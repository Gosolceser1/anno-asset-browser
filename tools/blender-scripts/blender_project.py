"""Blender-side half of the app <-> Blender project loop (runs inside Blender).

Every save of a project .blend also writes, next to it:
    <name>.glb                 what the app's viewer shows for the project
    <name>.anno-project.json   game, source asset, file names, save time
so the app can preview the edited scene and reopen the .blend for more work.
"""
import json
import os
import time

import blender_glb_images

try:
    import bpy
except ImportError:  # the app uses fix_glb_alpha without Blender
    bpy = None

MANIFEST_SUFFIX = ".anno-project.json"


def project_files(blend_path):
    stem = os.path.splitext(blend_path)[0]
    return stem + ".glb", stem + MANIFEST_SUFFIX


def _log(message, **fields):
    try:
        import debug_tools
        debug_tools.log("blender-project", message, **fields)
    except Exception:  # noqa: BLE001
        print("BLENDER_PROJECT:", message, fields)


_CUTOUT_WORDS = ("plant", "leaf", "leaves", "foliage", "grass", "ivy", "vine", "palm",
                 "cutout", "fence", "hair", "cloth_alpha", "decal")


def fix_glb_alpha(glb_path):
    """Blender's glTF exporter marks every material whose diffuse alpha is wired
    as BLEND; Anno's model shader only uses that alpha as a cut-out. Opaque
    walls came back half transparent ("ghost" buildings). Rewrite the GLB:
    BLEND -> MASK (cut-out) for foliage-like materials, else OPAQUE."""
    import struct
    with open(glb_path, "rb") as fh:
        data = fh.read()
    if data[:4] != b"glTF":
        return 0
    json_len = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20:20 + json_len].decode("utf-8"))
    rest = data[20 + json_len:]
    changed = 0
    for material in doc.get("materials", []):
        if material.get("alphaMode") != "BLEND":
            continue
        name = (material.get("name") or "").lower()
        if any(word in name for word in _CUTOUT_WORDS):
            material["alphaMode"] = "MASK"
            material["alphaCutoff"] = 0.5
        else:
            material.pop("alphaMode", None)
            material.pop("alphaCutoff", None)
        changed += 1
    if not changed:
        return 0
    blob = json.dumps(doc, separators=(",", ":")).encode("utf-8")
    blob += b" " * ((4 - len(blob) % 4) % 4)
    total = 12 + 8 + len(blob) + len(rest)
    with open(glb_path, "wb") as fh:
        fh.write(b"glTF" + struct.pack("<II", 2, total))
        fh.write(struct.pack("<I", len(blob)) + b"JSON" + blob)
        fh.write(rest)
    return changed


# Node name -> input that carries a rule glTF cannot hold (alpha cut, sheen,
# occlusion on the base colour: io_annocfg shader_node_templates.py). Unhooked,
# the input's default leaves the base colour and alpha as their textures say.
PREVIEW_ONLY_INPUTS = {"AnnoAlphaTest": 0, "AnnoSheen": 0, "AnnoOcclusion": 2}


def _glb_unsafe_input(node):
    if node.bl_idname == "ShaderNodeBump":
        return node.inputs.get("Height")
    index = PREVIEW_ONLY_INPUTS.get(getattr(node, "name", ""))
    return None if index is None else node.inputs[index]


def _detach_glb_unsafe_links():
    """Unhook every Bump node's Height input and the preview-only rules;
    returns the links to restore.

    io_annocfg feeds a height map (cHeightMap, parallax) into a Bump node
    whose Normal input carries the real normal map. Blender's glTF exporter
    follows the first image it meets upstream of the BSDF Normal, so the
    grey height map was exported as normalTexture (bogus bumps on every
    117 "prlx" material and decal in the project preview). glTF has no
    height slot, so the link only has to be gone while the exporter runs."""
    trees = [group for group in bpy.data.node_groups if group.bl_idname == "ShaderNodeTree"]
    trees += [material.node_tree for material in bpy.data.materials if material.node_tree]
    detached = []
    for tree in trees:
        for node in tree.nodes:
            socket = _glb_unsafe_input(node)
            for link in list(socket.links if socket is not None else ()):
                detached.append((tree, link.from_socket, link.to_socket))
                tree.links.remove(link)
    return detached


def _reattach(detached):
    for tree, from_socket, to_socket in detached:
        tree.links.new(from_socket, to_socket)


def write_project(blend_path, game="", source="", import_mode=""):
    glb, manifest = project_files(blend_path)
    started = time.perf_counter()
    previous = {}
    if os.path.isfile(manifest):
        try:
            with open(manifest, encoding="utf-8") as fh:
                previous = json.load(fh)
        except (OSError, ValueError):
            previous = {}
    try:
        detached = _detach_glb_unsafe_links()
        try:
            # Hidden engine helpers (IFO/FC wireframes) stay out of the preview.
            # No movements: the app reads none from it (rust/export/src/opened.rs), and Blender would work
            # through every frame of each at every save, minutes for a building with people.
            with blender_glb_images.each_picture_once(_log):
                result = bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB",
                                                   use_visible=True, export_extras=True,
                                                   export_animations=False)
        finally:
            _reattach(detached)
        if detached:
            _log("height maps and preview-only rules kept out of the GLB", path=glb, links=len(detached))
        glb_ok = "FINISHED" in result and os.path.isfile(glb)
        if glb_ok:
            fixed = fix_glb_alpha(glb)
            if fixed:
                _log("project GLB alpha fixed (BLEND -> opaque / cut-out)", path=glb, materials=fixed)
    except Exception as exc:  # noqa: BLE001
        glb_ok = False
        _log("project GLB export failed", path=glb, error=f"{type(exc).__name__}: {exc}", level="ERROR")
    data = {
        "format": 1,
        "game": game or previous.get("game", ""),
        "source": source or previous.get("source", ""),
        "import_mode": import_mode or previous.get("import_mode", ""),
        "blend": os.path.basename(blend_path),
        "glb": os.path.basename(glb) if glb_ok else previous.get("glb", ""),
        "saved_at": time.strftime("%Y-%m-%d %H:%M:%S"),
        "objects": len(bpy.data.objects),
        "saves": int(previous.get("saves", 0)) + 1,
    }
    with open(manifest, "w", encoding="utf-8") as fh:
        json.dump(data, fh, indent=2)
    _log("project written", blend=blend_path, glb=glb if glb_ok else "", game=data["game"],
         source=data["source"], ms=round((time.perf_counter() - started) * 1000, 1))
    return data


def register_save_handler(game="", source="", import_mode=""):
    """Write the GLB + manifest after every save of this session."""
    def _on_save(_dummy=None, *_args):
        path = bpy.data.filepath
        if path:
            try:
                write_project(path, game, source, import_mode)
            except Exception as exc:  # noqa: BLE001
                _log("project update failed", path=path, error=f"{type(exc).__name__}: {exc}",
                     level="ERROR")
    _on_save.__name__ = "anno_project_on_save"
    for handler in list(bpy.app.handlers.save_post):
        if getattr(handler, "__name__", "") == "anno_project_on_save":
            bpy.app.handlers.save_post.remove(handler)
    bpy.app.handlers.save_post.append(_on_save)
    return _on_save
