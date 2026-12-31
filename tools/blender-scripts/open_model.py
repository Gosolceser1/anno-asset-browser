"""Open a converted Anno CFG bundle or RDM/GLB in Blender's full editing workspace.

Usage:
  blender --python open_model.py -- model.glb [--cfg path/to/asset.cfg --rda-dir path/to/rda]
"""
import logging
import os
import sys
import time

import bpy

# Blender 5.3 dropped --no-splash (it is read as a file name), and
# --factory-startup ignores saved prefs, so hide the splash from here.
try:
    bpy.context.preferences.view.show_splash = False
except (AttributeError, RuntimeError):
    pass

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import blender_viewport  # noqa: E402
from blender_rock_stone import configure_anno_rock  # noqa: E402
from blender_preview_utils import (
    configure_anno_material_alpha,
    configure_anno_multi_dye,
    configure_anno_alpha_fade,
    configure_anno_splat,
    remove_anno_cutout_faces,
    setup_preview_render_scene,
    verify_blender_scene_textures,
)

try:
    import debug_tools
except Exception:  # noqa: BLE001
    debug_tools = None


def _parse_args(argv):
    args = argv[argv.index("--") + 1:] if "--" in argv else []
    model = ""
    cfg_path = ""
    rda_dir = ""
    idx = 0
    while idx < len(args):
        token = args[idx]
        if token == "--cfg" and idx + 1 < len(args):
            cfg_path = args[idx + 1]
            idx += 2
        elif token == "--rda-dir" and idx + 1 < len(args):
            rda_dir = args[idx + 1]
            idx += 2
        elif not model:
            model = token
            idx += 1
        else:
            idx += 1
    return model, cfg_path, rda_dir


model, cfg_path, rda_dir = _parse_args(sys.argv)
if not model and not cfg_path:
    raise SystemExit("usage: open_model.py -- model.glb [--cfg asset.cfg --rda-dir rda_root]")

trace_id = os.environ.get("ANNO_RDA_TRACE_ID", "")
asset_label = os.environ.get("ANNO_RDA_ASSET", cfg_path or model)
output_rda_dir = os.environ.get("ANNO_RDA_OUTPUT_DIR", "").strip()
focus_preview = os.environ.get("ANNO_RDA_PREVIEW_FOCUS", "0").strip().lower() \
    in ("1", "true", "yes", "on")
started = time.perf_counter()


def _diag(message, **fields):
    fields.setdefault("trace_id", trace_id)
    fields.setdefault("model", model)
    fields.setdefault("cfg", cfg_path)
    fields.setdefault("asset", asset_label)
    if debug_tools is not None:
        debug_tools.log("blender-open", message, **fields)
    else:
        print(f"BLENDER_OPEN_DIAG: {message} {fields}")


# Loggers of the io_annocfg add-on.  Blender sets up no logging, so only their
# warnings reached the console and their info lines (multi-dye colours, shared
# animation materials, texture conversion) were lost; forward them to the
# app's debug.log under this run's trace id.
_ADDON_LOGGERS = ("AnnoObjects", "AnnoShaderBase", "AnnoTextureConversion",
                  "AnnocfgMaterial", "ShaderComponents", "GameRules", "RockStone")


# What the add-on warned of, [level, text], for blender_check.py, which runs in the same Blender.
_ADDON_TOLD = bpy.app.driver_namespace.setdefault("anno_addon_told", [])
_DEBUG_LEVELS = {"WARNING": "WARN", "ERROR": "ERROR", "CRITICAL": "ERROR"}


class _AddonLogForwarder(logging.Handler):
    def emit(self, record):
        try:
            message = record.getMessage()
        except Exception:  # noqa: BLE001 - a bad format string must not break the import
            message = str(record.msg)
        if record.levelno >= logging.WARNING:
            _ADDON_TOLD.append((record.levelname, message))
        if debug_tools is not None:
            debug_tools.log("blender-addon", message, logger=record.name,
                            level=_DEBUG_LEVELS.get(record.levelname, "INFO"),
                            trace_id=trace_id)
        print(f"ADDON_{record.levelname}: {record.name}: {message}")


