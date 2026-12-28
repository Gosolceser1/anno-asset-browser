"""Shared geometry filtering for Blender's Anno package previews."""

import sys


def is_anno_cutout_material(material):
    """Return whether a GLB material marks an engine terrain/water cutout."""
    if material is None:
        return False
    try:
        anno_data = material.get("annoRda", {})
        if anno_data.get("cutout", False):
            return True
    except (AttributeError, TypeError):
        pass
    return str(getattr(material, "name", "")).lower() == "anno_cutout"


def cutout_material_indices(material_slots):
    """Find mesh material slots used only as Anno cutout volumes."""
    return {
        index for index, slot in enumerate(material_slots)
        if is_anno_cutout_material(getattr(slot, "material", None))
    }


def remove_anno_cutout_faces(objects):
    """Remove non-rendering terrain/water stencil faces, preserving other faces."""
    affected = []
    for obj in objects:
        if getattr(obj, "type", None) != "MESH":
            continue
        mesh = getattr(obj, "data", None)
        slots = cutout_material_indices(getattr(obj, "material_slots", ()))
        if mesh is not None and slots:
            affected.append((mesh, slots))
    if not affected:
        return 0, 0

    import bmesh

    removed_faces = 0
    changed_meshes = 0
    for mesh, slots in affected:
        bm = bmesh.new()
        try:
            bm.from_mesh(mesh)
            faces = [face for face in bm.faces if face.material_index in slots]
            if not faces:
                continue
            removed_faces += len(faces)
            bmesh.ops.delete(bm, geom=faces, context="FACES")
            loose_edges = [edge for edge in bm.edges if not edge.link_faces]
            if loose_edges:
                bmesh.ops.delete(bm, geom=loose_edges, context="EDGES")
            loose_vertices = [vertex for vertex in bm.verts if not vertex.link_edges]
            if loose_vertices:
                bmesh.ops.delete(bm, geom=loose_vertices, context="VERTS")
            bm.to_mesh(mesh)
            mesh.update()
            changed_meshes += 1
        finally:
            bm.free()
    return removed_faces, changed_meshes


def _alpha_settings(material):
    """Read the alpha contract preserved in this GLB's Anno metadata."""
    try:
        anno_data = material.get("annoRda", {})
        mode = str(anno_data.get("alphaMode", "OPAQUE")).upper()
        # BLEND/OPAQUE materials store alphaCutoff None: float(None) used to
        # fall through to OPAQUE and drew every water/decal/flipbook opaque.
        raw_cutoff = anno_data.get("alphaCutoff")
        cutoff = float(0.5 if raw_cutoff is None else raw_cutoff)
    except (AttributeError, TypeError, ValueError):
        return "OPAQUE", 0.5
    if mode not in {"OPAQUE", "MASK", "BLEND"}:
        return "OPAQUE", 0.5
    return mode, min(1.0, max(0.0, cutoff))


def _base_color_image_node(principled):
    """Find the texture feeding Principled Base Color, not a normal/mask texture."""
    base_color = principled.inputs.get("Base Color")
    pending = [link.from_node for link in (base_color.links if base_color else ())]
    seen = set()
    while pending:
        node = pending.pop()
        marker = id(node)
        if marker in seen:
            continue
        seen.add(marker)
        if node.type == "TEX_IMAGE" and node.image:
            return node
        for socket in node.inputs:
            pending.extend(link.from_node for link in socket.links)
    return None


