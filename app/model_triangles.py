"""What a model's triangles are made of, and the list of them once somebody asks.

A wonder has millions of triangles on far fewer vertices. The games hand the
vertices of a mesh to the card as they are; here too the corners for the card,
the room the camera needs and the bounds of a texture come from the vertices of
each primitive. Single triangles, which a click or taking the object apart asks
for, are written out then.
"""
from __future__ import annotations

import struct
from array import array
from bisect import bisect_left, bisect_right
from collections import Counter
from collections.abc import Sequence
from dataclasses import dataclass, field
from functools import cached_property
from itertools import chain, groupby, islice, repeat
from operator import itemgetter

import columns
import framing
import mesh_corners

VERTEX_FLOATS = 8               # x y z, u v, nx ny nz
NO_UV = (0.5, 0.5)
NO_NORMAL = (0.0, 0.0, 0.0)
SKIN_ROW = struct.Struct("8f")  # four joints, as floats, and their weights


class Vertices:
    """The vertices that the primitives of a mesh share, where the model has them."""

    def __init__(self, place, texture=(), facing=()):
        """Columns (columns.py): x, y and z of every vertex, u and v of its texture corner,
        x, y and z of its normal. There may be fewer or none of the last two."""
        self.place = place
        self.texture, self.facing = (
            axes if axes and axes[0] else () for axes in (texture, facing))

    def __len__(self):
        return len(self.place[0])

    @cached_property
    def points(self):
        """Where each vertex is."""
        return list(zip(*self.place))

    @cached_property
    def uvs(self):
        return list(zip(*self.texture))

    @cached_property
    def normals(self):
        return list(zip(*self.facing))

    @cached_property
    def rows(self):
        """Each vertex as the card reads it: the bytes of its VERTEX_FLOATS."""
        count = len(self)
        found = []
        for axes, missing in ((self.place, NO_NORMAL), (self.texture, NO_UV),
                              (self.facing, NO_NORMAL)):
            for axis, instead in zip(axes or [array("f")] * len(missing), missing):
                found.append(axis[:count] + columns.constant(instead, count - len(axis)))
        return [row for row, in struct.iter_unpack(
            f"{4 * VERTEX_FLOATS}s", columns.joined(found))]


class Primitive:
    """Triangles on *vertices*: *corners* names the three of each in turn."""

    def __init__(self, vertices, corners, left_out=0):
        """*left_out*: how many were not made, as they name a vertex that is not there."""
        self.vertices, self.corners, self.left_out = vertices, corners, left_out

    @classmethod
    def of(cls, vertices, indices, turned):
        """Those that the array *indices* names; *turned*: the other way round."""
        return cls(vertices, *mesh_corners.in_turn(indices, len(vertices), turned))

    def __len__(self):
        return len(self.corners) // 3

    @cached_property
    def used(self):
        """The vertices that it has a corner on, each once."""
        return list(set(self.corners))

    @cached_property
    def _stretch(self):
        """``(first, one past the last)`` of those, where it uses all between them."""
        first, last = columns.ends(self.corners)
        return (first, last + 1) if len(self.used) == last + 1 - first else None

    def _of_used(self, axes):
        """What the columns *axes* have for those."""
        if self._stretch:
            return [axis[slice(*self._stretch)] for axis in axes]
        return [array("f", map(axis.__getitem__, self.used)) for axis in axes]

    @cached_property
    def places(self):
        """Where those are."""
        return list(zip(*self._of_used(self.vertices.place)))

    @cached_property
    def lowest(self):
        """The height of its lowest corner."""
        return columns.ends(*self._of_used(self.vertices.place[1:2]))[0]

    @cached_property
    def even(self):
        """Whether all its corners have a texture corner or none has, and a normal
        likewise. A triangle that lacks one of the three has none."""
        last = columns.ends(self.corners)[1] if self.corners else -1
        return all(not axes or last < len(axes[0])
                   for axes in (self.vertices.texture, self.vertices.facing))

    @cached_property
    def uv_bounds(self):
        """``(u min, u max, v min, v max)`` of its texture corners."""
        return tuple(chain.from_iterable(
            map(columns.ends, self._of_used(self.vertices.texture))))

    def outer(self, yaw, pitch):
        """Those of its places that a framing.Outline of them and others needs."""
        known = self.__dict__.get("_outer")
        if known is None or known[0] != (yaw, pitch):
            known = self._outer = (yaw, pitch), framing.outer(
                self._of_used(self.vertices.place), yaw, pitch)
        return known[1]

    def triangles(self, material, first=0, last=None):
        """``(corners, texture corners or None, material)`` of all, or of a few from *first*
        to *last*."""
        return list(zip(self._by_triangle("points", "place", first, last),
                        self._by_triangle("uvs", "texture", first, last), repeat(material)))

    def normals(self, first=0, last=None):
        """The three normals of each of those, or None."""
        return list(self._by_triangle("normals", "facing", first, last))

    def _by_triangle(self, rows, axes, first, last):
        """*rows*, *axes*: what Vertices calls its values as a list of all and as columns."""
        corners = self.corners
        if last is not None:
            return mesh_corners.some_by_triangle(
                getattr(self.vertices, axes), corners[3 * first:3 * last])
        return mesh_corners.by_triangle(
            getattr(self.vertices, rows), corners[0::3], corners[1::3], corners[2::3])

    def stream(self, tails=None):
        """Its corners as the card reads them, in pieces that follow each other.
        *tails*: the bytes after each corner, or those for each vertex by its number."""
        rows = self.vertices.rows
        if tails is None:
            return [b"".join(map(rows.__getitem__, self.corners))]
        if isinstance(tails, bytes):
            return [tails.join(map(rows.__getitem__, self.corners)), tails]
        whole = {vertex: rows[vertex] + tail for vertex, tail in tails.items()}
        return [b"".join(map(whole.__getitem__, self.corners))]


