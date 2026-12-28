"""One mesh, many people: the geometry a package draws more than once.

A crowd repeats a few models (117 coliseum_naumachia: 883 people). Its skinned
parts keep their vertices in the model's own space and differ only in the bones
that move them, so a repeated primitive is stored once; each copy is the first
one with its joint numbers moved by a constant.
"""
from __future__ import annotations

from array import array
from bisect import bisect_right
from collections.abc import Sequence
from dataclasses import dataclass
from itertools import chain, groupby, product

import model_triangles


@dataclass(frozen=True)
class Run:
    """*count* triangles from *start*: those from *source*, *shift* joints on.

    The first placement of a primitive is its own source, with shift 0.
    """
    start: int
    count: int
    source: int
    shift: int
    places: object = None       # model_places.Places: where the copy is drawn, or None

    @property
    def repeats(self):
        return self.source != self.start


class CornerSkins(Sequence):
    """``(joints, weights)`` per triangle corner, as the plain list a single
    model has, without writing out the corners of a repeated primitive."""

    def __init__(self):
        self._starts = []       # first corner of each chunk
        self._chunks = []       # (records, first record, joint shift)
        self._length = 0
        self._open = None       # the records list still growing, or None

    def __len__(self):
        return self._length

    def extend(self, records):
        records = list(records)
        if not records:
            return
        if self._open is None:
            self._open = []
            self._starts.append(self._length)
            self._chunks.append((self._open, 0, 0))
        self._open.extend(records)
        self._length += len(records)

    def append(self, record):
        self.extend((record,))

    def records(self):
        """Every record written out, a repeated primitive's once."""
        for records, first, _shift in self._chunks:
            if not first and not _shift:
                yield from records

    def repeat(self, first, count, shift):
        """Append corners *first* .. *first* + *count* with joints moved by *shift*."""
        chunk = self._chunk_of(first)
        records, offset, own_shift = self._chunks[chunk]
        self._chunks.append((records, offset + first - self._starts[chunk], own_shift + shift))
        self._starts.append(self._length)
        self._length += count
        self._open = None

    def told(self, at_once):
        """Steps for ``hear``, with *at_once* records at most: how another process gets the
        same. A list of records that several chunks have goes over once."""
        numbers = {}
        for records, _first, _shift in self._chunks:
            if id(records) not in numbers:
                numbers[id(records)] = len(numbers)
                yield "list", None
                for some in model_triangles.batches(records, at_once):
                    yield "records", some
        yield "chunks", (self._starts, [(numbers[id(records)], first, shift)
                                        for records, first, shift in self._chunks], self._length)

    def hear(self, step, lists):
        """Take a *step* of ``told``; *lists*: those of records so far."""
        kind, value = step
        if kind == "list":
            lists.append([])
        elif kind == "records":
            lists[-1].extend(value)
        else:
            self._starts, chunks, self._length = value
            self._chunks = [(lists[number], first, shift) for number, first, shift in chunks]

    def _chunk_of(self, corner):
        return bisect_right(self._starts, corner) - 1

    def __getitem__(self, index):
        if isinstance(index, slice):
            return [self[k] for k in range(*index.indices(self._length))]
        if index < 0:
            index += self._length
        if not 0 <= index < self._length:
            raise IndexError(index)
        chunk = self._chunk_of(index)
        records, offset, shift = self._chunks[chunk]
        joints, weights = records[offset + index - self._starts[chunk]]
        return (tuple(joint + shift for joint in joints), weights) if shift else (joints, weights)

    def corners(self, start, stop):
        """The records of corners *start* .. *stop* as a list, chunk by chunk:
        asking for each corner alone searches its chunk every time."""
        found = []
        stop = min(stop, self._length)
        while start < stop:
            chunk = self._chunk_of(start)
            records, offset, shift = self._chunks[chunk]
            begin = self._starts[chunk]
            end = self._starts[chunk + 1] if chunk + 1 < len(self._starts) else self._length
            end = min(end, stop)
            part = records[offset + start - begin:offset + end - begin]
            if shift:
                part = [(tuple(joint + shift for joint in joints), weights)
                        for joints, weights in part]
            found += part
            start = end
        return found

    def __setitem__(self, index, values):
        """Replace the corners of the slice *index*; never those of a copy."""
        for corner, record in zip(range(*index.indices(self._length)), values, strict=True):
            chunk = self._chunk_of(corner)
            records, offset, shift = self._chunks[chunk]
            if shift:
                raise ValueError(f"corner {corner} belongs to a repeated primitive")
            records[offset + corner - self._starts[chunk]] = record


