"""The games' wind on what an object has of plants, fields and rippling cloth, in Blender.

The formulas come with the GLB: its ``extras.annoRda.wind`` holds the steps that the app took from
the shaders of the game (``rust/files/src/nodes/wind.rs``), and each material says which of them
moves it, with its numbers. They become geometry nodes here, one modifier for each object.
The arrow "Wind" says where it blows to: turn it, and all turns with it.
"""
import math
import sys

import bpy
import node_program
from blender_preview_utils import _anno_extra, _glb_texture_image

WIND = "Anno wind"
ARROW = "Wind"
CORNERS = "_ANNO_COLOR"
# What a gust adds to the colour of a corner, 1 being its own colour again.
BRIGHTER, OF_BRIGHTER = "anno_gust", "cWindColorBoost"
# What the small waves on a surface ask of the wind: how far it has blown (x, z) and its strength
# there; for a cloth the seconds alone.
FOR_WAVES, ON_CLOTH = "anno_wind", "clothWaves"
DIRECTION, STRENGTH, BLOWN = "Direction", "Strength", "Blown"
# Where a GLB is in Blender: the x of the games lies the other way round (annoRdaMirrorX).
SIDE = -1.0
_TURNS = 4294967296.0
# The colour of a material as the add-on's own shaders take it.
OF_ADDON = "cDiffuse"


def configure_anno_wind(meshes, glb, is_native=False):
    """Lets the wind blow on *meshes*. How many of them it moves.

    *is_native*: the add-on made them from the .cfg; what they lack is taken from *glb*, which
    holds the same object."""
    told = (((glb.doc or {}).get("asset") or {}).get("extras") or {}).get("annoRda") or {}
    wind = told.get("wind")
    if not wind:
        return 0
    images = {}
    files = _files(glb) if is_native else {}
    shared = None
    ways, moved = {}, 0
    for own in meshes:
        if is_native:
            on = _said_by_file(own, files, glb)
        else:
            on = [(material, _anno_extra(material, "wind"))
                  for material in own.data.materials if material is not None]
        on = [(material, way) for material, way in on if isinstance(way, dict)]
        if not on:
            continue
        shared = shared or _shared(wind)
        has_corners = CORNERS in own.data.attributes
        key = (tuple((material.name, str(way)) for material, way in on), has_corners)
        try:
            if key not in ways:
                ways[key] = _on_materials(on, wind, shared, glb, images, has_corners, is_native)
        except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
            print(f"PREVIEW_WIND_WARNING: {own.name} stands still: "
                  f"{type(exc).__name__}: {exc}", file=sys.stderr)
            ways[key] = None
        if ways[key] is not None:
            own.modifiers.new(WIND, "NODES").node_group = ways[key]
            moved += 1
    # Of some only a smaller copy is shown; Blender would drop them when it saves.
    for image in images.values():
        if image is not None and image.users == 0:
            bpy.data.images.remove(image)
    return moved


def _files(glb):
    """The pieces of each model file in the GLB, by its name without the ending."""
    found = {}
    for node in glb.doc.get("nodes") or ():
        said = (node.get("extras") or {}).get("anno") or {}
        number = node.get("mesh")
        if number is None:              # its mesh hangs beside its joints
            below = [glb.doc["nodes"][child] for child in node.get("children") or ()]
            number = next((own["mesh"] for own in below if "mesh" in own), None)
        if said.get("mesh") and number is not None:
            pieces = glb.doc["meshes"][number]["primitives"]
            first = found.setdefault(_bare(said["mesh"]), pieces)
            if [_way(glb, own) for own in first] != [_way(glb, own) for own in pieces]:
                print(f"PREVIEW_WIND_WARNING: {said['mesh']} is there with several materials: "
                      "all of them move as the first", file=sys.stderr)
    return found


def said_by_file(meshes, glb, key):
    """Each material of *meshes*, made by the add-on, with what the GLB says of it under *key*."""
    files = _files(glb)
    return [(material, _way(glb, piece, key))
            for own in meshes for material, piece in _pieces(own, files)]


def _pieces(own, files):
    """The materials of *own* with their pieces in the GLB."""
    found = []
    for piece in files.get(_bare(own.get("anno_model", ""))) or ():
        slot = (piece.get("extras") or {}).get("slot")
        if slot is not None and slot < len(own.data.materials) and own.data.materials[slot]:
            found.append((own.data.materials[slot], piece))
    return found


