"""Walls and roofs that break: a large piece that crashes down falls into a few ragged chunks,
each of which hops, drops from where it was, tips over and lies flat; one that is blown up comes
apart in the air. In an assembly it is the other way round: the chunks close up as it arrives.

The geometry is that of the game. A broken piece is drawn once for each of its chunks and shows
only what is nearest to the seed of that one (GLSL, gl_exploded): the seeds lie in a grid of a
few cells over its box, moved by chance. All this is a look of the viewer.
"""
from __future__ import annotations

import functools
import itertools
import math
from typing import NamedTuple

import falling
import rust_shards
import tumbling
import way_home
from exploded_layout import Box
from assembly_ways import PULL

LARGE = 0.13            # of the model's diagonal: what is smaller stays whole
MOST_PIECES = 26        # break, the largest
LEAST_CHUNKS = 3        # of one piece: with fewer it would be cut, not broken
DRAWN = 6_000_000       # triangles a picture may have for it
JITTER = 0.34           # of a cell: so far a seed is off its middle
APART = 0.16            # of its diagonal: how far the chunks go from each other in the air,
OPENS = 0.55            # in so many seconds, more and more slowly
TURNED = 0.55           # radians that they turn meanwhile
CLOSES = 0.8            # seconds in which they come together in an assembly
SPREADS = 0.2           # of its diagonal: how far they slide apart on the ground,
SLIDES = 0.3            # in so many seconds,
HOPS = 0.1              # and so fast they jump up, in sizes of the scene a second
TIPS = 0.55             # seconds in which one that lies already tips over
LEVELS = 0.25           # seconds until it no longer goes into the ground
STANDS = 0.22           # radians that it does not lie quite flat
CELLS = 16              # numbers of chunks in one float with a row


class Cells(NamedTuple):
    """The grid of a broken piece: its *low* corner, the *step* and the *count* of the cells to
    x, y and z, and the *seed* of its chances."""
    low: tuple
    step: tuple
    count: tuple
    seed: int

    def __len__(self):
        return math.prod(self.count)

    def corner(self, chunk):
        """The place in the grid of that *chunk*."""
        wide, high, _deep = self.count
        return chunk % wide, chunk // wide % high, chunk // (wide * high)

    def box(self, chunk):
        low = [start + step * at for start, step, at in zip(self.low, self.step,
                                                           self.corner(chunk))]
        return Box(tuple(low), tuple(a + b for a, b in zip(low, self.step)))

    def nearest(self, point):
        """The chunk that *point* belongs to, but for the ragged edge."""
        x, y, z = ((value - low) / step
                   for value, low, step in zip(point, self.low, self.step))
        far = [(x - a) ** 2 + (y - b) ** 2 + (z - c) ** 2 for a, b, c in seeds_of(self)]
        return far.index(min(far))

    def place(self, chunk):
        """Its seed, in cells."""
        return [at + 0.5 + (2.0 * by_chance(self.seed, chunk, axis) - 1.0) * JITTER
                * (self.count[axis] > 1) for axis, at in enumerate(self.corner(chunk))]


@functools.lru_cache(maxsize=4 * MOST_PIECES)
def seeds_of(cells):
    """The seeds of all chunks of these Cells: every small thing on the piece asks for them."""
    return tuple(tuple(cells.place(chunk)) for chunk in range(len(cells)))


def by_chance(seed, chunk, axis):
    """0 to 1, the same as in GLSL."""
    n = (seed * 1973 + chunk * 9277 + axis * 26699 + 1) & 0xffffffff
    n = ((n << 13) ^ n) & 0xffffffff
    n = (n * (n * n * 15731 + 789221) + 1376312589) & 0xffffffff
    return (n >> 8 & 0xffff) / 65535.0


