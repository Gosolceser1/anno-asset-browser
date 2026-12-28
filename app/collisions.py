"""What a building does when it comes down for real: its pieces and their chunks hit each other,
push, tip over, break where they are hit and pile up, instead of each going its own way.

The effect itself (disassembly_ways) says what stands how until when, and with what push it goes;
from then on it is up to rigid_bodies, which works it all out at the start of the effect. Where
something hits hard comes from there as well, so dust, sound, the shaking of the picture and the
wind are at the real hits. Without such a graphics card all is as before.
"""
from __future__ import annotations

import math
from array import array

import falling
import rigid_bodies
import rust_breaking
import tumbling

LOOKS = 0.02            # seconds after it goes: how far it is then gives its speed
TIPS = 0.55             # radians a second that a wall leans out as it gives way
BURSTS = 0.10           # sizes a second: how fast the chunks of what is blown up go apart
SOLID = 0.02            # of the model's size: the thinnest wall that is reckoned with
LIGHTEST = 0.03         # of the heaviest one's mass, or the heavy would crush the light
HARD, FULL = 0.22, 0.95         # sizes a second: a softer hit is none, and the hardest
SINCE, HITS = 0.35, 2   # seconds between two hits of one piece, and so many at the most
LOW = 0.06              # sizes over the ground: what hits higher up hits other pieces: these
INSIDE, WITHIN = 0.3, 0.3       # lie on each other so many seconds, and raise so little dust
BLENDS = 0.2            # seconds in which it takes over
SETTLES = 3.4           # seconds from the last that falls until all of it lies still
LONGEST = 16.0          # seconds of a show


