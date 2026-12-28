"""How the pieces that burst off a floor turn while they fly: tipped over by the bang, the
small ones further than the heavy ones, and nearly upright again where they end.

Without it they slide out like drawers. What moves them after that is adrift. All sizes
are the viewer's.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, replace

MOST = 1.15             # radians the smallest turn,
HEAVY = 7.0             # and how much less the larger ones do: per diagonal of the building
UNEVEN = 0.5            # by how much of that they differ
ASKEW = 0.6             # how far the line they turn about is off the level across their way
ENDS = 0.3              # of its lean is left at the end of its way
LATE = 3.0              # the power of the way by which they tip: furthest at LATE / (LATE + 1)
GOLDEN = 0.618034       # spreads the numbers evenly
STILL = (0.0, 0.0, 0.0)


@dataclass(frozen=True)
class Spin:
    """What turns about the line *axis* through *pivot*, by *most* radians at the most.
    *light*: 0 to 1, how light it is; *whole*: the building's diagonal."""
    axis: tuple
    pivot: tuple
    most: float
    light: float = 1.0
    whole: float = 1.0


def of(split, fronts):
    """The piece or small thing -> its Spin, of all that has a way in *fronts*
    (floor_fronts.Fronts). What is tiny turns with what it is on."""
    whole = max(1e-6, math.dist(*(tuple(pick(getattr(box, end)[axis] for box in split.boxes)
                                        for axis in range(3))
                                  for pick, end in ((min, "low"), (max, "high")))))
    found = {}
    for piece, way in fronts.ways.items():
        if piece not in fronts.rides:
            found[piece] = _spin(split.boxes[piece], way, piece, whole)
    for piece, beside in fronts.rides.items():
        found[piece] = found[beside]
    for thing, (_piece, way) in fronts.things.items():
        found[thing] = _spin(split.things.box_of(thing), way, thing, whole)
    return found


def _spin(box, way, number, whole):
    chance = number * GOLDEN % 1.0
    across = math.hypot(way[0], way[2])
    if across:      # its top goes first, as if it was hit from inside
        axis = way[2] / across, ASKEW * (2.0 * chance - 1.0), -way[0] / across
    else:
        axis = math.cos(math.tau * chance), 0.0, math.sin(math.tau * chance)
    long = math.hypot(*axis)
    light = 1.0 / (1.0 + HEAVY * box.diagonal / whole)
    return Spin(tuple(value / long for value in axis), box.middle,
                MOST * light * (1.0 + UNEVEN * (2.0 * (number * GOLDEN * GOLDEN % 1.0) - 1.0)),
                light, whole)


def lean(share):
    """How far it is tipped over, 0 to 1, after a *share* of its way."""
    share = min(1.0, max(0.0, share))
    top = LATE / (LATE + 1.0)
    most = (share / top) ** LATE * (1.0 - share) / (1.0 - top)
    return max(most, ENDS * share ** LATE)


def quaternion(spin, angle):
    """The turn by *angle* as the shader has it: x, y, z, w."""
    return about(spin.axis, angle)


def about(axis, angle):
    """The quaternion of a turn by *angle* about the unit way *axis*."""
    half, (x, y, z) = math.sin(0.5 * angle), axis
    return half * x, half * y, half * z, math.cos(0.5 * angle)


def then(first, second):
    """The quaternion of the turn *first* and after it *second*."""
    (a, b, c, d), (x, y, z, w) = first, second
    return (w * a + x * d + y * c - z * b, w * b - x * c + y * d + z * a,
            w * c + x * b - y * a + z * d, w * d - x * a - y * b - z * c)


def axis_angle(turn):
    """The unit way and the angle of the quaternion *turn*."""
    *axis, w = turn
    long = math.hypot(*axis)
    if long < 1.0e-9:
        return (0.0, 1.0, 0.0), 0.0
    return tuple(value / long for value in axis), 2.0 * math.atan2(long, w)


def turned(way, turn):
    """*way* after the quaternion *turn*."""
    x, y, z, w = turn
    a, b, c = way
    p, q, r = 2.0 * (y * c - z * b), 2.0 * (z * a - x * c), 2.0 * (x * b - y * a)
    return (a + w * p + y * r - z * q, b + w * q + z * p - x * r, c + w * r + x * q - y * p)


def both(first, second):
    """The one ``(Spin, angle)`` about the pivot of *second* that turns like *first* and then
    like that, each such a pair."""
    axis, angle = axis_angle(then(quaternion(*first), quaternion(*second)))
    return replace(second[0], axis=axis), angle


def shift(spin, angle, point):
    """How far *point*, where it is at home, goes when *spin* has turned by *angle*."""
    arm = [a - b for a, b in zip(point, spin.pivot)]
    x, y, z = spin.axis
    along = (1.0 - math.cos(angle)) * sum(a * b for a, b in zip(spin.axis, arm))
    cross = y * arm[2] - z * arm[1], z * arm[0] - x * arm[2], x * arm[1] - y * arm[0]
    return tuple((math.cos(angle) - 1.0) * a + math.sin(angle) * c + along * b
                 for a, c, b in zip(arm, cross, spin.axis))
