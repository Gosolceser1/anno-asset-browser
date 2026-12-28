"""Where the slicing plane lies: a flat cut through what is shown.

A tool of the viewer, not something the games do. Everything on one side of the
plane is left out, so one can look into a building; nothing is made up for the cut
itself: the games' walls are thin shells, and that is what it shows.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, replace
from itertools import product
from typing import NamedTuple

ABOVE, SIDE, FRONT, FACING = "From above", "Side to side", "Front to back", "Facing you"
DIRECTIONS = (ABOVE, SIDE, FRONT, FACING)
_AXES = {ABOVE: (0.0, 1.0, 0.0), SIDE: (1.0, 0.0, 0.0), FRONT: (0.0, 0.0, 1.0)}


class Plane(NamedTuple):
    """A point stays when its place times (x, y, z) plus w is not below 0."""
    x: float
    y: float
    z: float
    w: float

    def left(self, point):
        """How far *point* is inside what stays; below 0: it is cut off."""
        return _dot(self, point) + self.w

    def crossings(self, a, b):
        """The shares of the way from *a* to *b* at which the plane is."""
        here, there = self.left(a), self.left(b)
        return [here / (here - there)] if (here < 0.0) != (there < 0.0) else []

    def box_left(self, low, high):
        """``(low, high)`` around what is left of a box, None when it is all gone."""
        points = [corner for corner in product(*zip(low, high)) if self.left(corner) >= 0.0]
        if not points:
            return None
        points += [point for line in self.outline(low, high) for point in line]
        return tuple(map(min, zip(*points))), tuple(map(max, zip(*points)))

    def outline(self, low, high):
        """The ``(from, to)`` lines around the plane where it goes through the box."""
        corners = list(product(*zip(low, high)))
        points = [_between(a, b, share)
                  for number, a in enumerate(corners) for b in corners[number + 1:]
                  if sum(x != y for x, y in zip(a, b)) == 1 for share in self.crossings(a, b)]
        if len(points) < 3:
            return []
        middle = [sum(values) / len(points) for values in zip(*points)]
        first = _unit([a - b for a, b in zip(points[0], middle)])
        second = _cross(self, first)

        def turn(point):
            way = [a - b for a, b in zip(point, middle)]
            return math.atan2(_dot(second, way), _dot(first, way))

        points.sort(key=turn)
        return list(zip(points, points[1:] + points[:1]))


@dataclass(frozen=True)
class Cut:
    """*away*: the unit direction in which the left out side lies; *amount*: how
    much of the way through is left out, 0 (nothing) to 1 (all)."""
    away: tuple = _AXES[ABOVE]
    amount: float = 0.0

    def turned(self, direction, to_eye):
        """The same amount in one of DIRECTIONS; *to_eye*: from the model to the
        camera, unit length. A standing cut opens the side that faces it."""
        away = _AXES.get(direction) or tuple(to_eye)
        if direction != ABOVE and _dot(away, to_eye) < 0.0:
            away = tuple(-value for value in away)
        return replace(self, away=away)

    def resized(self, amount):
        return replace(self, amount=amount)

    def flipped(self):
        """The plane stays, the other side is left out."""
        return Cut(tuple(-value for value in self.away), 1.0 - self.amount)

    def shape(self, low, high):
        """The Plane through a model in the box *low* to *high*, None when
        nothing is left out."""
        if self.amount <= 0.0:
            return None
        far = [_dot(self.away, corner) for corner in product(*zip(low, high))]
        limit = max(far) - self.amount * (max(far) - min(far))
        return Plane(*(-value for value in self.away), limit)


def rest_of(shape, lines):
    """What a Plane or a slice_hole.Hole leaves of the ``(from, to)`` *lines*."""
    found = []
    for a, b in lines:
        shares = [0.0, *sorted(t for t in shape.crossings(a, b) if 0.0 < t < 1.0), 1.0]
        points = [a, *(_between(a, b, share) for share in shares[1:-1]), b]
        found += [(start, end) for start, end in zip(points, points[1:])
                  if shape.left(_between(start, end, 0.5)) >= 0.0]
    return found


def without_cut(shape, records):
    """*records* (lamps) with those on the cut off side switched off."""
    return [{**record, "off": True} if shape.left(record["pos"]) < 0.0 else record
            for record in records]


def carrying(shape, carry):
    """How far an effect at a point goes along with its piece (*carry*, None:
    nowhere), or None when that place is cut off or *carry* gives None."""
    def moved(record, point):
        way = carry(record, point) if carry is not None else (0.0, 0.0, 0.0)
        if way is None or shape.left([a + b for a, b in zip(point, way)]) < 0.0:
            return None
        return way
    return moved


def _between(a, b, share):
    return tuple(x + (y - x) * share for x, y in zip(a, b))


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _unit(way):
    length = math.sqrt(_dot(way, way)) or 1.0
    return tuple(value / length for value in way)