class Collisions:
    """The bodies of a *flight* (disassembly.Disassembly) and what becomes of them. *cells*:
    number of a piece -> shards.Cells, of those that break. ``bodies`` is empty where nothing
    of it falls."""

    def __init__(self, split, flight, cells, crowd=frozenset()):
        self._flight, scene = flight, flight.scene
        self.manner = scene.manner
        self._size, self._boxes = scene.size, split.boxes
        self._zero = scene.whole.middle[0], scene.ground, scene.whole.middle[2]
        self.film = None
        self._homes = {}            # number -> the rust_breaking.Homes of its chunks
        self.falls = {}             # number -> the second from which on it is on its own
        self._parts = {}            # number -> (its first body, the boxes of its chunks)
        self.bodies, self.keys = [], array("f")
        self._at_home = {}          # number -> its _row while it has not moved
        numbers = [number for number in range(len(split.boxes))
                   if number not in crowd and flight.moves(number)]
        self.falls = {number: at for number in numbers
                      if (at := flight.falls(number)) is not None}
        if not self.falls:
            return
        numbers.sort(key=lambda number: -split.boxes[number].diagonal)
        for number in numbers:
            parts = ([cells[number].box(chunk) for chunk in range(len(cells[number]))]
                     if number in cells else [split.boxes[number]])
            if sum(len(own) for _first, own in self._parts.values()) + len(parts) \
                    <= rigid_bodies.MOST:
                self._parts[number] = 0, parts
            else:
                self.falls.pop(number, None)
        first = 0
        for number, (_none, parts) in self._parts.items():
            self._parts[number] = first, parts
            first += len(parts)
        self._make(cells)
        until = max(self.falls.values(), default=0.0)
        flight.lies_until(min(LONGEST, until + SETTLES))
        self.seconds = min(LONGEST, max(flight.lasts, until))
        for key in range(math.ceil(until * rigid_bodies.KEYS) + 2):
            for number in self._parts:
                self.keys.extend(self._row(number, key / rigid_bodies.KEYS))

    def _row(self, number, seconds):
        """What _stands says, each place with a 0 behind it, in one row of numbers. Most still
        stand at home for a long time: that is worked out once."""
        pose = self._flight.pose(number, seconds)
        at_home = not pose.angle and not any(pose.way)
        if at_home and number in self._at_home:
            return self._at_home[number]
        found = array("f")
        for place, turn in self._stands(number, pose):
            found.extend((*place, 0.0, *turn))
        if at_home:
            self._at_home[number] = found
        return found

    def _stands(self, number, pose):
        """``[(the place, the quaternion) of each chunk]`` in that *pose* of its piece."""
        turn = tumbling.quaternion(pose.spin, pose.angle) if pose.angle else (0.0, 0.0, 0.0, 1.0)
        found = []
        for part in self._parts[number][1]:
            home = part.middle
            at = [a + b for a, b in zip(home, pose.way)]
            if pose.angle:
                at = [a + b for a, b in zip(at, tumbling.shift(pose.spin, pose.angle, home))]
            found.append((tuple((a - b) / self._size for a, b in zip(at, self._zero)), turn))
        return found

    def _make(self, cells):
        volumes = {number: [math.prod(max(high - low, SOLID * self._size) for low, high in zip(
            part.low, part.high)) for part in parts]
                   for number, (_first, parts) in self._parts.items()}
        most = max(max(own) for own in volumes.values())
        for number, (first, parts) in self._parts.items():
            at, shatters = self.falls.get(number), self._flight.shatters(number)
            goes = self._goes(number, at) if at is not None else [((0.0,) * 3,) * 2] * len(parts)
            for chunk, (part, (speed, spin), volume) in enumerate(
                    zip(parts, goes, volumes[number])):
                beside, bonds = (-1,) * 6, 0
                if number in cells:
                    beside, bonds = _beside(cells[number], chunk, first,
                                            self.manner.cracked if shatters else 0.0)
                if shatters:
                    speed = tuple(value + BURSTS * _chance(number, chunk, axis)
                                  for axis, value in enumerate(speed))
                half = tuple(max(0.5 * (high - low), 0.25 * SOLID * self._size) / self._size
                             for low, high in zip(part.low, part.high))
                self.bodies.append(rigid_bodies.Body(
                    half, max(LIGHTEST, volume / most), math.inf if at is None else at, speed,
                    spin, beside, bonds))

    def _goes(self, number, at):
        """``[(speed, spin) of each chunk]`` with which it goes."""
        before, after = (self._stands(number, self._flight.pose(number, moment))
                         for moment in (at, at + LOOKS))
        x, _y, z = self._boxes[number].middle
        x, z = x - self._zero[0], z - self._zero[2]
        out = math.hypot(x, z)
        tips = (0.0 if self._flight.shatters(number) or out < 0.05 * self._size
                else TIPS / out)
        found = []
        for (a, turn), (b, later) in zip(before, after):
            *way, w = tumbling.then(tuple((*(-value for value in turn[:3]), turn[3])), later)
            side = 2.0 if w >= 0.0 else -2.0
            spin = [side * value / LOOKS for value in way]
            found.append((tuple((q - p) / LOOKS for p, q in zip(a, b)),
                          (spin[0] + tips * z, spin[1], spin[2] - tips * x)))
        return found

    def ready(self, film):
        """The rigid_bodies.Film is there: from now on it says where everything is."""
        self.film = film
        self._flight.meets({number: found for number in self.falls
                            if (found := self._strikes(number))})

    def _strikes(self, number):
        """The falling.Landings of that piece: its hardest hits."""
        first, parts = self._parts[number]
        weight, found = self._flight.weight(number), []
        for body, part in enumerate(parts, first):
            found += [(at, min(1.0, hard / FULL), body, part)
                      for at, hard in self.film.hits(body, HARD) if at > self.falls[number]
                      + (0.0 if self._is_low(body, part, at) else INSIDE)]
        kept = []
        for own in sorted(found, key=lambda hit: -hit[1]):
            if len(kept) < HITS and all(abs(own[0] - other[0]) > SINCE for other in kept):
                kept.append(own)
        strikes = []
        for at, hard, body, part in sorted(kept, key=lambda hit: hit[0]):
            place, turn = self.film.pose(body, at)
            wide, high, deep = falling.halves(part, turn)
            x, y, z = (a * self._size + b for a, b in zip(place, self._zero))
            reach = 1.0 if len(parts) == 1 else 1.6     # its neighbours come down with it
            strikes.append(falling.Landing(at, weight * (0.35 + 0.65 * hard), (
                x, max(self._zero[1], y - high), z), (reach * wide, reach * deep),
                dusty=1.0 if self._is_low(body, part, at) else WITHIN))
        return strikes

    def _is_low(self, body, part, at):
        """Whether it hits the ground, or what lies on it, at that second."""
        place, turn = self.film.pose(body, at)
        return place[1] * self._size - falling.halves(part, turn)[1] < LOW * self._size

    def poses(self, number, seconds, offset, turn):
        """``[(way, quaternion, pivot) of each chunk]`` of a piece at that second of the show,
        None while it still stands; *offset*, *turn*: where the effect itself has it."""
        at = self.falls.get(number)
        if self.film is None or at is None or seconds <= at:
            return None
        if number not in self._homes:
            self._homes[number] = rust_breaking.Homes(
                part.middle for part in self._parts[number][1])
        found = rust_breaking.poses(
            self.film, rigid_bodies.FRAMES, self._parts[number][0], self._homes[number], seconds,
            (at, BLENDS, self._size, self._zero, offset, turn))
        return self._poses(number, seconds, offset, turn) if found is None else found

    def _poses(self, number, seconds, offset, turn):
        """``poses`` without the Rust library, of a piece that is on its own."""
        at, (first, parts) = self.falls[number], self._parts[number]
        share = min(1.0, (seconds - at) / BLENDS)
        share, found = share * share * (3.0 - 2.0 * share), []
        for body, part in enumerate(parts, first):
            place, turned = self.film.pose(body, seconds)
            home = part.middle
            way = [a * self._size + b - c for a, b, c in zip(place, self._zero, home)]
            if share < 1.0:
                own = tumbling.shift(*turn, home) if turn else (0.0, 0.0, 0.0)
                way = [a + b + (c - a - b) * share for a, b, c in zip(offset, own, way)]
                was = tumbling.quaternion(*turn) if turn else (0.0, 0.0, 0.0, 1.0)
                same = 1.0 if sum(a * b for a, b in zip(was, turned)) >= 0.0 else -1.0
                turned = [a + (same * b - a) * share for a, b in zip(was, turned)]
                long = math.sqrt(sum(value * value for value in turned)) or 1.0
                turned = tuple(value / long for value in turned)
            found.append((tuple(way), turned, home))
        return found


def _beside(cells, chunk, first, cracked):
    """``(the bodies beside it, a bit for each it holds to)`` of the *chunk* of a shards.Cells
    whose first one is the body *first*; *cracked*: the share of those that hold no more."""
    wide, high, _deep = cells.count
    at, found, bonds = cells.corner(chunk), [], 0
    for side in range(6):
        axis, way = side % 3, -1 if side < 3 else 1
        other = list(at)
        other[axis] += way
        if not 0 <= other[axis] < cells.count[axis]:
            found.append(-1)
            continue
        number = other[0] + wide * (other[1] + high * other[2])
        found.append(first + number)
        if 0.5 + 0.5 * _chance(cells.seed, min(chunk, number), axis) >= cracked:
            bonds |= 1 << side
    return tuple(found), bonds


def _chance(number, chunk, axis):
    """-1 to 1, always the same for that chunk."""
    return 2.0 * ((number * 0.754877666 + chunk * 0.569840291 + axis * 0.381966011) % 1.0) - 1.0
