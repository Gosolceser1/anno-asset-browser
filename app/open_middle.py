"""Whether a building is open in the middle, as an arena or a courtyard is, and the room in there:
for a camera that flies in over the rim.

Found from the shape alone, for both games: the model seen from above is a map of heights, and
water poured on it stays where walls stand all around. Where it would stand deep over much of the
building there is a room inside. How deep and how much is the viewer's choice.
"""
from __future__ import annotations

import ctypes
import heapq
import math
import time
from array import array
from typing import NamedTuple

import figure_steps
import passing_triangles
import rust_library

CELLS = 56              # of the map along the longer side
LOOKS = 60000           # triangles that are looked at, besides all large ones
DEEP = 0.25             # of the building's height the water has to stand
WIDE = 0.06             # of the building's ground it has to cover
FLAT = 0.12             # of the height: so far above the lowest it is still the floor
LOWEST = 0.2            # the share of the room that is lower than what counts as its lowest
EDGE = 0.05             # the share of the floor at each end that does not count for its length
CALM, RESTS = 1000, 0.001  # after so many triangles so many seconds for the drawing beside it
SIDES = 9               # ways beside each other through the room that are tried


class Room(NamedTuple):
    """The room inside: the *middle* of its floor, x and z; its *axis*, the way it is long, x and z
    of length 1; half of the length and width of the free floor, *floor_long*, *floor_wide*, and
    of all that is open up at the rim, *rim_long*, *rim_wide*; the heights of its *floor* and of
    the lowest place of its *rim*; the *lane*: so far beside the middle, the way (-z, x) of the
    axis, one goes through with the least in the way; and the *map* that all this was found in."""
    middle: tuple
    axis: tuple
    floor_long: float
    floor_wide: float
    rim_long: float
    rim_wide: float
    floor: float
    rim: float
    lane: float
    map: object

    def top(self, x, z):
        """How high the highest thing at that place is, minus infinity beside the model."""
        found = self.map.heights[self.map.at(x, z)]
        return -math.inf if found is None else found


