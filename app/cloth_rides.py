"""What cloth, flags and ropes feel while their pieces move in the exploded view: they trail behind
a wall that flies, swing on when it hits the ground, hang down when it lies on its side, and the
waves of the blasts (moved_air) throw them up.

The simulation (cloth) moves them at their place in the closed model, and the graphics card
carries them along with the piece. So here they get what somebody who sits on the piece feels.
"""
from __future__ import annotations

import math

import tumbling

SMOOTH = 0.06           # seconds: pictures do not come evenly, so the speed is a mean
MOST = 18.0             # metres a second: what is thrown faster trails no further
STILL = (0.0, 0.0, 0.0)
DOWN = (0.0, -1.0, 0.0)


class Rides:
    """For the *runs* of a viewer_cloth.ClothPlayer, whose places are those of the *model*."""

    def __init__(self, runs, model):
        self._runs = [run for run in runs if run.steps]
        self._homes = [_middle(run, model) for run in self._runs]
        self._split, self._pieces = None, []
        self._was, self._speeds = [], []

    def feel(self, explosion, air, seconds):
        """Tell each cloth what it feels *seconds* after the last time; None for *explosion*:
        nothing is taken apart."""
        if explosion is None or explosion.split is not self._split:
            self._forget(explosion)
        if explosion is None or seconds <= 0.0:
            return
        share = 1.0 - math.exp(-seconds / SMOOTH)
        for number, (run, home, (own, piece)) in enumerate(
                zip(self._runs, self._homes, self._pieces)):
            away = [a + b for a, b in zip(explosion.offset_of(own),
                                          explosion.turned(own, home, piece))]
            speed = [(a - b) / seconds for a, b in zip(away, self._was[number])]
            fast = math.hypot(*speed)
            if fast > MOST:
                speed = [value * MOST / fast for value in speed]
            speed = tuple(old + (new - old) * share
                          for old, new in zip(self._speeds[number], speed))
            self._was[number], self._speeds[number] = away, speed
            x, z = air.push(home[0] + away[0], home[2] + away[2])
            turn = explosion.turns.get(own) or explosion.turns.get(piece)
            if turn is None and not (x or z) and max(map(abs, speed)) < 1e-3:
                run.feels = None
            else:
                back = _back(turn)
                run.feels = tuple(tumbling.turned(way, back) if back else way
                                  for way in ((x, 0.0, z), speed, DOWN))

    def _forget(self, explosion):
        split = self._split = explosion.split if explosion is not None else None
        self._was = [STILL] * len(self._runs)
        self._speeds = [STILL] * len(self._runs)
        self._pieces = []
        for run in self._runs:
            run.feels = None
            if split is not None:
                first = run.slots[0]
                own = split.things.numbers[first] if split.things else split.piece_of[first]
                self._pieces.append((own, split.piece_of[first]))


def _back(turn):
    """The quaternion that undoes *turn*, (a tumbling.Spin, its angle) or None."""
    if turn is None:
        return None
    x, y, z, w = tumbling.quaternion(*turn)
    return -x, -y, -z, w


def _middle(run, model):
    corners = [corner for triangle in (run.slots[0], run.slots[-1])
               for corner in model.triangles[triangle][0]]
    return tuple(sum(axis) / len(corners) for axis in zip(*corners))
