"""The building as a machine: ways for assembly_ways.Way in which it is folded up like a card
or turned up out of the ground like a screw. Nothing bends, all of it stops hard.

After films, with times and sizes made up here: the streets that fold up on hinges in
"Inception", the towns of wheels in the titles of "Game of Thrones".
"""
from __future__ import annotations

import math

import falling
import tumbling
from assembly_ways import (AXES, BEHIND, DEEP, JERKED, UPRIGHT, Pose, Way, by_weight, hinge,
                           jerk_ends, jerks)

FOLDS = 2.1, 1.3        # the power of the time by which it is folded, more for what is heavy
FLAPS = 0.1             # radians the lightest piece springs back when it is shut
NOTCHES = 9             # so many for the highest building
NOTCHED = math.radians(30.0)    # it turns by that much with each,
MOST = 0.5 * math.pi            # and each storey by no more than this
SCREWED = 0.5           # how little dust that raises


class Fold(Way):
    """It hangs on a hinge at the outer edge of its foot and is folded up, slowly first: what
    is high lies out there before, what is flat stands there and falls shut like a lid."""
    chunks = False

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        to = self._outside()
        self._hinge = hinge(self.box, self.box.low[1], to)
        self.spin = tumbling.Spin(self._hinge.axis, self.box.middle, 1.0)
        self._power = FOLDS[0] + FOLDS[1] * self.weight
        # Where its middle goes as it shuts.
        arm = [a - b for a, b in zip(self.box.middle, self._hinge.pivot)]
        inwards, down = arm[1], abs(arm[0] * to[0] + arm[2] * to[1])
        long = math.hypot(inwards, down) or 1.0
        self.along = -to[0] * inwards / long, -down / long, -to[1] * inwards / long

    @classmethod
    def takes(cls, seconds, weight):
        return by_weight(seconds, weight)

    def _outside(self):
        """The one of AXES to its side of the model, rather across a wall than along it. What
        is large lies away from the camera, or it would hide all the others."""
        box, scene = self.box, self.scene
        (x, z), toward = scene.out(box, self.number), scene.toward
        if self.weight > BEHIND and x * toward[0] + z * toward[1] > 0.0:
            x, z = -toward[0], -toward[1]
        wide = [max(box.high[axis] - box.low[axis], 1e-6) for axis in (0, 2)]
        return max(AXES, key=lambda way: way[0] * x / wide[0] + way[1] * z / wide[1])

    def _folded(self, angle, faded=0.0):
        return Pose(tumbling.shift(self._hinge, angle, self.box.middle), angle, faded)

    def comes(self, seconds):
        return self._folded(0.5 * math.pi * (1.0 - self.share(seconds) ** self._power),
                            self.faded(seconds))

    def hops(self, share):
        return self._folded(FLAPS * share)


class Clockwork(Way):
    """A screw turns the building up out of the ground, notch by notch, its highest storey
    first. The next one comes up under it, turns the other way and lifts all that is there.
    What is still under the ground is not drawn (Style.cut)."""
    chunks = False
    axis = UPRIGHT

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self._hops, self.ends = 0.0, self.hits
        storeys = scene.storeys
        own = [storey.mover for storey in storeys].index(mover)
        top = max(storey.mover.reach.high[1] for storey in storeys)
        # How far off its place all of it is, and how far this storey is turned, at each stop.
        self._ways, self._turns = [scene.ground - top - DEEP * scene.size], []
        stops, sign = [], 1.0 if own % 2 else -1.0
        for number in reversed(range(len(storeys))):
            # The foot of the lowest one may be over the ground or in it.
            first, last = self._ways[-1], scene.ground - storeys[number].foot if number else 0.0
            count = max(1, round(NOTCHES * (last - first) / scene.height))
            self._ways += [first + (last - first) * (notch + 1) / count for notch in range(count)]
            turned = min(MOST, NOTCHED * count) * sign
            if number == own:
                stops = [len(self._turns) + notch for notch in range(count)]
            self._turns += [turned * (1.0 - notch / count) if number == own
                            else turned * (number > own) for notch in range(count)]
        self._turns.append(0.0)
        self._count, ends = len(self._ways) - 1, jerk_ends(len(self._ways) - 1)
        lifted = min(1.0, math.hypot(*(storey.mover.weight for storey in storeys[own:])))
        x, _y, z = self.box.middle
        wide, _high, deep = falling.halves(self.box, falling.UNTURNED)
        self.strikes = tuple(
            falling.Landing(starts + lasts * ends[stop],
                            lifted * (1.0 if stop == self._count - 1 else JERKED),
                            (x, scene.ground, z), (wide, deep), SCREWED) for stop in stops)

    def comes(self, seconds):
        at = jerks(self.share(seconds), self._count) * self._count
        done = min(int(at), self._count - 1)
        way, angle = (own[done] + (own[done + 1] - own[done]) * (at - done)
                      for own in (self._ways, self._turns))
        return Pose((0.0, way, 0.0), angle, float(seconds <= self.starts))
