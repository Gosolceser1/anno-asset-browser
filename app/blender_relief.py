"""Depth by a map of heights (parallax mapping), in Blender.

The formula comes with the GLB: its ``extras.annoRda.relief`` holds the steps that the app took
from the shaders of the game (``rust/files/src/nodes/relief.rs``). They go along the look into the
surface until it is below a height of the map; all pictures of the material are read there. It
belongs to the camera, as in the games: what looks at the surface from elsewhere sees it so too.
"""
import math
import sys

import bpy
from blender_nodes import (PLACES, Builder, ends, give_places, passes, read_as_it_stands,
                           told_by_file, ways_of)
from blender_preview_utils import _glb_texture_image

RELIEF = "Anno relief"


def configure_anno_relief(meshes, glb, is_native=False):
    """Gives the materials of *meshes* their depth. How many have some.

    *is_native*: the add-on made them from the .cfg; what they lack is taken from *glb*, which
    holds the same object."""
    relief = told_by_file(glb, "relief")
    ways = ways_of(meshes, glb, "relief", is_native) if relief else {}
    images, made, deep = {}, {}, 0
    for material, way in ways.items():
        try:
            which = int(way["texture"]), way["numbers"]["cParallaxScale"]
            if which not in made:
                image = _glb_texture_image(glb, which[0], images, False)
                if image is None:
                    raise LookupError(f"picture {which[0]}")
                made[which] = _deep(relief, way["numbers"], image)
            give_places(material, made[which], RELIEF)
            read_as_it_stands(material.node_tree)
            deep += 1
        except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
            print(f"PREVIEW_RELIEF_WARNING: {material.name} stays flat: "
                  f"{type(exc).__name__}: {exc}", file=sys.stderr)
    return deep


def _deep(relief, numbers, image):
    """The node group that turns a place of the pictures into the one that is seen there."""
    tree = bpy.data.node_groups.new(RELIEF, "ShaderNodeTree")
    try:
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket(name=PLACES, in_out=way, socket_type="NodeSocketVector")
        before = Builder(tree, numbers, {"cHeightMap": image}, 1.0)
        places = tree.nodes.new("NodeGroupInput").outputs[PLACES]
        passes(tree, [(places, PLACES)])
        before.looks(places)
        starts = before.run(relief["before"])
        goes_in = tree.nodes.new("GeometryNodeRepeatInput")
        goes_out = tree.nodes.new("GeometryNodeRepeatOutput")
        goes_in.pair_with_output(goes_out)
        goes_out.repeat_items.clear()
        for name in relief["changes"]:
            goes_out.repeat_items.new("VECTOR" if name.endswith("Offset") else "FLOAT", name)
        # As often as the deepest look needs; the steps themselves say when they have ended.
        least, most = relief["samples"]
        goes_in.inputs["Iterations"].default_value = math.ceil(
            max(least, most, most * numbers["cParallaxScale"]))
        goes_in.location = (before.right + 250.0, 0.0)
        each = Builder(tree, numbers, {"cHeightMap": image}, 1.0)
        each.ends_at_edge = relief["endsAtEdge"]
        for name, value in starts.items():
            if name in relief["changes"]:
                before.put(value, goes_in.inputs[name])
                value = goes_in.outputs[name]
            each._places[name] = value
        for name, value in each.run(relief["each"]).items():
            each.put(value, goes_out.inputs[name])
        goes_out.location = (each.right + 250.0, 0.0)
        found, = each._step("vadd", [starts["texCoord"], goes_out.outputs["curOffset"]])
        tree.links.new(each.turned(found), ends(tree, each.right + 700.0).inputs[PLACES])
    except Exception:
        bpy.data.node_groups.remove(tree)
        raise
    return tree