# For the fragment programs, once *v_cell* and *v_in_cells* are known (live_ground.GLSL).
GLSL = f"""
flat in ivec4 v_cell;           // the chunk from 1, 0: not broken; the seed; cells to x and y
flat in int v_cells;
in vec3 v_in_cells;
float g_rim = 0.0;              // 1 at the broken edge
float cell_chance(int chunk, int axis) {{
    uint n = uint(v_cell.y) * 1973u + uint(chunk) * 9277u + uint(axis) * 26699u + 1u;
    n = (n << 13) ^ n;
    n = n * (n * n * 15731u + 789221u) + 1376312589u;
    return float(n >> 8 & 0xffffu) / 65535.0;
}}
bool other_chunk() {{
    if (v_cell.x == 0) return false;
    vec3 at = v_in_cells, p = v_in_cells * 9.0;
    at += 0.075 * sin(p.yzx * 1.7 + 2.0 * sin(p.zxy * 1.1)) + 0.03 * sin(p.zxy * 6.1 + p.yzx * 4.3);
    float nearest = 1e9, next = 1e9;
    int found = 0;
    ivec2 count = v_cell.zw;
    for (int chunk = 0; chunk < v_cells; chunk++) {{
        ivec3 cell = ivec3(chunk % count.x, chunk / count.x % count.y, chunk / (count.x * count.y));
        ivec3 of = ivec3(count, v_cells / (count.x * count.y));
        vec3 seed = vec3(cell) + 0.5;
        for (int axis = 0; axis < 3; axis++)
            if (of[axis] > 1) seed[axis] += (2.0 * cell_chance(chunk, axis) - 1.0) * {JITTER};
        vec3 way = at - seed;
        for (int axis = 0; axis < 3; axis++) if (of[axis] == 1) way[axis] = 0.0;
        float far = dot(way, way);
        if (far < nearest) {{ next = nearest; nearest = far; found = chunk; }}
        else next = min(next, far);
    }}
    g_rim = 1.0 - smoothstep(0.03, 0.075, sqrt(next) - sqrt(nearest));
    return found != v_cell.x - 1;
}}
"""


def cells_of(box, most, seed, slim=1.0):
    """The Cells into which *box* breaks, *most* at most: the longest side is divided first.
    *slim*: how many times as long as wide they are, along its longest side."""
    sides = [max(top - low, 1e-6) for low, top in zip(box.low, box.high)]
    along = sides.index(max(sides))
    long = [side / slim if axis == along else side for axis, side in enumerate(sides)]
    count = [1, 1, 1]
    while True:
        axis = max(range(3), key=lambda one: long[one] / count[one])
        more = [number + (one == axis) for one, number in enumerate(count)]
        if math.prod(more) > most:
            break
        count = more
    return Cells(tuple(box.low), tuple(a / b for a, b in zip(sides, count)), tuple(count), seed)


class Break(NamedTuple):
    """When a piece comes apart in the air, None for not; when it *lands* and how *hard*, at
    what height; when its chunks have *closed* up, in an assembly."""
    opens: float | None = None
    lands: float | None = None
    hard: float = 0.0
    height: float = 0.0
    closed: float | None = None


