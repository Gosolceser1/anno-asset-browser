"""The people on the ground while a building is taken apart: thrown over by the blast, swept
away by the storm, stumbling in the earthquake.

What is done to somebody at a place says the flight (swept_away); here it is asked for all who
stand on its ground: the few of a small building are pieces of their own, those of a crowd are
small things (model_parts.Split). Who stands on a floor flies with that.
"""
from __future__ import annotations

import math

from exploded_layout import box_around

HEAVY = 0.6             # a crate goes so much less far than somebody
EDGE = 0.13             # of its width: so far within the building's ground people come to lie;
# towards the edge many a ground (theatre_01 of 117) fades away until nothing is seen of it


def held(feet, way, ground):
    """The share of the *way* over the ground after which somebody from *feet* is still on it, a
    Box: beyond its edge there is nothing, and he would lie in the air. Who stands outside
    already goes no further."""
    share = 1.0
    for axis in (0, 2):
        low, high = ground.low[axis], ground.high[axis]
        inside = EDGE * (high - low)
        end = feet[axis] + way[axis]
        if way[axis] < 0.0 and end < low + inside:
            share = min(share, max(0.0, feet[axis] - low - inside) / -way[axis])
        elif way[axis] > 0.0 and end > high - inside:
            share = min(share, max(0.0, high - inside - feet[axis]) / way[axis])
    return share


class PushedPeople:
    """Those of one *split* whom the *flight* (disassembly.Disassembly) can push, and what stands
    there as loosely: *standing*, {thing: the piece it is on} (loose_things.find)."""

    def __init__(self, split, flight, standing=()):
        self._flight = flight
        self._feet = {}             # number of a piece or small thing -> the point at its feet
        self.host = {}              # the same -> the piece of the ground it stands on, or None
        self._shares = {}           # the same -> held, of whom goes less far
        ground = getattr(flight, "uncut", ())
        if not hasattr(flight, "pushes"):       # an assembly pushes nobody
            return
        for person, host in flight.on_the_ground().items():
            self._stands(person, split.boxes[person], host)
        for thing in split.crowd:
            host = split.piece_with(thing)
            if host in ground:
                self._stands(thing, split.things.box_of(thing), host)
        self._solid = {}            # number of a crate -> its width, height and depth
        for thing in standing:
            if standing[thing] in ground:
                box = split.things.box_of(thing)
                self._solid[thing] = [top - low for low, top in zip(box.low, box.high)]
                self._stands(thing, split.things.box_of(thing), standing[thing])
        self._shares = self._held(split, ground) if self._feet and ground else {}

    def _held(self, split, ground):
        """{number: held} of those who are still there at the end, and would lie outside."""
        push = self._flight.pushes(self._flight.calm)
        if push is None:
            return {}
        whole, found = box_around(split.boxes[piece] for piece in ground), {}
        for number, feet in self._feet.items():
            way, _spin, _angle, gone = push(feet) or ((0.0,) * 3, None, 0.0, 1.0)
            share = held(feet, way, whole) if gone < 1.0 else 1.0
            if share < 1.0:
                found[number] = share
        return found

    def _stands(self, number, box, host):
        x, _y, z = box.middle
        self._feet[number], self.host[number] = (x, box.low[1], z), host

    def at(self, seconds):
        """``{number: (its way, tumbling.Spin, angle, the share that is not drawn)}`` of
        those who are moved at this second of the flight, beside what their ground does."""
        push = self._flight.pushes(seconds) if self._feet else None
        if push is None:
            return {}
        found = {number: pushed for number, feet in self._feet.items()
                 if (pushed := push(feet)) is not None}
        for number, share in self._shares.items():
            if number in found:
                (x, y, z), *rest = found[number]
                found[number] = ((x * share, y, z * share), *rest)
        for number in self._solid.keys() & found.keys():
            found[number] = _on_its_side(self._solid[number], *found[number])
        return found


def _on_its_side(sides, way, spin, angle, gone):
    """The same for a crate: over on its side it lies on the ground, not half in it."""
    (wide, high, deep), (x, _up, z) = sides, spin.axis
    level = math.hypot(x, z)
    out = 0.5 * (wide * abs(z) + deep * abs(x))
    up = level * out * abs(math.sin(angle)) + level * high * max(0.0, -math.cos(angle))
    x, y, z = (value * HEAVY for value in way)
    return (x, y + up, z), spin, angle, gone
