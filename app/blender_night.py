"""The windows that the games light by night, in Blender.

The formula comes with the GLB: its ``extras.annoRda.night`` holds the steps that the app took from
the shaders of the game (``rust/files/src/nodes/night.rs``), and each material names its picture.
The empty "Night" says how dark it is: 0 is the day, 1 the night (its custom properties). Which
third of its windows an object lights is a matter of chance, as in the games.
"""
import sys

import bpy
import node_program
from blender_preview_utils import _anno_extra, _glb_texture_image
from blender_wind import said_by_file

NIGHT = "Anno night"
HANDLE = "Night"
DARK, ELECTRIC = "night", "electricity"
DAY, GROUP, COLOR, PLACES = "Day", "Windows", "Color", "UV"
# The picture of the windows as the add-on's own shader takes it (it shines by day too).
OF_ADDON = "cNightGlow"


def configure_anno_night(meshes, glb, is_native=False):
    """Lights the windows of *meshes* by night. How many materials have some.

    *is_native*: the add-on made them from the .cfg; what they lack is taken from *glb*, which
    holds the same object."""
    told = (((glb.doc or {}).get("asset") or {}).get("extras") or {}).get("annoRda") or {}
    night = told.get("night")
    if not night:
        return 0
    if is_native:
        ways = said_by_file(meshes, glb, "night")
    else:
        ways = [(material, _anno_extra(material, "night"))
                for own in meshes for material in own.data.materials if material is not None]
    ways = {material: way for material, way in ways if isinstance(way, dict)}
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
    tree = material.node_tree
    end = tree.get_output_node("ALL") or tree.get_output_node("EEVEE")
    if end is None or not end.inputs["Surface"].links:
        raise LookupError("a surface")
    surface = end.inputs["Surface"].links[0].from_socket
    shader = surface.node
    group = tree.nodes.new("ShaderNodeGroup")
    group.node_tree = windows
    group.label = NIGHT
    group.location = (shader.location.x - 250.0, shader.location.y - 700.0)
    principled = next((own for own in tree.nodes if own.type == "BSDF_PRINCIPLED"), None)
    tree.links.new(_places(tree, principled), group.inputs[PLACES])
    if principled is not None:
        _add(tree, principled, group.outputs[NIGHT])
        return
    # The add-on's own shader is a group: its light by night goes, this one is added.
    old = shader.inputs.get(OF_ADDON)
    if old is not None:
        for link in list(old.links):
            tree.links.remove(link)
        old.default_value = (0.0, 0.0, 0.0, 1.0) if old.type == "RGBA" else (0.0, 0.0, 0.0)
    shines = tree.nodes.new("ShaderNodeEmission")
    tree.links.new(group.outputs[NIGHT], shines.inputs["Color"])
    both = tree.nodes.new("ShaderNodeAddShader")
    tree.links.new(surface, both.inputs[0])
    tree.links.new(shines.outputs[0], both.inputs[1])
    tree.links.new(both.outputs[0], end.inputs["Surface"])


def _places(tree, principled):
    """Where the pictures of a material lie: as that of its colour."""
    color = principled and principled.inputs["Base Color"]
    picture = color.links[0].from_node if color and color.links else None
    if picture is not None and picture.type == "TEX_IMAGE" and picture.inputs["Vector"].links:
        return picture.inputs["Vector"].links[0].from_socket
    return tree.nodes.new("ShaderNodeTexCoord").outputs["UV"]


def _add(tree, principled, light):
    """*light* on top of what *principled* shines by day."""
    color, strength = principled.inputs["Emission Color"], principled.inputs["Emission Strength"]
    own = tree.nodes.new("ShaderNodeVectorMath")
    own.operation = "MULTIPLY_ADD"
    if color.links:
        tree.links.new(color.links[0].from_socket, own.inputs[0])
    else:
        own.inputs[0].default_value = color.default_value[:3]
    if strength.links:
        tree.links.new(strength.links[0].from_socket, own.inputs[1])
        tree.links.remove(strength.links[0])
    else:
        own.inputs[1].default_value = [strength.default_value] * 3
    tree.links.new(light, own.inputs[2])
    tree.links.new(own.outputs[0], color)
    strength.default_value = 1.0
