"""Anno 117's sun, moon and day/night values at a time of day.

PROVEN in Anno117.exe (analysed copy; installed addresses below):
the values 0x142474630, the sun's and the moon's way 0x142473c90 with
0x142474340, the light's own direction 0x142474470 / 0x142474550.
"""
from __future__ import annotations

import math
from types import SimpleNamespace

import daytime
import engine_runtime

GAME = "117"
# Installed exe: (instruction, its bytes before the operand).
_FLOATS = {"edge": (0x14247593E, "c5c25825"),        # half a dawn, part of a day
           "moon_low": (0x142475014, "c5fa1005"),    # sines of the moon's height
           "moon_high": (0x142475047, "c5fa1005")}
_LOWEST_LIGHT = (0x14AEF80B2, "c787e43f0000")        # radians; the setting's start value
_CACHE = {}


def constants(install_root=None):
    """The exe's numbers as attributes, or None when one is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        reader = engine_runtime.open_reader(GAME, root)
        values = {name: reader.rip_float(at, form, "Daytime " + name)
                  for name, (at, form) in _FLOATS.items()}
        values["lowest_light"] = reader.immediate_float(*_LOWEST_LIGHT, "Daytime lowest light")
        _CACHE[root] = None if None in values.values() else SimpleNamespace(**values)
    return _CACHE[root]


def _height(low, high, share):
    """Between two heights given as sines; the angles are blended."""
    low, high = (math.asin(max(-1.0, min(1.0, sine))) for sine in (low, high))
    return low + (high - low) * share


def _lift(fraction):
    return 0.5 - 0.5 * math.cos(math.tau * fraction)


def moment(name, fraction, low, high, edge):
    """The Moment at *fraction* of a day whose sun stands between the sines
    *low* (MinSunElevation) and *high* (MaxSunElevation); from *edge* before
    to *edge* after the sun crosses the horizon it is neither day nor night."""
    if low > 0.0 or high < 0.0:             # the sun never sets, or never rises
        day = 1.0 if low > 0.0 else 0.0
        return daytime.Moment(name, fraction, day > 0.0, day, day, 1.0 - day)
    crossing = -math.asin(low) / (math.asin(high) - math.asin(low))
    sunrise = math.asin(2.0 * crossing - 1.0) / math.tau + 0.25
    into_day = min(fraction - sunrise, 1.0 - sunrise - fraction) / edge
    clamp = lambda value: max(0.0, min(1.0, value))
    return daytime.Moment(name, fraction, into_day >= 0.0, clamp(0.5 + into_day / 2.0),
                          clamp(into_day), clamp(-into_day))


def _toward(height, azimuth, turn):
    azimuth += turn + 3.0 * math.pi / 4.0
    return (math.cos(height) * math.cos(azimuth), math.sin(height),
            math.cos(height) * math.sin(azimuth))


def sun(fraction, low, high, turn, lowest=-math.inf):
    """Toward the sun; *turn* is CamYRotOffset2, *lowest* the height the
    light never goes below."""
    return _toward(max(_height(low, high, _lift(fraction)), lowest),
                   math.tau * fraction, turn)


def moon(fraction, numbers, turn, lowest=-math.inf):
    """Toward the moon, highest at midnight."""
    return _toward(max(_height(numbers.moon_low, numbers.moon_high, 1.0 - _lift(fraction)),
                       lowest),
                   math.pi - math.tau * fraction, turn)
