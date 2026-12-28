"""The landscape's stone, ice and snow on Anno 1800's rocks (prop_terrain.fx).

The app reads the game's shader and hands it over as node programs
(``app/terrain_stone_nodes.py``); this puts the right one between a rock's material
and its shader group. Without the app a rock keeps its own, mostly white, texture.
"""
import json
import logging
import os
from pathlib import Path

import bpy

from .. import node_program
from ..prefs import IO_AnnocfgPreferences
from .shader_components import AbstractLink, FlaglessTextureLink

ROCKS_ENV = "ANNO_RDA_ROCK_SHADERS"
STONE, COLOR, NORMAL, GLOSS = "Stone", "Stone Color", "Stone Normal", "Stone Gloss"
log = logging.getLogger("RockStone")


class StoneSocket(AbstractLink):
    """An input of the shader group that no field of the material stands for."""

    def __init__(self, link_key, socket_type, default_value=None):
        super().__init__(default_value, is_invalid=True)
        self.link_key, self.socket_type = link_key, socket_type


class StoneComponent:
    def __init__(self):
        self.links = [StoneSocket(STONE, "NodeSocketFloat", 0.0),
                      StoneSocket(COLOR, "NodeSocketColor"),
                      StoneSocket(NORMAL, "NodeSocketVector"),
                      StoneSocket(GLOSS, "NodeSocketFloat", 0.0)]


def lay_on(material, group, fields):
    """Puts the stone on *material*; *fields* finds a field's text by its tag."""
    loaded = set()
    try:
        programs = json.loads(os.environ.get(ROCKS_ENV) or "{}").get("programs") or []
        on = [name for program in programs for name in program["switches"]
              if (fields(name) or "").strip() == "1"]
        program = node_program.chosen(programs, on)
        if program is None:
            if not programs:
                log.warning("%s is not set: rock %s keeps its own texture", ROCKS_ENV,
                            material.name)
            return
        if group.inputs.get(STONE) is None:
            log.warning("An older rock shader is in this file: %s keeps its own texture",
                        material.name)
            return
        defaults = program["defaults"]
        settings = {name: float(fields(name) or defaults[name])
                    for name in program["settings"]}
        images = {name: _image(name, fields(name) or defaults.get(name), loaded)
                  for name in program["textures"]}
        tree = node_program.group(
            "Stone", program, settings, images,
            -1.0 if IO_AnnocfgPreferences.mirror_models() else 1.0)
    except (KeyError, LookupError, TypeError, ValueError, RuntimeError) as exc:
        log.warning("Rock %s keeps its own texture: %s: %s", material.name,
                    type(exc).__name__, exc)
        return
    stone = material.node_tree.nodes.new("ShaderNodeGroup")
    stone.name = stone.label = "Stone"
    stone.node_tree = tree
    stone.location = (group.location.x - 300.0, group.location.y - 400.0)
    for output, key in ((node_program.COLOR, COLOR), (node_program.NORMAL, NORMAL),
                        (node_program.GLOSS, GLOSS)):
        material.node_tree.links.new(stone.outputs[output], group.inputs[key])
    group.inputs[STONE].default_value = 1.0
    _drop_unused(loaded)


def _drop_unused(names):
    """The stone shows raw copies. Blender would drop an original nobody shows on save."""
    for name in names:
        image = bpy.data.images.get(name)
        if image is not None and image.users == 0:
            bpy.data.images.remove(image)


def _image(name, path, loaded):
    if not path:
        if name == "cPropNormalTex":
            return None                     # a rock without one is flat
        raise LookupError(f"no {name}")
    image = FlaglessTextureLink(name, name).get_texture(Path(path))
    if image is None:
        raise LookupError(f"{path} did not load")
    raw = node_program.raw_image(image)
    loaded.update((image.name, raw.name))
    return raw
