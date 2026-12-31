"""Headless round-trip check, run inside Blender after open_model.py.

    blender --background --factory-startup --python open_model.py \
            --python blender_check.py -- model.glb [--cfg x.cfg --rda-dir dir]

Env:
    ANNO_RDA_CHECK_REPORT  JSON report path (required)
    ANNO_RDA_SAVE_BLEND    the .blend open_model.py saved (re-opened here)
    ANNO_RDA_CHECK_EXPORT  folder for the io_annocfg .cfg export test

Checks: nothing missing (what the add-on told, the meshes of the GLB), every object local
and editable, materials and images resolvable (packed or on disk), armatures/actions, save -> reopen gives the same scene,
no missing files after reopen, native CFG export writes outside the temp dir.
"""
import json
import os
import sys
import tempfile
import time
import traceback

import bpy

REPORT = os.environ.get("ANNO_RDA_CHECK_REPORT", "").strip()
SAVED = os.environ.get("ANNO_RDA_SAVE_BLEND", "").strip()
EXPORT_DIR = os.environ.get("ANNO_RDA_CHECK_EXPORT", "").strip()
result = {"checks": {}, "problems": [], "warnings": [], "started": time.time()}


def problem(text):
    result["problems"].append(text)


def warn(text):
    result["warnings"].append(text)


def snapshot():
    objects = list(bpy.data.objects)
    meshes = [o for o in objects if o.type == "MESH"]
    return {
        "objects": len(objects),
        "meshes": len(meshes),
        "vertices": sum(len(o.data.vertices) for o in meshes),
        "polygons": sum(len(o.data.polygons) for o in meshes),
        "materials": len([m for m in bpy.data.materials if m.users]),
        "images": len([i for i in bpy.data.images if i.source in ("FILE", "SEQUENCE", "TILED")]),
        "packed_images": len([i for i in bpy.data.images if i.packed_file is not None]),
        "armatures": len([o for o in objects if o.type == "ARMATURE"]),
        "actions": len(bpy.data.actions),
        "collections": len(bpy.data.collections),
    }


def check_nothing_is_missing():
    """What the add-on could not bring in, and what a GLB has that the scene does not."""
    lost, others = [], []
    for level, text in bpy.app.driver_namespace.get("anno_addon_told", ()):
        told = others if level == "WARNING" else lost
        if text not in told:            # a prop that stands there often is told each time
            told.append(text)
    result["checks"]["addon_lost"] = len(lost)
    if lost:
        problem(f"{len(lost)} parts are missing: {lost[:5]}")
    if others:
        warn(f"{len(others)} warnings of the add-on: {others[:5]}")
    model = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv[:-1] else ""
    if result["import_mode"] != "glb" or not os.path.isfile(model):
        return
    from glb_io import read_glb_file
    wanted = sum("mesh" in node for node in read_glb_file(model).doc.get("nodes", ()))
    result["checks"]["glb_meshes"] = wanted
    if result["opened"]["meshes"] < wanted:
        problem(f"the file has {wanted} meshes, the scene {result['opened']['meshes']}")


def check_local_and_editable():
    linked = [o.name for o in bpy.data.objects if o.library is not None or o.override_library is not None]
    if linked:
        problem(f"{len(linked)} linked/override objects are not editable: {linked[:5]}")
    instanced = [o.name for o in bpy.data.objects if o.instance_type == "COLLECTION" and o.instance_collection]
    if instanced:
        warn(f"{len(instanced)} collection instances (edit the source collection): {instanced[:5]}")
    import bmesh
    tested = 0
    for obj in [o for o in bpy.data.objects if o.type == "MESH"][:8]:
        mesh = obj.data
        if mesh.library is not None:
            problem(f"mesh {mesh.name} is library data")
            continue
        before = len(mesh.vertices)
        bm = bmesh.new()
        try:
            bm.from_mesh(mesh)
            if bm.verts:
                bm.verts.ensure_lookup_table()
                original = bm.verts[0].co.copy()
                bm.verts[0].co.x += 0.25
                bm.to_mesh(mesh)
                moved = abs(mesh.vertices[0].co.x - original.x - 0.25) < 1e-4
                bm.verts[0].co = original
                bm.to_mesh(mesh)
                if not moved:
                    problem(f"mesh {mesh.name}: vertex edit did not stick")
            if len(mesh.vertices) != before:
                problem(f"mesh {mesh.name}: vertex count changed by an edit round trip")
            tested += 1
        except Exception as exc:  # noqa: BLE001
            problem(f"mesh {mesh.name} not editable: {type(exc).__name__}: {exc}")
        finally:
            bm.free()
    # Object transforms must be writable (not locked by drivers/constraints).
    for obj in list(bpy.data.objects)[:8]:
        try:
            old = obj.location.copy()
            obj.location.x += 1.0
            obj.location = old
        except Exception as exc:  # noqa: BLE001
            problem(f"object {obj.name} cannot move: {exc}")
    result["checks"]["edited_meshes"] = tested