class Shards:
    """The chunks of all pieces of the *split* that break in this *flight*."""

    def __init__(self, split, flight, crowd=frozenset()):
        self._flight, self._size = flight, flight.scene.size
        manner = flight.scene.manner
        self._boxes = split.boxes
        self.cells = {}             # number of a piece or story -> its Cells
        self._breaks = {}
        stories = [len(own) for _cuts, own in split.stories.values()]
        most = min(manner.chunks, int(
            DRAWN / max(1, len(split.piece_of)) / max(stories, default=1)))
        if most >= LEAST_CHUNKS:
            whole = math.dist(*(tuple(pick(getattr(box, end)[axis] for box in split.boxes)
                                      for axis in range(3))
                                for pick, end in ((min, "low"), (max, "high"))))
            large = sorted((number for number, box in enumerate(split.boxes)
                            if box.diagonal > LARGE * whole and number not in crowd
                            and number not in flight.uncut),
                           key=lambda number: -split.boxes[number].diagonal)
            for number in large:
                found = flight.breaks(number)
                if found is not None and len(self.cells) < MOST_PIECES:
                    self.cells[number] = cells_of(split.boxes[number], most, number,
                                                  manner.slim)
                    self._breaks[number] = found
        self._rust = rust_shards.chunks_of(self.cells, self._breaks, split.boxes, self._size)
        self.hits = None            # collisions.Collisions: where the chunks really go
        self.things = self._things_on(split)
        self._lay = None            # the poses at the end, once they go home
        self._nearest = {}          # what ``carry`` found out
        self._ask = None            # tells the ``poses`` and ``_lay`` that are worked out
        self._parts = {}            # elsewhere (moving_pieces), and the ``parts`` there
        self.poses = {}

    @property
    def poses(self):
        """number -> [(way, quaternion, pivot) of each chunk] of what is in chunks now."""
        self.fetch()
        return self._poses

    @poses.setter
    def poses(self, found):
        self._poses, self._ask = found, None

    @property
    def parts(self):
        """number -> how many chunks, of the same."""
        return self._parts if self._ask is not None else {
            number: len(own) for number, own in self._poses.items()}

    def comes_from(self, ask, parts):
        """Until ``poses`` are set again they are what *ask* tells, when somebody wants them."""
        self._ask, self._parts = ask, parts

    def fetch(self):
        if self._ask is not None:
            self._poses, self._lay = self._ask()
            self._ask = None

    def _things_on(self, split):
        """{small thing: (the broken piece, its chunk) that it is on}."""
        if split.things is None or not self.cells:
            return {}
        return {number: (host, self.cells[host].nearest(box.middle)) for number, (host, box)
                in enumerate(zip(split.things.hosts, split.things.boxes), split.things.first)
                if host in self.cells}

    def place(self, seconds, offsets, turns):
        """Work out the ``poses`` at that second; *offsets* and *turns* of the pieces then."""
        gone = getattr(self._flight, "gone_home", None)
        if gone is not None and gone(seconds):
            self._go_home(seconds)
            return
        now = self._flight.moment(seconds)
        if self.hits is not None and self.hits.film is not None:
            self.poses = {number: poses for number in self.cells if (poses := self.hits.poses(
                number, now, offsets[number], turns.get(number))) is not None}
            return
        apart = {number for number in self.cells if self._apart(number, now)}
        if self._rust is not None and apart:
            found = self._rust.at(now, offsets, turns, apart)
            if found is not None:
                self.poses = found
                return
        self.poses = {number: self._chunks(number, cells, now, offsets[number], turns.get(number))
                      for number, cells in self.cells.items() if number in apart}

    def _go_home(self, seconds):
        """The chunks from where they lie to their places, those of a piece together."""
        if self._lay is None:
            self._lay = self.poses
        self.poses = {number: [way_home.pose_of(pose, share) for pose in poses]
                      for number, poses in self._lay.items()
                      if (share := self._flight.home(number, seconds)) < 1.0}

    def carry(self, number, point):
        """How far what stands at *point* on the broken piece *number* goes with its chunk."""
        key = number, tuple(point)
        if key not in self._nearest:
            self._nearest[key] = self.cells[number].nearest(point)
        way, turned, pivot = self.poses[number][self._nearest[key]]
        arm = [a - b for a, b in zip(point, pivot)]
        return tuple(a + b - c for a, b, c in zip(way, tumbling.turned(arm, turned), arm))

    def turned(self, number, point):
        """The quaternion of the chunk that is at *point*."""
        self.carry(number, point)
        return self.poses[number][self._nearest[number, tuple(point)]][1]

    def _apart(self, number, now):
        own = self._breaks[number]
        if own.closed is not None:
            return now < own.closed
        return now > min(at for at in (own.opens, own.lands) if at is not None)

    def _chunks(self, number, cells, now, offset, turn):
        own, box = self._breaks[number], self._boxes[number]
        quaternion = tumbling.quaternion(*turn) if turn else (0.0, 0.0, 0.0, 1.0)
        found = []
        for chunk in range(len(cells)):
            part = cells.box(chunk)
            home = part.middle
            at = [a + b for a, b in zip(home, offset)]
            if turn:
                at = [a + b for a, b in zip(at, tumbling.shift(*turn, home))]
            away = tumbling.turned([a - b for a, b in zip(home, box.middle)], quaternion)
            at, turned = self._in_the_air(cells, chunk, now, own, at, away, quaternion, box)
            if own.lands is not None and now > own.lands:
                at, turned = self._down(cells, chunk, now - own.lands, own, at, away, turned,
                                        part, box.diagonal)
            found.append((tuple(a - b for a, b in zip(at, home)), turned, home))
        return found

    def _in_the_air(self, cells, chunk, now, own, at, away, turned, box):
        if own.closed is not None:
            share = min(1.0, max(0.0, (own.closed - now) / CLOSES)) ** 1.5
        elif own.opens is not None and now > own.opens:
            share = 1.0 - math.exp((own.opens - now) / OPENS)
        else:
            return at, turned
        chance = [2.0 * by_chance(cells.seed, chunk, axis) - 1.0 for axis in range(3, 6)]
        long = math.hypot(*away) or 1.0
        far = APART * box.diagonal * share
        at = [a + far * (b / long + 0.4 * c) for a, b, c in zip(at, away, chance)]
        level = math.hypot(*chance) or 1.0
        return at, tumbling.then(turned, tumbling.about(
            [value / level for value in chance], TURNED * share * abs(chance[0] + chance[1])))

    def _down(self, cells, chunk, gone, own, at, away, turned, part, long):
        """Its piece has hit the ground *gone* seconds ago: it is on its own from then on."""
        chance = [by_chance(cells.seed, chunk, axis) for axis in range(6, 10)]
        pull = PULL * self._size
        around = math.tau * chance[0]
        out = (away[0] + 0.2 * long * math.cos(around), away[2] + 0.2 * long * math.sin(around))
        level = math.hypot(*out) or 1.0
        far = SPREADS * long * (0.4 + 0.6 * own.hard) * (0.4 + chance[1]) * (
            1.0 - math.exp(-gone / SLIDES))
        up = HOPS * self._size * own.hard * (0.3 + chance[2])
        high = max(0.0, at[1] - own.height)
        falls = (up + math.sqrt(up * up + 2.0 * pull * high)) / pull
        turned = tumbling.then(turned, self._lies_flat(part, turned, chance, _smooth(
            gone / max(TIPS, 1.15 * falls))))
        half = falling.halves(part, turned)[1]
        least = own.height + half
        if at[1] < least:           # it lay deeper before: up on the ground, not at once
            least = at[1] + (least - at[1]) * _smooth(gone / LEVELS)
        return (at[0] + far * out[0] / level, max(least, at[1] + (up - 0.5 * pull * gone) * gone),
                at[2] + far * out[1] / level), turned

    @staticmethod
    def _lies_flat(part, turned, chance, share):
        """The turn by which its thinnest side comes to lie on the ground, but for a little."""
        sides = [top - low for low, top in zip(part.low, part.high)]
        thin = [0.0] * 3
        thin[sides.index(min(sides))] = 1.0
        x, y, z = tumbling.turned(thin, turned)
        if y < 0.0:
            x, y, z = -x, -y, -z
        lean = STANDS * (chance[3] - 0.3)
        level = math.hypot(x, z)
        if level < 1e-6:
            return tumbling.about((1.0, 0.0, 0.0), lean * share)
        # About the level line that brings that way up.
        return tumbling.about((-z / level, 0.0, x / level),
                              (math.atan2(level, y) - lean) * share)


