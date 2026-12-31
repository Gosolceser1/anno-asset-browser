"""Pictures that lie over others, that slide, and the rooms behind windows, in Blender.

The formulas come with the GLB, where the app put them from the shaders of the game: the second
pictures and the rooms of Anno 117 (``rust/files/src/nodes/second.rs`` and ``rooms.rs``). A picture
slides by so many of its widths in a second (``cTexScrollSpeed`` of both games).
"""
import sys

import bpy
from blender_nodes import (PLACES, Builder, addon_group, ends, give_places, passes,
                           read_as_it_stands, told_by_file, ways_of)
from blender_preview_utils import _glb_texture_image
from blender_night import _add
from blender_wind import CORNERS, _surface, corners_by_file

SECOND, ROOM, SLIDES = "Anno second picture", "Anno room", "Anno slide"
CHANGES, ALPHA = "Anno changing picture", "Alpha"
COLOR, NORMAL, ROUGH, GLOW, NIGHT = "Color", "Normal", "Rough", "Glow", "Night"


def _each(ways, what, make):
    """*make* for each material; one that fails stays as it is."""
    many = 0
    for material, way in ways.items():
        try:
            make(material, way)
            many += 1
        except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
            print(f"PREVIEW_PICTURES_WARNING: {material.name} without {what}: "
                  f"{type(exc).__name__}: {exc}", file=sys.stderr)
    return many


def _group(name, inputs, outputs):
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    for way, sockets in (("INPUT", inputs), ("OUTPUT", outputs)):
        for own, kind in sockets:
            tree.interface.new_socket(name=own, in_out=way, socket_type=f"NodeSocket{kind}")
    return tree


def configure_anno_second(meshes, glb, is_native=False):
    """The second pictures show where the corners say so. How many materials have some."""
    program, images = told_by_file(glb, "second"), {}
    ways = ways_of(meshes, glb, "second", is_native) if program else {}
    if not ways:
        return 0
    if is_native:
        corners_by_file(meshes, glb)

    def make(material, way):
        def picture(key, color=False):
            image = _glb_texture_image(glb, int(way[key]), images, color)
            if image is None:
                raise LookupError(f"picture {way[key]}")
            return image

        sockets = _over_native(material) if is_native else _over_glb(material)
        if way.get("normal") is None:
            sockets = sockets[:1]
        named = [(name, "Float" if name == ROUGH else "Color") for name, _socket in sockets]
        tree = _group(SECOND, [(PLACES, "Vector"), *named], named)
        start = tree.nodes.new("NodeGroupInput").outputs
        passes(tree, [(start[name], name) for name, _kind in named])
        has_height = way.get("height") is not None
        builder = Builder(tree, way["numbers"],
                          {"cHeightMap": picture("height") if has_height else None}, 1.0)
        said = builder._node("ShaderNodeAttribute")
        said.attribute_name = CORNERS
        builder._places["TexCoord"] = builder.turned(start[PLACES])
        builder._places["VertexAlpha"] = said.outputs["Alpha"]
        share = builder.run(program["byHeight" if has_height else "plain"])["Share"]
        found = {COLOR: builder._step("vmix", [start[COLOR], _read(
            builder, picture("diffuse", True), start[PLACES])["Color"], share])[0]}
        if len(sockets) > 1:
            other = _read(builder, picture("normal"), start[PLACES])
            if is_native:
                found[NORMAL], = builder._step("vmix", [start[NORMAL], other["Color"], share])
                found[ROUGH], = builder._step("mix", [start[ROUGH], other["Alpha"], share])
            else:
                found[NORMAL] = _stands_up(builder, start[NORMAL], other["Color"], share)
                gloss, = builder._step("saturate", builder._step(
                    "mul", [other["Alpha"], way["gloss"]])[:1])
                rough, = builder._step("sub", [1.0, gloss])
                found[ROUGH], = builder._step("mix", [start[ROUGH], rough, share])
        end = ends(tree, builder.right + 250.0)
        for name, value in found.items():
            tree.links.new(value, end.inputs[name])
        _put_between(material.node_tree, tree, SECOND, sockets)
        read_as_it_stands(material.node_tree)

    return _each(ways, "its second pictures", make)


def _read(builder, image, places):
    return builder._node("ShaderNodeTexImage", places, image=image).outputs