def _bounds(uvs):
    us, vs = zip(*uvs)
    return min(us), max(us), min(vs), max(vs)


@dataclass
class Block:
    """*count* triangles of one *material* from triangle *start* on: those of
    *primitive*, or without one those written down in *lists*."""
    start: int
    count: int
    material: object
    primitive: Primitive | None
    skin: object = None         # (joints, weights) of all, or by vertex; None without bones
    shift: int = 0              # how much higher its joints' numbers are
    lists: dict = field(default_factory=dict)   # "triangles", "normals" -> written out

    def written(self, kind):
        """Its triangles or their normals (*kind*) as a list."""
        found = self.lists.get(kind)
        if found is None:
            found = self.lists[kind] = (
                self.primitive.triangles(self.material) if kind == "triangles"
                else self.primitive.normals())
        return found

    def uv_bounds(self):
        """``(u min, u max, v min, v max)`` of its texture corners, None without."""
        if self.primitive is not None and self.primitive.even:
            return self.primitive.uv_bounds if self.primitive.vertices.texture else None
        uvs = list(chain.from_iterable(
            filter(None, map(itemgetter(1), self.written("triangles")))))
        return _bounds(uvs) if uvs else None

    def by_record(self):
        """``(joints and weights, places it moves)``, or None where they are not known."""
        if self.primitive is None or self.skin is None or self.shift:
            return None
        if not isinstance(self.skin, dict):
            return [(self.skin, self.primitive.places)]
        points, found = self.primitive.vertices.points, {}
        for vertex, record in self.skin.items():
            found.setdefault(id(record), (record, []))[1].append(points[vertex])
        return list(found.values())

    def stream(self, skinned):
        """Primitive.stream of its corners, with joints and weights when *skinned*;
        None where only the lists can tell."""
        if self.primitive is None or not self.primitive.even or (skinned and self.skin is None):
            return None
        if not skinned:
            return self.primitive.stream()
        if not isinstance(self.skin, dict):
            return self.primitive.stream(self._row(self.skin))
        rows = {id(record): self._row(record) for record in self.skin.values()}
        return self.primitive.stream(
            {vertex: rows[id(record)] for vertex, record in self.skin.items()})

    def _row(self, record):
        joints, weights = record
        return SKIN_ROW.pack(*(joint + self.shift for joint in joints[:4]), *weights[:4])


