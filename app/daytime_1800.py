"""Anno 1800's day/night values at a time of day.

PROVEN in Anno1800.exe: 0x14f9a79e0 makes them from the times of day that
0x141e77c20 sets. Unlike 117's they do not depend on the sun's height.
"""
from __future__ import annotations

from types import SimpleNamespace

import daytime
import engine_runtime

GAME = "1800"
# (instruction, its bytes before the number), all parts of a day.
_FLOATS = {"twilight": (0x141E77D71, "c78760010000"),   # from full night to full day
           "sunrise": (0x141E77D85, "c78764010000"),
           "half": (0x141E77D8F, "c78768010000"),       # night to sunrise, sunrise to day
           "day": (0x141E77D99, "c7876c010000"),        # full day from here
           "night": (0x141E77DA3, "c78770010000")}      # full night until here
_CACHE = {}


def constants(install_root=None):
    """The exe's numbers as attributes, or None when one is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        reader = engine_runtime.open_reader(GAME, root)
        values = {name: reader.immediate_float(at, form, "Daytime " + name)
                  for name, (at, form) in _FLOATS.items()}
        _CACHE[root] = None if None in values.values() else SimpleNamespace(**values)
    return _CACHE[root]


def moment(name, fraction, numbers):
    """The Moment at *fraction* of the day."""
    near = min(fraction, 1.0 - fraction)        # evening runs as morning, backwards
    is_day = near >= numbers.sunrise
    if near >= numbers.day:
        return daytime.Moment(name, fraction, is_day, 1.0, 1.0, 0.0)
    if near <= numbers.night:
        return daytime.Moment(name, fraction, is_day, 0.0, 0.0, 1.0)
    return daytime.Moment(name, fraction, is_day,
                          (near - numbers.night) / numbers.twilight,
                          max((near - numbers.sunrise) / numbers.half, 0.0),
                          1.0 - min((near - numbers.night) / numbers.half, 1.0))