def configure_anno_material_alpha(material):
    """Apply the GLB/PRP alpha mode instead of treating every texture alpha alike."""
    tree = getattr(material, "node_tree", None)
    if tree is None:
        return "OPAQUE"
    principled = next(
        (node for node in tree.nodes if node.type == "BSDF_PRINCIPLED"), None)
    if principled is None:
        return "OPAQUE"
    alpha_input = principled.inputs.get("Alpha")
    if alpha_input is None:
        return "OPAQUE"

    mode, cutoff = _alpha_settings(material)
    # The glTF importer puts an untextured baseColorFactor alpha (water 0.45,
    # clipped cutout volumes 0.0) on the socket itself; keep it rather than
    # forcing 1.0, which drew water as an opaque slab.
    constant = (1.0 if list(alpha_input.links)
                else float(getattr(alpha_input, "default_value", 1.0)))
    for link in list(alpha_input.links):
        tree.links.remove(link)
    alpha_input.default_value = 1.0

    image_node = _base_color_image_node(principled)
    alpha_output = image_node.outputs.get("Alpha") if image_node else None
    if mode == "MASK":
        if alpha_output is not None:
            threshold = tree.nodes.new("ShaderNodeMath")
            threshold.operation = "GREATER_THAN"
            threshold.inputs[1].default_value = cutoff
            tree.links.new(alpha_output, threshold.inputs[0])
            tree.links.new(threshold.outputs[0], alpha_input)
        else:
            alpha_input.default_value = 1.0 if constant > cutoff else 0.0
        render_method = "DITHERED"
    elif mode == "BLEND":
        if alpha_output is not None:
            tree.links.new(alpha_output, alpha_input)
        else:
            alpha_input.default_value = constant
        render_method = "BLENDED"
    else:
        render_method = "DITHERED"

    try:
        material.surface_render_method = render_method
    except (AttributeError, TypeError):
        try:
            material.blend_method = {
                "MASK": "CLIP", "BLEND": "BLEND"}.get(mode, "OPAQUE")
            material.alpha_threshold = cutoff
        except (AttributeError, TypeError) as exc:
            # Runs inside Blender, which has no app logger: stderr lands in the
            # captured render output and in Blender's console for the viewer.
            print(f"PREVIEW_ALPHA_WARNING: material {getattr(material, 'name', '?')!r} "
                  f"alpha mode {mode} not applied (neither surface_render_method nor "
                  f"blend_method is settable): {type(exc).__name__}: {exc}",
                  file=sys.stderr)
    return mode


_HELPER_PREFIXES = (
    "BoundingBox", "MeshBoundingBox", "BuildBlocker", "WaterBlocker",
    "FeedbackBlocker", "PriorityFeedbackBlocker", "UnevenBlocker",
    "QuayArea", "InvisibleQuayArea", "IntersectBox", "MeshHeightmap")


def hide_engine_helpers_from_render():
    """Mark Anno engine-only helper boxes so F12 does not render white cubes."""
    import bpy

    scene = bpy.context.scene
    roots = {
        obj for obj in scene.objects
        if obj.name in ("IFOFILE", "FCFILE")
        or obj.name.startswith(("IFOFILE.", "FCFILE."))
    }
    hidden = 0
    for obj in scene.objects:
        current = obj
        helper = False
        while current is not None:
            if current in roots or current.name.startswith(_HELPER_PREFIXES):
                helper = True
                break
            current = current.parent
        if not helper:
            continue
        try:
            obj.hide_render = True
            hidden += 1
        except AttributeError:
            pass
    return hidden