class Surface:
    """The triangles of a model: primitives and single ones, in blocks."""

    def __init__(self):
        self._starts, self._blocks, self._count = [], [], 0
        self._whole = {}        # "triangles", "normals" -> the list of all

    def __len__(self):
        return self._count

    def add(self, primitive, material, skin=None):
        """Append *primitive*; *skin*: see Block."""
        self._append(Block(self._count, len(primitive), material, primitive, skin))

    def repeat(self, start, shift):
        """Append the block at *start* once more, its joints moved by *shift*."""
        block = self._block_of(start)
        self._append(Block(self._count, block.count, block.material, block.primitive,
                           block.skin, block.shift + shift, block.lists))

    def _append(self, block):
        if block.count:
            self._starts.append(block.start)
            self._blocks.append(block)
            self._count += block.count

    def _block_of(self, number):
        return self._blocks[bisect_right(self._starts, number) - 1]

    def between(self, start, stop):
        """``(block, first, last)`` of what lies between triangle *start* and *stop*."""
        at = max(bisect_right(self._starts, start) - 1, 0)
        while start < stop and at < len(self._blocks):
            block = self._blocks[at]
            last = min(stop, block.start + block.count)
            if last > start:
                yield block, start, last
                start = last
            at += 1

    def view(self, kind):
        """The triangles or their normals: a list once all were asked for, till
        then what looks like one and writes out what is asked for."""
        return self._whole.get(kind) or _View(self, kind)

    def whole(self, kind):
        """The list of all, made at the first call."""
        found = self._whole.get(kind)
        if found is None:
            found = []
            for block in self._blocks:
                found += block.written(kind)
            found = self._whole.setdefault(kind, found)
            for block in self._blocks:
                if block.primitive is not None:     # from now on the list has them
                    block.lists.pop(kind, None)
        return found

    def part(self, kind, start, stop):
        """The list of those from *start* to *stop*."""
        found = self._whole.get(kind)
        if found is not None:
            return found[start:stop]
        found = []
        for block, first, last in self.between(start, stop):
            found += block.written(kind)[first - block.start:last - block.start]
        return found

    def one(self, kind, number):
        found = self._whole.get(kind)
        if found is not None:
            return found[number]
        block, own = self._block_of(number), None
        at, primitive = number - block.start, block.primitive
        if primitive is None or kind in block.lists:
            return block.written(kind)[at]
        # Not the whole mesh for one: a large one stops the picture for 0.05 seconds.
        own = (primitive.triangles(block.material, at, at + 1) if kind == "triangles"
               else primitive.normals(at, at + 1))
        return own[0]

    def replace(self, kind, number, value):
        """Put *value* in the place of triangle *number*, which is of the same material."""
        block = self._block_of(number)
        for other in ("triangles", "normals"):
            block.written(other)
        block.primitive = None
        block.lists[kind][number - block.start] = value

    def append(self, kind, value):
        """Add a single triangle, or the normals of the one added last."""
        if kind == "normals":
            self._blocks[-1].lists[kind].append(value)
            return
        block = self._blocks[-1] if self._blocks else None
        if (block is None or block.primitive is not None or block.material != value[2]
                or block.start + block.count != self._count):
            block = Block(self._count, 0, value[2], None,
                          lists={"triangles": [], "normals": []})
            self._starts.append(block.start)
            self._blocks.append(block)
        block.lists[kind].append(value)
        block.count += 1
        self._count += 1

    def corners_of(self, number):
        """The three points of triangle *number*, without writing out its whole block."""
        block = self._block_of(number)
        if block.primitive is None or "triangles" in block.lists or "triangles" in self._whole:
            return self.one("triangles", number)[0]
        at = number - block.start
        return block.primitive.triangles(block.material, at, at + 1)[0][0]

    def materials(self, numbers):
        """material -> how many of *numbers*, a list in rising order, are of it."""
        found, at = Counter(), 0
        while at < len(numbers):
            block = self._block_of(numbers[at])
            end = bisect_left(numbers, block.start + block.count, at)
            found[block.material] += end - at
            at = end
        return found

    def meshes(self):
        """``[(block, how often it is there)]``: what was repeated once."""
        found = {}
        for block in list(self._blocks):
            whose = id(block.lists if block.primitive is None else block.primitive)
            first, times = found.get((whose, block.material), (block, 0))
            found[whose, block.material] = first, times + 1
        return list(found.values())

    def bare(self, at_once):
        """Its blocks, *at_once* of them at a time, with nothing that was worked out since and
        without bones: what another process needs to ``take`` the same triangles."""
        vertices, primitives = {}, {}
        for some in batches(list(self._blocks), at_once):
            found = []
            for block in some:
                own = block.primitive
                if own is not None and id(own) not in primitives:
                    corners = own.vertices
                    if id(corners) not in vertices:
                        vertices[id(corners)] = Vertices(
                            corners.place, corners.texture, corners.facing)
                    primitives[id(own)] = Primitive(
                        vertices[id(corners)], own.corners, own.left_out)
                found.append(Block(block.start, block.count, block.material, None,
                                   lists=block.lists) if own is None else
                             Block(block.start, block.count, block.material,
                                   primitives[id(own)]))
            yield found

    def take(self, blocks):
        """Append *blocks* that ``bare`` gave."""
        for block in blocks:
            self._append(block)

    def counts(self):
        """material -> how many triangles it has."""
        found = Counter()
        for block in self._blocks:
            found[block.material] += block.count
        return found


