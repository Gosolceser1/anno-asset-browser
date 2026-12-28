"""Material colours as the shaders get them.

Both engines raise a material value declared as ``color`` to the gamma
exponent before a shader reads it (value type 8: Anno 117 0x14238edb0,
Anno 1800 0x141eca7e0; nothing is clamped there). Every effect of both games
declares cDiffuseColor and cEmissiveColor that way (117 ``.fxm``, 1800 ``.fx``
and model_materials.fxh). The exponent is read from the shown game's
functions.fxh; when it cannot be read, the reader logs it and the colour
stays as the file says.
"""
from __future__ import annotations

import game_lighting


def _raised(channels, exponent):
    return tuple(max(0.0, float(value)) ** exponent for value in channels)


def linear(game, channels):
    """The shader's value of a colour written in a CFG or PRP."""
    gamma = game_lighting.gamma_value(game)
    return tuple(channels) if gamma is None else _raised(channels, gamma)


def as_written(game, channels):
    """The file's value of a shader colour; also its brightness on screen."""
    gamma = game_lighting.gamma_value(game)
    return tuple(channels) if gamma is None else _raised(channels, 1.0 / gamma)
