"""The rows from which the card knows where each piece is, written by rust/crowd (rows.rs).

gl_exploded says what they mean and writes them itself where the library is missing: here is
only what stands between the two.
"""
from __future__ import annotations

import ctypes
from array import array
from functools import cache, partial
from itertools import accumulate, chain

import joined_triangles
import rust_library

_WHOLE = 0xFFFFFFFF             # rows.rs: no chunk, but the piece itself


class _Drawing(ctypes.Structure):
    _fields_ = [("story", ctypes.c_uint32), ("piece", ctypes.c_uint32),
                ("number", ctypes.c_uint32), ("chunk", ctypes.c_uint32),
                ("low", ctypes.c_double), ("high", ctypes.c_double)]


class _Moved(ctypes.Structure):
    _fields_ = [("way", ctypes.c_double * 3), ("gone", ctypes.c_double),
                ("number", ctypes.c_uint32)]


class _Rider(ctypes.Structure):
    _fields_ = [("number", ctypes.c_uint32), ("chunk", ctypes.c_uint32)]


# What rows.rs reads as lists, each with its length: as many entries as it says there.
_LISTS = ("offsets", "faded", "hosts", "turned", "turns", "uncut", "drawings", "chunks", "grids",
          "parts", "moved", "riders", "alone", "gone")


class _List(ctypes.Structure):
    _fields_ = [("at", ctypes.c_void_p), ("count", ctypes.c_size_t)]


_NOTHING = dict.fromkeys(
    ("offsets", "faded", "turned", "gone", "turns", "moved"), (None, _List()))


class _Told(ctypes.Structure):
    _fields_ = [*((name, _List) for name in _LISTS), ("far", ctypes.c_double),
                ("uncut_row", ctypes.c_double), ("cells", ctypes.c_double)]


class PieceRows:
    """Writes the rows of *split*. *entries*: what the drawings of a piece show (shards.entries);
    *grid_of*: the row of the cells of a broken piece; *far*, *uncut_row*, *cells*: see rows.rs."""

    def __init__(self, split, entries, grid_of, far, uncut_row, cells):
        self.split, self._entries, self._grid_of, self._far = split, entries, grid_of, far
        self._numbers = far, uncut_row, cells
        things = getattr(split, "things", None)
        self._hosts = array("I", things.hosts if things else ())
        self._drawn = None, None    # ((what is broken, into how many), what follows)

    def write(self, explosion, textures):
        """Fill *textures*, float arrays of the same length, one for each drawing. False: they
        may not be used."""
        broken, motion = getattr(explosion, "shards", None), getattr(explosion, "in_rust", None)
        parts = broken.parts if broken is not None else {}
        broken = broken if parts else None
        if self._drawn[0] != (broken, parts):
            self._drawn = (broken, parts), self._drawn_of(broken, parts)
        drawings, grids, riders = self._drawn[1]
        lists = _NOTHING if motion is not None else self._moves_of(explosion)
        lists = {
            **lists, "hosts": _numbers(self._hosts),
            "uncut": _numbers(getattr(getattr(explosion, "flight", None), "uncut", ())),
            "drawings": drawings, "grids": grids, "parts": _numbers(parts.values()),
            "chunks": _rows_of(10, () if broken is None or motion is not None else
                               chain.from_iterable(chain.from_iterable(broken.poses.values()))),
            "riders": riders,
            "alone": _numbers(explosion.shown_things)}
        told = _Told(*(lists[name][1] for name in _LISTS), *self._numbers)
        write = compiled().anno_crowd_rows
        if motion is not None:
            write = partial(compiled().anno_crowd_motion_rows, ctypes.c_void_p(motion))
        return write(
            ctypes.byref(told),
            (ctypes.c_void_p * len(textures))(*(own.buffer_info()[0] for own in textures)),
            ctypes.c_size_t(len(textures)), ctypes.c_size_t(len(textures[0]))
        ) == rust_library.DONE

    @staticmethod
    def _moves_of(explosion):
        """What rust/crowd has itself while it moves the pieces (moving_pieces)."""
        share, turns = getattr(explosion, "things_faded", {}), getattr(explosion, "turns", {})
        return {
            "offsets": _rows_of(3, explosion.offsets), "faded": _rows_of(1, [explosion.faded]),
            "turned": _numbers(turns), "gone": _numbers(getattr(explosion, "hidden", ())),
            "turns": _rows_of(7, ((*spin.axis, angle, *spin.pivot)
                                  for spin, angle in turns.values())),
            "moved": _structures(_Moved, [(tuple(way), share.get(number, 0.0), number)
                                          for number, way in explosion.things_moved.items()])}

    def _drawn_of(self, broken, parts):
        """``(the drawings of all pieces, the cells of the broken ones, which small things
        stand on their chunks)``: the same until something else breaks."""
        first_chunk = dict(zip(parts, accumulate(parts.values(), initial=0)))
        drawings = [
            (story, piece, number, _WHOLE if chunk is None else first_chunk[number] + chunk,
             max(-self._far, low), min(self._far, high))
            for piece in range(len(self.split.boxes))
            for story, (number, chunk, low, high) in enumerate(
                self._entries(self.split, broken, piece))]
        grids = [self._grid_of(broken.cells[number]) for number in parts]
        riders = [(number, first_chunk[piece] + chunk) for number, (piece, chunk) in (
            broken.things.items() if parts else ()) if chunk < parts.get(piece, 0)]
        return _structures(_Drawing, drawings), _rows_of(8, grids), _structures(_Rider, riders)


@cache
def compiled():
    """rust/crowd, None without it. The call keeps Python's lock: it takes microseconds, and
    another thread could otherwise make the picture wait."""
    library = joined_triangles.compiled()
    return None if library is None else ctypes.PyDLL(library._name, handle=library._handle)


# Each gives what holds the memory and the _List that points to it.
def _rows_of(width, rows):
    values = array("d", chain.from_iterable(rows))
    return values, _List(values.buffer_info()[0], len(values) // width)


def _numbers(values):
    values = array("I", values)
    return values, _List(*values.buffer_info())


def _structures(kind, rows):
    values = (kind * len(rows))(*rows)
    return values, _List(ctypes.addressof(values), len(rows))
