"""Two ways of the film camera, worked out by rust/effects: behind a shell (shell_ride.rs) and
into a building that is open from above (inside.rs). Without the library shell_ride and
inside_flight do it."""
from __future__ import annotations

import ctypes
from array import array

import rust_breaking
import rust_library


def _library():
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is not None and library.anno_effects_shell_ride.argtypes is None:
        size, number, there = ctypes.c_size_t, ctypes.c_double, ctypes.c_void_p
        library.anno_effects_shell_ride.argtypes = there, size, number, there, number, there
        library.anno_effects_inside_new.argtypes = (
            there, size, there, size, there, ctypes.c_int32, ctypes.POINTER(there), there)
        library.anno_effects_inside_at.argtypes = there, number, there
        library.anno_effects_inside_free.argtypes = there,
        library.anno_effects_inside_free.restype = None
    return library


class Ride:
    """The camera behind a shell, *told* in the numbers that shell_ride.rs reads."""

    def __init__(self, told):
        self._told = array("d", told)

    def at(self, seconds, last, ends):
        """See shell_ride.Ride.at; None without the library."""
        library = _library()
        if library is None:
            return None
        whole, found = array("d", (*last[0], *last[1])), array("d", bytes(48))
        if library.anno_effects_shell_ride(
                self._told.buffer_info()[0], len(self._told), seconds, whole.buffer_info()[0],
                ends, found.buffer_info()[0]) != rust_library.DONE:
            return None
        return tuple(found[:3]), tuple(found[3:])


class Inside:
    """The way through a room, see inside_flight.Inside."""

    def __init__(self, library, where, seconds):
        self._library, self._where, self.seconds = library, where, seconds

    def __del__(self):
        self._library.anno_effects_inside_free(self._where)

    def at(self, share):
        found = array("d", bytes(48))
        self._library.anno_effects_inside_at(self._where, share, found.buffer_info()[0])
        return tuple(found[:3]), *found[3:]


def inside(room, first, last, sees=None):
    """The Inside of that open_middle.Room; None without the library, or without its map."""
    library, there = _library(), getattr(room, "map", None)
    if library is None or there is None:
        return None
    told = array("d", (*room.middle, *room.axis, room.floor_long, room.floor_wide, room.rim_long,
                       room.rim_wide, room.floor, room.rim, room.lane, there.low[0], there.low[2],
                       there.size, there.wide, there.deep))
    heights = array("d", (-float("inf") if high is None else high for high in there.heights))
    ends = array("d", (value for point in (first, last, *(sees or (first, last)))
                       for value in point))
    where, seconds = ctypes.c_void_p(), ctypes.c_double()
    if library.anno_effects_inside_new(
            told.buffer_info()[0], len(told), heights.buffer_info()[0], len(heights),
            ends.buffer_info()[0], sees is not None, ctypes.byref(where),
            ctypes.byref(seconds)) != rust_library.DONE:
        return None
    return Inside(library, where, seconds.value)
