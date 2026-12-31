"""Headless Blender preview render for an RDM converted to GLB.

Usage:
  blender -b --factory-startup --python render_model.py -- model.glb out.png
"""
import math
import os
import sys
import time

import bpy
import numpy as np
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_rock_stone import configure_anno_rock
from blender_preview_utils import (
    configure_anno_material_alpha,
    configure_anno_multi_dye,
    configure_anno_alpha_fade,
    configure_anno_splat,
    remove_anno_cutout_faces,
    verify_blender_scene_textures,
)

try:
    import debug_tools
except Exception:  # noqa: BLE001
    debug_tools = None

args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
if len(args) < 2:
    raise SystemExit("usage: render_model.py -- model.glb out.png [width height]")
model, output = args[0], args[1]
res_w = max(640, min(2560, int(args[2]))) if len(args) >= 4 else 1440
res_h = max(480, min(1920, int(args[3]))) if len(args) >= 4 else 1080
trace_id = os.environ.get("ANNO_RDA_TRACE_ID", "")
asset_label = os.environ.get("ANNO_RDA_ASSET", model)
render_kind = os.environ.get("ANNO_RDA_RENDER_KIND", "model")
started = time.perf_counter()


def _diag(message, **fields):
    fields.setdefault("trace_id", trace_id)
    fields.setdefault("asset", asset_label)
    fields.setdefault("render_kind", render_kind)
    if debug_tools is not None:
        debug_tools.log("blender-render", message, **fields)
    else:
        print(f"BLENDER_RENDER_DIAG: {message} {fields}")


_CURRENT_STAGE = "startup"
_previous_excepthook = sys.excepthook


def _diagnostic_excepthook(exc_type, exc, tb):
    if debug_tools is not None:
        debug_tools.exception(
            "blender-render", (exc_type, exc, tb), trace_id=trace_id,
            asset=asset_label, render_kind=render_kind, stage=_CURRENT_STAGE)
    _previous_excepthook(exc_type, exc, tb)


sys.excepthook = _diagnostic_excepthook

bpy.ops.wm.read_factory_settings(use_empty=True)
_CURRENT_STAGE = "GLB import"
_diag("import start", glb=model,
      glb_bytes=os.path.getsize(model) if os.path.isfile(model) else 0,
      resolution=(res_w, res_h))
# Blender draws a grey ball for each joint that has none after it; it would lie there as a mesh of the object.
_gltf_has = bpy.ops.import_scene.gltf.get_rna_type().properties.keys()
_wishes = {"disable_bone_shape": True} if "disable_bone_shape" in _gltf_has else {}
# The strength of a lamp in the file counts from a white surface as 1, not in lumens.
if "export_import_convert_lighting_mode" in _gltf_has:
    _wishes["export_import_convert_lighting_mode"] = "COMPAT"
import_result = bpy.ops.import_scene.gltf(filepath=model, **_wishes)

meshes = [obj for obj in bpy.context.scene.objects if obj.type == "MESH"]
if not meshes:
    raise SystemExit("no mesh in glb")
_diag("import complete", import_result=tuple(import_result),
      scene_objects=len(bpy.context.scene.objects),
      mesh_objects=len(meshes),
      unique_mesh_datablocks=len({id(obj.data) for obj in meshes}),
      vertices=sum(len(obj.data.vertices) for obj in meshes),
      polygons=sum(len(obj.data.polygons) for obj in meshes),
      material_slots=sum(len(obj.material_slots) for obj in meshes))

# CUT_OUT_TERRAIN / CUT_OUT_WATER meshes are engine stencil volumes, not visible
# surfaces. Orbit already skips their tagged faces; keep Blender previews consistent.
_CURRENT_STAGE = "cutout filtering"
cutout_faces, cutout_meshes = remove_anno_cutout_faces(meshes)
_diag("cutout filter complete", faces_removed=cutout_faces,
      meshes_changed=cutout_meshes,
      remaining_mesh_objects=sum(
          obj.type == "MESH" and obj.data and len(obj.data.polygons)
          for obj in bpy.context.scene.objects))
if cutout_faces:
    print(f"PREVIEW_CUTOUTS: removed {cutout_faces} faces from {cutout_meshes} mesh(es)")
meshes = [obj for obj in meshes if obj.data and len(obj.data.polygons)]
if not meshes:
    raise SystemExit("no visible mesh remains after filtering Anno cutout volumes")

# Apply explicit GLB/PRP alpha mode and cutout threshold. OPAQUE base-color
# textures can carry unrelated alpha data; only MASK/BLEND materials use it.
_CURRENT_STAGE = "material alpha configuration"
for material in bpy.data.materials:
    configure_anno_material_alpha(material)
alpha_modes = {}
for material in bpy.data.materials:
    method = (getattr(material, "surface_render_method", None)
              or getattr(material, "blend_method", None)
              or "OPAQUE")
    alpha_modes[str(method)] = alpha_modes.get(str(method), 0) + 1
_diag("material alpha configured", material_count=len(bpy.data.materials),
      alpha_modes=alpha_modes)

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

_CURRENT_STAGE = "texture verification"
try:
    _tex_audit = verify_blender_scene_textures(bpy)
    _tex_warn = (_tex_audit["broken_images"] > 0
                 or _tex_audit["broken_base_color_materials"] > 0)
    _diag("scene texture verification",
          level="WARN" if _tex_warn else "INFO",
          **_tex_audit)