def corner_skins(skins, start, stop):
    """Corners *start* .. *stop* of a CornerSkins or a plain list; shorter
    where *skins* ends earlier."""
    corners = getattr(skins, "corners", None)
    return corners(start, stop) if callable(corners) else skins[start:stop]


def _between(runs, total):
    """The triangle ranges of *total* that no run of *runs* (in order) covers."""
    position = 0
    for run in runs:
        if run.start > position:
            yield position, run.start
        position = run.start + run.count
    if position < total:
        yield position, total


def own_ranges(model):
    """The triangle ranges of *model* that repeat no other."""
    runs = getattr(model, "shared_runs", None) or ()
    return list(_between([run for run in runs if run.repeats], len(model.triangles)))


def own_triangles(model):
    """Every triangle of *model* that repeats no other."""
    for start, stop in own_ranges(model):
        yield from model.triangles[start:stop]


def material_shifts(model):
    """material -> joint shift and ground share (live_ground) of each copy, one
    after the other, for the materials whose every triangle belongs to
    primitives repeated by the same shifts: those can be drawn as instances of
    the first copy. A copy with places is there once for each of them."""
    runs = getattr(model, "shared_runs", None) or ()
    if not any(run.repeats or run.places for run in runs):
        return {}
    grounds = getattr(model, "corner_grounds", None)
    shifts = {}                 # material -> {source: [(shift, share, places), ...]}
    for run in runs:
        material = model_triangles.material_at(model, run.source)
        shifts.setdefault(material, {}).setdefault(run.source, []).append(
            (run.shift, grounds[run.start * 3] if grounds else 0.0, run.places))
    loose = {material for start, stop in _between(runs, len(model.triangles))
             for material, *_ends in model_triangles.between(model, start, stop)}
    found = {}
    for material, by_source in shifts.items():
        first, *others = by_source.values()
        if (material not in loose and (len(first) > 1 or first[0][2])
                and all(other == first for other in others)):
            found[material] = array("f", chain.from_iterable(
                (shift, share) * times(places) for shift, share, places in first))
    return found


def times(places):
    """How often a copy with *places* (None: without) is drawn."""
    return len(places) if places else 1


def material_places(model, material):
    """The places of each copy of *material*, None for one without, in the order
    of ``material_shifts``."""
    return places_by_material(model, (material,))[material]


def places_by_material(model, materials):
    """``material_places`` of each of *materials*, with one walk over the runs: one walk
    for each of them stopped the picture of a colosseum for 1.1 s."""
    found, first, seen = {material: [] for material in materials}, {}, {}
    for run in getattr(model, "shared_runs", None) or ():
        if run.source not in seen:
            seen[run.source] = model_triangles.material_at(model, run.source)
        material = seen[run.source]
        if material in found and first.setdefault(material, run.source) == run.source:
            found[material].append(run.places)
    return found


def placed_runs(model):
    """The runs of *model* that are drawn at places of their own."""
    return [run for run in getattr(model, "shared_runs", None) or () if run.places]


def drawn_ranges(model, instanced):
    """The triangle ranges to write into the vertex buffer when the materials
    in *instanced* are drawn as instances."""
    runs = [run for run in getattr(model, "shared_runs", None) or ()
            if run.repeats and model_triangles.material_at(model, run.source) in instanced]
    return list(_between(runs, len(model.triangles)))