class _Map:
    """The highest point of the model over each square of the ground, None where there is none."""

    def __init__(self, triangles, box):
        self.low, self.high = box.low, box.high
        self.size = max(self.high[0] - self.low[0], self.high[2] - self.low[2], 1e-6) / CELLS
        self.wide, self.deep = (int((self.high[axis] - self.low[axis]) / self.size) + 3
                                for axis in (0, 2))         # one empty square around it all
        self._highest = array("d", [-math.inf]) * (self.wide * self.deep)
        step = max(1, len(triangles) // LOOKS)
        for first, mesh, own in passing_triangles.pieces(triangles):
            if mesh is None or not self._compiled(mesh, first, step):
                self._look_at(own, first, step)
        self.heights = [None if high == -math.inf else high for high in self._highest]

    def _compiled(self, mesh, first, step):
        """``_look_at`` by the compiled library (rust/picture from_above.rs)."""
        numbers = array("Q", (self.wide, self.deep, first, step))
        ground = array("d", (self.low[0], self.low[2], self.size))
        return figure_steps.library_calls()["from_above"](ctypes.byref(mesh), *map(
            figure_steps.address, (numbers, ground, self._highest))) == rust_library.DONE

    def _look_at(self, triangles, first, step):
        """Raise the map to those of *triangles*, the first of them number *first* of all, that
        are larger than a square, and to every *step*th of the others."""
        for number, triangle in enumerate(triangles, first):
            if number % CALM == 0:
                time.sleep(RESTS)
            corners = triangle[0]
            if len(corners) != 3:
                continue
            reach = max(max(corner[axis] for corner in corners)
                        - min(corner[axis] for corner in corners) for axis in (0, 2))
            if reach > self.size or number % step == 0:
                self._cover(corners, reach)

    def _cover(self, corners, reach):
        many = int(2.0 * reach / self.size) + 1
        a, b, c = corners
        for i in range(many + 1):
            for j in range(many + 1 - i):
                u, v = i / many, j / many
                w = 1.0 - u - v
                x, y, z = (a[axis] * w + b[axis] * u + c[axis] * v for axis in range(3))
                at = self.at(x, z)
                self._highest[at] = max(self._highest[at], y)

    def at(self, x, z):
        column = 1 + int((x - self.low[0]) / self.size)
        row = 1 + int((z - self.low[2]) / self.size)
        return (min(self.deep - 1, max(0, row)) * self.wide
                + min(self.wide - 1, max(0, column)))

    def place(self, at):
        return (self.low[0] + (at % self.wide - 0.5) * self.size,
                self.low[2] + (at // self.wide - 0.5) * self.size)

    def beside(self, at):
        column, row = at % self.wide, at // self.wide
        if column:
            yield at - 1
        if column < self.wide - 1:
            yield at + 1
        if row:
            yield at - self.wide
        if row < self.deep - 1:
            yield at + self.wide

    def levels(self):
        """How high water would stand on each square: up to the lowest way out of there."""
        found = [None] * len(self.heights)
        rim = [(-math.inf, at) for at in range(len(found))
               if at % self.wide in (0, self.wide - 1) or at // self.wide in (0, self.deep - 1)]
        for level, at in rim:
            found[at] = level
        heapq.heapify(rim)
        while rim:
            level, at = heapq.heappop(rim)
            for other in self.beside(at):
                if found[other] is None:
                    own = self.heights[other]
                    found[other] = max(level, -math.inf if own is None else own)
                    heapq.heappush(rim, (found[other], other))
        return found


def find(triangles, box, ground):
    """The Room inside what these *triangles* show, ``((corners, ...), ...)``, with that *box*
    around it, on the *ground* at that height; None without one. Needs no viewer."""
    tall = box.high[1] - ground
    if not triangles or tall <= 0.0:
        return None
    seen = _Map(triangles, box)
    levels = seen.levels()
    built = sum(own is not None for own in seen.heights)
    room = _largest(seen, {at for at, own in enumerate(seen.heights)
                           if own is not None and levels[at] - own >= DEEP * tall})
    if not room or len(room) < WIDE * built:
        return None
    heights = sorted(seen.heights[at] for at in room)
    floor = heights[int(LOWEST * len(heights))]
    flat = [at for at in room if seen.heights[at] <= floor + FLAT * tall]
    x, z, axis = _turned([seen.place(at) for at in flat])
    a, b, floor_long, floor_wide = _reach(seen, flat, x, z, axis)
    _a, _b, rim_long, rim_wide = _reach(seen, room, x, z, axis)
    middle = x + a * axis[0] - b * axis[1], z + a * axis[1] + b * axis[0]
    return Room(middle, axis, floor_long, floor_wide, rim_long, rim_wide, floor,
                min(levels[at] for at in room),
                _lane(seen, middle, axis, floor_long, floor_wide, floor), seen)


def _largest(seen, squares):
    best = []
    while squares:
        own, new = [], [squares.pop()]
        while new:
            at = new.pop()
            own.append(at)
            for other in seen.beside(at):
                if other in squares:
                    squares.remove(other)
                    new.append(other)
        best = max(best, own, key=len)
    return best


def _turned(places):
    """``(x, z, (x, z))``: the middle of the *places*, and the way they reach furthest."""
    x, z = (sum(place[axis] for place in places) / len(places) for axis in (0, 1))
    xx = sum((a - x) ** 2 for a, _b in places)
    zz = sum((b - z) ** 2 for _a, b in places)
    xz = sum((a - x) * (b - z) for a, b in places)
    turn = 0.5 * math.atan2(2.0 * xz, xx - zz)
    return x, z, (math.cos(turn), math.sin(turn))


def _reach(seen, squares, x, z, axis):
    """``(middle along, middle across, half length, half width)`` of the *squares* from x, z."""
    places = [seen.place(at) for at in squares]
    cut = int(EDGE * len(places))
    found = []
    for a, b in (axis, (-axis[1], axis[0])):
        own = sorted((place[0] - x) * a + (place[1] - z) * b for place in places)
        found.append((0.5 * (own[cut] + own[-1 - cut]), 0.5 * (own[-1 - cut] - own[cut])))
    (along, length), (across, width) = found
    return along, across, length, width


def _lane(seen, middle, axis, length, width, floor):
    """So far beside the middle is the way through with the least on it, of equal ones that
    nearest to the middle."""
    found = []
    for number in range(SIDES):
        beside = 0.8 * width * (2.0 * number / (SIDES - 1) - 1.0)
        most = floor
        for step in range(2 * CELLS + 1):
            far = 0.8 * length * (step / CELLS - 1.0)
            own = seen.heights[seen.at(middle[0] + far * axis[0] - beside * axis[1],
                                       middle[1] + far * axis[1] + beside * axis[0])]
            most = max(most, floor if own is None else own)
        found.append((round((most - floor) / seen.size), abs(beside), beside))
    return min(found)[2]
