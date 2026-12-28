"""A piece of the burst building that was clicked or pushed by hand.

A click takes it out of the others: it stops drifting, comes a little towards the one who
looks, stands upright and turns its broad side to them; let go, it floats back. A push
sends it on: it glides a while, the heavy ones less far, and stays there. All of it is the
viewer's own.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, replace

import tumbling

OUT = 0.50              # of the building's diagonal: how far it comes
SECONDS = 0.60          # until it is there, or back
THIN = 0.5              # of its longer side on the ground: less deep, and it has a front
GLIDES = 0.22, 0.5      # seconds until about a third of the push is left: heavy, light
FASTEST = 0.7           # of the building's diagonal a second
RESTS = 0.002           # the same: slower is still


@dataclass
class Lift:
    """What was clicked: its *numbers* (piece and small things), *toward* the camera then."""
    numbers: frozenset
    toward: tuple
    front: tuple            # the quaternion that turns its front there
    share: float = 0.0
    out: bool = True

    def step(self, seconds):
        """True while it moves."""
        goal = float(self.out)
        if self.share == goal:
            return False
        by = seconds / SECONDS
        self.share = min(1.0, self.share + by) if self.out else max(0.0, self.share - by)
        return True

    @property
    def eased(self):
        return self.share * self.share * (3.0 - 2.0 * self.share)

    def moved(self, spin, turn, way):
        """``(its Spin, its angle, its way)`` for the quaternion *turn* and the *way* off
        its place that it had while adrift."""
        share, back = self.eased, 1.0 - self.eased
        axis, angle = tumbling.axis_angle(_between(turn, self.front, share))
        far = OUT * spin.whole * share
        return (replace(spin, axis=axis), angle,
                tuple(a * back + b * far for a, b in zip(way, self.toward)))


def eye_of(projection, view):
    """Where the camera of these matrices (column by column) is, None without perspective."""
    if not projection[11]:
        return None
    return tuple(-sum(view[4 * axis + row] * view[12 + row] for row in range(3))
                 for axis in range(3))


def way_to(eye, point):
    """The unit way from *point* to the *eye*."""
    way = [a - b for a, b in zip(eye, point)]
    far = math.hypot(*way) or 1.0
    return tuple(value / far for value in way)


def front(box, middle, toward):
    """The quaternion that turns the broad outer side of what is in *box*, of a building
    around *middle*, *toward* the camera; what has none is only set upright."""
    sides = [box.high[axis] - box.low[axis] for axis in (0, 2)]
    if min(sides) > THIN * max(sides):
        return 0.0, 0.0, 0.0, 1.0
    thin = 0 if sides[0] < sides[1] else 2
    normal = [0.0, 0.0, 0.0]
    normal[thin] = 1.0 if box.middle[thin] >= middle[thin] else -1.0
    turn = math.atan2(toward[0], toward[2]) - math.atan2(normal[0], normal[2])
    turn = (turn + math.pi) % math.tau - math.pi
    return 0.0, math.sin(0.5 * turn), 0.0, math.cos(0.5 * turn)


def _between(old, new, share):
    """The turn a *share* of the shorter way from the quaternion *old* to *new*."""
    dot = sum(a * b for a, b in zip(old, new))
    if dot < 0.0:
        dot, new = -dot, tuple(-value for value in new)
    apart = math.acos(min(1.0, dot))
    if apart < 1.0e-4:
        return new
    first, second = math.sin((1.0 - share) * apart), math.sin(share * apart)
    return tuple((a * first + b * second) / math.sin(apart) for a, b in zip(old, new))


class Push:
    """*pieces* that a hand let go at *speed* (the world's units a second)."""

    def __init__(self, pieces, speed, light, whole):
        fast = math.hypot(*speed)
        most = FASTEST * whole
        self.pieces = pieces
        self._speed = [value * min(1.0, most / fast) if fast else 0.0 for value in speed]
        self._glides = GLIDES[0] + (GLIDES[1] - GLIDES[0]) * light
        self._least = RESTS * whole

    def step(self, seconds):
        """The way of this step, None once it rests."""
        if math.hypot(*self._speed) < self._least:
            return None
        left = math.exp(-seconds / self._glides)
        way = tuple(value * self._glides * (1.0 - left) for value in self._speed)
        self._speed = [value * left for value in self._speed]
        return way