def setup_preview_render_scene(meshes, resolution=(1440, 1080)):
    """Frame F12 on the imported asset with a camera, neutral world and sun lights.

    Open-in-Blender keeps Blender's default Camera/Light so the workspace stays
    editable; without this setup F12 renders the default camera (and the Anno
    BoundingBox helper meshes). Returns the created camera or None.
    """
    import math

    import bpy
    from mathutils import Vector

    scene = bpy.context.scene
    hide_engine_helpers_from_render()
    for name in ("AnnoPreviewCamera", "AnnoPreviewKey",
                 "AnnoPreviewFill", "AnnoPreviewRim"):
        existing = bpy.data.objects.get(name)
        if existing is not None:
            bpy.data.objects.remove(existing, do_unlink=True)

    visible = [
        obj for obj in meshes
        if obj.type == "MESH" and not obj.hide_render
        and obj.data and len(obj.data.polygons)
    ]
    if not visible:
        return None

    lo = Vector((1e30, 1e30, 1e30))
    hi = Vector((-1e30, -1e30, -1e30))
    points = []
    for obj in visible:
        matrix = obj.matrix_world
        vertices = obj.data.vertices
        step = max(1, len(vertices) // 400)
        for index in range(0, len(vertices), step):
            point = matrix @ vertices[index].co
            points.append(point)
            lo.x, lo.y, lo.z = min(lo.x, point.x), min(lo.y, point.y), min(lo.z, point.z)
            hi.x, hi.y, hi.z = max(hi.x, point.x), max(hi.y, point.y), max(hi.z, point.z)
    center = (lo + hi) * 0.5
    radius = max((hi - lo).x, (hi - lo).y, (hi - lo).z, 0.001)

    camera_data = bpy.data.cameras.new("AnnoPreviewCamera")
    camera = bpy.data.objects.new("AnnoPreviewCamera", camera_data)
    scene.collection.objects.link(camera)
    direction = Vector((1.0, -1.0, 0.72)).normalized()
    quaternion = direction.to_track_quat("Z", "Y")
    camera.rotation_euler = quaternion.to_euler()
    camera_data.lens = 55
    camera_data.sensor_width = 36.0
    aspect = resolution[0] / max(1.0, resolution[1])
    tan_h = max(0.05, math.tan(camera_data.angle_x * 0.5))
    tan_v = tan_h / aspect
    right = quaternion @ Vector((1.0, 0.0, 0.0))
    up = quaternion @ Vector((0.0, 1.0, 0.0))
    forward = quaternion @ Vector((0.0, 0.0, 1.0))
    distance = radius * 1.35
    for point in points:
        relative = point - center
        px = abs(relative.dot(right))
        py = abs(relative.dot(up))
        pz = relative.dot(forward)
        distance = max(distance, pz + px / (tan_h * 0.84),
                       pz + py / (tan_v * 0.84))
    camera.location = center + forward * distance
    camera_data.clip_start = max(0.001, distance * 0.02)
    camera_data.clip_end = max(100.0, distance * 10.0)
    scene.camera = camera

    for name, energy, vector, angle_deg in (
        ("AnnoPreviewKey", 3.4, Vector((1.0, -1.1, 1.4)), 12.0),
        ("AnnoPreviewFill", 1.35, Vector((-1.2, 0.8, 0.9)), 28.0),
        ("AnnoPreviewRim", 0.95, Vector((-0.6, -1.0, 0.4)), 20.0),
    ):
        light_data = bpy.data.lights.new(name, type="SUN")
        light_data.energy = energy
        light_data.angle = math.radians(angle_deg)
        light = bpy.data.objects.new(name, light_data)
        scene.collection.objects.link(light)
        light.rotation_euler = vector.normalized().to_track_quat("Z", "Y").to_euler()
    default_light = bpy.data.objects.get("Light")
    if default_light is not None and default_light.type == "LIGHT":
        default_light.hide_render = True
        # Viewport "Rendered" ignores hide_render: the 1000 W default point
        # light then sits a few metres above the asset and burns it white.
        default_light.hide_set(True)

    world = scene.world
    if world is None:
        world = bpy.data.worlds.new("AnnoPreviewWorld")
        scene.world = world
    if not getattr(world, "node_tree", None):
        world.use_nodes = True
    nodes = world.node_tree.nodes
    nodes.clear()
    background = nodes.new("ShaderNodeBackground")
    background.inputs[0].default_value = (0.34, 0.36, 0.40, 1.0)
    background.inputs[1].default_value = 0.85
    output = nodes.new("ShaderNodeOutputWorld")
    world.node_tree.links.new(background.outputs["Background"], output.inputs["Surface"])

    for engine in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"):
        try:
            scene.render.engine = engine
            break
        except TypeError:
            continue
    scene.render.resolution_x, scene.render.resolution_y = resolution
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    # Standard clips at 1.0: with ~5.7 W/m2 of sun, light albedo (117 limestone,
    # plaster) rendered greyish-white. AgX (Blender's default) rolls highlights off.
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = 0.0
    return camera


def multi_dye_tint(color):
    """Linear albedo multiplier for one MULTI_DYE palette colour.

    model_common.fxh texel-fetches the palette unconverted and multiplies the
    linear albedo by it where the mask is set, so the raw 0..1 value is the
    multiplier itself (1.0 = unchanged).
    """
    return [min(1.0, max(0.0, float(value))) for value in list(color)[:3]]


def _glb_texture_image(glb, texture_index, cache, color=False):
    """A bpy image for GLB texture *texture_index* (embedded PNG), loaded once.

    Masks and heights are Non-Color; *color* textures (splat layers) are sRGB,
    which Blender linearises as the engine does in the shader.
    """
    import os
    import tempfile
    import bpy
    key = (texture_index, bool(color))
    if key in cache:
        return cache[key]
    image = None
    try:
        doc = glb.doc or {}
        source = doc["textures"][texture_index]["source"]
        view = doc["bufferViews"][doc["images"][source]["bufferView"]]
        start = int(view.get("byteOffset", 0))
        data = bytes(glb.binary[start:start + int(view["byteLength"])])
        handle, path = tempfile.mkstemp(prefix="anno-dye-mask-", suffix=".png")
        with os.fdopen(handle, "wb") as fh:
            fh.write(data)
        image = bpy.data.images.load(path)
        image.pack()
        image.colorspace_settings.name = "sRGB" if color else "Non-Color"
        # Masks, splat weights and layer sharpness pack independent data in
        # RGBA; Blender would otherwise premultiply RGB by alpha.
        image.alpha_mode = "CHANNEL_PACKED"
        image.name = f"anno_glb_texture_{texture_index}"
        os.remove(path)
    except (KeyError, IndexError, TypeError, ValueError, OSError, RuntimeError) as exc:
        print(f"PREVIEW_TEXTURE_WARNING: GLB texture {texture_index} not loaded: "
              f"{type(exc).__name__}: {exc}", file=sys.stderr)
    cache[key] = image
    return image


def configure_anno_multi_dye(material, glb, image_cache):
    """Tint a MULTI_DYE material (117 skin, hair, cloth) by its palette colours.

    The GLB keeps the palette colours this model took (annoRda.multiDyeColors,
    one per mask channel) and the mask as a custom texture index
    (annoRda.dyeMaskTexture), which the glTF importer does not load.  The
    Base Color is multiplied by mix(1, tint, mask channel) per channel.
    Returns True when the material was tinted.
    """
    tree = getattr(material, "node_tree", None)
    try:
        anno_data = material.get("annoRda", {})
        colors = list(anno_data.get("multiDyeColors") or ())
        mask_index = anno_data.get("dyeMaskTexture")
    except (AttributeError, TypeError):
        return False
    if tree is None or not colors or mask_index is None:
        return False
    principled = next((node for node in tree.nodes if node.type == "BSDF_PRINCIPLED"), None)
    base_input = principled.inputs.get("Base Color") if principled else None
    if base_input is None or not base_input.links:
        return False
    mask_image = _glb_texture_image(glb, int(mask_index), image_cache)
    if mask_image is None:
        return False
    color_source = base_input.links[0].from_socket
    mask = tree.nodes.new("ShaderNodeTexImage")
    mask.image = mask_image
    mask.label = "Anno multi-dye mask"
    base_image = _base_color_image_node(principled)
    uv_links = base_image.inputs["Vector"].links if base_image else ()
    if uv_links:
        tree.links.new(uv_links[0].from_socket, mask.inputs["Vector"])
    channels = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(mask.outputs["Color"], channels.inputs["Color"])
    result = color_source
    # At most two channels (R, G).  The engine takes the larger channel's
    # colour; its mask regions never overlap, so the product of both
    # mix(1, tint, mask) factors is the same colour.
    for channel, color in zip(("Red", "Green"), colors[:2]):
        tint = multi_dye_tint(color)
        # mask * (tint - 1) + 1: 1 where the channel is off, tint where on.
        factor = tree.nodes.new("ShaderNodeVectorMath")
        factor.operation = "MULTIPLY_ADD"
        tree.links.new(channels.outputs[channel], factor.inputs[0])
        factor.inputs[1].default_value = [value - 1.0 for value in tint]
        factor.inputs[2].default_value = (1.0, 1.0, 1.0)
        scaled = tree.nodes.new("ShaderNodeVectorMath")
        scaled.operation = "MULTIPLY"
        tree.links.new(result, scaled.inputs[0])
        tree.links.new(factor.outputs["Vector"], scaled.inputs[1])
        result = scaled.outputs["Vector"]
    tree.links.new(result, base_input)
    return True


def _plain(value):
    """An annoRda custom property as plain Python (Blender wraps dicts/lists)."""
    if hasattr(value, "to_dict"):
        return value.to_dict()
    if hasattr(value, "to_list"):
        return value.to_list()
    if isinstance(value, dict):
        return {key: _plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)) or (hasattr(value, "__len__")
                                           and hasattr(value, "__getitem__")
                                           and not isinstance(value, str)):
        return [_plain(item) for item in value]
    return value