def _way(glb, piece, key="wind"):
    """What the GLB says under *key* of the material of *piece*."""
    if "material" not in piece:
        return None
    own = glb.doc["materials"][piece["material"]]
    return ((own.get("extras") or {}).get("annoRda") or {}).get(key)


def _bare(name):
    return str(name).replace("\\", "/").lower().rsplit(".", 1)[0]


def _said_by_file(own, files, glb):
    """What the GLB says of the materials of *own*, which gets the numbers of its corners too."""
    on = [(material, _way(glb, piece)) for material, piece in _pieces(own, files)]
    if any(way for _material, way in on) and CORNERS not in own.data.attributes:
        _give_corners(own.data, files[_bare(own["anno_model"])], glb)
    return on


def _give_corners(mesh, pieces, glb):
    """Each corner of *mesh* gets the numbers of the one that lies there in the GLB."""
    import numpy
    from mathutils.kdtree import KDTree

    accessors = {tuple(piece["attributes"].get(name) for name in ("POSITION", CORNERS))
                 for piece in pieces if CORNERS in piece["attributes"]}
    places = [(_floats(glb, place), _floats(glb, said)) for place, said in sorted(accessors)]
    if not places:
        return
    places, said = (numpy.concatenate(own) for own in zip(*places))
    tree = KDTree(len(places))
    for number, (x, height, z) in enumerate(places):
        tree.insert((-x, -z, height), number)       # the add-on mirrors its meshes
    tree.balance()
    found = [tree.find(corner.co)[1] for corner in mesh.vertices]
    own = mesh.attributes.new(CORNERS, "FLOAT_COLOR", "POINT")
    own.data.foreach_set("color", said[found].astype(numpy.float32).ravel())


def _floats(glb, number):
    import numpy

    own = glb.doc["accessors"][number]
    view = glb.doc["bufferViews"][own["bufferView"]]
    wide = {"VEC3": 3, "VEC4": 4}[own["type"]]
    start = view.get("byteOffset", 0) + own.get("byteOffset", 0)
    step = view.get("byteStride") or wide * 4
    return numpy.ndarray((own["count"], wide), "<f4", glb.binary, start, (step, 4))


def _shared(wind):
    """The node group that says where the wind goes, how strong it is and how far it has blown."""
    arrow = bpy.data.objects.new(ARROW, None)
    arrow.empty_display_type = "SINGLE_ARROW"
    arrow.rotation_euler = (0.0, SIDE * math.pi / 2.0, 0.0)
    arrow["light"] = str(wind.get("light") or "")
    bpy.context.scene.collection.objects.link(arrow)
    tree = bpy.data.node_groups.new(WIND, "GeometryNodeTree")
    builder = _Builder(tree, {}, {}, SIDE)
    info = builder._node("GeometryNodeObjectInfo", arrow, transform_space="ORIGINAL")
    way = builder._node("FunctionNodeTransformDirection", (0.0, 0.0, 1.0), info.outputs[0])
    parts = builder._node("ShaderNodeSeparateXYZ", builder._to_game(way.outputs[0])).outputs
    flat = builder._node("ShaderNodeCombineXYZ", parts[0], parts[2], 0.0).outputs[0]
    flat = builder._node("ShaderNodeVectorMath", flat, operation="NORMALIZE").outputs[0]
    end = tree.nodes.new("NodeGroupOutput")
    tree.interface.new_socket(name=DIRECTION, in_out="OUTPUT", socket_type="NodeSocketVector")
    tree.links.new(flat, end.inputs[DIRECTION])
    for name, key in ((STRENGTH, "strength"), (BLOWN, "blown")):
        node = tree.nodes.new("ShaderNodeValue")
        node.name = node.label = name
        tree.interface.new_socket(name=name, in_out="OUTPUT", socket_type="NodeSocketFloat")
        tree.links.new(node.outputs[0], end.inputs[name])
        _runs(tree, node.outputs[0], wind[key], float(wind["every"]))
    end.location = (builder.right + 250.0, 0.0)
    return tree


