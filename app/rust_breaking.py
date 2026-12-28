"""The heavy sums of what breaks and falls in Rust (folder rust/effects): None wherever Python
has to do them itself, so every caller keeps its own way beside it."""
from __future__ import annotations

import ctypes
import functools
from array import array

import rust_library

VERSION = 12
NOTHING = (0.0, 0.0, 0.0)


class _Leaves(ctypes.Structure):
    """See rust/effects/src/film.rs, Leaves."""
    _fields_ = [("at", ctypes.c_double), ("blends", ctypes.c_double),
                ("frames", ctypes.c_double), ("size", ctypes.c_double),
                *((name, ctypes.c_double * 3) for name in ("zero", "offset", "axis", "pivot")),
                ("angle", ctypes.c_double), ("turns", ctypes.c_double)]


class Homes:
    """The middles of the chunks of one piece, as the library reads them, and where its answers
    go."""

    def __init__(self, middles):
        self.middles = [tuple(middle) for middle in middles]
        self._homes = array("d", [value for middle in self.middles for value in middle])
        self._found = array("d", bytes(56 * len(self.middles)))
        self.homes, self.found = (own.buffer_info()[0] for own in (self._homes, self._found))

    def answers(self):
        """``[(way, quaternion, pivot) of each chunk]``"""
        own = self._found
        return [(tuple(own[at:at + 3]), tuple(own[at + 3:at + 7]), middle)
                for at, middle in zip(range(0, len(own), 7), self.middles)]


@functools.cache
def _library():
    library = rust_library.load("effects", VERSION)
    if library is not None:
        # Small calls, many in a picture: Python's lock is kept, or others would get in between.
        library = ctypes.PyDLL(None, handle=library._handle)
        size, there = ctypes.c_size_t, ctypes.c_void_p
        library.anno_effects_poses.argtypes = (
            there, size, size, size, there, size, ctypes.c_double, there, there)
        library.anno_effects_poses.restype = ctypes.c_int32
    return library


def poses(film, frames, first, homes, seconds, leaves):
    """collisions.Collisions.poses of the piece with those *homes*, the first of whose chunks is
    the body *first* of the rigid_bodies.Film *film* with *frames* pictures a second. *leaves*:
    ``(at, blends, size, zero, offset, turn)``."""
    library = _library()
    if library is None:
        return None
    at, blends, size, zero, offset, turn = leaves
    spin, angle = turn or (None, 0.0)
    own = _Leaves(at, blends, frames, size, tuple(zero), tuple(offset),
                  tuple(spin.axis) if turn else NOTHING, tuple(spin.pivot) if turn else NOTHING,
                  angle, float(bool(turn)))
    where, floats = film.data.buffer_info()
    done = library.anno_effects_poses(where, floats, film.count, first, homes.homes,
                                      len(homes.middles), seconds, ctypes.addressof(own),
                                      homes.found)
    return homes.answers() if done == rust_library.DONE else None
