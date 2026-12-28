"""Some triangles of a model, for what story_cuts and model_parts ask about all of them.

``of`` lets rust/crowd (faces.rs) look at them where the model has them as meshes; Listed does
the same in Python. Both give the same numbers: the rules that use them are not here.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from itertools import batched, chain

import joined_triangles
import rust_library

_ENDS, _BETWEEN, _ABOVE, _SHAPES, _SIZES, _LEVEL_EDGES, _AREAS, _CROSSINGS, _NEAREST = (
    range(9))           # faces.rs, ask


def of(model, numbers):
    """The triangles *numbers* of *model*, in this order."""
    return _in_the_library(model, numbers) or Listed(
        [model.triangles[number][0] for number in numbers])


def on_texture(model, numbers):
    """The same triangles as they lie on their texture, at ``(u, v, 0)``; None where the
    library cannot tell."""
    kept = []

    def flat(vertices):
        axes = vertices.texture
        if len(axes) != 2:
            return ()
        kept.append(array("f", bytes(4 * len(axes[0]))))
        return *axes, kept[-1]

    return _in_the_library(model, numbers, flat)


def facing(corners):
    """(the upward share of a triangle's normal, its area)."""
    (a, b, c), (d, e, f), (g, h, i) = corners
    d, e, f, g, h, i = d - a, e - b, f - c, g - a, h - b, i - c
    x, y, z = e * i - f * h, f * g - d * i, d * h - e * g
    length = math.sqrt(x * x + y * y + z * z)
    return (y / length, length / 2.0) if length else (0.0, 0.0)


class Listed:
    """*triangles*: the three corners of each."""

    def __init__(self, triangles):
        self._all = triangles

    def __len__(self):
        return len(self._all)

    def ends(self):
        """``((lowest x, y, z), (highest))`` of all corners, None without any."""
        return _ends(self._all)

    def between(self, low, high):
        """The same of those that reach below *high* and above *low*."""
        return _ends([corners for corners in self._all
                      if min(point[1] for point in corners) < high
                      and max(point[1] for point in corners) > low])

    def above(self, under):
        """The same of those that lie above *under*."""
        return _ends([corners for corners in self._all
                      if min(point[1] for point in corners) >= under])

    def shapes(self, low, height, steps, level, upright):
        """``(area of the walls, {step: (area that looks down, that looks up, (low x, low z),
        (high x, high z))} of the level faces, [(lowest, highest, area)] of the slopes)``: a
        step is one of *steps* from *low* over *height*; at least *level* of the normal of a
        level face goes up or down, and at most *upright* of a wall's."""
        flats, slopes, walls = {}, [], 0.0
        for corners in self._all:
            upward, area = facing(corners)
            if area <= 0.0:
                continue
            if abs(upward) >= level:
                middle = (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0
                entry = flats.setdefault(int((middle - low) / height * steps), [
                    0.0, 0.0, math.inf, math.inf, -math.inf, -math.inf])
                entry[upward > 0.0] += area
                for x, _y, z in corners:
                    entry[2:] = (min(entry[2], x), min(entry[3], z),
                                 max(entry[4], x), max(entry[5], z))
            elif abs(upward) <= upright:
                walls += area
            elif upward > 0.0:
                levels = [corner[1] for corner in corners]
                slopes.append((min(levels), max(levels), area))
        return walls, {step: _flat(entry) for step, entry in flats.items()}, slopes

    def sizes(self, every, ground, band):
        """number of a *band* above the *ground* -> how wide and deep those are that go
        through it, of one of *every* so many."""
        found = {}
        for corners in self._all[::every]:
            (a, d, g), (b, e, h), (c, f, i) = corners
            ends = min(a, b, c), max(a, b, c), min(g, h, i), max(g, h, i)
            for number in range(max(0, int((min(d, e, f) - ground) // band)),
                                int((max(d, e, f) - ground) // band) + 1):
                low, high, near, far = found.get(number, ends)
                found[number] = (min(low, ends[0]), max(high, ends[1]),
                                 min(near, ends[2]), max(far, ends[3]))
        return {number: (high - low, far - near)
                for number, (low, high, near, far) in found.items()}

    def level_edges(self, every, ground, step):
        """step -> how long the level edges are at this height, and from where to where they
        reach, ``(length, low x, high x, low z, high z)``, of one of *every* so many."""
        found = {}
        for corners in self._all[::every]:
            for (a, low, b), (c, high, d) in zip(corners, (*corners[1:], corners[0])):
                if abs(high - low) < 0.5 * step:
                    entry = found.setdefault(int((low - ground) / step),
                                             [0.0, math.inf, -math.inf, math.inf, -math.inf])
                    across, along = c - a, d - b
                    entry[0] += math.sqrt(across * across + along * along)
                    entry[1:] = (min(entry[1], a, c), max(entry[2], a, c),
                                 min(entry[3], b, d), max(entry[4], b, d))
        return {number: tuple(entry) for number, entry in found.items()}

    def areas(self, ends):
        """How much surface those up to each of *ends* have, from the one before on."""
        found, start = [], 0
        for end in ends:
            total = 0.0
            for corners in self._all[start:end]:
                total += facing(corners)[1]
            found.append(total)
            start = end
        return found

    def crossings(self, heights):
        """For each of *heights* the ``((x, z), (x, z))`` lines along which they meet it."""
        return [[line for corners in self._all if (line := _crossing(corners, height))]
                for height in heights]

    def nearest(self, asked):
        """For each of *asked*, ``(first, end, low, high, places)``: the middles of edges next
        to its places, None where there is none. It looks at the triangles from number *first*
        up to *end* and there from the height *low* up to *high*."""
        return [self._nearest(*one) for one in asked]

    def _nearest(self, first, end, low, high, places):
        best = [(math.inf, None)] * len(places)
        for a, b, c in self._all[first:end]:
            for one, two in ((a, b), (b, c), (c, a)):
                at = tuple((p + q) * 0.5 for p, q in zip(one, two))
                if not low <= at[1] < high:
                    continue
                for number, goal in enumerate(places):
                    x, y, z = (p - q for p, q in zip(at, goal))
                    far = x * x + y * y + z * z
                    if far < best[number][0]:
                        best[number] = far, at
        return [at for _far, at in best]


class _Gathered:
    """The same, kept by the library until nobody needs it."""

    def __init__(self, library, faces, count):
        self._library, self._faces, self._count = library, faces, count

    def __del__(self):
        self._library.anno_crowd_faces_free(self._faces)

    def __len__(self):
        return self._count

    def ends(self):
        return _halves(self._ask(_ENDS))

    def between(self, low, high):
        return _halves(self._ask(_BETWEEN, low, high))

    def above(self, under):
        return _halves(self._ask(_ABOVE, under))

    def shapes(self, low, height, steps, level, upright):
        found = self._ask(_SHAPES, low, height, steps, level, upright)
        end = 2 + 7 * int(found[1])
        return (found[0], {int(step): _flat(entry) for step, *entry in batched(found[2:end], 7)},
                list(batched(found[end:], 3)))

    def sizes(self, every, ground, band):
        return {int(number): (high - low, far - near) for number, low, high, near, far
                in batched(self._ask(_SIZES, every, ground, band), 5)}

    def level_edges(self, every, ground, step):
        return {int(number): tuple(entry) for number, *entry
                in batched(self._ask(_LEVEL_EDGES, every, ground, step), 6)}

    def areas(self, ends):
        return self._ask(_AREAS, *ends).tolist()

    def crossings(self, heights):
        found = [[] for _height in heights]
        for number, *ends in batched(self._ask(_CROSSINGS, *heights), 5):
            found[int(number)].append((tuple(ends[:2]), tuple(ends[2:])))
        return found

    def nearest(self, asked):
        """*asked*: here with four places each."""
        found = self._ask(_NEAREST, *(value for first, end, low, high, places in asked for value
                                      in (first, end, low, high, *chain(*places))))
        rows = [None if far == math.inf else tuple(at) for far, *at in batched(found, 4)]
        return list(map(list, batched(rows, 4)))

    def _ask(self, kind, *numbers):
        given, length = array("d", numbers), ctypes.c_size_t()
        told = self._library.anno_crowd_faces_ask(
            self._faces, ctypes.c_uint32(kind), ctypes.c_void_p(given.buffer_info()[0]),
            ctypes.c_size_t(len(given)), ctypes.byref(length))
        found = array("d", bytes(8 * length.value))
        if told != rust_library.DONE or self._library.anno_crowd_faces_answer(
                self._faces, ctypes.c_void_p(found.buffer_info()[0])) != rust_library.DONE:
            raise RuntimeError(f"anno_crowd did not answer question {kind}")
        return found


def _in_the_library(model, numbers, axes=None):
    """The _Gathered of ``of``, None where the library cannot do it; *axes*: see
    joined_triangles.stretches_of."""
    library = joined_triangles.compiled()
    surface = getattr(model, "surface", None)
    if library is None or surface is None or not numbers:
        return None
    first, kept = min(numbers), []
    stretches = joined_triangles.stretches_of(
        surface, [(first, max(numbers) + 1 - first, None)], kept, axes)
    if stretches is None:
        return None
    given, faces = array("I", numbers), ctypes.c_void_p()
    if library.anno_crowd_faces(
            (joined_triangles.Stretch * len(stretches))(*stretches),
            ctypes.c_size_t(len(stretches)), ctypes.c_void_p(given.buffer_info()[0]),
            ctypes.c_size_t(len(given)), ctypes.byref(faces)) != rust_library.DONE:
        return None
    return _Gathered(library, faces, len(given))


def _crossing(corners, height):
    """Where the plane at *height* meets a triangle, None where it does not."""
    ends = []
    for (x, y, z), (to_x, to_y, to_z) in zip(corners, (*corners[1:], corners[0])):
        if (y < height) != (to_y < height):
            share = (height - y) / (to_y - y)
            ends.append((x + (to_x - x) * share, z + (to_z - z) * share))
    return tuple(ends) if len(ends) == 2 and ends[0] != ends[1] else None


def _ends(triangles):
    axes = list(zip(*chain.from_iterable(triangles)))
    return (tuple(map(min, axes)), tuple(map(max, axes))) if axes else None


def _halves(six):
    return (tuple(six[:3]), tuple(six[3:])) if six else None


def _flat(entry):
    down, up, *reach = entry
    return down, up, tuple(reach[:2]), tuple(reach[2:])
