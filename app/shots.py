"""Shots that come in slow motion, leave rings in the air as in "The Matrix", and go into the
building: each one ends at the wall that it meets, and there it breaks first.

A look of the viewer, not something the games do. Lengths are shares of the model's size, times
are seconds of the effect, before it is slowed down.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import assembly_ways
import targets

COUNT = 8               # how many
FAST = 8.0              # a second
SPREADS = 0.05          # seconds between the first one and the last one
HIGH = 0.2              # of the building's height: none meets it lower than that
ACROSS = math.radians(68.0)     # from the way to the camera: nearly across the picture
FALLS = math.radians(15.0)      # so steeply they come when the game does not say it
SPRAYS = 0.05           # how much each one goes another way
THICK = 0.011           # half of how thick one is
FAR = 3.0               # how far off they start
HARD = 0.5              # how hard one hits


class Shot(NamedTuple):
    """Where its head is, its unit direction, how far it has flown, half its thickness."""
    place: tuple
    way: tuple
    flown: float
    thick: float


class Strike(NamedTuple):
    """What a shot does to a piece: *at* which second it goes, the unit *way* the shot came,
    how *hard* it hit, and the *place* if it is this piece that it has met, else None."""
    at: float
    way: tuple
    hard: float
    place: tuple | None


class Volley:
    """All shots at the building of the assembly_ways.Scene *scene*, of whose pieces those are the
    *points* (targets); the first one hits at the second *hits*. *strikes*: {piece: its Strike}."""

    def __init__(self, scene, points, hits, angle=None):
        chance = assembly_ways.chance
        self._scene, self._lanes, self.strikes = scene, [], {}
        turned = math.atan2(*scene.toward) - ACROSS
        way = targets.way_down((math.sin(turned), math.cos(turned)), angle or FALLS)
        sight = targets.seen_from(points, way, scene.size)
        high = scene.ground + HIGH * scene.height
        met = sight.spread(COUNT, high) or sight.spread(COUNT, -math.inf)
        lates = [SPREADS * chance(number, 5) for number in range(len(met))]
        for number, (piece, place) in enumerate(met):
            own = [a + SPRAYS * (chance(number, 1 + axis) - 0.5) for axis, a in enumerate(way)]
            long = math.hypot(*own)
            own = tuple(value / long for value in own)
            at = hits + lates[number] - min(lates)
            self._lanes.append((place, own, at))
            if piece not in self.strikes or at < self.strikes[piece].at:
                self.strikes[piece] = Strike(at, own, HARD, place)

    @property
    def last(self):
        """The second at which the last one hits."""
        return max((at for _place, _way, at in self._lanes), default=0.0)

    def at(self, seconds):
        """The Shots that are in the air then."""
        size, found = self._scene.size, []
        for place, way, hits in self._lanes:
            far = FAST * (seconds - hits)
            if -FAR < far < 0.0:
                found.append(Shot(
                    tuple(a + b * far * size for a, b in zip(place, way)), way,
                    (far + FAR) * size, THICK * size))
        return found