def _stands_up(builder, first, other, share):
    """Two normals of the games mixed by their first two numbers, and the third from them. The
    green of *first* counts up already."""
    x, y, _glow = builder._step("separate", [other])
    y, = builder._step("sub", [1.0, y])
    both, = builder._step("vmix", [first, builder._step("combine", [x, y, 0.0])[0], share])
    x, y, _height = builder._step("separate", [both])
    parts = []
    for own in (x, y):
        own, = builder._step("sub", [builder._step("mul", [own, 2.0])[0], 1.0])
        parts.append(builder._step("mul", [own, own])[0])
    left, = builder._step("sub", [1.0, builder._step("add", parts)[0]])
    height, = builder._step("sqrt", builder._step("max", [left, 0.0])[:1])
    height, = builder._step("add", [builder._step("mul", [height, 0.5])[0], 0.5])
    return builder._step("combine", [x, y, height])[0]


def _over_native(material):
    group = addon_group(material)
    if group is None:
        raise LookupError("the shader of the add-on")
    return [(COLOR, group.inputs["cDiffuse"]), (NORMAL, group.inputs["cNormal"]),
            (ROUGH, group.inputs["Glossiness"])]


def _over_glb(material):
    tree, principled = _surface(material)
    picture = _picture_before(principled.inputs["Base Color"])
    if picture is None:
        raise LookupError("the first picture")
    normal = principled.inputs["Normal"]
    bumps = normal.links and normal.links[0].from_node
    sockets = [(COLOR, picture)]
    if bumps and bumps.type == "NORMAL_MAP" and principled.inputs["Roughness"].links:
        sockets += [(NORMAL, bumps.inputs["Color"]), (ROUGH, principled.inputs["Roughness"])]
    return sockets


def _picture_before(socket):
    """The socket that a picture goes into on its way to *socket*."""
    left, seen = [socket], set()
    while left:
        own = left.pop(0)
        for link in own.links:
            node = link.from_node
            if node.type == "TEX_IMAGE":
                return own
            if node not in seen:
                seen.add(node)
                left.extend(node.inputs)
    return None


def _put_between(tree, group, label, sockets):
    """*group* takes what goes into each of *sockets* and hands it on."""
    node = tree.nodes.new("ShaderNodeGroup")
    node.node_tree, node.label = group, label
    first = sockets[0][1].node
    node.location = (first.location.x - 220.0, first.location.y + 250.0)
    places = tree.nodes.new("ShaderNodeTexCoord")
    places.location = (node.location.x - 250.0, node.location.y)
    tree.links.new(places.outputs["UV"], node.inputs[PLACES])
    for name, socket in sockets:
        own = node.inputs[name]
        if socket.links:
            tree.links.new(socket.links[0].from_socket, own)
        elif own.type == "RGBA":
            own.default_value = (*socket.default_value[:3], 1.0)
        else:
            own.default_value = socket.default_value
        tree.links.new(node.outputs[name], socket)
    return node


def configure_anno_rooms(meshes, glb, is_native=False):
    """A wall is seen behind the windows. How many materials have some.

    Before the night: a window that is dark in here shines less then."""
    rooms, images = told_by_file(glb, "rooms"), {}
    ways = ways_of(meshes, glb, "room", is_native) if rooms else {}

    def make(material, way):
        window = _glb_texture_image(glb, int(way["texture"]), images, False)
        wall = _glb_texture_image(glb, int(rooms["wall"]), images, True)
        if window is None or wall is None:
            raise LookupError("the pictures of its windows")
        named = [(COLOR, "Color"), (GLOW, "Color")]
        tree = _group(ROOM, [(PLACES, "Vector"), *named], [*named, (NIGHT, "Float")])
        start = tree.nodes.new("NodeGroupInput").outputs
        passes(tree, [(start[COLOR], COLOR), (start[GLOW], GLOW)])
        builder = Builder(tree, way["numbers"],
                          {"cNightGlowMap": window, "cWindowInteriorTex": wall}, 1.0)
        builder.smaller_by = way["smallerBy"]
        builder.looks(start[PLACES])
        builder._places["Albedo"] = start[COLOR]
        found = builder.run(rooms["program"])
        end = ends(tree, builder.right + 250.0)
        for name, own in ((COLOR, found["Albedo"]), (NIGHT, found["NightGlow"]),
                          (GLOW, builder._step("scale", [start[GLOW], found["Glow"]])[0])):
            tree.links.new(own, end.inputs[name])
        surface, principled = _surface(material)
        _put_between(surface, tree, ROOM, [(COLOR, principled.inputs["Base Color"]),
                                           (GLOW, principled.inputs["Emission Color"])])
        read_as_it_stands(material.node_tree)

    return _each(ways, "its rooms", make)