class _View(Sequence):
    """The triangles or normals of a Surface, as the list of them would be."""

    __hash__ = None

    def __init__(self, surface, kind):
        self._surface, self._kind = surface, kind

    def __len__(self):
        return len(self._surface)

    def __getitem__(self, index):
        count = len(self._surface)
        if isinstance(index, slice):
            start, stop, step = index.indices(count)
            if step != 1 or stop - start == count:
                return self._surface.whole(self._kind)[index]
            return self._surface.part(self._kind, start, stop)
        if index < 0:
            index += count
        if not 0 <= index < count:
            raise IndexError(index)
        return self._surface.one(self._kind, index)

    def __iter__(self):
        return iter(self._surface.whole(self._kind))

    def __eq__(self, other):
        return self._surface.whole(self._kind) == (
            list(other) if isinstance(other, _View) else other)

    def __setitem__(self, index, value):
        self._surface.replace(self._kind, index, value)

    def append(self, value):
        self._surface.append(self._kind, value)

    def materials(self, numbers):
        """``materials_of`` for *numbers* in rising order."""
        return self._surface.materials(numbers)


def batches(rows, count):
    """Tuples of *count* of *rows*, the last one of what is left."""
    rows = iter(rows)
    while some := tuple(islice(rows, count)):
        yield some


def written_out(model):
    """The triangles of *model* as a plain list, for whoever looks at them one by one."""
    surface = getattr(model, "surface", None)
    return model.triangles if surface is None else surface.whole("triangles")


def between(model, start, stop):
    """``(material, first, last)`` of each stretch of one material between triangle
    *start* and *stop* of *model*."""
    surface = getattr(model, "surface", None)
    if surface is not None:
        for block, first, last in surface.between(start, stop):
            yield block.material, first, last
        return
    for material, group in groupby(map(itemgetter(2), model.triangles[start:stop])):
        first, start = start, start + sum(1 for _triangle in group)
        yield material, first, start


def materials_of(triangles, numbers):
    """material -> how many of *numbers* are of it, the first one's first; *triangles*: those
    of a model, as it gives them or as a list."""
    if not isinstance(triangles, _View):
        return Counter(triangles[number][2] for number in numbers)
    return triangles.materials(sorted(numbers))


def of_material(model, numbers, material):
    """Those of *numbers*, a list in rising order, that are triangles of *material*."""
    found = []
    if numbers:
        for its, first, last in between(model, numbers[0], numbers[-1] + 1):
            if its == material:
                found += numbers[bisect_left(numbers, first):bisect_left(numbers, last)]
    return found


def material_at(model, number):
    """The material of triangle *number*."""
    return next(between(model, number, number + 1))[0]


def lowest_between(model, start, stop):
    """``(material, first, last, height of its lowest corner)``, as ``between``."""
    surface = getattr(model, "surface", None)
    for material, first, last in between(model, start, stop):
        block = surface and next(surface.between(first, last))[0]
        if block and block.primitive and last - first == block.count:
            yield material, first, last, block.primitive.lowest
            continue
        points = chain.from_iterable(map(itemgetter(0), model.triangles[first:last]))
        yield material, first, last, min(map(itemgetter(1), points))