def _runs(tree, socket, numbers, every):
    """*socket* goes through *numbers*, one *every* so many seconds, and then on from the last."""
    scene = bpy.context.scene
    each = every * scene.render.fps / scene.render.fps_base
    path = f'nodes["{socket.node.name}"].outputs[0].default_value'
    socket.keyframe_insert("default_value", frame=0)
    motion = tree.animation_data
    channels = motion.action.layers[0].strips[0].channelbag(motion.action_slot).fcurves
    curve = next(own for own in channels if own.data_path == path)
    curve.keyframe_points.add(len(numbers) - 1)
    places = [part for number, own in enumerate(numbers) for part in (number * each, own)]
    curve.keyframe_points.foreach_set("co", places)
    straight = bpy.types.Keyframe.bl_rna.properties["interpolation"].enum_items["LINEAR"].value
    curve.keyframe_points.foreach_set("interpolation", [straight] * len(numbers))
    curve.update()
    again = curve.modifiers.new("CYCLES")
    again.mode_after = "REPEAT_OFFSET" if socket.node.name == BLOWN else "REPEAT"


def _on_materials(on, wind, shared, glb, images, has_corners, is_native):
    """A node group that moves the corners of each of these materials its own way."""
    tree = bpy.data.node_groups.new(WIND, "GeometryNodeTree")
    try:
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket(name="Geometry", in_out=way,
                                      socket_type="NodeSocketGeometry")
        start = tree.nodes.new("NodeGroupInput")
        geometry = start.outputs[0]
        for material, way in on:
            pictures = {name: _picture(glb, number, images)
                        for name, number in (wind.get("textures") or {}).items()}
            if way.get("texture") is not None:
                pictures["cWindRippleTex"] = _picture(glb, way["texture"], images)
            is_it = None
            waves = way.get("waves")
            if waves:
                builder = _Builder(tree, {}, {}, SIDE)
                builder.blows(shared, waves, has_corners, is_native)
                is_it = builder._node("GeometryNodeMaterialSelection", material).outputs[0]
                node = builder._node("GeometryNodeStoreNamedAttribute", geometry, is_it, FOR_WAVES,
                                     builder.for_waves(waves), data_type="FLOAT_VECTOR",
                                     domain="POINT")
                geometry = node.outputs[0]
                _waves(material, waves, wind, _picture(glb, waves["texture"], images))
            if "moves" not in way:
                continue
            builder = _Builder(tree, way["numbers"], pictures, SIDE)
            builder.blows(shared, way, has_corners, is_native)
            program = wind["programs"][way["moves"]]
            found = builder.run(program)
            is_it = builder._node("GeometryNodeMaterialSelection", material).outputs[0]
            if way["numbers"].get(OF_BRIGHTER) and "ColorBoost" in found:
                more = builder._step("sub", [found["ColorBoost"], 1.0])[0]
                geometry = builder._node("GeometryNodeStoreNamedAttribute", geometry, is_it,
                                         BRIGHTER, more, data_type="FLOAT",
                                         domain="POINT").outputs[0]
                _brightens(material)
            place = builder.to_blender(found["PositionWS"])
            back = builder._node("FunctionNodeInvertMatrix", builder.stands).outputs[0]
            place = builder._node("FunctionNodeTransformPoint", place, back).outputs[0]
            node = builder._node("GeometryNodeSetPosition", geometry, is_it, place)
            geometry = node.outputs[0]
        end = tree.nodes.new("NodeGroupOutput")
        end.location = (node.location.x + 250.0, node.location.y)
        tree.links.new(geometry, end.inputs[0])
    except Exception:
        bpy.data.node_groups.remove(tree)
        raise
    return tree


def _surface(material):
    """The Principled BSDF of *material* with its nodes: those of the add-on lie in a group,
    of which this material gets its own."""
    tree = material.node_tree
    principled = next((own for own in tree.nodes if own.type == "BSDF_PRINCIPLED"), None)
    if principled is not None:
        return tree, principled
    for group in tree.nodes:
        if group.type == "GROUP" and OF_ADDON in group.inputs:
            if group.node_tree.users > 1:
                group.node_tree = group.node_tree.copy()
            tree = group.node_tree
            return tree, next(own for own in tree.nodes if own.type == "BSDF_PRINCIPLED")
    raise LookupError(f"the surface of {material.name}")


