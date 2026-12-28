"""Shader rules of the installed game, handed to the Blender add-on.

* alpha cut: an effect that defines USE_ALPHA_REF drops every pixel whose
  diffuse alpha is below the game's limit (AlphaTest in model_common.fxh);
* colour gamma: the engine raises a material value of type "color" to this
  power before a shader gets it (value type 8: Anno 117 0x14238edb0,
  Anno 1800 0x141eca7e0), the exponent of GammaToLinear in functions.fxh;
* rocks of Anno 1800: the stone, ice and snow of prop_terrain.fx as node programs
  (terrain_stone_nodes).

Everything is read from the game. What cannot be read is left out, and the
add-on (``shaders/game_rules.py``) then shows the material without that rule.
"""
from __future__ import annotations

import json

import effect_lookup
import game_lighting
import shader_sources
import terrain_stone_1800
import terrain_stone_nodes

ALPHA_TEST_ENV = "ANNO_RDA_ALPHA_TEST"
COLOR_GAMMA_ENV = "ANNO_RDA_COLOR_GAMMA"
ROCKS_ENV = "ANNO_RDA_ROCK_SHADERS"


def alpha_limits(game):
    """``{ShaderID text: limit}`` of the game's model effects that cut."""
    lookup = effect_lookup.load_lookup(game)
    if lookup is None:
        return {}
    cutting = [shader_id for shader_id, effect in lookup.table("model").items()
               if shader_sources.effect_uses_alpha_ref(game, effect.path)]
    limit = shader_sources.alpha_ref_value(game) if cutting else None
    return {} if limit is None else {str(shader_id): limit for shader_id in cutting}


def environment(game):
    """The variables the add-on reads."""
    gamma = game_lighting.gamma_value(game)
    return {ALPHA_TEST_ENV: json.dumps(alpha_limits(game)),
            COLOR_GAMMA_ENV: "" if gamma is None else str(gamma),
            ROCKS_ENV: rock_shaders(game)}


def rock_shaders(game):
    """Anno 1800's rocks as node programs, and where a GLB keeps what they need."""
    programs = terrain_stone_nodes.programs() if str(game) == terrain_stone_1800.GAME else []
    return json.dumps({"programs": programs, **terrain_stone_nodes.extras_names()},
                      separators=(",", ":")) if programs else ""
