"""Where all chunks of the pieces that break are, worked out by rust/effects (chunks.rs) in one call
a picture; without the library shards.Shards does it, chunk by chunk."""
from __future__ import annotations

import ctypes
import math
from array import array

import rust_breaking
import rust_library

PLACE, ROW = 11, 7      # numbers for where a piece is (rust_flight.EACH), and for a chunk


def _library():
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is not None and library.anno_effects_shards_at.argtypes is None:
        size, there = ctypes.c_size_t, ctypes.c_void_p
        library.anno_effects_shards_new.argtypes = there, size, ctypes.POINTER(there)
        library.anno_effects_shards_at.argtypes = there, ctypes.c_double, there, size, there, size
        library.anno_effects_shards_free.argtypes = there,
        library.anno_effects_shards_free.restype = None
    return library


class Chunks:
    """Those of all *cells* (number of a piece -> its shards.Cells) with the shards.Breaks
    *breaks* and the *boxes* of the pieces, in a scene so large (*size*)."""

    def __init__(self, library, cells, breaks, boxes, size):
        self._library, self._where = library, ctypes.c_void_p()
        self._cells = {number: [own.box(chunk).middle for chunk in range(len(own))]
                       for number, own in cells.items()}
        told = array("d", (size, len(cells)))
        for number, own in cells.items():
            told.extend((*boxes[number].low, *boxes[number].high, *own.step, own.seed, *own.count))
            told.extend(math.nan if value is None else value for value in breaks[number])
        self._rows = array("d", bytes(8 * PLACE * len(cells)))
        self._many = sum(map(len, self._cells.values()))
        self._found = array("d", bytes(8 * ROW * self._many))
        self.made = library.anno_effects_shards_new(
            told.buffer_info()[0], len(told), ctypes.byref(self._where)) == rust_library.DONE

    def __del__(self):
        self._library.anno_effects_shards_free(self._where)

    def at(self, now, offsets, turns, wanted):
        """``{number: [(way, quaternion, pivot) of each chunk]}`` of those *wanted* at the second
        *now* of the show; *offsets* and *turns* of the pieces then. None when it cannot."""
        rows = self._rows
        for start, number in zip(range(0, len(rows), PLACE), self._cells):
            spin, angle = turns.get(number) or (None, 0.0)
            rows[start:start + PLACE] = array("d", (
                *offsets[number], 0.0, angle, *(spin.axis if spin else (0.0,) * 3),
                *(spin.pivot if spin else (0.0,) * 3)))
        if self._library.anno_effects_shards_at(
                self._where, now, rows.buffer_info()[0], len(self._cells),
                self._found.buffer_info()[0], self._many) != rust_library.DONE:
            return None
        own, found, start = self._found.tolist(), {}, 0
        for number, middles in self._cells.items():
            if number in wanted:
                found[number] = [(tuple(own[at:at + 3]), tuple(own[at + 3:at + 7]), middle)
                                 for at, middle in zip(range(start, len(own), ROW), middles)]
            start += ROW * len(middles)
        return found


def chunks_of(cells, breaks, boxes, size):
    """The Chunks, None without the library or when it refuses."""
    library = _library() if cells else None
    found = library and Chunks(library, cells, breaks, boxes, size)
    return found if found and found.made else None
