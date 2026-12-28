"""The way of a camera through a building that hangs in the air in pieces: in on one side, between
the pieces and close by its middle, and out on the other.

The space is cut into cells. Those with something of a piece in them are closed, and the way is
the shortest one that keeps away from them (Dijkstra). A look of the viewer, not something the
games do.
"""
from __future__ import annotations

import heapq
import math
from collections import deque
from itertools import product

import rust_through
import tumbling

CELLS = 24              # so many in the longest direction,
MOST = 12000            # and so many triangles are looked at, at the most
NARROW = 6.0            # how much longer a way seems that touches something
WIDE = 4                # cells: from so far away nothing is near
FEW = 0.02              # of the corners are thrown farther than the way has to care for
SMOOTHED, POINTS = 60, 120      # times each point goes to between its two, of so many
SLOW = 1.6              # so many times longer it needs for a way in there than outside
STEPS = [step for step in product((-1, 0, 1), repeat=3) if 0 < sum(map(abs, step)) < 3]


def moved(triangles, piece_of, flight, seconds, holds=None):
    """The triangles (three points each) of at most MOST of the model's *triangles* where the
    *flight* has their pieces at that second; *piece_of*: the piece of each, or a small thing,
    whose piece *holds* tells. What is not drawn then is left out."""
    offsets, faded, turns = flight.at(seconds)
    found = []
    for number in range(0, len(triangles), max(1, len(triangles) // MOST)):
        piece = piece_of[number]
        if holds is not None:
            piece = holds(piece)
        if piece < len(offsets) and faded[piece] < 1.0:
            corners, way = triangles[number][0], offsets[piece]
            if piece in turns:
                spin, angle = turns[piece]
                corners = [tuple(a + b for a, b in zip(
                    corner, tumbling.shift(spin, angle, corner))) for corner in corners]
            found.append([tuple(a + b for a, b in zip(corner, way)) for corner in corners])
    return found


class Space:
    """The cells between *low* and *high*, those closed in which a piece is, or that are under
    *ground*."""

    def __init__(self, triangles, low, high, ground):
        self.cell = max(b - a for a, b in zip(low, high)) / CELLS
        self.low = [value - 2.0 * self.cell for value in low]
        self.counts = [int((b - a) / self.cell) + 5 for a, b in zip(low, high)]
        closed = {self.of(point) for corners in triangles for point in self._over(corners)}
        self._lowest = int((ground - self.low[1]) / self.cell) + 1      # no cell under that
        self.far = self._how_far(closed)
        self._tops = {}         # how high something is over each place of the ground
        for x, y, z in closed:
            self._tops[x, z] = max(y, self._tops.get((x, z), 0))

    def of(self, point):
        """The cell that *point* is in, or the nearest one."""
        return tuple(min(count - 1, max(0, int((value - low) / self.cell)))
                     for value, low, count in zip(point, self.low, self.counts))

    def middle(self, cell):
        return tuple(low + (number + 0.5) * self.cell for low, number in zip(self.low, cell))

    def _over(self, corners):
        """Points on a triangle, no further apart than a cell."""
        a, b, c = corners
        parts = min(2 * CELLS, 1 + int(max(math.dist(a, b), math.dist(b, c), math.dist(c, a))
                                   / (0.5 * self.cell)))
        for one in range(parts + 1):
            for two in range(parts + 1 - one):
                u, v = one / parts, two / parts
                yield tuple(p + (q - p) * u + (r - p) * v for p, q, r in zip(a, b, c))

    def _inside(self, cell):
        return (all(0 <= number < count for number, count in zip(cell, self.counts))
                and cell[1] >= self._lowest)

    def _around(self, cell, steps=STEPS):
        for step in steps:
            other = cell[0] + step[0], cell[1] + step[1], cell[2] + step[2]
            if self._inside(other):
                yield other, step

    def _how_far(self, closed):
        """How many cells it is from each open one to the nearest closed one, up to WIDE."""
        found, waits = dict.fromkeys(closed, 0), deque(closed)
        while waits:
            cell = waits.popleft()
            if found[cell] < WIDE:
                for other, _step in self._around(cell):
                    if other not in found:
                        found[other] = found[cell] + 1
                        waits.append(other)
        return found

    def room(self, cell):
        """0 where something is, up to WIDE far away from all."""
        return self.far.get(cell, WIDE) if self._inside(cell) else 0

    def way(self, first, last):
        """The cells from one to the other, None without a way."""
        came, best, waits = {first: None}, {first: 0.0}, [(0.0, first)]
        while waits:
            cost, cell = heapq.heappop(waits)
            if cell == last:
                found = []
                while cell is not None:
                    found.append(cell)
                    cell = came[cell]
                return found[::-1]
            if cost > best[cell]:
                continue
            for other, step in self._around(cell):
                room = self.room(other)
                if room and self._passes(cell, step):
                    seems = cost + math.sqrt(sum(map(abs, step))) * (1.0 + NARROW * (
                        1.0 / room - 1.0 / WIDE))
                    if seems < best.get(other, math.inf):
                        best[other], came[other] = seems, cell
                        heapq.heappush(waits, (seems, other))
        return None

    def _passes(self, cell, step):
        """Whether there is room on both sides of a step across: it does not cut a corner."""
        sides = [axis for axis in range(3) if step[axis]]
        return len(sides) == 1 or all(self.room(tuple(
            number + step[axis] * (axis == side) for axis, number in enumerate(cell)))
            for side in sides)

    def widest(self, middle, within):
        """The open cell with the most room around it that is no further from *middle*, None
        without any. If there is room under something it is there: over all of it is only air."""
        cells = [cell for cell in product(*map(range, self.counts))
                 if self.room(cell) and math.dist(self.middle(cell), middle) < within]
        under = [cell for cell in cells
                 if self.room(cell) > 1 and cell[1] < self._tops.get((cell[0], cell[2]), 0)]
        return max(under or cells, default=None, key=lambda cell: (
            self.room(cell), -math.dist(self.middle(cell), middle)))


def _spread(points, count):
    """So many points on the line through *points*, all as far apart."""
    ways = [0.0]
    for one, two in zip(points, points[1:]):
        ways.append(ways[-1] + math.dist(one, two))
    found, at = [], 0
    for number in range(count):
        way = ways[-1] * number / (count - 1)
        while at < len(points) - 2 and ways[at + 1] < way:
            at += 1
        share = (way - ways[at]) / max(1e-9, ways[at + 1] - ways[at])
        found.append(tuple(a + (b - a) * min(1.0, share)
                           for a, b in zip(points[at], points[at + 1])))
    return found


class Way:
    """The way of the eye through *points*, slower where it is no further than *near* from
    *middle*."""

    def __init__(self, points, middle, near, heart):
        self.points, self._times = points, [0.0]
        self.near, self.heart = near, heart         # where most of the pieces are
        for one, two in zip(points, points[1:]):
            slow = SLOW if math.dist(one, middle) < near else 1.0
            self._times.append(self._times[-1] + slow * math.dist(one, two))
        self.inside = self.share_at(min(range(len(points)),
                                        key=lambda at: math.dist(points[at], middle)))

    def share_at(self, number):
        """The share of the time after which it is at that one of the points."""
        return self._times[number] / self._times[-1]

    def at(self, share):
        """Where it is after that *share* of the time, 0 to 1."""
        time, low, high = share * self._times[-1], 0, len(self._times) - 1
        while high - low > 1:
            half = (low + high) // 2
            low, high = (half, high) if self._times[half] <= time else (low, half)
        part = (time - self._times[low]) / max(1e-9, self._times[high] - self._times[low])
        return tuple(a + (b - a) * min(1.0, max(0.0, part))
                     for a, b in zip(self.points[low], self.points[high]))


def find(triangles, ground, first, last):
    """The Way from the point *first* to *last* through what hangs there, None without any.
    *triangles*: three points each; nothing goes under *ground*."""
    found = rust_through.find(triangles, ground, first, last)
    if found is rust_through.NO_LIBRARY:
        return _searched(triangles, ground, first, last)
    return found and Way(*found)


def _searched(triangles, ground, first, last):
    """``find`` without the library."""
    points = [point for corners in triangles for point in corners if point[1] > ground]
    if not points:
        return None
    middle, reach, low, high = _most(points)
    low[1] = min(ground, low[1])
    # Where most of it is: the few that are thrown the highest do not count.
    space = Space(triangles, low, high, ground)
    through = space.widest(middle, max(reach, 2.0 * space.cell))
    if through is None:
        return None
    ways = [space.way(_entrance(space, end, middle), through) for end in (first, last)]
    if None in ways:
        return None
    line = [first, *map(space.middle, ways[0]), *map(space.middle, reversed(ways[1][:-1])), last]
    return Way(_smoothed(_spread(line, POINTS), space), space.middle(through), 2.0 * reach, middle)


def _most(points):
    """``(their middle, how far the half around it reaches, their lowest, their highest place)`` of
    most of the *points*: the few that are thrown the farthest do not count."""
    middle, reach, low, high = [], 0.0, [], []
    for values in zip(*points):
        values = sorted(values)
        quarter, few = len(values) // 4, int(len(values) * FEW)
        half = values[quarter:len(values) - quarter]
        middle.append(sum(half) / len(half))
        reach = max(reach, 0.5 * (half[-1] - half[0]))
        low.append(values[few])
        high.append(values[-1 - few])
    return middle, reach, low, high


def _entrance(space, end, middle):
    """The outermost cell on the way from *end* to the *middle*: around the pieces all are open."""
    low, high = space.low, [
        a + count * space.cell for a, count in zip(space.low, space.counts)]
    enters = 0.0
    for a, b, least, most in zip(end, middle, low, high):
        if a != b:
            enters = max(enters, min((least - a) / (b - a), (most - a) / (b - a)))
    x, y, z = space.of([a + (b - a) * enters for a, b in zip(end, middle)])
    return x, max(y, space._lowest), z


def _smoothed(points, space):
    """The same without corners; no point goes nearer to something than a cell."""
    def room(point):
        return space.room(space.of(point)) if _within(space, point) else WIDE
    for _time in range(SMOOTHED):
        for at in range(1, len(points) - 1):
            goes = tuple(0.25 * a + 0.5 * b + 0.25 * c
                         for a, b, c in zip(*points[at - 1:at + 2]))
            if room(goes) >= min(2, room(points[at])):
                points[at] = goes
    return points


def _within(space, point):
    return all(low <= value < low + count * space.cell
               for value, low, count in zip(point, space.low, space.counts))