def _forward_addon_logs():
    handler = _AddonLogForwarder(logging.INFO)
    for name in _ADDON_LOGGERS:
        addon_log = logging.getLogger(name)
        addon_log.setLevel(logging.INFO)
        addon_log.addHandler(handler)
        addon_log.propagate = False


_forward_addon_logs()


def _scene_counts():
    objects = list(bpy.context.scene.objects)
    meshes = [obj for obj in objects if obj.type == "MESH"]
    animated = [
        obj.name for obj in objects
        if getattr(obj, "animation_data", None)
        and getattr(obj.animation_data, "action", None)
    ]
    return {
        "scene_objects": len(objects),
        "mesh_objects": len(meshes),
        "unique_mesh_datablocks": len({id(obj.data) for obj in meshes}),
        "vertices": sum(len(obj.data.vertices) for obj in meshes),
        "polygons": sum(len(obj.data.polygons) for obj in meshes),
        "material_slots": sum(len(obj.material_slots) for obj in meshes),
        "armatures": sum(1 for obj in objects if obj.type == "ARMATURE"),
        "actions": len(bpy.data.actions),
        "animated_objects": animated[:12],
        "empty_objects": [obj.name for obj in objects if obj.type == "EMPTY"][:40],
        "mesh_object_names": [obj.name for obj in meshes[:100]],
    }


def _selected_object_count():
    selected = getattr(bpy.context, "selected_objects", None)
    if selected is not None:
        return len(selected)
    return sum(
        1 for obj in bpy.context.scene.objects
        if obj.select_get())


def _collection_name(label, fallback_path):
    """Build a clean Outliner collection name for the imported Anno asset."""
    raw = (label or "").strip()
    if raw:
        cleaned = raw
        for prefix in ("complete package ", "PARTIAL package "):
            if cleaned.startswith(prefix):
                cleaned = cleaned[len(prefix):]
        if " (" in cleaned:
            cleaned = cleaned.split(" (", 1)[0]
        cleaned = os.path.splitext(os.path.basename(cleaned))[0].strip()
        if cleaned:
            return cleaned[:60]
    stem = os.path.splitext(os.path.basename(fallback_path or ""))[0].strip()
    return (stem or "Anno Asset")[:60]


def _sync_annocfg_tool_prefs(rda_target):
    """Enable io_annocfg and ensure its tool paths and rda folder are ready."""
    import addon_utils
    addon_utils.enable("io_annocfg", default_set=True)
    import io_annocfg
    from io_annocfg.tool_paths import find_tool_path

    prefs = bpy.context.preferences.addons["io_annocfg"].preferences
    tool_specs = (
        ("path_to_rdm4", ("RDM4",), ("rdm4-bin.exe", "rdm4-bin", "rdm4")),
        ("path_to_texconv", ("TEXCONV",), ("texconv.exe", "texconv")),
        ("path_to_filedb_reader", ("FILEDB_READER", "FILEDBREADER"),
         ("FileDBReader.exe", "FileDBReader")),
    )
    for attr, env_names, exe_names in tool_specs:
        current = getattr(prefs, attr, "")
        resolved = find_tool_path(current, env_names, exe_names, io_annocfg.__file__)
        if resolved and resolved != current:
            setattr(prefs, attr, resolved)
    previous_rda = getattr(prefs, "path_to_rda_folder", "")
    if rda_target and os.path.isdir(rda_target):
        prefs.path_to_rda_folder = rda_target
    # Bundle staging carries the shipped texture LODs (normally _0.dds); force the
    # add-on to request that quality so Blender does not look for an absent _1/_2.
    if getattr(prefs, "texture_quality", "0") != "0":
        try:
            prefs.texture_quality = "0"
            _diag("texture quality forced to high for staged bundle")
        except (AttributeError, TypeError) as exc:
            _diag("could not force texture quality; textures may be missing "
                  "(add-on will look for absent _1/_2 LODs)",
                  level="WARN", current=getattr(prefs, "texture_quality", ""),
                  error=f"{type(exc).__name__}: {exc}")
    # A cached SubFile can shadow the freshly staged bundle (upstream README warns
    # that cache mistakes persist); always parse the bundle for a launched preview.
    if getattr(prefs, "cfg_cache_loading_enabled_bool", False):
        try:
            prefs.cfg_cache_loading_enabled_bool = False
            _diag("cfg cache loading disabled for staged bundle")
        except (AttributeError, TypeError) as exc:
            _diag("could not disable cfg cache loading; a cached SubFile may "
                  "shadow the staged bundle", level="WARN",
                  error=f"{type(exc).__name__}: {exc}")
    return prefs, previous_rda


