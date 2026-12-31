"""The windows that the games light by night, in Blender.

The formula comes with the GLB: its ``extras.annoRda.night`` holds the steps that the app took from
the shaders of the game (``rust/files/src/nodes/night.rs``), and each material names its picture.
The empty "Night" says how dark it is: 0 is the day, 1 the night (its custom properties). Which
third of its windows an object lights is a matter of chance, as in the games.
"""
import sys

import bpy
import node_program
from blender_nodes import ends, passes, read_as_it_stands, told_by_file, ways_of
from blender_preview_utils import _glb_texture_image
from blender_wind import _surface

NIGHT = "Anno night"
HANDLE = "Night"
DARK, ELECTRIC = "night", "electricity"
DAY, GROUP, COLOR, PLACES = "Day", "Windows", "Color", "UV"
STRENGTH, SHARE = "Strength", "Share"
# The picture of the windows as the add-on's own shader takes it (it shines by day too).
OF_ADDON = "cNightGlow"


def configure_anno_night(meshes, glb, is_native=False):
    """Lights the windows of *meshes* by night. How many materials have some.

    *is_native*: the add-on made them from the .cfg; what they lack is taken from *glb*, which
    holds the same object."""
    night = told_by_file(glb, "night")
    ways = ways_of(meshes, glb, "night", is_native) if night else {}
    if not ways:
        return 0
    shared, images, lit = _shared(night), {}, 0
    for material, way in ways.items():
        try:
            _light(material, _windows(material, way, night, shared, glb, images))
            lit += 1
        except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
            print(f"PREVIEW_NIGHT_WARNING: the windows of {material.name} stay dark: "
                  f"{type(exc).__name__}: {exc}", file=sys.stderr)
    return lit


def _shared(night):
    """The node group that says how late it is, which windows of an object shine and how."""
    handle = bpy.data.objects.new(HANDLE, None)
    handle.empty_display_type = "SPHERE"
    handle["light"] = str(night.get("light") or "")
    bpy.context.scene.collection.objects.link(handle)
    tree = bpy.data.node_groups.new(NIGHT, "ShaderNodeTree")
    builder = _Builder(tree, {}, {}, 1.0)
    dark = _slider(tree, handle, DARK, "0: the day, 1: the night")
    day = builder._node("ShaderNodeMath", 1.0, dark, operation="SUBTRACT").outputs[0]
    # As many of the numbers that a model can get light each of the three.
    many = night["many"]
    chance = builder._node("ShaderNodeObjectInfo").outputs["Random"]
    second, third = (builder._node("ShaderNodeMath", chance, sum(many[:end]) / sum(many),
                                   operation="GREATER_THAN").outputs[0] for end in (1, 2))
    first = builder._node("ShaderNodeMath", 1.0, second, operation="SUBTRACT").outputs[0]
    second = builder._node("ShaderNodeMath", second, third, operation="SUBTRACT").outputs[0]
    windows = builder._node("ShaderNodeCombineXYZ", first, second, third).outputs[0]
    color = tuple(night["colors"][0])
    if len(night["colors"]) > 1:
        electric = _slider(tree, handle, ELECTRIC, "1: as of a house that has electricity")
        color, = builder._step("vmix", [color, tuple(night["colors"][1]), electric])
    end = tree.nodes.new("NodeGroupOutput")
    end.location = (builder.right + 250.0, 0.0)
    for name, kind, value in ((DAY, "NodeSocketFloat", day), (GROUP, "NodeSocketVector", windows),
                              (COLOR, "NodeSocketVector", color)):
        tree.interface.new_socket(name=name, in_out="OUTPUT", socket_type=kind)
        builder.put(value, end.inputs[name])
    return tree


def _slider(tree, handle, name, about):
    """A number of *tree* that follows the property *name* of the empty."""
    handle[name] = 0.0
    handle.id_properties_ui(name).update(min=0.0, max=1.0, description=about)
    node = tree.nodes.new("ShaderNodeValue")
    node.name = node.label = name
    driver = node.outputs[0].driver_add("default_value").driver
    driver.type = "SUM"         # of one: no script runs for it
    follows = driver.variables.new()
    follows.targets[0].id = handle
    follows.targets[0].data_path = f'["{name}"]'
    return node.outputs[0]


