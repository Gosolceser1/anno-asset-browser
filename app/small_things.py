"""The small things of a model, each with a number of its own: a basket on a wall.

A piece of the exploded view is something large, and the small things beside it go
with it. They are numbered after the pieces, so that a click can mean one of them
and they can come off their piece. The sizes are the viewer's choice, not game rules.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from dataclasses import dataclass, field
from itertools import chain, compress, count, islice, pairwise
from operator import ne

import joined_triangles
import rust_library
from exploded_layout import box_around

LEAST = 0.005           # of the part's diagonal: a smaller bit stays with its piece
MOST = 6000             # things of one model; the largest get a number
WOVEN = 0.1             # of the part's diagonal: larger bits stay the pieces that they are
ALIKE = 0.4             # of the larger one's diagonal: such bits can be one thing
SHARED = 0.5            # of the smaller one's room: they are one (a basket and its inside)
THICK = 0.01            # of the larger one's diagonal: so thick even flat ones are
WAY_OFF = 0.2           # of the piece's diagonal: how far its things come off it
NUMBERS = (1 << 16) - 2     # the picking has two bytes for a piece or a thing


@dataclass
class Things:
    """*numbers*: the piece or thing of each triangle; *first*: the number of the
    first thing; *hosts*: the piece each goes with; *boxes*: where each is; *meshes*:
    a thing that is another one drawn again, on another piece -> that one."""
    numbers: array
    first: int
    hosts: list = field(default_factory=list)
    boxes: list = field(default_factory=list)
    meshes: dict = field(default_factory=dict)
    _ranges: dict = field(default=None, repr=False, compare=False)

    def is_one(self, number):
        return number is not None and number >= self.first

    def piece_of(self, number):
        """The piece that *number*, a piece or a thing, belongs to."""
        return self.hosts[number - self.first] if self.is_one(number) else number

    def box_of(self, number):
        return self.boxes[number - self.first]

    def reaches(self, boxes):
        """The *boxes* of the pieces, each around all the things on it too."""
        own = [[box] for box in boxes]
        for host, box in zip(self.hosts, self.boxes):
            own[host].append(box)
        return list(map(box_around, own))

    def on(self, piece):
        """The numbers of the things on *piece*."""
        return [self.first + place for place, host in enumerate(self.hosts) if host == piece]

    def triangles_of(self, number):
        if self._ranges is None:    # of millions of triangles: once for all things
            self._ranges = {}
            changes = compress(count(1), map(ne, islice(self.numbers, 1, None), self.numbers))
            for start, stop in pairwise((0, *changes, len(self.numbers))):
                self._ranges.setdefault(self.numbers[start], []).append(range(start, stop))
        return [*chain.from_iterable(self._ranges.get(self.mesh_of(number), ()))]

    def mesh_of(self, number):
        """The thing that has the triangles of *number*."""
        return self.meshes.get(number, number)

    def on_each(self, number, boxes):
        """The thing *number* is drawn on several pieces: piece -> its number there, that of
        the piece where there is none left. *boxes*: piece -> its box there."""
        found = {}
        for piece, box in boxes.items():
            found[piece] = piece
            if piece == self.piece_of(number):
                found[piece] = number
            elif self.is_one(number) and self.first + len(self.hosts) < NUMBERS:
                found[piece] = self.first + len(self.hosts)
                self.meshes[found[piece]] = number
                self.hosts.append(piece)
                self.boxes.append(box)
        return found


def number(piece_of, pieces, *found):
    """The Things in the lists *found* of ``(box, triangles, piece)``, those in the first
    list before the others; *piece_of* has the piece of each triangle, of which there are
    *pieces*."""
    things = Things(array(piece_of.typecode, piece_of), pieces)
    room = min(MOST, NUMBERS - pieces)
    in_turn = chain.from_iterable(
        sorted(own, key=lambda one: -one[0].diagonal) for own in found)
    for box, triangles, piece in islice(in_turn, max(0, room)):
        for triangle in triangles:
            things.numbers[triangle] = pieces + len(things.hosts)
        things.hosts.append(piece)
        things.boxes.append(box)
    return things


def joined(bits):
    """*bits*, ``(box, triangles)`` on one piece, with those in one that share
    their room: a basket is woven from several."""
    bits = sorted(bits, key=lambda bit: bit[0].low[0])
    boxes, groups = [box for box, _triangles in bits], {}
    for group, bit in zip(_groups_compiled(boxes) or _groups(boxes), bits):
        groups.setdefault(group, []).append(bit)
    return [(box_around(box for box, _own in own), [one for _box, more in own for one in more])
            for own in groups.values()]


def _groups_compiled(boxes):
    """_groups by rust/crowd (woven.rs), None where it cannot."""
    library = joined_triangles.compiled()
    if library is None or not boxes:
        return None
    ends = array("d", chain.from_iterable((*box.low, *box.high) for box in boxes))
    diagonals = array("d", (box.diagonal for box in boxes))
    rule, found = array("d", (ALIKE, SHARED, THICK)), array("I", bytes(4 * len(boxes)))
    done = library.anno_crowd_woven(
        ctypes.c_void_p(ends.buffer_info()[0]), ctypes.c_void_p(diagonals.buffer_info()[0]),
        ctypes.c_size_t(len(boxes)), ctypes.c_void_p(rule.buffer_info()[0]),
        ctypes.c_void_p(found.buffer_info()[0]))
    return found if done == rust_library.DONE else None


def _groups(boxes):
    """For each of *boxes*, in the order of their lowest x, the number of one that it is one
    with, the same for all of these."""
    parent = list(range(len(boxes)))

    def root(one):
        while parent[one] != one:
            parent[one] = parent[parent[one]]
            one = parent[one]
        return one

    open_ones = []              # (its number, box, diagonal, low and high y and z)
    for place, box in enumerate(boxes):
        size, left = box.diagonal, box.low[0]
        (_x, low, near), (_x, high, far) = box.low, box.high
        open_ones = [one for one in open_ones if one[1].high[0] >= left]
        for other, its, across, bottom, front, top, back in open_ones:
            # Most pairs, of which a part can have millions, are too unlike or too far apart.
            large = across if across > size else size
            thick = THICK * large
            if large and (
                    across < ALIKE * large or size < ALIKE * large
                    or bottom - high >= thick or low - top >= thick
                    or front - far >= thick or near - back >= thick):
                continue
            if _are_one(box, its):
                parent[root(place)] = root(other)
        open_ones.append((place, box, size, low, near, high, far))
    return list(map(root, range(len(boxes))))


def _are_one(one, two):
    small, large = sorted((one, two), key=lambda box: box.diagonal)
    if small.diagonal < ALIKE * large.diagonal:
        return False
    thick = THICK * large.diagonal
    both = own = 1.0
    for a, b, c, d in zip(small.low, small.high, large.low, large.high):
        both *= max(0.0, min(b, d) - max(a, c) + thick)
        own *= b - a + thick
    return both >= SHARED * own


def ways_off(things, piece, box):
    """thing -> its way off *piece*, which is in *box*: out through the side it is
    nearest to, all equally far, so that they keep their places among each other."""
    length = WAY_OFF * box.diagonal
    found = {}
    for one in things.on(piece):
        away = [(at - middle) / max(half, 1e-6) for at, middle, half in zip(
            things.box_of(one).middle, box.middle,
            ((high - low) * 0.5 for low, high in zip(box.low, box.high)))]
        away[1] = max(0.0, away[1])             # nothing goes down into the ground
        axis = max(range(3), key=lambda number: abs(away[number]))
        found[one] = tuple(math.copysign(length, away[axis]) if number == axis else 0.0
                           for number in range(3))
    return found