def _smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def rows(shards, first):
    """``(the texels, {(piece, chunk): its row}, {the same: the row for a small thing on it})``;
    *first*: the number of the first row. Each chunk has two: with and without its cell."""
    texels, own, whole = [], {}, {}
    grids = first + 2 * sum(map(len, shards.poses.values()))
    row = first
    for place, (number, poses) in enumerate(shards.poses.items()):
        for chunk, (_way, turned, pivot) in enumerate(poses):
            texels += (*turned, *pivot, float(CELLS * (grids + place) + chunk),
                       *turned, *pivot, 0.0)
            own[number, chunk], whole[number, chunk] = row, row + 1
            row += 2
    for number in shards.poses:
        texels += grid_row(shards.cells[number])
    return texels, own, whole


def grid_row(cells):
    """The row that tells the card where the *cells* of a broken piece are."""
    wide, high, deep = cells.count
    return *cells.low, float(cells.seed), *cells.step, float(wide + 16 * high + 256 * deep)


def entries(split, shards, piece):
    """What the drawings of *piece* show, one after the other: ``[(the number of itself or of a
    story, its chunk or None, the lowest and the highest height)]``."""
    cuts, own = split.stories.get(piece, ((), (piece,)))
    ends = (-math.inf, *cuts, math.inf)
    broken = shards.parts if shards is not None else {}
    return list(itertools.chain.from_iterable(
        [(number, chunk, low, high) for chunk in range(broken[number])]
        if number in broken else [(number, None, low, high)]
        for number, (low, high) in zip(own, itertools.pairwise(ends))))


def draws(split, shards, piece):
    """How many drawings it has at the most, all the time of the effect."""
    own = split.stories[piece][1] if piece in split.stories else (piece,)
    cells = shards.cells if shards is not None else {}
    return sum(len(cells[number]) if number in cells else 1 for number in own)