def _waves(material, waves, wind, image):
    """The small waves turn the normal of *material*."""
    if any(own.name == FOR_WAVES for own in _surface(material)[0].nodes):
        return
    tree, principled = _surface(material)
    normal = principled.inputs["Normal"]
    builder = _OnSurface(tree, waves["numbers"], {"cWindRippleTex": image,
                                                  "cClothRippleTex": image}, SIDE)
    old = normal.links[0].from_socket if normal.links else builder._node(
        "ShaderNodeNewGeometry").outputs["Normal"]
    builder.waves(old)
    found = builder.run(wind["programs"][waves["draws"]])["NormalWS"]
    tree.links.new(builder.to_blender(found), normal)


class _OnSurface(node_program._Builder):
    def waves(self, normal):
        said = self._node("ShaderNodeAttribute")
        said.attribute_name = said.name = FOR_WAVES
        parts = self._node("ShaderNodeSeparateXYZ", said.outputs["Vector"]).outputs
        self._places.update({
            "NormalWS": self._to_game(normal), "cTimer": parts[0], "cWindStrength": parts[2],
            "cAccumulatedWind": self._node("ShaderNodeCombineXYZ", *parts[:2]).outputs[0],
            "CenterWS": self._to_game(self._node("ShaderNodeObjectInfo").outputs["Location"])})


def _brightens(material):
    """The colour of *material* takes what a gust adds; where nothing is said it stays."""
    tree = material.node_tree
    if any(own.type == "ATTRIBUTE" and own.attribute_name == BRIGHTER for own in tree.nodes):
        return
    principled = next((own for own in tree.nodes if own.type == "BSDF_PRINCIPLED"), None)
    colors = [principled.inputs["Base Color"]] if principled else [
        own.inputs[OF_ADDON] for own in tree.nodes
        if own.type == "GROUP" and OF_ADDON in own.inputs]
    if not colors:
        raise LookupError(f"the colour of {material.name}")
    said = tree.nodes.new("ShaderNodeAttribute")
    said.attribute_name = BRIGHTER
    for color in colors:
        node = tree.nodes.new("ShaderNodeVectorMath")
        node.operation, node.label = "MULTIPLY_ADD", WIND
        node.location = (color.node.location.x - 200.0, color.node.location.y + 200.0)
        if color.links:
            for own in (node.inputs[0], node.inputs[2]):
                tree.links.new(color.links[0].from_socket, own)
        else:
            node.inputs[0].default_value = node.inputs[2].default_value = color.default_value[:3]
        tree.links.new(said.outputs["Fac"], node.inputs[1])
        tree.links.new(node.outputs[0], color)


def _picture(glb, number, images):
    image = _glb_texture_image(glb, int(number), images)
    if image is None:
        raise LookupError(f"picture {number}")
    return image