def configure_anno_changes(meshes, glb, is_native=False):
    """Pictures that change do so while time goes by. How many materials have one."""
    programs, images = told_by_file(glb, "changes"), {}
    ways = ways_of(meshes, glb, "changes", is_native) if programs else {}

    def make(material, way):
        def picture(key):
            return _glb_texture_image(glb, int(way[key]), images, True) if key in way else None

        own = picture("texture")
        if own is None:
            raise LookupError("its picture")
        named = [(COLOR, "Color"), (ALPHA, "Float")]
        tree = _group(CHANGES, [(PLACES, "Vector"), *named], [*named, (GLOW, "Color")])
        start = tree.nodes.new("NodeGroupInput").outputs
        passes(tree, [(start[COLOR], COLOR), (start[ALPHA], ALPHA)])
        builder = Builder(tree, way["numbers"], {
            "cModelDiffTex": own, "cDiffuseRampTex": picture("colors"),
            "cEmissiveRampTex": picture("glow")}, 1.0)
        builder.ends_at_edge = ("cDiffuseRampTex", "cEmissiveRampTex")
        seconds = _seconds(tree)
        gone = builder._node("ShaderNodeVectorMath", (*way["speed"], 0.0), None, None, seconds,
                             operation="SCALE").outputs[0]
        builder._places["TexCoord"], = builder._step(
            "vadd", [builder.turned(start[PLACES]), gone])
        builder._places["Seconds"] = seconds
        found = builder.run(programs[way["way"]])
        end = ends(tree, builder.right + 250.0)
        for name, value in found.items():
            tree.links.new(value, end.inputs[name])
        group = None if not is_native else addon_group(material)
        outside = material.node_tree
        color = group.inputs["cDiffuse"] if group else _picture_before(
            _surface(material)[1].inputs["Base Color"])
        if color is None or not color.links:
            raise LookupError("where its picture is seen")
        first = color.links[0].from_node
        seen = [(name, link.to_socket) for name in (COLOR, ALPHA)
                for link in first.outputs[name].links]
        node = _put_between(outside, tree, CHANGES, [
            (name, next(own for which, own in seen if which == name))
            for name in dict.fromkeys(which for which, _own in seen)])
        for name, socket in seen:
            outside.links.new(node.outputs[name], socket)
        if GLOW in found:
            inside, principled = _surface(material)
            shines = inside.nodes.new("ShaderNodeGroup")
            shines.node_tree, shines.label = tree, CHANGES
            shines.location = (principled.location.x - 450.0, principled.location.y - 900.0)
            places = inside.nodes.new("ShaderNodeTexCoord")
            places.location = (shines.location.x - 250.0, shines.location.y)
            inside.links.new(places.outputs["UV"], shines.inputs[PLACES])
            _add(inside, principled, shines.outputs[GLOW])
        read_as_it_stands(material.node_tree)

    return _each(ways, "its other pictures", make)


def configure_anno_slides(meshes, glb, is_native=False):
    """Pictures that slide do so while time goes by. How many materials have one. After all that
    asks where a picture is read."""
    made = {}

    def make(material, way):
        across, down = way["speed"]
        if (across, down) not in made:
            made[across, down] = _slide(across, -down)
        give_places(material, made[across, down], SLIDES)
        read_as_it_stands(material.node_tree)

    return _each(ways_of(meshes, glb, "slides", is_native), "its way", make)


def _slide(across, up):
    tree = _group(SLIDES, [(PLACES, "Vector")], [(PLACES, "Vector")])
    start = tree.nodes.new("NodeGroupInput").outputs[PLACES]
    passes(tree, [(start, PLACES)])
    way = tree.nodes.new("ShaderNodeVectorMath")
    way.operation = "SCALE"
    way.inputs[0].default_value = (across, up, 0.0)
    tree.links.new(_seconds(tree), way.inputs["Scale"])
    there = tree.nodes.new("ShaderNodeVectorMath")
    tree.links.new(start, there.inputs[0])
    tree.links.new(way.outputs[0], there.inputs[1])
    tree.links.new(there.outputs[0], ends(tree, 700.0).inputs[PLACES])
    return tree


def _seconds(tree):
    """The seconds that have gone by, of which frame 0 is the first."""
    seconds = tree.nodes.new("ShaderNodeValue")
    seconds.name = seconds.label = "Seconds"
    scene = bpy.context.scene
    path = 'nodes["Seconds"].outputs[0].default_value'
    for second in (0.0, 1.0):
        seconds.outputs[0].default_value = second
        seconds.outputs[0].keyframe_insert(
            "default_value", frame=second * scene.render.fps / scene.render.fps_base)
    motion = tree.animation_data
    channels = motion.action.layers[0].strips[0].channelbag(motion.action_slot).fcurves
    curve = next(own for own in channels if own.data_path == path)
    curve.extrapolation = "LINEAR"
    for key in curve.keyframe_points:
        key.interpolation = "LINEAR"
    return seconds.outputs[0]
