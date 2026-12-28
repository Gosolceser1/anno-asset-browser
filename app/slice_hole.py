"""The round hole of the slicing tool: a ball out of what is shown.

A tool of the viewer, not something the games do. The hole lies where the user
clicked and leaves the rest of the building whole.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, replace
from typing import NamedTuple

import burn_edge
from burn_edge import Burn


class Hole(NamedTuple):
    """The ball around *centre*; *only*: it alone is shown; *burn*: its edge burns.
    What is asked here about points leaves out how ragged that makes it."""
    centre: tuple
    radius: float
    only: bool = False
    burn: Burn | None = None
    loose: tuple = ()       # burn_loose.Loose: what burns away with it

    def left(self, point):
        """How far *point* is inside what stays; below 0: it is cut off."""
        away = math.dist(point, self.centre) - self.radius
        return -away if self.only else away

    def burnt_away(self, point):
        """How far *point* is outside the ragged edge of a burning hole."""
        away = math.dist(point, self.centre) - self.radius
        if self.burn.ragged > 0.0 and abs(away) < self.burn.ragged + self.burn.charred:
            away += burn_edge.ragged(point, self.burn.cell) * self.burn.ragged
        return away

    def is_gone(self, point):
        """Whether *point* burns away; quicker than burnt_away, which most need not ask."""
        away = math.dist(point, self.centre) - self.radius
        if abs(away) >= self.burn.ragged:
            return away <= 0.0
        return away + burn_edge.ragged(point, self.burn.cell) * self.burn.ragged <= 0.0

    def crossings(self, a, b):
        """The shares of the way from *a* to *b* at which the ball's skin is."""
        way = [y - x for x, y in zip(a, b)]
        start = [x - c for x, c in zip(a, self.centre)]
        square = sum(x * x for x in way)
        half = sum(x * y for x, y in zip(way, start))
        under = half * half - square * (sum(x * x for x in start) - self.radius ** 2)
        if square == 0.0 or under <= 0.0:
            return []
        root = math.sqrt(under)
        return [(-half - root) / square, (-half + root) / square]

    def box_left(self, low, high):
        """``(low, high)`` around what is left of a box, None when it is all gone."""
        if not self.only:
            farthest = tuple(a if c - a > b - c else b
                             for a, b, c in zip(low, high, self.centre))
            return (low, high) if self.left(farthest) >= 0.0 else None
        nearest = tuple(min(max(c, a), b) for a, b, c in zip(low, high, self.centre))
        if self.left(nearest) < 0.0:
            return None
        return (tuple(max(a, c - self.radius) for a, c in zip(low, self.centre)),
                tuple(min(b, c + self.radius) for b, c in zip(high, self.centre)))

    def outline(self, _low, _high):
        """No lines: the hole's edge on the walls shows where it is."""
        return []


@dataclass(frozen=True)
class HoleCut:
    """What the user chose: *centre*, and *amount*, 0 (no hole) to 1 (as large as
    the model). Small holes take more of the slider's way than large ones."""
    centre: tuple
    amount: float
    only: bool = False
    burns: bool = False

    def resized(self, amount):
        return replace(self, amount=amount)

    def flipped(self):
        """Show what is in the ball alone, or the rest again."""
        return replace(self, only=not self.only)

    def shape(self, low, high, opened=1.0):
        """The Hole in a model in the box *low* to *high*, None without one.
        *opened*: the share of its size that it has now."""
        if self.amount <= 0.0:
            return None
        diagonal = math.dist(low, high)
        radius = self.amount ** 2 * diagonal * opened
        return Hole(self.centre, radius, self.only,
                    Burn.of(diagonal, self.amount ** 2 * diagonal, opened) if self.burns else None)