def _anno_extra(material, key):
    try:
        anno_data = material.get("annoRda", {})
        return _plain(anno_data.get(key)) if anno_data else None
    except (AttributeError, TypeError):
        return None


def _math(tree, operation, first, second=None, clamp=False):
    """A Math node: *first*/*second* are sockets or numbers; returns its output."""
    node = tree.nodes.new("ShaderNodeMath")
    node.operation = operation
    node.use_clamp = clamp
    for socket, value in zip(node.inputs, (first, second)):
        if value is None:
            continue
        if isinstance(value, (int, float)):
            socket.default_value = float(value)
        else:
            tree.links.new(value, socket)
    return node.outputs[0]


def _vector(tree, operation, first, second=None, scale=None):
    node = tree.nodes.new("ShaderNodeVectorMath")
    node.operation = operation
    tree.links.new(first, node.inputs[0])
    if second is not None:
        tree.links.new(second, node.inputs[1])
    if scale is not None:
        tree.links.new(scale, node.inputs["Scale"])
    return node.outputs["Vector"]


def _uv_socket(tree, principled):
    """The UV the base colour image samples with (None: the active UV map)."""
    base_image = _base_color_image_node(principled)
    links = base_image.inputs["Vector"].links if base_image else ()
    return links[0].from_socket if links else None


