"""The way of the camera through pieces that hang in the air, searched by rust/effects
(through.rs): Python's own lock is free meanwhile, so the picture goes on. Without the library
flown_through does it."""
from __future__ import annotations

import ctypes
from array import array
from itertools import chain

import rust_breaking
import rust_library

POINTS, REST = 120, 3       # of the way, and what is told after them
NO_LIBRARY = object()


def find(triangles, ground, first, last):
    """``(points, the middle of where it goes through, how near to that it is slower, where the
    most of the pieces are)``; None: there is no way; NO_LIBRARY: that is not known."""
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is None:
        return NO_LIBRARY
    if library.anno_effects_through.argtypes is None:
        there = ctypes.c_void_p
        library.anno_effects_through.argtypes = (
            there, ctypes.c_size_t, ctypes.c_double, there, there, there)
    told = array("d", chain.from_iterable(chain.from_iterable(triangles)))
    ends = array("d", first), array("d", last)
    found = array("d", bytes(24 * (POINTS + REST)))
    done = library.anno_effects_through(
        told.buffer_info()[0], len(told) // 9, ground, *(end.buffer_info()[0] for end in ends),
        found.buffer_info()[0])
    if done == rust_library.REFUSED:
        return None
    if done != rust_library.DONE:
        return NO_LIBRARY
    rows = list(zip(*[iter(found)] * 3))
    middle, (near, _x, _y), heart = rows[POINTS:]
    return rows[:POINTS], middle, near, heart
