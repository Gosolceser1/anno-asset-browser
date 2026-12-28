"""The landscape's stone, ice and snow on Anno 1800's rocks in a GLB opened in Blender.

The add-on does the same for a CFG it imports itself (``shaders/rock_stone.py``).
"""
import json
import os
import sys

import node_program
from blender_preview_utils import _anno_extra, _glb_texture_image

ROCKS_ENV = "ANNO_RDA_ROCK_SHADERS"


def configure_anno_rock(material, glb, image_cache):
    """Lays the stone on *material* when it is such a rock. True when it did."""
    stone = _anno_extra(material, "terrainStone")
    tree = getattr(material, "node_tree", None)
    if tree is None or not isinstance(stone, dict):
        return False
    try:
        rules = json.loads(os.environ.get(ROCKS_ENV) or "{}")
        program = node_program.chosen(rules["programs"], rules["variants"][str(stone["variant"])])
        principled = next(node for node in tree.nodes if node.type == "BSDF_PRINCIPLED")
        images = {name: _image(name, principled, stone, rules["textures"], glb, image_cache)
                  for name in program["textures"]}
        mirrored = any((node.get("extras") or {}).get("annoRdaMirrorX")
                       for node in (glb.doc or {}).get("nodes") or ())
        group = tree.nodes.new("ShaderNodeGroup")
        group.node_tree = node_program.group(
            "Stone", program, dict(zip(rules["numbers"], stone["numbers"])),
            images, -1.0 if mirrored else 1.0)
    except (KeyError, LookupError, StopIteration, TypeError, ValueError, RuntimeError) as exc:
        print(f"PREVIEW_ROCK_WARNING: {material.name} keeps its own texture: "
              f"{type(exc).__name__}: {exc}", file=sys.stderr)
        return False
    group.name = group.label = "Stone"
    rough = tree.nodes.new("ShaderNodeMath")
    rough.operation = "SUBTRACT"
    rough.inputs[0].default_value = 1.0
    for output, target in ((group.outputs[node_program.COLOR], principled.inputs["Base Color"]),
                           (group.outputs[node_program.NORMAL], principled.inputs["Normal"]),
                           (group.outputs[node_program.GLOSS], rough.inputs[1]),
                           (rough.outputs[0], principled.inputs["Roughness"])):
        tree.links.new(output, target)
    return True


def _image(name, principled, stone, slots, glb, image_cache):
    if name in slots:
        image = _glb_texture_image(glb, int(stone[slots[name]]), image_cache)
    else:
        own = {"cPropDiffuseTex": "Base Color", "cPropNormalTex": "Normal"}[name]
        image = _behind(principled.inputs[own])
        if image is None and own == "Normal":
            return None                     # a rock without one is flat
    if image is None:
        raise LookupError(f"no {name}")
    return node_program.raw_image(image)


def _behind(socket):
    """The picture that feeds *socket*, through any nodes between."""
    waiting = [link.from_node for link in socket.links]
    while waiting:
        node = waiting.pop()
        if node.type == "TEX_IMAGE":
            return node.image
        waiting += [link.from_node for part in node.inputs for link in part.links]
    return None
