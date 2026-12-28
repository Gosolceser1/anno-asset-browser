"""Wwise parameter curves: what a game value (RTPC) does to a sound.

A bank node lists curves of a game parameter: at this value, add this much
volume, pitch or repeat time. The lookup is ``CAkConversionTable`` in
Anno1800.exe, 0x1449c5540 (PROVEN): the last point at or below the value
starts the segment, the point's own shape number bends it, a value outside
the curve takes the end point, and a curve of scaling 2 holds its volumes as
linear gains that are turned into decibels after the lookup. The shapes are
the jump tables at 0x1449c5540 and 0x144a04ac0 (the same numbers; the engine
writes the sines as polynomials that differ from them by under 0.001).
"""
from __future__ import annotations

import math
from dataclasses import dataclass

# Property a curve drives (bank version 0x87), the ones followed here.
VOLUME = 0
PITCH = 2
# Trigger rate of a random/sequence container, in seconds. INFERRED from the
# data: the curves run 10 .. 4 on containers whose own rate is 3000-10000 ms.
TRANSITION = 15

NOT_FOLLOWED = -2         # any other property (filters, sends): not played here

SCALING_DB = 2
SILENT_DB = -4096.0       # 0xc5800000, returned at 0x1449c5540 for gain -1

_SHAPES = {
    0: lambda t: 1.0 - (1.0 - t) ** 3,
    1: lambda t: math.sin(t * math.pi / 2.0),
    2: lambda t: t * (3.0 - t) / 2.0,
    3: lambda t: (math.sin(math.pi * t) / 2.0 if t <= 0.5
                  else 1.0 - math.sin(math.pi * t) / 2.0),
    4: lambda t: t,
    5: lambda t: (1.0 - math.cos(math.pi * t)) / 2.0,
    6: lambda t: t * (t + 1.0) / 2.0,
    7: lambda t: 1.0 - math.cos(t * math.pi / 2.0),
    8: lambda t: t ** 3,
    9: lambda _t: 0.0,
}


@dataclass(frozen=True)
class Curve:
    """One curve: *parameter* (RTPC id) drives *prop*, *points* are
    ``(value, result, shape of the segment that starts here)``."""
    parameter: int
    prop: int
    scaling: int
    points: tuple

    def at(self, value):
        """What the curve adds at *value*: dB, cents or seconds."""
        result = interpolate(self.points, value)
        return gain_db(result) if self.scaling == SCALING_DB else result


def interpolate(points, value):
    """The curve's own number at *value*, before any scaling."""
    if not points:
        return 0.0
    if value <= points[0][0]:
        return points[0][1]
    for (x0, y0, shape), (x1, y1, _next) in zip(points, points[1:]):
        if x0 <= value < x1:
            return y0 + (y1 - y0) * _SHAPES[shape]((value - x0) / (x1 - x0))
    return points[-1][1]


def gain_db(gain):
    """Decibels of a stored gain: -1 is silence, 0 leaves the sound alone."""
    if gain <= -1.0:
        return SILENT_DB
    if gain < 0.0:
        return 20.0 * math.log10(1.0 + gain)
    return -20.0 * math.log10(1.0 - gain) if gain < 1.0 else -SILENT_DB


def offset(curves, prop, values):
    """Sum of what *curves* add to *prop* under the game *values*
    ({parameter id: value}); parameters the caller does not know add nothing."""
    return sum(curve.at(values[curve.parameter]) for curve in curves
               if curve.prop == prop and curve.parameter in values)
