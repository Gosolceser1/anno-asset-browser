"""cGlowBrightness and cNightGlowBrightness as the shaders get them.

An ambient document writes GlowBrightness and NightGlowBrightness; neither
engine hands them on as written.

PROVEN, Anno 1800 (LightSingleton_UpdateFrame 0x141e79570): both are raised to
the power the function loads at 0x141e796d5.
PROVEN, Anno 117 (0x142583480 analysed, 0x14258467d installed): both are raised
to the power loaded at 0x142584685, then multiplied by GlowFactor and
NightGlowFactor of globals.xml (light manager +0x138 and +0x13c).
"""
from __future__ import annotations

import re

import debug_tools
import engine_runtime

GLOBALS_117 = "data/base/config/engine/globals.xml"
# Installed exe: (instruction, its bytes before the number).
_POWER = {"117": (0x142584685, "c5fa100d"),
          "1800": (0x141E796D5, "f3440f1005")}
_FACTORS_117 = ("GlowFactor", "NightGlowFactor")


def power(game):
    """The exponent *game*'s exe raises both values to, or None (reported)."""
    reader = engine_runtime.open_reader(game, engine_runtime.installed_root(game))
    return reader.rip_float(*_POWER[game], "GlowPower")


def factors(game, read_text):
    """What each raised value is multiplied by: 117's globals, nothing in 1800."""
    if game != "117":
        return 1.0, 1.0
    text = read_text(GLOBALS_117) or ""
    found = [re.search(rf"<{tag}>\s*([0-9.eE+-]+)\s*<", text) for tag in _FACTORS_117]
    return tuple(float(match.group(1)) if match else None for match in found)


def for_shader(game, glow, night_glow, read_text):
    """``(cGlowBrightness, cNightGlowBrightness)`` of the document's two values;
    a part whose number is NOT FOUND is reported and does not glow (0)."""
    raised_to = power(game)
    result = []
    for name, value, factor in zip(("GlowBrightness", "NightGlowBrightness"),
                                   (glow, night_glow), factors(game, read_text)):
        if None in (raised_to, value, factor):
            debug_tools.log("lighting", f"{name} or its rule NOT FOUND; this glow is not drawn",
                            level="WARN", code="NF-LIGHTING", name=name, game=game)
            result.append(0.0)
        else:
            result.append(max(value, 0.0) ** raised_to * factor)
    return tuple(result)
