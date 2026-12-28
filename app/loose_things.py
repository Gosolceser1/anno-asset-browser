"""Which small things of a building are not built in: what hangs, like a lamp or a sign on its
chain, swings when a blast or a falling wall sets off the air or shakes what it hangs on; what only
stands on the ground, like a barrel or a crate, falls over.

The games' files do not say it, so it is found from what touches the thing: something above it and
nothing else, or something under it and nothing else. The sizes are the viewer's own.
"""
from __future__ import annotations

import math
import time

import tumbling

SIZES = 0.006, 0.09     # of the model's diagonal: smaller is not seen, larger is no small thing
MOST = 60               # of each kind, the largest
LOOKED_AT = 300_000     # triangles of the pieces that they are on
AT_ONCE = 50            # so many between two looks at the clock:
WORKS = 0.002           # after so many seconds it rests as long, for it runs beside the drawing,
WAITS = 0.05            # and looks so often whether it may go on
WIDE = 9                # squares of the plan: what covers more is held against all things
BAND = 0.12             # of its height: so much of its top and of its foot is looked at,
AROUND = 0.1            # and so far beyond it
FLAT = 0.25             # of its width: what is lower than that is no crate but a slab
FALLS = 9.81            # metres a second and second
BLOWN = 0.9             # how fast a wind of one metre a second turns something that hangs,
LIGHT = 0.25            # for one that is a metre high
DAMPED = 0.12           # of what would stop it at once
MOST_TURNED = 1.25      # radians
STEP = 1.0 / 90.0       # seconds
LEAST = 0.002           # radians: it hangs still


def find(split, triangles, plants=(), wanted=lambda: True):
    """``({a thing that hangs: the point it hangs on}, {one that stands on the ground: the piece it
    stands on})`` of the *split* (model_parts.Split); *plants*: things that are left out. It
    only reads, and rests half of the time, so it can run beside the drawing. *wanted*: whether it
    may go on now, None for no more at all: then it has found nothing."""
    things = split.things
    if things is None or not split.boxes:
        return {}, {}
    size = math.dist(*(tuple(pick(getattr(box, end)[axis] for box in split.boxes)
                             for axis in range(3)) for pick, end in ((min, "low"), (max, "high"))))
    small = [things.first + place for place, box in enumerate(things.boxes)
             if SIZES[0] * size < box.diagonal < SIZES[1] * size]
    small = [number for number in small if number not in split.crowd and number not in plants
             and number not in things.meshes]
    small.sort(key=lambda number: -things.box_of(number).diagonal)
    small = small[:4 * MOST]
    touched = _touched(small, split, triangles, wanted)
    if touched is None:
        return {}, {}
    hanging, standing = {}, {}
    for number in small:
        box, (top, middle, foot) = things.box_of(number), touched[number]
        x, _y, z = box.middle
        if top and not middle and not foot and len(hanging) < MOST:
            hanging[number] = x, box.high[1], z
        elif foot and not middle and not top and len(standing) < MOST and _is_solid(box):
            standing[number] = things.piece_of(number)
    return hanging, standing


def _is_solid(box):
    wide, high, deep = (top - low for low, top in zip(box.low, box.high))
    return high > FLAT * max(wide, deep) and min(wide, deep) > FLAT * max(wide, deep)


def _rested(began, wanted):
    """Rest if it is time to: when it went on, None when it is not wanted any more."""
    now = time.perf_counter()
    if now - began > WORKS:
        time.sleep(now - began)
        while not (may := wanted()):
            if may is None:
                return None
            time.sleep(WAITS)
        return time.perf_counter()
    return began


class _Plan:
    """Some small things of one piece, by the squares of the plan that they are in."""

    def __init__(self, things):
        self._all = things
        self._side = max(max(high[axis] - low[axis] for axis in (0, 2))
                         for _number, ((low, high), _bands) in things) or 1.0
        self._in = {}
        for thing in things:
            for square in self._squares(*thing[1][0]):
                self._in.setdefault(square, []).append(thing)

    def _squares(self, low, high):
        x, z, to_x, to_z = (math.floor(end[axis] / self._side)
                            for end in (low, high) for axis in (0, 2))
        if (to_x - x + 1) * (to_z - z + 1) > WIDE:
            return None
        return [(a, b) for a in range(x, to_x + 1) for b in range(z, to_z + 1)]

    def near(self, low, high):
        """Those that may be where something from *low* to *high* is."""
        squares = self._squares(low, high)
        if squares is None:
            return self._all
        if len(squares) == 1:
            return self._in.get(squares[0], ())
        return {thing[0]: thing for square in squares for thing in self._in.get(square, ())
                }.values()


