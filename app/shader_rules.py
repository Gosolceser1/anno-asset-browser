"""Numbers that stand in both games' shaders but are not the same.

Each is read from the open game's own shipped shader source; None: NOT FOUND
(reported by shader_sources).
"""
from __future__ import annotations

import shader_sources

_FUNCTIONS = "data/shaders/include/functions.fxh"
_WATER_117 = "data/shaders/include/functions_water.fxh"
_WATER_1800 = "data/shaders/fx/model_water.fx"


def gloss_exponent(game):
    """functions.fxh GetMaxGeometryGloss: how a bent surface limits gloss."""
    return game and shader_sources.source_number(
        game, _FUNCTIONS, r"dot\(normalWSdy, normalWSdy\)\)\),\s*([0-9.]+)\)",
        "curvature gloss exponent")


def wave_height(game):
    """The up part of a small water wave's normal, before it is normalised."""
    if game == "117":
        strength = shader_sources.source_number(
            game, _WATER_117, r"#define\s+MODEL_WATER_WAVE_NORMAL_STRENGTH\s+([0-9.]+)",
            "small wave strength")
        return 1.0 / strength if strength else None
    return game and shader_sources.source_number(
        game, _WATER_1800, r"float3\(gradientSmall\.x,\s*([0-9.]+),\s*gradientSmall\.y\)",
        "small wave strength")
