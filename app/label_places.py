"""The places of the names beside an open exploded view, found by rust/crowd (labels.rs).

What can have a name is told when it changes: another part open alone, another way to open it,
something hidden. A picture is then one call with the camera and where the pieces are. The
rules are those of exploded_labels, which does the same without the library.
"""
from __future__ import annotations

import ctypes
import math
import struct
import weakref
from array import array
from functools import cache
from itertools import chain

import piece_rows
import rust_library

_NO_TEXT = 0xffffffff
_ITEM, _UNIT = struct.Struct("<2dIiIi9I4x"), struct.Struct("<6d2I")
_NAMED = struct.Struct("<8dI4x")
_NOTHING = (math.nan,) * 6


class _List(ctypes.Structure):
    _fields_ = [("at", ctypes.c_void_p), ("count", ctypes.c_size_t)]


class _Items(ctypes.Structure):
    _fields_ = [*((name, _List) for name in (
        "items", "units", "pieces", "boxes", "reaches", "places", "points")),
                ("group", ctypes.c_uint32), ("floors", ctypes.c_uint32)]


class _Picture(ctypes.Structure):
    _fields_ = [("projection", ctypes.c_double * 16), ("view", ctypes.c_double * 16),
                ("size", ctypes.c_double * 2), ("taken", ctypes.c_double * 2),
                ("now", ctypes.c_double), ("offsets", _List), ("goal", _List),
                ("given", _List), ("boxed", ctypes.c_uint32)]


class _Answer(ctypes.Structure):
    _fields_ = [("names", _List), ("moving", ctypes.c_uint32)]


@cache
def _library():
    library = piece_rows.compiled()
    if library is not None:
        library.anno_crowd_labels.restype = ctypes.c_void_p
        library.anno_crowd_labels_free.argtypes = ctypes.c_void_p,
        library.anno_crowd_labels_free.restype = None
    return library


def made():
    """A LabelPlaces, None without the library."""
    return None if _library() is None else LabelPlaces()


class LabelPlaces:
    """The names of one viewer. ``tell`` it what can have one, then ``arrange`` each picture."""

    def __init__(self):
        self._labels = ctypes.c_void_p(_library().anno_crowd_labels())
        weakref.finalize(self, _library().anno_crowd_labels_free, self._labels)
        self._group = None, 0       # how the parts are grouped, how often that changed
        self._goal = None, None     # the list that was asked for last, and as it goes over

    def tell(self, explosion, items, points):
        """*items*: ``(key, tag, text number or None, land or None, whether it comes first,
        whether it has a name in any case)`` of what can have a name, *points*: of each piece
        the places on its surface (surface_points)."""
        way, split = explosion.way, explosion.split
        group, staying = way.group, explosion._staying
        if self._group[0] is not group:
            self._group = group, self._group[1] + 1
        rows, units, pieces = bytearray(), bytearray(), array("I")

        def some(numbers):
            first = len(pieces)
            pieces.extend(numbers)
            return first, len(numbers)
        for (part, unit), tag, text, land, first, always in items:
            whole, start = explosion.pieces_of(part, unit), len(units) // _UNIT.size
            for number in range(len(group.units[part])) if unit is None else (unit,):
                box = group.boxes[part][number]
                units += _UNIT.pack(*box.low, *box.high, *some(staying(group.units[part][number])))
            rows += _ITEM.pack(
                *tag.size, part, -1 if unit is None else unit, _NO_TEXT if text is None else text,
                -1 if land is None else land, start, len(units) // _UNIT.size - start,
                *some(staying(whole)), *some(whole), first, always,
                way.by_floor and unit is not None)
        places, spread, first = array("I"), array("d"), 0
        for own in points or ():
            places.extend((first, len(own)))
            spread.extend(chain.from_iterable(own))
            first += len(own)
        lists = [(array("B", rows), _ITEM.size), (array("B", units), _UNIT.size), (pieces, 1),
                 (_flat(split.boxes), 6), (_flat(split.reaches), 6), (places, 2), (spread, 3)]
        self._done(_library().anno_crowd_labels_items(self._labels, ctypes.byref(_Items(
            *(_told(*each) for each in lists), self._group[1], bool(way.floors)))))

    def arrange(self, camera, size, taken, now, explosion, given=None):
        """Of each name of this picture ``(the number of its item, (left, top), its line)``, and
        whether they are still on their way. *camera*: the projection and the view; *given*: of
        each item its four boxes, see labels.rs, instead of those that follow from where the
        pieces of *explosion* are."""
        goal = explosion.goal()
        if self._goal[0] is not goal:
            self._goal = goal, array("d", chain.from_iterable(goal))
        offsets = array("d", chain.from_iterable(explosion.offsets))
        boxes = _flat(chain.from_iterable(given or ()))
        told, answer = _Picture(
            tuple(camera[0]), tuple(camera[1]), tuple(size), tuple(taken), now, _told(offsets, 3),
            _told(self._goal[1], 3), _told(boxes, 24), bool(explosion.shown_things)), _Answer()
        self._done(_library().anno_crowd_labels_arrange(
            self._labels, ctypes.byref(told), ctypes.byref(answer)))
        rows = ctypes.string_at(answer.names.at, answer.names.count * _NAMED.size)
        return ([(number, (int(left), int(top)), (tuple(line[:3]), tuple(line[3:])))
                 for left, top, *line, number in _NAMED.iter_unpack(rows)], bool(answer.moving))

    @staticmethod
    def _done(told):
        if told != rust_library.DONE:
            raise RuntimeError(f"anno_crowd said {told}")


def _told(values, each):
    """Points to *values*, *each* of them for one of the list: they have to stay until the call
    is over."""
    at, count = values.buffer_info()
    return _List(at, count // each)


def _flat(boxes):
    return array("d", chain.from_iterable(
        _NOTHING if box is None else (*box.low, *box.high) for box in boxes))
