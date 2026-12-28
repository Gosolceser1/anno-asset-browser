"""The ways that a direction of the exploded view gives by itself, before anything
is in the way: around an axis, away from a point, or up a spiral.

``exploded_layout.spread`` sends each box further along its way until it is clear of
the others. The sizes are the viewer's own, not game rules.
"""
from __future__ import annotations

import math

GROWS = 0.6             # of its distance from the middle: how much further out a box goes
TURN = math.pi / 4.0    # from one step of the spiral to the next: eight make a round
WIDE = 0.75             # of the whole's width: how far from its axis the spiral is
_NEAR = 1e-6
_UP = (0.0, 1.0, 0.0)


def outward(box, middle, level):
    """``(way, length)`` for *box* straight away from *middle*, or, *level*, from the
    upright axis through it. What is right there goes up."""
    away = [at - centre for at, centre in zip(box.middle, middle)]
    if level:
        away[1] = 0.0
    distance = math.hypot(*away)
    if distance <= 0.01 * box.diagonal + _NEAR:
        return _UP, 0.0
    return tuple(value / distance for value in away), GROWS * distance


def up_the_spiral(box, whole, step, steps):
    """``(way, length)`` that take *box* to the *step* of *steps* on a spiral around the
    box *whole*, which is once more as high as that; the first stays."""
    if not step:
        return _UP, 0.0
    wide = max(whole.high[axis] - whole.low[axis] for axis in (0, 2))
    x, _y, z = whole.middle
    rise = (whole.high[1] - whole.low[1]) * step / max(1, steps - 1)
    there = (x + WIDE * wide * math.cos(step * TURN), box.middle[1] + rise,
             z + WIDE * wide * math.sin(step * TURN))
    way = [to - at for to, at in zip(there, box.middle)]
    length = math.hypot(*way)
    return (tuple(value / length for value in way), length) if length > _NEAR else (_UP, 0.0)