def _touched(small, split, triangles, wanted):
    """Of each of the *small* things whether its top, its middle and its foot touch another."""
    things, found = split.things, {number: [False] * 3 for number in small}
    on = {}
    for number in small:
        on.setdefault(things.piece_of(number), []).append((number, _bands(things.box_of(number))))
    on = {piece: _Plan(own) for piece, own in on.items()}
    looked, began = 0, time.perf_counter()
    for place, piece in enumerate(split.piece_of):
        near = on.get(piece)
        if near is None:
            continue
        looked += 1
        if looked > LOOKED_AT:
            break
        if looked % AT_ONCE == 0 and (began := _rested(began, wanted)) is None:
            return None
        corners, own = triangles[place][0], things.numbers[place]
        low, high = tuple(map(min, *corners)), tuple(map(max, *corners))
        for number, (whole, bands) in near.near(low, high):
            if number == own or not _meet(low, high, *whole):
                continue
            for part, band in enumerate(bands):
                if not found[number][part] and _meet(low, high, *band):
                    found[number][part] = _cuts(corners, *band)
    return found


def _bands(box):
    """``(the box and what is around it, (those of its top, its middle, its foot))``."""
    wide, high, deep = (top - low for low, top in zip(box.low, box.high))
    beside = AROUND * min(wide, high, deep) + 0.02 * box.diagonal
    (x, y, z), (to_x, to_y, to_z) = box.low, box.high
    x, z, to_x, to_z = x - beside, z - beside, to_x + beside, to_z + beside
    edges = to_y - BAND * high, y + BAND * high
    return (((x, y - beside, z), (to_x, to_y + beside, to_z)),
            (((x, edges[0], z), (to_x, to_y + beside, to_z)),
             ((x, edges[1], z), (to_x, edges[0], to_z)),
             ((x, y - beside, z), (to_x, edges[1], to_z))))


def _meet(low, high, its_low, its_high):
    return (low[0] <= its_high[0] and high[0] >= its_low[0] and low[1] <= its_high[1]
            and high[1] >= its_low[1] and low[2] <= its_high[2] and high[2] >= its_low[2])


def _cuts(corners, low, high):
    """Whether something of the triangle is within the box: it is cut at each side of that."""
    found = corners
    for axis in range(3):
        for side, end in ((1.0, low[axis]), (-1.0, high[axis])):
            kept = []
            for one, two in zip(found, (*found[1:], found[0])):
                a, b = side * (one[axis] - end), side * (two[axis] - end)
                if a >= 0.0:
                    kept.append(one)
                if (a >= 0.0) != (b >= 0.0):
                    share = a / (a - b)
                    kept.append(tuple(p + (q - p) * share for p, q in zip(one, two)))
            if not kept:
                return False
            found = kept
    return True


class Swinging:
    """What hangs, each as a pendulum: *hanging*, see ``find``; *boxes*: the box of each."""

    def __init__(self, hanging, boxes):
        self._all = [_Pendulum(point, max(1e-3, point[1] - boxes[number].low[1]))
                     for number, point in hanging.items()]
        self._numbers = list(hanging)

    def step(self, seconds, speed_of, wind_at):
        """Go on by *seconds*; *speed_of(number, point)*: how fast what it hangs on goes there;
        *wind_at(x, z)*: the wind."""
        for number, own in zip(self._numbers, self._all):
            own.step(seconds, speed_of(number, own.point), wind_at(own.point[0], own.point[2]))

    def turns(self):
        """``{number: (tumbling.Spin, angle)}`` of those that do not hang still."""
        return {number: turn for number, own in zip(self._numbers, self._all)
                if (turn := own.turn()) is not None}


class _Pendulum:
    def __init__(self, point, long):
        self.point = point
        # Half of its length down is its weight. A short one is quick, a long one slow.
        self._pulls, self._arm = FALLS / (0.5 * long), 0.5 * long
        self._slows = 2.0 * DAMPED * math.sqrt(self._pulls)
        self._light = BLOWN / (1.0 + long / LIGHT)
        self._lean, self._fast = [0.0, 0.0], [0.0, 0.0]     # how far it hangs to x and z
        self._speed = None

    def step(self, seconds, speed, wind):
        """What it hangs on goes with that *speed* now."""
        before, self._speed = self._speed or speed, speed
        steps = max(1, math.ceil(seconds / STEP))
        for axis, way in ((0, 0), (1, 2)):
            # It stays behind when that sets off, and swings on when it stops.
            self._fast[axis] -= (speed[way] - before[way]) / self._arm
            for _step in range(steps):
                self._fast[axis] += seconds / steps * (
                    self._light * wind[axis] - self._pulls * math.sin(self._lean[axis])
                    - self._slows * self._fast[axis])
                self._lean[axis] += seconds / steps * self._fast[axis]
            if abs(self._lean[axis]) > MOST_TURNED:
                self._lean[axis] = math.copysign(MOST_TURNED, self._lean[axis])
                self._fast[axis] *= -0.3

    def turn(self):
        x, z = self._lean
        angle = math.hypot(x, z)
        if angle < LEAST and math.hypot(*self._fast) < LEAST:
            return None
        if not angle:
            return None
        # To x it goes about minus z: what is below the point goes the way it leans.
        return tumbling.Spin((-z / angle, 0.0, x / angle), self.point, 1.0), min(MOST_TURNED, angle)