except Exception as exc:  # noqa: BLE001
    _diag("scene texture verification failed", error=f"{type(exc).__name__}: {exc}")

# Every point of every part: with a selection of them the edge of a wall was cut off.
world_points = []
for obj in meshes:
    vertices = getattr(obj.data, "vertices", None)
    if vertices:
        own = np.empty(len(vertices) * 3, dtype=np.float32)
        vertices.foreach_get("co", own)
        own = own.reshape(-1, 3)
    else:
        own = np.array([tuple(corner) for corner in obj.bound_box])
    matrix = np.array(obj.matrix_world)
    world_points.append(own @ matrix[:3, :3].T + matrix[:3, 3])
world_points = np.concatenate(world_points) if world_points else np.zeros((1, 3))
lo, hi = Vector(world_points.min(axis=0).tolist()), Vector(world_points.max(axis=0).tolist())

center = (lo + hi) * 0.5
size = hi - lo
radius = max(size.x, size.y, size.z, 0.001)

camera_data = bpy.data.cameras.new("PreviewCamera")
camera = bpy.data.objects.new("PreviewCamera", camera_data)
bpy.context.scene.collection.objects.link(camera)
direction = Vector((1.0, -1.0, 0.72)).normalized()
quat = direction.to_track_quat("Z", "Y")
camera.rotation_euler = quat.to_euler()
camera_data.lens = 55
camera_data.sensor_width = 36.0

# Tight perspective fit across the actual aspect ratio so long colonnades and tall
# towers both fill ~82% of the frame without distance-induced blur or clipping.
aspect = res_w / max(1.0, res_h)
fov_h = camera_data.angle_x
tan_h = max(0.05, math.tan(fov_h * 0.5))
tan_v = tan_h / aspect
cam_right = quat @ Vector((1.0, 0.0, 0.0))
cam_up = quat @ Vector((0.0, 1.0, 0.0))
cam_fwd = quat @ Vector((0.0, 0.0, 1.0))  # points toward camera (+Z in Blender cam space)
# The nearest place from which all points are in the picture, the model in its middle: a point is
# inside when |its way to the side - shift| <= slope * (distance - its way toward the camera).
rel = world_points - np.array(center)
toward = rel @ np.array(cam_fwd)
req_dist = toward.max() + radius * 0.05
shifts = []
for axis, slope in ((cam_right, tan_h * 0.84), (cam_up, tan_v * 0.84)):
    aside = rel @ np.array(axis)
    most, least = (aside + slope * toward).max(), (aside - slope * toward).min()
    req_dist = max(req_dist, (most - least) / (2.0 * slope))
    shifts.append(float((most + least) / 2.0))
req_dist = float(req_dist)

camera.location = center + cam_fwd * req_dist + cam_right * shifts[0] + cam_up * shifts[1]
camera_data.clip_start = max(0.001, req_dist * 0.02)
camera_data.clip_end = max(100.0, req_dist * 10.0)

scene = bpy.context.scene
scene.camera = camera
for engine in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"):
    try:
        scene.render.engine = engine
        break
    except TypeError:
        continue
if hasattr(scene, "eevee") and hasattr(scene.eevee, "taa_render_samples"):
    scene.eevee.taa_render_samples = 48
scene.render.film_transparent = True
scene.view_settings.view_transform = "Standard"
scene.view_settings.look = "None"
scene.view_settings.exposure = 0.25

# Bright neutral studio world + size-independent Sun lights (no 1/r^2 dimness on large buildings).
world = bpy.data.worlds.new("PreviewWorld")
if not getattr(world, "node_tree", None):
    world.use_nodes = True
nodes = world.node_tree.nodes
nodes.clear()
background = nodes.new("ShaderNodeBackground")
background.inputs[0].default_value = (0.34, 0.36, 0.40, 1.0)
background.inputs[1].default_value = 0.85
world_output = nodes.new("ShaderNodeOutputWorld")
world.node_tree.links.new(background.outputs["Background"], world_output.inputs["Surface"])
scene.world = world

for name, energy, vec, angle_deg in (
    ("KeySun", 3.4, Vector((1.0, -1.1, 1.4)), 12.0),
    ("FillSun", 1.35, Vector((-1.2, 0.8, 0.9)), 28.0),
    ("RimSun", 0.95, Vector((-0.6, -1.0, 0.4)), 20.0),
):
    ldata = bpy.data.lights.new(name, type="SUN")
    ldata.energy = energy
    ldata.angle = math.radians(angle_deg)
    lobj = bpy.data.objects.new(name, ldata)
    scene.collection.objects.link(lobj)
    lobj.rotation_euler = vec.normalized().to_track_quat("Z", "Y").to_euler()

scene.render.resolution_x = res_w
scene.render.resolution_y = res_h
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.filepath = output
_diag("render start", resolution=(res_w, res_h), engine=scene.render.engine,
      camera_distance=round(req_dist, 5), object_counts={
          "mesh_objects": len(meshes),
          "polygons": sum(len(obj.data.polygons) for obj in meshes),
          "material_slots": sum(len(obj.material_slots) for obj in meshes),
      })
_CURRENT_STAGE = "render"
bpy.ops.render.render(write_still=True)
_CURRENT_STAGE = "render complete"
_diag("render complete",
      elapsed_ms=round((time.perf_counter() - started) * 1000, 1),
      output=output,
      output_bytes=os.path.getsize(output) if os.path.isfile(output) else 0)
print("PREVIEW:", output)