def _image_node(tree, image, vector, label):
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    node.label = label
    if vector is not None:
        tree.links.new(vector, node.inputs["Vector"])
    return node


def configure_anno_alpha_fade(material, glb, image_cache):
    """Fade a 117 decal's edges as functions_pbr.fxh ALPHA_TEXTURE_ENABLED does.

    alpha *= smoothstep(cAlphaTex.g), or with a height map (annoRda.alphaFade
    heightTexture) h = remap(height.r, low, high) - (1 - g) and
    alpha *= g >= 1 ? 1 : linearstep(0, 0.06, h).  Returns True when applied.
    """
    fade = _anno_extra(material, "alphaFade")
    tree = getattr(material, "node_tree", None)
    if tree is None or not isinstance(fade, dict) or fade.get("alphaTexture") is None:
        return False
    principled = next((node for node in tree.nodes if node.type == "BSDF_PRINCIPLED"), None)
    alpha_input = principled.inputs.get("Alpha") if principled else None
    alpha_image = _glb_texture_image(glb, int(fade["alphaTexture"]), image_cache)
    if alpha_input is None or alpha_image is None:
        return False
    uv = _uv_socket(tree, principled)
    green = tree.nodes.new("ShaderNodeSeparateColor")
    tree.links.new(_image_node(tree, alpha_image, uv, "Anno alpha fade").outputs["Color"],
                   green.inputs["Color"])
    g = green.outputs["Green"]
    height_image = (_glb_texture_image(glb, int(fade["heightTexture"]), image_cache)
                    if fade.get("heightTexture") is not None else None)
    if height_image is not None:
        low = float(fade.get("low", 0.4))
        span = max(float(fade.get("high", 1.0)) - low, 0.0001)
        red = tree.nodes.new("ShaderNodeSeparateColor")
        tree.links.new(_image_node(tree, height_image, uv, "Anno fade height").outputs["Color"],
                       red.inputs["Color"])
        height = _math(tree, "MULTIPLY", _math(tree, "SUBTRACT", red.outputs["Red"], low),
                       1.0 / span)
        height = _math(tree, "SUBTRACT", _math(tree, "ADD", height, g), 1.0)
        ramp = _math(tree, "MULTIPLY", height, 1.0 / 0.06, clamp=True)
        factor = _math(tree, "MAXIMUM", ramp, _math(tree, "GREATER_THAN", g, 0.9999))
    else:
        smooth = tree.nodes.new("ShaderNodeMapRange")
        smooth.interpolation_type = "SMOOTHSTEP"   # x * x * (3 - 2 x) on 0..1
        tree.links.new(g, smooth.inputs["Value"])
        factor = smooth.outputs["Result"]
    if alpha_input.links:
        current = alpha_input.links[0].from_socket
        tree.links.new(_math(tree, "MULTIPLY", current, factor), alpha_input)
    else:
        tree.links.new(_math(tree, "MULTIPLY", factor, float(alpha_input.default_value)),
                       alpha_input)
    return True


