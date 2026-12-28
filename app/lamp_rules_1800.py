"""How bright Anno 1800's lamps shine, and how their glow is drawn.

PROVEN (installed Anno1800.exe). The light config reader (0x141ca2c40)
multiplies Diffuse by its a and holds Falloff at a limit (0x141ca3030). A lamp
whose tinted colour adds up to a limit or less is left out (0x141ca251f). The
sorter (0x141d8d990) raises each channel to a power (0x141d8da0c) and gives the
surfaces that times one factor (0x141d8da65), the glow in the air that times
another (0x141d8da87). A lamp with <ClusteredShading>0 lights no surface.
"""
from __future__ import annotations

import functools
from typing import NamedTuple

import engine_runtime

GAME = "1800"
_POWER = (0x141D8DA0C, "f30f103d")
_SURFACE = (0x141D8DA65, "f30f100d")
_VOLUME = (0x141D8DA87, "f30f101d")
_DARKEST = (0x141CA251F, "0f2f05")
_FALLOFF = (0x141CA3030, "f30f5d05")


class LampRules(NamedTuple):
    power: float
    surface: float
    volume: float
    darkest: float          # r + g + b at or below this is no light
    falloff: float          # the largest Falloff

    def linear(self, color):
        """The lamp's *color* (tint and a included) in linear light."""
        if sum(color) <= self.darkest:
            return [0.0, 0.0, 0.0]
        return [abs(value) ** self.power for value in color]


def read():
    """The rules, or None (reported by engine_runtime) when one is NOT FOUND."""
    return _rules(engine_runtime.installed_root(GAME))


@functools.lru_cache(maxsize=None)
def _rules(root):
    reader = engine_runtime.open_reader(GAME, root)
    values = [reader.rip_float(*at, "Lamp" + name) for name, at in (
        ("Power", _POWER), ("SurfaceFactor", _SURFACE), ("VolumeFactor", _VOLUME),
        ("Darkest", _DARKEST), ("MaxFalloff", _FALLOFF))]
    return None if None in values else LampRules(*values)
