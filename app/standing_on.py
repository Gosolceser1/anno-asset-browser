"""What people stand on: the surface right below them.

The pieces of a large building lie in each other's boxes, so the nearest box does not tell
whether a spectator sits on the stands or hangs under the awning above.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from bisect import bisect_left
from itertools import chain

import joined_triangles
import rust_library

STRIPS = 2048           # that the places are sorted into, across the building


def within(footprints, places):
    """Whether each of *places* lies in the *footprints*, triangles of ``(x, z)``."""
    flat = [(tuple((x, 0.0, z) for x, z in corners),) for corners in footprints]
    return [hit is not None for hit in below(
        flat, [(0, len(flat))], [(x, 0.0, z) for x, _y, z in places])]


def under(model, runs, places):
    """``below`` in *runs* of the triangles of *model*, by rust/crowd (ground.rs) if it can."""
    found = _compiled(model, runs, places)
    return below(model.triangles, runs, places) if found is None else found


def _compiled(model, runs, places):
    library = joined_triangles.compiled()
    surface = getattr(model, "surface", None)
    if library is None or surface is None:
        return None
    kept = []               # the lists that the library reads
    stretches = joined_triangles.stretches_of(
        surface, [(run[0], run[1], None) for run in runs], kept)
    if stretches is None:
        return None
    count, given = len(places), array("d", chain.from_iterable(places))
    numbers, heights = array("I", bytes(4 * count)), array("d", bytes(8 * count))
    done = library.anno_crowd_below(
        (joined_triangles.Stretch * len(stretches))(*stretches), ctypes.c_size_t(len(stretches)),
        ctypes.c_void_p(given.buffer_info()[0]), ctypes.c_size_t(count),
        ctypes.c_size_t(STRIPS), ctypes.c_void_p(numbers.buffer_info()[0]),
        ctypes.c_void_p(heights.buffer_info()[0]))
    if done != rust_library.DONE:
        return None
    return [None if height == -math.inf else (number, height)
            for number, height in zip(numbers, heights)]


def below(triangles, runs, places):
    """For each of *places* ``(x, height, z)`` the ``(number of the triangle, its height
    there)`` of the highest surface that is not above it, None without one. *runs*:
    ``(first, count, ...)`` of the *triangles* to look at."""
    found, heights = [None] * len(places), [-math.inf] * len(places)
    if not places:
        return found
    left, right = min(x for x, _y, _z in places), max(x for x, _y, _z in places)
    near, far = min(z for _x, _y, z in places), max(z for _x, _y, z in places)
    highest, per = max(y for _x, y, _z in places), STRIPS / (right - left or 1.0)
    strips = [[] for _strip in range(STRIPS + 1)]
    for place, (x, y, z) in enumerate(places):
        strips[int((x - left) * per)].append((z, x, y, place))
    for strip in strips:
        strip.sort()
    deep = [[z for z, *_more in strip] for strip in strips]
    for start, count, *_more in runs:
        # Written out: a wonder has two million triangles.
        for number, (corners, *_look) in enumerate(triangles[start:start + count], start):
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = corners
            low, high = (ax, bx) if ax < bx else (bx, ax)
            low, high = cx if cx < low else low, cx if cx > high else high
            front, back = (az, bz) if az < bz else (bz, az)
            front, back = cz if cz < front else front, cz if cz > back else back
            if high < left or low > right or back < near or front > far:
                continue
            for strip in range(int((low - left) * per) if low > left else 0,
                               (int((high - left) * per) if high < right else STRIPS) + 1):
                own = deep[strip]
                at = bisect_left(own, front)
                while at < len(own) and own[at] <= back:
                    z, x, top, place = strips[strip][at]
                    at += 1
                    twice = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz)
                    if not twice:           # upright
                        continue
                    one = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / twice
                    two = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / twice
                    if one >= 0.0 and two >= 0.0 and one + two <= 1.0:
                        height = one * ay + two * by + (1.0 - one - two) * cy
                        if heights[place] < height <= top:
                            heights[place], found[place] = height, (number, height)
    return found