def configure_anno_splat(material, glb, image_cache):
    """Blend a 117 splat-map ground as model_common.fxh GetSplatMapShading does.

    Weights pow(saturate(splat), 8 * max(layer alpha, 0.1)), normalised (0.3
    grey where they sum to 0.0001 or less); layers
    tile by cSplatTiling over the UV or, with worldTiling, over world XZ with V
    flipped (Blender X, Y after the glTF Y-up import).  With mixAlbedo the
    base colour becomes saturate(splat * 2 * linear diffuse red).
    """
    splat = _anno_extra(material, "splat")
    tree = getattr(material, "node_tree", None)
    if tree is None or not isinstance(splat, dict) or splat.get("mapTexture") is None:
        return False
    principled = next((node for node in tree.nodes if node.type == "BSDF_PRINCIPLED"), None)
    base_input = principled.inputs.get("Base Color") if principled else None
    map_image = _glb_texture_image(glb, int(splat["mapTexture"]), image_cache)
    if base_input is None or map_image is None:
        return False
    uv = _uv_socket(tree, principled)
    if uv is None:
        uv = tree.nodes.new("ShaderNodeTexCoord").outputs["UV"]
    weights_rgba = tree.nodes.new("ShaderNodeSeparateColor")
    map_node = _image_node(tree, map_image, uv, "Anno splat map")
    tree.links.new(map_node.outputs["Color"], weights_rgba.inputs["Color"])
    channel_sockets = [weights_rgba.outputs["Red"], weights_rgba.outputs["Green"],
                       weights_rgba.outputs["Blue"], map_node.outputs["Alpha"]]
    if splat.get("worldTiling"):
        tile_source = tree.nodes.new("ShaderNodeNewGeometry").outputs["Position"]
    else:
        tile_source = uv
    color_sum = total = None
    for layer in splat.get("layers") or ():
        channel = layer.get("channel") if isinstance(layer, dict) else None
        image = (_glb_texture_image(glb, int(layer["texture"]), image_cache, color=True)
                 if channel in (0, 1, 2, 3) and layer.get("texture") is not None else None)
        if image is None:
            continue
        tiling = tree.nodes.new("ShaderNodeVectorMath")
        tiling.operation = "SCALE"
        tree.links.new(tile_source, tiling.inputs[0])
        tiling.inputs["Scale"].default_value = float(layer.get("tiling", 1.0))
        layer_node = _image_node(tree, image, tiling.outputs["Vector"], f"Anno splat {channel}")
        sharpness = _math(tree, "MULTIPLY",
                          _math(tree, "MAXIMUM", layer_node.outputs["Alpha"], 0.1), 8.0)
        weight = _math(tree, "POWER", _math(tree, "MULTIPLY", channel_sockets[channel], 1.0,
                                            clamp=True), sharpness)
        weighted = _vector(tree, "SCALE", layer_node.outputs["Color"], scale=weight)
        color_sum = weighted if color_sum is None else _vector(tree, "ADD", color_sum, weighted)
        total = weight if total is None else _math(tree, "ADD", total, weight)
    if color_sum is None:
        return False
    # model_common.fxh: with wsum <= 0.0001 the albedo stays its 0.3 grey default.
    normalised = _vector(tree, "SCALE", color_sum,
                         scale=_math(tree, "DIVIDE", 1.0, _math(tree, "MAXIMUM", total, 0.0001)))
    fallback = tree.nodes.new("ShaderNodeMix")
    fallback.data_type = "RGBA"
    fallback.blend_type = "MIX"
    tree.links.new(_math(tree, "GREATER_THAN", total, 0.0001), fallback.inputs["Factor"])
    fallback.inputs[6].default_value = (0.3, 0.3, 0.3, 1.0)   # A: no weight
    tree.links.new(normalised, fallback.inputs[7])              # B: weighted layers
    albedo = fallback.outputs[2]
    if splat.get("mixAlbedo") and base_input.links:
        diffuse = tree.nodes.new("ShaderNodeSeparateColor")
        tree.links.new(base_input.links[0].from_socket, diffuse.inputs["Color"])
        tinted = _vector(tree, "SCALE", albedo,
                         scale=_math(tree, "MULTIPLY", diffuse.outputs["Red"], 2.0))
        clamp = tree.nodes.new("ShaderNodeMix")
        clamp.data_type = "RGBA"
        clamp.blend_type = "MIX"
        clamp.clamp_result = True
        clamp.inputs["Factor"].default_value = 1.0
        tree.links.new(tinted, clamp.inputs[7])     # B (RGBA)
        albedo = clamp.outputs[2]                   # Result (RGBA)
    tree.links.new(albedo, base_input)
    return True