def _import_native_cfg(cfg_file, rda_root, pre_ids):
    """Import full Anno .cfg/.ifo/.fc hierarchy via io_annocfg for round-trip modding."""
    if not cfg_file or not os.path.isfile(cfg_file) or not rda_root or not os.path.isdir(rda_root):
        return False, [], []
    try:
        prefs, previous_rda = _sync_annocfg_tool_prefs(rda_root)
        op = getattr(bpy.ops, "import").anno_cfg_files
        res = op(
            filepath=cfg_file,
            files=[{"name": os.path.basename(cfg_file)}],
            also_import_ifo=True,
            also_import_cf7=True,
        )
        imported = [obj for obj in bpy.context.scene.objects if id(obj) not in pre_ids]
        meshes = [obj for obj in imported if obj.type == "MESH"]
        if "FINISHED" in res and meshes:
            # Keep rda folder pointing to a valid directory so Export -> Anno (.cfg) works immediately.
            if previous_rda and os.path.isdir(previous_rda):
                prefs.path_to_rda_folder = previous_rda
            elif output_rda_dir and os.path.isdir(os.path.join(output_rda_dir, "data")):
                prefs.path_to_rda_folder = output_rda_dir
            else:
                prefs.path_to_rda_folder = rda_root
            _diag("native io_annocfg import complete",
                  import_result=tuple(res),
                  imported_objects=len(imported),
                  rda_folder=prefs.path_to_rda_folder,
                  **_scene_counts())
            return True, imported, meshes
        _diag("native io_annocfg import produced no meshes; falling back to GLB",
              import_result=tuple(res), imported_objects=len(imported))
        for obj in imported:
            try:
                bpy.data.objects.remove(obj, do_unlink=True)
            except ReferenceError:
                pass
    except Exception as exc:  # noqa: BLE001
        _diag("native io_annocfg import failed; falling back to GLB",
              error=f"{type(exc).__name__}: {exc}")
        for obj in [o for o in list(bpy.context.scene.objects) if id(o) not in pre_ids]:
            try:
                bpy.data.objects.remove(obj, do_unlink=True)
            except ReferenceError:
                pass
    return False, [], []


_CURRENT_STAGE = "startup"
_previous_excepthook = sys.excepthook


def _diagnostic_excepthook(exc_type, exc, tb):
    if debug_tools is not None:
        debug_tools.exception(
            "blender-open", (exc_type, exc, tb), trace_id=trace_id,
            asset=asset_label, model=model, stage=_CURRENT_STAGE)
    _previous_excepthook(exc_type, exc, tb)


sys.excepthook = _diagnostic_excepthook

_CURRENT_STAGE = "prepare scene"
# Keep Blender's full default workspaces, Outliner, Properties, Camera, Light,
# and user add-ons intact; only clear pre-existing starter mesh objects (such as
# the default Cube) so the user lands in a full editing workspace ready to work.
starter_meshes = [obj for obj in list(bpy.context.scene.objects) if obj.type == "MESH"]
for obj in starter_meshes:
    starter_data = obj.data
    bpy.data.objects.remove(obj, do_unlink=True)
    # The default Cube's mesh would linger as orphan data holding "Material".
    if starter_data is not None and starter_data.users == 0:
        bpy.data.meshes.remove(starter_data)
pre_import_ids = {id(obj) for obj in bpy.context.scene.objects}

