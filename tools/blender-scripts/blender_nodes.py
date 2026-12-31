"""What the scripts that rebuild parts of the games' shaders have in common, in Blender: groups that
Blender's own glTF exporter can pass, the look of the camera, and who reads a picture where."""
import bpy
import node_program
from blender_preview_utils import _anno_extra
from blender_wind import OF_ADDON, said_by_file

PLACES = "UV"
# Blender's glTF exporter reads a material with a group of such a name as it stands; of any other
# it makes one flat list first, with each turn of a loop written out.
AS_IT_STANDS = "glTF Material Output"


def told_by_file(glb, key):
    told = (((glb.doc or {}).get("asset") or {}).get("extras") or {}).get("annoRda") or {}
    return told.get(key)


def ways_of(meshes, glb, key, is_native):
    """What the file says under *key* of each material of *meshes*.

    *is_native*: the add-on made them from the .cfg; what they lack is taken from *glb*, which
    holds the same object."""
    if is_native:
        ways = said_by_file(meshes, glb, key)
    else:
        ways = [(material, _anno_extra(material, key))
                for own in meshes for material in own.data.materials if material is not None]
    return {material: way for material, way in ways if isinstance(way, dict)}


def passes(tree, ends):
    """A first output of *tree* that hands on what came in: *ends* are pairs of a socket and the
    name of the output.

    Blender's glTF exporter follows the first output of a group, Blender itself the active one.
    The exporter would take a picture of ours for that of the material, or walk each of the very
    many ways through the nodes one by one until the memory is full. The active one comes after."""
    end = tree.nodes.new("NodeGroupOutput")
    end.label = "for exporters"
    end.is_active_output = False
    end.location = (300.0, 400.0)
    for socket, name in ends:
        tree.links.new(socket, end.inputs[name])


def ends(tree, right):
    """The output of *tree* that Blender draws."""
    end = tree.nodes.new("NodeGroupOutput")
    end.is_active_output = True
    end.location = (right, 0.0)
    return end


def read_as_it_stands(tree):
    if any(own.type == "GROUP" and own.node_tree and own.node_tree.name.startswith(AS_IT_STANDS)
           for own in tree.nodes):
        return
    name = f"{AS_IT_STANDS} (Anno)"
    says = bpy.data.node_groups.get(name) or bpy.data.node_groups.new(name, "ShaderNodeTree")
    node = tree.nodes.new("ShaderNodeGroup")
    node.node_tree, node.label, node.hide = says, "for exporters", True
    node.location = (300.0, -300.0)


def addon_group(material):
    """The node of the add-on's own shader in *material*, or None."""
    return next((own for own in material.node_tree.nodes
                 if own.type == "GROUP" and OF_ADDON in own.inputs), None)


def give_places(material, moved, label):
    """All that reads a picture of *material* by its first places reads it where the group *moved*
    says."""
    trees = [material.node_tree]
    group = addon_group(material)
    if group and any(own.type in ("TEX_IMAGE", "TEX_COORD") for own in group.node_tree.nodes):
        if group.node_tree.users > 1:
            group.node_tree = group.node_tree.copy()
        trees.append(group.node_tree)
    for tree in trees:
        _give(tree, moved, label)


def _give(tree, moved, label):
    asks = []
    for node in tree.nodes:
        if node.type == "TEX_IMAGE" and not node.inputs["Vector"].links:
            asks.append(node.inputs["Vector"])
        elif node.type == "TEX_COORD" or node.type == "UVMAP" and node.uv_map in ("", "UVMap"):
            asks.extend(link.to_socket for link in node.outputs["UV"].links)
    if not asks:
        return
    group = tree.nodes.new("ShaderNodeGroup")
    group.node_tree, group.label = moved, label
    left = min(own.node.location.x for own in asks)
    group.location = (left - 300.0, 0.0)
    places = tree.nodes.new("ShaderNodeTexCoord")
    places.location = (left - 550.0, 0.0)
    for own in asks:
        tree.links.new(group.outputs[PLACES], own)
    tree.links.new(places.outputs["UV"], group.inputs[PLACES])


class Builder(node_program._Builder):
    """Steps of a game's shader as nodes of a material."""
    # True, or the names of the pictures of which it is so.
    ends_at_edge = False
    # By how many halvings the pictures of the file are smaller than those of the game.
    smaller_by = 0

    def turned(self, places):
        """The games count a picture's rows from the top, Blender from the bottom."""
        return self._node("ShaderNodeVectorMath", places, (1.0, -1.0, 0.0), (0.0, 1.0, 0.0),
                          operation="MULTIPLY_ADD").outputs[0]

    def looks(self, places):
        """Where on the picture a point lies, and where the camera stands."""
        self._places["TexCoord"] = self.turned(places)
        geometry = self._places["geometry"] = self._node("ShaderNodeNewGeometry")
        far = self._node("ShaderNodeCameraData").outputs["View Distance"]
        back = self._node("ShaderNodeVectorMath", geometry.outputs["Incoming"], None, None, far,
                          operation="SCALE").outputs[0]
        self._places["cCamPosition"] = self._to_game(self._node(
            "ShaderNodeVectorMath", geometry.outputs["Position"], back,
            operation="ADD").outputs[0])

    def _step(self, operation, values):
        if operation == "trunc":
            return self._node("ShaderNodeMath", values[0], operation="TRUNC").outputs[0],
        if operation == "texture_level":
            name, level, at = values
            values = [name, max(0, int(level) - self.smaller_by), at]
        return super()._step(operation, values)

    def _texture(self, image, at, label):
        found = super()._texture(image, at, label)
        ends = self.ends_at_edge
        if image is not None and (ends is True or ends and label in ends):
            found[0].node.extension = "EXTEND"
        return found