def verify_blender_scene_textures(bpy_module=None):
    """Audit Blender's loaded images and material Base Color bindings.

    Flags missing/zero-sized images or empty Base Color image slots that render
    magenta in Blender (supports passing a mock *bpy_module* in unit tests).
    """
    if bpy_module is None:
        import bpy as bpy_module

    data = getattr(bpy_module, "data", None)
    if data is None:
        return {
            "images": 0,
            "broken_images": 0,
            "broken_image_names": [],
            "materials": 0,
            "textured_base_color_materials": 0,
            "broken_base_color_materials": 0,
            "broken_material_names": [],
        }

    broken_images = []
    broken_ids = set()
    image_count = 0
    for image in getattr(data, "images", ()) or ():
        name = str(getattr(image, "name", "") or "")
        if name in ("Render Result", "Viewer Node"):
            continue
        image_count += 1
        size = tuple(getattr(image, "size", ()) or ())
        has_data = getattr(image, "has_data", True)
        packed = getattr(image, "packed_file", None)
        if len(size) < 2 or size[0] <= 0 or size[1] <= 0 or (not has_data and packed is None):
            broken_images.append(name or f"image_{image_count - 1}")
            broken_ids.add(id(image))

    materials = list(getattr(data, "materials", ()) or ())
    textured_materials = 0
    broken_materials = []
    for material in materials:
        if material is None or not getattr(material, "use_nodes", False):
            continue
        tree = getattr(material, "node_tree", None)
        if tree is None:
            continue
        principled = next(
            (node for node in getattr(tree, "nodes", ()) if node.type == "BSDF_PRINCIPLED"),
            None,
        )
        if principled is None:
            continue
        base_color = principled.inputs.get("Base Color")
        if base_color is None or not getattr(base_color, "links", None):
            continue
        pending = [link.from_node for link in base_color.links]
        seen = set()
        tex_node = None
        while pending:
            node = pending.pop()
            marker = id(node)
            if marker in seen:
                continue
            seen.add(marker)
            if getattr(node, "type", None) == "TEX_IMAGE":
                tex_node = node
                break
            for sock in getattr(node, "inputs", ()) or ():
                pending.extend(link.from_node for link in getattr(sock, "links", ()) or ())
        if tex_node is None:
            continue
        textured_materials += 1
        linked_img = getattr(tex_node, "image", None)
        if linked_img is None or id(linked_img) in broken_ids:
            broken_materials.append(str(getattr(material, "name", "") or "unnamed"))

    return {
        "images": image_count,
        "broken_images": len(broken_images),
        "broken_image_names": broken_images[:20],
        "materials": len(materials),
        "textured_base_color_materials": textured_materials,
        "broken_base_color_materials": len(broken_materials),
        "broken_material_names": broken_materials[:20],
    }