def check_materials_and_images():
    missing_images = []
    for image in bpy.data.images:
        if image.source not in ("FILE", "SEQUENCE", "TILED"):
            continue
        if image.packed_file is not None:
            continue
        path = bpy.path.abspath(image.filepath)
        if not path or not os.path.isfile(path):
            missing_images.append(f"{image.name} -> {image.filepath}")
        elif tempfile.gettempdir().lower() in os.path.abspath(path).lower():
            problem(f"image {image.name} points into the temp folder (lost when Blender closes): {path}")
    if missing_images:
        problem(f"{len(missing_images)} images missing: {missing_images[:5]}")
    empty_nodes = []
    for material in bpy.data.materials:
        if not material.use_nodes or material.node_tree is None:
            continue
        for node in material.node_tree.nodes:
            if node.type == "TEX_IMAGE" and node.image is None:
                empty_nodes.append(material.name)
    if empty_nodes:
        warn(f"{len(empty_nodes)} image nodes without an image: {sorted(set(empty_nodes))[:5]}")
    untextured = [m.name for m in bpy.data.materials if m.users and m.use_nodes and m.node_tree
                  and not any(n.type == "TEX_IMAGE" for n in m.node_tree.nodes)]
    result["checks"]["untextured_materials"] = len(untextured)


def check_animation():
    armatures = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    skinned = [o for o in bpy.data.objects if o.type == "MESH"
               and any(m.type == "ARMATURE" for m in o.modifiers)]
    if skinned and not armatures:
        problem(f"{len(skinned)} skinned meshes without an armature")
    for mesh_obj in skinned:
        for modifier in mesh_obj.modifiers:
            if modifier.type == "ARMATURE" and modifier.object is None:
                problem(f"{mesh_obj.name}: armature modifier has no armature")
    result["checks"]["skinned_meshes"] = len(skinned)


def check_export():
    mains = [o for o in bpy.data.objects if o.name.startswith("MAIN_FILE_")]
    cfg_arg = sys.argv[sys.argv.index("--cfg") + 1] if "--cfg" in sys.argv else ""
    wanted = "MAIN_FILE_" + os.path.basename(cfg_arg) if cfg_arg else ""
    main = (next((o for o in mains if o.name == wanted), None)
            or next((o for o in mains if o.parent is None), None)
            or (mains[0] if mains else None))
    result["checks"]["export_root"] = main.name if main else ""
    if main is None:
        result["checks"]["export"] = "skipped (GLB import, no MAIN_FILE)"
        return
    if not EXPORT_DIR:
        result["checks"]["export"] = "skipped (no export folder)"
        return
    os.makedirs(EXPORT_DIR, exist_ok=True)
    target = os.path.join(EXPORT_DIR, main.name[len("MAIN_FILE_"):] or "asset.cfg")
    if not target.lower().endswith(".cfg"):
        target += ".cfg"
    try:
        for obj in bpy.context.view_layer.objects:
            obj.select_set(False)
        main.select_set(True)
        bpy.context.view_layer.objects.active = main
        res = bpy.ops.export.anno_cfg_files(filepath=target, also_export_ifo=True,
                                            also_export_feedback=False)
        size = os.path.getsize(target) if os.path.isfile(target) else 0
        result["checks"]["export"] = {"result": list(res), "cfg": target, "bytes": size}
        if "FINISHED" not in res or size == 0:
            problem(f"CFG export failed: {list(res)} size={size}")
    except Exception as exc:  # noqa: BLE001
        problem(f"CFG export raised {type(exc).__name__}: {exc}")


def run():
    result["opened"] = snapshot()
    result["import_mode"] = "io_annocfg" if any(o.name.startswith("MAIN_FILE_") for o in bpy.data.objects) else "glb"
    if not result["opened"]["meshes"]:
        problem("no meshes imported")
    check_nothing_is_missing()
    check_local_and_editable()
    check_materials_and_images()
    check_animation()
    check_export()
    path = SAVED if SAVED and os.path.isfile(SAVED) else ""
    if not path:
        if SAVED:
            problem(f"open_model.py did not save the scene to {SAVED}")
        path = os.path.join(tempfile.mkdtemp(prefix="anno-blend-check-"), "check.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path, check_existing=False)
    else:
        bpy.ops.wm.save_mainfile()  # save the post-edit state (edits were undone)
    result["saved"] = path
    result["saved_bytes"] = os.path.getsize(path)
    before = snapshot()
    names_before = {m.name: m.users for m in bpy.data.materials if m.users}
    bpy.ops.wm.open_mainfile(filepath=path)
    after = snapshot()
    names_after = {m.name for m in bpy.data.materials if m.users}
    lost = sorted(set(names_before) - names_after)
    if lost:
        result["lost_materials"] = {name: names_before[name] for name in lost}
    result["reopened"] = after
    for key in ("objects", "meshes", "vertices", "polygons", "materials", "images", "armatures", "actions"):
        if before[key] != after[key]:
            problem(f"reopen changed {key}: {before[key]} -> {after[key]}")
    if after["images"] and after["packed_images"] < after["images"]:
        unpacked = after["images"] - after["packed_images"]
        warn(f"{unpacked} images not packed after reopen (they must exist on disk)")
    check_materials_and_images()


try:
    run()
except Exception as exc:  # noqa: BLE001
    problem(f"check crashed: {type(exc).__name__}: {exc}")
    result["traceback"] = traceback.format_exc()
result["seconds"] = round(time.time() - result.pop("started"), 1)
result["ok"] = not result["problems"]
if REPORT:
    os.makedirs(os.path.dirname(REPORT), exist_ok=True)
    with open(REPORT, "w", encoding="utf-8") as fh:
        json.dump(result, fh, indent=2)
print("BLENDER_CHECK", "OK" if result["ok"] else "FAIL", json.dumps(result["problems"])[:2000])
sys.stdout.flush()