# Always ensure io_annocfg tool preferences are populated even when opening a standalone GLB/RDM.
try:
    _sync_annocfg_tool_prefs(
        output_rda_dir if (output_rda_dir and os.path.isdir(output_rda_dir)) else rda_dir)
except Exception as exc:  # noqa: BLE001
    _diag("io_annocfg preference sync skipped", error=f"{type(exc).__name__}: {exc}")
# The add-on detects 117 vs 1800 from the cfg itself; the app already knows,
# so hand it over (a 117 feedback-only cfg has no material markers to detect).
try:
    bpy.context.scene["anno_game"] = os.environ.get("ANNO_RDA_GAME", "")
except Exception as exc:  # noqa: BLE001
    _diag("could not pass the game to the add-on", error=f"{type(exc).__name__}: {exc}")
blender_viewport.sharpen_textures(_diag)

_CURRENT_STAGE = "native CFG import"
native_ok, imported_objects, imported_meshes = _import_native_cfg(
    cfg_path, rda_dir, pre_import_ids)
import_mode = "io_annocfg" if native_ok else "glb"

if not native_ok and model and os.path.isfile(model):
    _diag("GLB import start", glb_bytes=os.path.getsize(model),
          removed_starter_meshes=len(starter_meshes))
    _CURRENT_STAGE = "GLB import"
    # Blender draws a grey ball for each joint that has none after it; it would lie there as a mesh of the object.
    _gltf_has = bpy.ops.import_scene.gltf.get_rna_type().properties.keys()
    _wishes = {"disable_bone_shape": True} if "disable_bone_shape" in _gltf_has else {}
    # The strength of a lamp in the file counts from a white surface as 1, not in lumens.
    if "export_import_convert_lighting_mode" in _gltf_has:
        _wishes["export_import_convert_lighting_mode"] = "COMPAT"
    import_result = bpy.ops.import_scene.gltf(filepath=model, **_wishes)
    from blender_smoke import by_night
    _by_night = by_night()              # out of the way until the end: its own scene and collection
    imported_objects = [obj for obj in bpy.context.scene.objects
                        if id(obj) not in pre_import_ids and obj.name not in _by_night]
    imported_meshes = [obj for obj in imported_objects if obj.type == "MESH"]
    _diag("GLB import complete", import_result=tuple(import_result),
          imported_objects=len(imported_objects), **_scene_counts())

    # Organize imported GLB objects into a dedicated Outliner collection named after the asset.
    _CURRENT_STAGE = "organize collection"
    if imported_objects:
        col_name = _collection_name(asset_label, cfg_path or model)
        asset_collection = bpy.data.collections.new(col_name)
        bpy.context.scene.collection.children.link(asset_collection)
        for obj in imported_objects:
            if obj.name not in asset_collection.objects:
                asset_collection.objects.link(obj)
            for parent_col in list(obj.users_collection):
                if parent_col is not asset_collection:
                    parent_col.objects.unlink(obj)

    # CUT_OUT_TERRAIN / CUT_OUT_WATER meshes are engine stencil volumes, not visible
    # surfaces. Keep package contents in the GLB but omit these faces from the viewport.
    _CURRENT_STAGE = "cutout filtering"
    meshes = imported_meshes or [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
    cutout_faces, cutout_meshes = remove_anno_cutout_faces(meshes)
    _diag("cutout filter complete", faces_removed=cutout_faces,
          meshes_changed=cutout_meshes, **_scene_counts())
    if cutout_faces:
        print(f"PREVIEW_CUTOUTS: removed {cutout_faces} faces from {cutout_meshes} mesh(es)")

    # Honor explicit GLB/PRP alpha mode and cutoff instead of treating every
    # alpha-bearing base-color image as transparent.
    _CURRENT_STAGE = "material alpha configuration"
    for material in bpy.data.materials:
        configure_anno_material_alpha(material)
    _diag("material alpha configured", material_count=len(bpy.data.materials))

    # 117 MULTI_DYE skin, hair and cloth: tint by the palette colours the GLB
    # records; the glTF importer alone leaves people stone-grey.
    _CURRENT_STAGE = "multi-dye tint"
    try:
        from glb_io import read_glb_file
        _model_glb = read_glb_file(model)
        _mask_images = {}
        tinted = sum(configure_anno_multi_dye(material, _model_glb, _mask_images)
                     for material in list(bpy.data.materials))
        _diag("multi-dye materials tinted", materials=tinted)
    except Exception as exc:  # noqa: BLE001 - grey people beat a failed preview
        _diag("multi-dye tint skipped", error=f"{type(exc).__name__}: {exc}")

    # 117 splat-map grounds and decal edge fades (extras.annoRda.splat /
    # alphaFade): the glTF importer knows neither, so grounds showed their grey
    # tint map and decals ended in hard squares.
    _CURRENT_STAGE = "splat grounds and decal fades"
    try:
        from glb_io import read_glb_file
        _extra_glb = read_glb_file(model)
        _extra_images = {}
        splat_count = sum(configure_anno_splat(material, _extra_glb, _extra_images)
                          for material in list(bpy.data.materials))
        fade_count = sum(configure_anno_alpha_fade(material, _extra_glb, _extra_images)
                         for material in list(bpy.data.materials))
        rock_count = sum(configure_anno_rock(material, _extra_glb, _extra_images)
                         for material in list(bpy.data.materials))
        _diag("splat grounds and decal fades configured", splat=splat_count, fades=fade_count,
              rocks=rock_count)
    except Exception as exc:  # noqa: BLE001 - a plain ground beats a failed preview
        _diag("splat grounds and decal fades skipped", error=f"{type(exc).__name__}: {exc}")
else:
    meshes = imported_meshes or [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]

# What the wind of the game moves, by the formula of its own shaders; the GLB has it for both ways.
_CURRENT_STAGE = "wind"
if model and os.path.isfile(model):
    try:
        from blender_wind import configure_anno_wind
        from glb_io import read_glb_file
        blown = configure_anno_wind([obj for obj in meshes if obj.type == "MESH"],
                                    read_glb_file(model), native_ok)
        _diag("wind configured", meshes=blown)
    except Exception as exc:  # noqa: BLE001 - what stands still beats a failed preview
        _diag("wind skipped", error=f"{type(exc).__name__}: {exc}")

# Smoke, fire and sparks, after the wind that carries them.
_CURRENT_STAGE = "smoke"
if model and os.path.isfile(model):
    try:
        from blender_smoke import configure_anno_smoke
        from glb_io import read_glb_file
        _made, _failed = configure_anno_smoke(read_glb_file(model), native_ok)
        _diag("smoke configured", effects=_made, failed=_failed)
    except Exception as exc:  # noqa: BLE001 - an object without its smoke beats a failed preview
        _diag("smoke skipped", error=f"{type(exc).__name__}: {exc}")

# What is there only now and then; the add-on's own import has no numbers of the file's nodes.
_CURRENT_STAGE = "comes and goes"
if model and os.path.isfile(model) and not native_ok:
    try:
        from blender_comes import configure_anno_comes
        from glb_io import read_glb_file
        _diag("comes and goes configured", parts=configure_anno_comes(read_glb_file(model)))
    except Exception as exc:  # noqa: BLE001 - what always stands there beats a failed preview
        _diag("comes and goes skipped", error=f"{type(exc).__name__}: {exc}")

# The ways of people around it, before the sounds: they can make the scene longer.
_CURRENT_STAGE = "ways of people"
if model and os.path.isfile(model) and not native_ok:
    try:
        from blender_walks import configure_anno_walks
        from glb_io import read_glb_file
        _diag("ways of people configured", people=configure_anno_walks(read_glb_file(model)))
    except Exception as exc:  # noqa: BLE001 - people who stand beat a failed preview
        _diag("ways of people skipped", error=f"{type(exc).__name__}: {exc}")

# What it sounds like, from the folder beside the model.
_CURRENT_STAGE = "sounds"
if model and os.path.isfile(model):
    try:
        from blender_sounds import configure_anno_sounds
        _diag("sounds configured", sounds=configure_anno_sounds(model))
    except Exception as exc:  # noqa: BLE001 - a silent object beats a failed preview
        _diag("sounds skipped", error=f"{type(exc).__name__}: {exc}")

# Second pictures and the rooms behind windows, before the night: it shines less in a dark room.
_CURRENT_STAGE = "pictures over pictures"
if model and os.path.isfile(model):
    try:
        from blender_pictures import (configure_anno_changes, configure_anno_rooms,
                                      configure_anno_second)
        from glb_io import read_glb_file
        _own = [obj for obj in meshes if obj.type == "MESH"], read_glb_file(model), native_ok
        _diag("pictures over pictures configured", second=configure_anno_second(*_own),
              changes=configure_anno_changes(*_own),
              rooms=configure_anno_rooms(*_own))
    except Exception as exc:  # noqa: BLE001 - the first picture beats a failed preview
        _diag("pictures over pictures skipped", error=f"{type(exc).__name__}: {exc}")

# The windows that shine by night; dark until the empty "Night" says otherwise.
_CURRENT_STAGE = "night"
if model and os.path.isfile(model):
    try:
        from blender_night import configure_anno_night
        from glb_io import read_glb_file
        lit = configure_anno_night([obj for obj in meshes if obj.type == "MESH"],
                                   read_glb_file(model), native_ok)
        _diag("night configured", materials=lit)
    except Exception as exc:  # noqa: BLE001 - dark windows beat a failed preview
        _diag("night skipped", error=f"{type(exc).__name__}: {exc}")

# Depth by a map of heights: after all that adds pictures, which are read by it too.
_CURRENT_STAGE = "relief"
if model and os.path.isfile(model):
    try:
        from blender_relief import configure_anno_relief
        from glb_io import read_glb_file
        deep = configure_anno_relief([obj for obj in meshes if obj.type == "MESH"],
                                     read_glb_file(model), native_ok)
        _diag("relief configured", materials=deep)
    except Exception as exc:  # noqa: BLE001 - a flat surface beats a failed preview
        _diag("relief skipped", error=f"{type(exc).__name__}: {exc}")

# Pictures that slide: after the relief, whose places slide with them.
_CURRENT_STAGE = "slides"
if model and os.path.isfile(model):
    try:
        from blender_pictures import configure_anno_slides
        from glb_io import read_glb_file
        slid = configure_anno_slides([obj for obj in meshes if obj.type == "MESH"],
                                     read_glb_file(model), native_ok)
        _diag("slides configured", materials=slid)
    except Exception as exc:  # noqa: BLE001 - a still picture beats a failed preview
        _diag("slides skipped", error=f"{type(exc).__name__}: {exc}")

_CURRENT_STAGE = "render scene"
try:
    preview_camera = setup_preview_render_scene(meshes)
    _diag("render scene prepared",
          camera=getattr(preview_camera, "name", ""),
          **_scene_counts())
except Exception as exc:  # noqa: BLE001
    _diag("render scene setup failed", error=f"{type(exc).__name__}: {exc}")

# Pack imported textures into the in-memory .blend so saving immediately keeps
# every texture even after the temporary staging folder is cleaned up.
_CURRENT_STAGE = "pack textures"
try:
    bpy.ops.file.pack_all()
except Exception as exc:  # noqa: BLE001
    _diag("pack_all skipped", error=f"{type(exc).__name__}: {exc}")

_CURRENT_STAGE = "texture verification"
try:
    _tex_audit = verify_blender_scene_textures(bpy)
    _tex_warn = (_tex_audit["broken_images"] > 0
                 or _tex_audit["broken_base_color_materials"] > 0)
    _diag("scene texture verification",
          level="WARN" if _tex_warn else "INFO",
          **_tex_audit)
    if _tex_warn:
        print(
            f"PREVIEW_WARNING: {_tex_audit['broken_images']} broken image(s), "
            f"{_tex_audit['broken_base_color_materials']} broken Base Color material(s)"
        )
except Exception as exc:  # noqa: BLE001
    _diag("scene texture verification failed", error=f"{type(exc).__name__}: {exc}")

# Give the scene a permanent home at once: the staging folder is deleted when
# Blender closes, so Ctrl+S must never point there.
save_blend = os.environ.get("ANNO_RDA_SAVE_BLEND", "").strip()
saved_blend = ""
try:
    import blender_project
    blender_project.register_save_handler(
        game=os.environ.get("ANNO_RDA_GAME", ""),
        source=os.environ.get("ANNO_RDA_SOURCE", ""), import_mode=import_mode)
except Exception as exc:  # noqa: BLE001
    _diag("project save handler unavailable", error=f"{type(exc).__name__}: {exc}")
if save_blend:
    _CURRENT_STAGE = "initial save"
    try:
        os.makedirs(os.path.dirname(save_blend), exist_ok=True)
        result = bpy.ops.wm.save_as_mainfile(filepath=save_blend, check_existing=False,
                                             compress=True, relative_remap=False)
        saved_blend = bpy.data.filepath
        print(f"PREVIEW_SAVED: {saved_blend}")
        _diag("scene saved to permanent file", path=saved_blend, result=tuple(result))
    except Exception as exc:  # noqa: BLE001
        _diag("initial save failed: Ctrl+S will ask for a path", path=save_blend,
              error=f"{type(exc).__name__}: {exc}", level="WARN")

def _hide_helper_subtrees(imported):
    """Hide engine-only IFOFILE/FCFILE helper wireframes in the viewport by default.

    All objects remain intact in the Outliner (1 click to show) and are still
    exported by io_annocfg (which walks bpy.data.objects).
    """
    helper_roots = {
        obj for obj in imported
        if obj.name in ("IFOFILE", "FCFILE")
        or obj.name.startswith(("IFOFILE.", "FCFILE.", "MeshHeightmap"))
    }
    if not helper_roots:
        return 0
    hidden = 0
    for obj in imported:
        cur = obj
        is_helper = False
        while cur is not None:
            if cur in helper_roots:
                is_helper = True
                break
            cur = cur.parent
        if is_helper:
            try:
                obj.hide_set(True)
                hidden += 1
            except RuntimeError:
                pass
    return hidden


_CURRENT_STAGE = "prepare selection"
hidden_helpers = _hide_helper_subtrees(imported_objects) if native_ok else 0
frame_targets = [
    obj for obj in meshes
    if not obj.hide_get() and not obj.name.startswith(("IFO", "MeshHeightmap"))
] or meshes
for obj in bpy.context.scene.objects:
    try:
        obj.select_set(obj in frame_targets)
    except RuntimeError:
        pass
root_expected = f"MAIN_FILE_{os.path.basename(cfg_path)}" if cfg_path else ""
main_root = (
    next((obj for obj in imported_objects if obj.parent is None and obj.name == root_expected), None)
    or next((obj for obj in imported_objects if obj.parent is None and obj.name.startswith("MAIN_FILE_")), None)
    or next((obj for obj in imported_objects if obj.name.startswith("MAIN_FILE_")), None)
)
active_target = main_root or (frame_targets[0] if frame_targets else (imported_objects[0] if imported_objects else None))
if active_target is not None:
    try:
        bpy.context.view_layer.objects.active = active_target
    except (AttributeError, RuntimeError):
        pass
_diag("selection prepared", import_mode=import_mode,
      hidden_helpers=hidden_helpers,
      selected_objects=_selected_object_count(),
      active_object=getattr(bpy.context.view_layer.objects.active, "name", ""),
      **_scene_counts())


def frame_selected_view():
    global _CURRENT_STAGE
    _CURRENT_STAGE = "viewport framing"
    """Wait for Blender's UI screen, then frame the imported selection."""
    frame_selected_view.attempts += 1
    window_manager = getattr(bpy.context, "window_manager", None)
    windows = list(getattr(window_manager, "windows", ()) or ())
    active_window = getattr(bpy.context, "window", None)
    if active_window is not None and active_window not in windows:
        windows.insert(0, active_window)

    last_error = ""
    for window in windows:
        screen = getattr(window, "screen", None)
        if screen is None:
            continue
        for area in screen.areas:
            if area.type != "VIEW_3D":
                continue
            region = next(
                (item for item in area.regions if item.type == "WINDOW"), None)
            if region is None:
                continue
            space = area.spaces.active
            try:
                try:
                    space.shading.type = "MATERIAL"
                except (AttributeError, TypeError):
                    pass
                space.region_3d.view_perspective = "PERSP"
                with bpy.context.temp_override(
                        window=window, screen=screen, area=area, region=region):
                    result = bpy.ops.view3d.view_selected(use_all_regions=False)
                if "FINISHED" not in result:
                    last_error = f"view_selected returned {result}"
                    continue
                focus_succeeded = False
                if focus_preview:
                    try:
                        with bpy.context.temp_override(
                                window=window, screen=screen, area=area, region=region):
                            focus_result = bpy.ops.screen.screen_full_area(
                                use_hide_panels=True)
                        if "FINISHED" in focus_result:
                            focused_screen = getattr(window, "screen", None)
                            focused_area = next(
                                (item for item in getattr(
                                    focused_screen, "areas", ())
                                 if item.type == "VIEW_3D"),
                                None)
                            focused_region = next(
                                (item for item in getattr(
                                    focused_area, "regions", ())
                                 if item.type == "WINDOW"),
                                None) if focused_area is not None else None
                            if focused_area is not None and focused_region is not None:
                                focused_area.spaces.active.region_3d.view_perspective = "PERSP"
                                with bpy.context.temp_override(
                                        window=window, screen=focused_screen,
                                        area=focused_area, region=focused_region):
                                    focus_frame_result = bpy.ops.view3d.view_selected(
                                        use_all_regions=False)
                                focus_succeeded = "FINISHED" in focus_frame_result
                    except Exception as exc:  # noqa: BLE001
                        _diag("viewport focus failed", error=f"{type(exc).__name__}: {exc}")
            except Exception as exc:  # noqa: BLE001
                last_error = f"{type(exc).__name__}: {exc}"
                continue
            print(
                f"PREVIEW_VIEWPORT: framed ({import_mode})"
                + ("; focused 3D view" if focus_succeeded else ""))
            _diag("viewport framed", import_mode=import_mode,
                  attempts=frame_selected_view.attempts,
                  elapsed_ms=round((time.perf_counter() - started) * 1000, 1),
                  selected_objects=_selected_object_count(),
                  focus_mode=focus_succeeded)
            return None

    if frame_selected_view.attempts < 40:
        return 0.1
    detail = f" ({last_error})" if last_error else ""
    print(f"PREVIEW_VIEWPORT: no usable 3D view after waiting{detail}")
    _diag("viewport framing unavailable", import_mode=import_mode,
          attempts=frame_selected_view.attempts,
          elapsed_ms=round((time.perf_counter() - started) * 1000, 1),
          last_error=last_error, **_scene_counts())
    return None


frame_selected_view.attempts = 0
if bpy.app.background:
    print(f"PREVIEW_VIEWPORT: skipped in background Blender ({import_mode})")
    _diag("viewport framing skipped in background", import_mode=import_mode, **_scene_counts())
else:
    _diag("viewport framing scheduled", import_mode=import_mode)
    bpy.app.timers.register(frame_selected_view, first_interval=0.1)

# Diagnostic hook: render the prepared F12 scene without opening the GUI.
verify_render = os.environ.get("ANNO_RDA_RENDER_AFTER", "").strip()
if verify_render:
    _CURRENT_STAGE = "verification render"
    try:
        bpy.context.scene.render.filepath = verify_render
        result = bpy.ops.render.render(write_still=True)
        print(f"PREVIEW_RENDER: {tuple(result)} {verify_render}")
        _diag("verification render complete", output=verify_render,
              render_result=tuple(result))
    except Exception as exc:  # noqa: BLE001
        _diag("verification render failed", error=f"{type(exc).__name__}: {exc}")
        raise
