"""Where all clouds of dust are at a moment, worked out by rust/effects (billows.rs) in one call for
all of them; without the library billows.now does it, one by one."""
from __future__ import annotations

import ctypes
from array import array

import billows
import rust_breaking
import rust_library

_told = [None, None]        # the clouds that were told last, and what _tell made of them
ROW = 7                 # numbers for a cloud: place, size, thick, turn, tall


def _library():
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is not None and library.anno_effects_billows.argtypes is None:
        size, there = ctypes.c_size_t, ctypes.c_void_p
        library.anno_effects_billows.argtypes = (
            there, size, size, there, size, ctypes.c_double, there, there)
    return library


def now(puffs, clock, wind):
    """What billows.now gives for each of *puffs*."""
    library = _library() if puffs else None
    if library is not None:
        found = _all(library, puffs, clock, wind)
        if found is not None:
            return found
    return [billows.now(puff, clock, wind) for puff in puffs]


def _all(library, puffs, clock, wind):
    if _told[0] != puffs:       # others than in the last picture
        _told[:] = list(puffs), _tell(puffs)
    if _told[1] is None:
        return None
    rows, courses, moments, told = _told[1]
    blows, found = array("d", wind), array("d", bytes(8 * ROW * len(puffs)))
    if library.anno_effects_billows(
            rows.buffer_info()[0], courses, moments, told.buffer_info()[0],
            len(puffs), clock, blows.buffer_info()[0], found.buffer_info()[0]) != rust_library.DONE:
        return None
    own = found.tolist()
    return [(tuple(own[at:at + 3]), *own[at + 3:at + ROW]) if own[at + 3] > 0.0 else None
            for at in range(0, len(own), ROW)]


def _tell(puffs):
    """``(the moments of all courses, how many courses, moments of each, the clouds)``, None when
    they have not all as many moments."""
    courses = {id(puff.course): puff.course for puff in puffs}
    place = {own: number for number, own in enumerate(courses)}
    moments = {len(course.out) for course in courses.values()}
    if len(moments) != 1:
        return None
    rows = array("d", (value for course in courses.values() for moment in zip(
        course.out, course.up, course.size, course.thick) for value in moment))
    told = array("d")
    for puff in puffs:
        told.extend((*puff.place, *puff.out, puff.size, puff.starts, puff.lasts, puff.thick,
                     puff.turn, puff.sinks, puff.mounts, puff.climbs, puff.goes,
                     place[id(puff.course)]))
    return rows, len(courses), moments.pop(), told
