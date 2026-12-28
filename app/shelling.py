"""Shells from guns far away, one after the other: each one ends at the wall that it breaks, and
the last and largest one brings down what is left. As in "The Guns of Navarone" and "Pearl
Harbor"; the camera starts at the first gun and flies behind its shell (shell_ride).

That they shoot at this building is a look of the viewer, not something the games do; the guns
are theirs (artillery). Lengths are shares of the model's diagonal, times are seconds of the
effect, before it is slowed down.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import piece_weights
import targets
from shots import Shot, Strike

FAR = 12.0              # how far away the guns are
ANGLE = math.radians(27.5)      # at which they shoot when the game does not say it
MUZZLE = 0.2            # of the building's height: from so high then
RAISES = 2.6            # seconds until the first shot: the gun gets ready
FLIES = 4.0             # a shell needs from there to the building
FIRST, APART, LAST = 3.8, 1.2, 1.8      # after the first shot, until the camera is back from it,
                        # between two, and before the last one
SMALL = 4               # so many before the last one, at the most
TAKES = 0.22            # of all the weight: no small one knocks off more than that
THICK, LARGER = 0.015, 1.7      # half of how thick a shell is, and the last one beside it
HARD = 0.35, 1.0        # how hard a small one hits, and the last one
SPREADS = 0.05          # seconds between two pieces that one shell takes with it
ROW = 1.5               # sizes of a gun from one to the next: they stand side by side


class Gun(NamedTuple):
    """The guns, one for each shot. *places*: where each stands; *toward*: the level unit way
    (x, z) from there to the building; *fires*: the second of each shot, the last one the
    largest; *muzzles*: where the shells leave them, and the unit *ways* out of the barrels;
    *size*: of one gun."""
    places: tuple
    toward: tuple
    fires: tuple
    muzzles: tuple = ()
    ways: tuple = ()
    size: float = 0.0


def level(whole, ground):
    """How high the ground is on which the guns stand and the model in the box *whole* is looked
    at: what reaches under the height 0, the ground of the games, stands in that."""
    return 0.0 if ground < 0.0 < whole.high[1] else ground


def gun_place(whole, ground, toward, number=0, size=0.0):
    """Where the gun of that *number*, so large, stands: from the model in the box *whole* in the
    direction *toward* (x, z). The first is in the middle of the row."""
    x, _y, z = whole.middle
    far = FAR * whole.diagonal
    aside = ROW * size * ((number + 1) // 2) * (-1.0 if number % 2 else 1.0)
    return (x + toward[0] * far + toward[1] * aside, ground,
            z + toward[1] * far - toward[0] * aside)


class Barrage:
    """The shells at the building of the assembly_ways.Scene *scene* with the pieces in *boxes*,
    each of that weight, and *held* by those (piece_weights.carriers); *points*: of those pieces
    (targets); *gun*: the artillery.Artillery of the game, None without."""

    def __init__(self, boxes, weights, held, scene, points, gun=None):
        self._scene, whole, ground = scene, scene.whole, level(scene.whole, scene.ground)
        self._size, self._angle = whole.diagonal, gun.angle if gun else ANGLE
        chosen = _targets(boxes, weights, held, scene)
        everything = {number for _target, own in chosen for number in own}
        rest = [number for number in range(len(boxes)) if number not in everything]
        if rest:
            # The heaviest one low down: with that all comes down.
            chosen.append((max(rest, key=lambda number: weights[number]), rest))
        fires, at, last = [], RAISES, len(chosen) - 1
        for number in range(len(chosen)):
            if number:
                at += max(FIRST * (number == 1), LAST if number == last else APART)
            fires.append(at)
        self.fires = tuple(fires)
        self.hits = tuple(at + FLIES for at in fires)
        away = tuple(-value for value in scene.toward)
        places = [gun_place(whole, ground, scene.toward, number, gun.size if gun else 0.0)
                  for number in range(len(chosen))]
        if gun is None:
            muzzles = [(x, ground + MUZZLE * scene.height, z) for x, _y, z in places]
        else:
            muzzles = [gun.muzzle_at(place, away) for place in places]
        self.gun = Gun(tuple(places), away, self.fires, tuple(muzzles),
                       ((gun.way_at(away) if gun else targets.way_down(
                           scene.toward, -self._angle)),) * len(places),
                       gun.size if gun else 0.0)
        sight = targets.seen_from(points, targets.way_down(scene.toward, self._angle), scene.size)
        self._ends, self.strikes = [], {}
        for number, (target, own) in enumerate(chosen):
            end = (sight.middle_of(target, scene.ground) or self._meets(boxes[target]))
            self._ends.append(end)
            way = _unit([b - a for a, b in zip(self.along(number, 0.98), end)])
            own = sorted(own, key=lambda other: math.dist(boxes[other].middle, end))
            for turn, other in enumerate(own):
                self.strikes[other] = Strike(
                    self.hits[number] + SPREADS * min(turn, 6) * (other != target), way,
                    HARD[number == last], end if other == target else None)

    def _meets(self, box):
        """The point of *box* that a shell gets to first, when others are in the way of it all."""
        middle, (x, z) = box.middle, self._scene.toward
        reach = min(0.5 * (box.high[axis] - box.low[axis]) / max(abs(way), 1e-6)
                    for axis, way in ((0, x), (2, z)))
        return middle[0] + x * reach, max(middle[1], self._scene.ground), middle[2] + z * reach

    def along(self, number, share):
        """Where the shell of that *number* is after that *share* of its flight."""
        first, end = self.gun.muzzles[number], self._ends[number]
        x, y, z = (a + (b - a) * share for a, b in zip(first, end))
        flat = math.hypot(end[0] - first[0], end[2] - first[2])
        return x, y + math.tan(self._angle) * flat * share * (1.0 - share), z

    def path(self, number):
        """Where that shell comes from, where it goes, and the slope that ``along`` adds."""
        return *self.gun.muzzles[number], *self._ends[number], math.tan(self._angle)

    def thick(self, number):
        """Half of how thick the shell of that *number* is."""
        return THICK * self._size * (LARGER if number == len(self.fires) - 1 else 1.0)

    def at(self, seconds):
        """The shots.Shots that are in the air then."""
        found, far = [], FAR * self._size
        for number, fires in enumerate(self.fires):
            share = (seconds - fires) / FLIES
            if 0.0 < share < 1.0:
                here, on = self.along(number, share), self.along(number, share + 1e-3)
                found.append(Shot(here, _unit([b - a for a, b in zip(here, on)]), far * share,
                                  self.thick(number)))
        return found


def _unit(way):
    long = math.sqrt(sum(value * value for value in way)) or 1.0
    return tuple(value / long for value in way)


def _targets(boxes, weights, held, scene):
    """``[(a piece, all that comes down with it)]`` for the small shells: what one of them can knock
    off, from the top down, one time more to the left, one time more to the right."""
    above, whole = [set() for _box in boxes], sum(weights) or 1.0
    for number, under in enumerate(piece_weights.all_under(held)):
        for other in under:
            above[other].add(number)
    x, z = scene.toward

    def aside(number):
        middle = boxes[number].middle
        return ((middle[0] - scene.whole.middle[0]) * z - (middle[2] - scene.whole.middle[2]) * x)
    free = [number for number in range(len(boxes))
            if boxes[number].middle[1] > scene.ground + 0.15 * scene.height
            and weights[number] + sum(weights[other] for other in above[number]) <= TAKES * whole]
    free.sort(key=lambda number: -weights[number])
    found, taken = [], set()
    for number in free:
        own = {number, *above[number]}
        near = any((aside(number) > 0.0) == (aside(other) > 0.0)
                   and abs(boxes[number].middle[1] - boxes[other].middle[1]) < 0.25 * scene.height
                   for other, _own in found)
        if len(found) < SMALL and not near and not own & taken:
            found.append((number, own))
            taken |= own
    found.sort(key=lambda each: -boxes[each[0]].middle[1])
    return found