def moved_points(model, start, stop):
    """``((joints, weights) or None, the points they move)`` for the corners of the
    triangles from *start* to *stop*; the same record comes once or a few times."""
    surface = getattr(model, "surface", None)
    for block, first, last in (surface.between(start, stop) if surface is not None
                               else ((None, start, stop),)):
        known = block and last - first == block.count and block.by_record()
        if known:
            yield from known
            continue
        points = list(chain.from_iterable(
            triangle[0] for triangle in model.triangles[first:last]))
        records = list(corner_skins(model.vertex_skin, first * 3, last * 3))
        records += [None] * (len(points) - len(records))
        # By record object: hashing its floats for every corner took most of the
        # time, and what stands still has one for thousands of corners.
        by_record, at = {}, 0
        for identity, same in groupby(map(id, records)):
            end = at + len(list(same))
            by_record.setdefault(identity, (records[at], set()))[1].update(points[at:end])
            at = end
        yield from by_record.values()


def boxes(model, run):
    """``(joint, middle, half its size)`` of the box around the corners that each joint
    moves, for the source of *run*."""
    return [(joint, [(a + b) * 0.5 for a, b in zip(low, high)],
             [(b - a) * 0.5 for a, b in zip(low, high)])
            for joint, (low, high) in _bone_boxes(model, run).items()]


def _bone_boxes(model, run):
    """joint -> (low, high) of the corners it moves, for the source of *run*."""
    start, stop = run.source, run.source + run.count
    moved = {}                  # joint -> the points it moves
    for (joints, weights), points in moved_points(model, start, stop):
        for joint, weight in zip(joints, weights):
            if weight > 0.0:
                moved.setdefault(joint, []).extend(points)
    return {joint: tuple(map(list, zip(*((min(axis), max(axis)) for axis in zip(*points)))))
            for joint, points in moved.items()}


def copies_bounds(model, poses, actor_slots=(), walking=None, crowd=None):
    """Corner points of a box around each copy in each of *poses* (lists of
    joint matrices). A skinned vertex lies between where its joints alone would
    put it, so the box around every joint's own corners holds the whole copy.
    *walking*: a list that gets those of the copies on *actor_slots* instead.
    *crowd*: gets the boxes of those copies (``copy``) and of what they repeat,
    where all of it is on *actor_slots* (``first``), and sees to both itself."""
    boxes_of = {}
    points = []
    runs = getattr(model, "shared_runs", None) or ()
    for run in runs:
        if not run.repeats and not run.places:
            continue
        found = boxes_of.get(run.source)
        if found is None:
            found = boxes_of[run.source] = boxes(model, run)
        walks = walking is not None and any(
            joint + run.shift in actor_slots for joint, *_box in found)
        if walks and crowd is not None and not run.places:
            crowd.copy(run, found)
            continue
        corners = box_corners(found, run.shift, poses)
        if run.places:
            corners = run.places.moved(_box_around(corners))
        (walking if walks else points).extend(corners)
    if crowd is not None:
        for run in runs:
            found = () if run.repeats or run.places else boxes_of.get(run.source, ())
            if found and all(joint in actor_slots for joint, *_box in found):
                crowd.first(run, found)
    return points


def _box_around(points):
    """The corners of one box around *points*."""
    return list(product(*((min(axis), max(axis)) for axis in zip(*points))))


def box_corners(boxes, shift, poses):
    """The corners of the box around *boxes*, those of single joints, in each of
    *poses*, for the copy whose joints are *shift* further on."""
    points = []
    for matrices in poses:
        low = high = None
        for joint, (x, y, z), (a, b, c) in boxes:
            slot = joint + shift
            if not 0 <= slot < len(matrices):
                continue
            m = matrices[slot]
            middle = [m[i] * x + m[4 + i] * y + m[8 + i] * z + m[12 + i] for i in range(3)]
            reach = [abs(m[i]) * a + abs(m[4 + i]) * b + abs(m[8 + i]) * c for i in range(3)]
            near = [p - r for p, r in zip(middle, reach)]
            far = [p + r for p, r in zip(middle, reach)]
            low = near if low is None else list(map(min, low, near))
            high = far if high is None else list(map(max, high, far))
        if low is not None:
            points += [(px, py, pz) for px in (low[0], high[0]) for py in (low[1], high[1])
                       for pz in (low[2], high[2])]
    return points