class _Builder(node_program._Builder):
    """The same for geometry: the places are those of the corners of an object."""

    def blows(self, shared, way, has_corners, is_native):
        # The meshes of the add-on are mirrored themselves, a GLB as a whole.
        self.along = -1.0 if is_native else 1.0
        # All corners are at once where the object stands, turns and is as large as it is.
        own = self._node("GeometryNodeSelfObject").outputs[0]
        info = self._node("GeometryNodeObjectInfo", own, transform_space="ORIGINAL")
        self.stands = info.outputs[0]
        wind = self._node("GeometryNodeGroup")
        wind.node_tree = shared
        way_of = wind.outputs[DIRECTION]
        strength = wind.outputs[STRENGTH]
        red, alpha = 0.0 if way.get("moves") != "plant" or "trunk" in way["numbers"] else 1.0, 0.0
        if has_corners and (way.get("leaf") or way.get("alpha")):
            said = self._node("GeometryNodeInputNamedAttribute", CORNERS,
                              data_type="FLOAT_COLOR").outputs[0]
            parts = self._node("FunctionNodeSeparateColor", said).outputs
            red, alpha = parts[0], parts[3]
        if not way.get("leaf"):
            red = 1.0
        if way.get("alpha"):
            strength = self._node("ShaderNodeMath", strength, alpha,
                                  operation="MULTIPLY").outputs[0]
        far = self._node("ShaderNodeVectorMath", way_of, None, None, wind.outputs[BLOWN],
                         operation="SCALE").outputs[0]
        self._places.update({"cWindDirection": way_of, "cWindStrength": strength,
                             "cAccumulatedWind": far, "Leaf": red})

    def for_waves(self, waves):
        if waves["draws"] == ON_CLOTH:
            return self._node("ShaderNodeCombineXYZ", self._place("cTimer")).outputs[0]
        far = self._node("ShaderNodeSeparateXYZ", self._places["cAccumulatedWind"]).outputs
        return self._node("ShaderNodeCombineXYZ", far[0], far[1],
                          self._places["cWindStrength"]).outputs[0]

    def _step(self, operation, values):
        if operation == "trunc":
            return self._node("FunctionNodeFloatToInt", values[0],
                              rounding_mode="TRUNCATE").outputs[0],
        if operation == "tea":
            return self._drawn(*values),
        return super()._step(operation, values)

    def _drawn(self, first, second, added, *keys):
        """TeaRand of Anno 117: whole numbers of 32 bits without a sign."""
        up, down = keys[4:]

        def whole(number):
            return int(number) - (int(_TURNS) if number >= _TURNS / 2 else 0)

        def add(a, b):
            return self._node("FunctionNodeIntegerMath", a, b, operation="ADD").outputs[0]

        def mix(a, b):
            return self._node("FunctionNodeBitMath", a, b, operation="XOR").outputs[0]

        def shift(own, by):
            return self._node("FunctionNodeBitMath", own, None, int(by),
                              operation="SHIFT").outputs[0]

        def turn(own, by, one, two):
            bits = mix(add(shift(by, up), whole(one)), add(by, whole(added)))
            return add(own, mix(bits, add(shift(by, -down), whole(two))))

        first = turn(first, second, keys[0], keys[1])
        second = turn(second, first, keys[2], keys[3])
        is_less = self._node("ShaderNodeMath", second, 0.0, operation="LESS_THAN").outputs[0]
        return self._node("ShaderNodeMath", is_less, _TURNS, second,
                          operation="MULTIPLY_ADD").outputs[0]

    def _texture(self, image, at, label):
        turned = self._node("ShaderNodeVectorMath", at, (1.0, -1.0, 1.0), (0.0, 1.0, 0.0),
                            operation="MULTIPLY_ADD")
        node = self._node("GeometryNodeImageTexture", image, turned.outputs[0])
        node.label = label
        return node.outputs["Color"], node.outputs["Alpha"]

    def _made_place(self, name):
        if name == "cTimer":
            return self._node("GeometryNodeInputSceneTime").outputs["Seconds"]
        if name in ("PositionOS", "PositionWS"):
            own = self._node("GeometryNodeInputPosition").outputs[0]
            if name == "PositionWS":
                return self._to_game(
                    self._node("FunctionNodeTransformPoint", own, self.stands).outputs[0])
            parts = self._node("ShaderNodeSeparateXYZ", own).outputs
            depth = self._node("ShaderNodeMath", parts[1], -1.0, operation="MULTIPLY")
            across = self._node("ShaderNodeMath", parts[0], self.along, operation="MULTIPLY")
            return self._node("ShaderNodeCombineXYZ", across.outputs[0], parts[2],
                              depth.outputs[0]).outputs[0]
        if name == "CenterWS":
            return self._to_game(self._node(
                "FunctionNodeTransformPoint", (0.0, 0.0, 0.0), self.stands).outputs[0])
        if name == "ScaleY":            # up in the game is z in Blender
            up = self._node("FunctionNodeTransformDirection", (0.0, 0.0, 1.0), self.stands)
            return self._node("ShaderNodeVectorMath", up.outputs[0],
                              operation="LENGTH").outputs[1]
        way = (self.along, 0.0, 0.0) if name == "AlongWS" else None
        if name == "NormalWS":
            way = self._node("GeometryNodeInputNormal").outputs[0]
        if way is None:
            raise KeyError(name)
        way = self._node("FunctionNodeTransformDirection", way, self.stands).outputs[0]
        if name == "NormalWS":
            way = self._node("ShaderNodeVectorMath", way, operation="NORMALIZE").outputs[0]
        return self._to_game(way)