def _windows(material, way, night, shared, glb, images):
    """A node group with the light of the windows of *material*."""
    def picture(key, color):
        image = _glb_texture_image(glb, int(way[key]), images, color)
        if image is None:
            raise LookupError(f"picture {way[key]}")
        return image

    tree = bpy.data.node_groups.new(f"{NIGHT} {material.name}", "ShaderNodeTree")
    try:
        tree.interface.new_socket(name=PLACES, in_out="INPUT", socket_type="NodeSocketVector")
        builder = _Builder(tree, {**night["numbers"], **way["numbers"]},
                           {"cNightGlowMap": picture("texture", False)}, 1.0)
        around = builder._node("ShaderNodeGroup")
        around.node_tree = shared
        places = tree.nodes.new("NodeGroupInput").outputs[PLACES]
        diffuse = (1.0, 1.0, 1.0)
        if way.get("diffuse") is not None:
            diffuse = builder._node("ShaderNodeTexImage", places,
                                    image=picture("diffuse", True)).outputs["Color"]
        if night.get("isAlbedo"):
            diffuse, = builder._step("vmul", [diffuse, tuple(way["color"])])
        builder.knows(places, {"Diffuse": diffuse, "DayNight": around.outputs[DAY],
                               "WindowGroup": around.outputs[GROUP],
                               "WindowColor": around.outputs[COLOR]})
        light = builder.run(night["program"])["Night"]
        end = tree.nodes.new("NodeGroupOutput")
        end.location = (builder.right + 250.0, 0.0)
        tree.interface.new_socket(name=NIGHT, in_out="OUTPUT", socket_type="NodeSocketColor")
        tree.links.new(light, end.inputs[NIGHT])
    except Exception:
        bpy.data.node_groups.remove(tree)
        raise
    return tree


class _Builder(node_program._Builder):
    def knows(self, places, own):
        turned = self._node("ShaderNodeVectorMath", places, (1.0, -1.0, 0.0), (0.0, 1.0, 0.0),
                            operation="MULTIPLY_ADD").outputs[0]
        self._places.update(own, TexCoord=turned)


def _light(material, windows):
    """*material* shines with *windows* besides all that it has."""
    # The add-on's own shader is a group: its light by night goes, this one is added.
    old = next((own.inputs[OF_ADDON] for own in material.node_tree.nodes
                if own.type == "GROUP" and OF_ADDON in own.inputs), None)
    if old is not None:
        for link in list(old.links):
            material.node_tree.links.remove(link)
        old.default_value = (0.0, 0.0, 0.0, 1.0) if old.type == "RGBA" else (0.0, 0.0, 0.0)
    tree, principled = _surface(material)
    group = tree.nodes.new("ShaderNodeGroup")
    group.node_tree = windows
    group.label = NIGHT
    group.location = (principled.location.x - 450.0, principled.location.y - 700.0)
    tree.links.new(_places(tree, principled), group.inputs[PLACES])
    _add(tree, principled, group.outputs[NIGHT])
    read_as_it_stands(material.node_tree)


def _places(tree, principled):
    """Where the pictures of a material lie: as that of its colour."""
    color = principled and principled.inputs["Base Color"]
    picture = color.links[0].from_node if color and color.links else None
    if picture is not None and picture.type == "TEX_IMAGE" and picture.inputs["Vector"].links:
        return picture.inputs["Vector"].links[0].from_socket
    return tree.nodes.new("ShaderNodeTexCoord").outputs["UV"]


def _add(tree, principled, light):
    """*light* on top of what *principled* shines by day, which is all that a glTF can hold."""
    color, strength = principled.inputs["Emission Color"], principled.inputs["Emission Strength"]
    both = _both()
    node = tree.nodes.new("ShaderNodeGroup")
    node.node_tree, node.label = both, NIGHT
    node.location = (principled.location.x - 220.0, principled.location.y - 500.0)
    own = node.inputs[COLOR]
    if strength.links:
        tree.links.new(strength.links[0].from_socket, node.inputs[STRENGTH])
        tree.links.remove(strength.links[0])
        strength.default_value = 1.0
    elif strength.default_value > 0.0 and color.links:
        # It stays, because a glTF has it apart from the picture.
        node.inputs[SHARE].default_value = 1.0 / strength.default_value
    else:
        shines = [part * strength.default_value for part in color.default_value[:3]]
        if color.links:
            tree.links.remove(color.links[0])
        color.default_value = (*shines, 1.0)
        strength.default_value = 1.0
    if color.links:
        tree.links.new(color.links[0].from_socket, own)
    else:
        own.default_value = color.default_value
    tree.links.new(light, node.inputs[NIGHT])
    tree.links.new(node.outputs[COLOR], color)


def _both():
    """The node group that adds the light by night to that by day."""
    name = f"{NIGHT} and day"
    tree = bpy.data.node_groups.get(name)
    if tree is not None:
        return tree
    tree = bpy.data.node_groups.new(name, "ShaderNodeTree")
    for own, kind, value in ((COLOR, "Color", (0.0, 0.0, 0.0, 1.0)), (STRENGTH, "Float", 1.0),
                             (NIGHT, "Color", (0.0, 0.0, 0.0, 1.0)), (SHARE, "Float", 1.0)):
        socket = tree.interface.new_socket(name=own, in_out="INPUT",
                                           socket_type=f"NodeSocket{kind}")
        socket.default_value = value
    tree.interface.new_socket(name=COLOR, in_out="OUTPUT", socket_type="NodeSocketColor")
    start = tree.nodes.new("NodeGroupInput").outputs
    passes(tree, [(start[COLOR], COLOR)])
    builder = node_program._Builder(tree, {}, {}, 1.0)
    day, = builder._step("scale", [start[COLOR], start[STRENGTH]])
    night, = builder._step("scale", [start[NIGHT], start[SHARE]])
    found, = builder._step("vadd", [day, night])
    tree.links.new(found, ends(tree, builder.right + 250.0).inputs[COLOR])
    return tree
