"""What the names of the pieces come from (exploded_labels.names_of), by rust/crowd (names.rs):
the surface of each material on them, and what of it shows from outside (seen_surface).

``of`` is None where the library cannot do it: then exploded_labels looks for itself.
"""
from __future__ import annotations

import ctypes
from array import array
from collections import Counter
from itertools import batched, chain

import joined_triangles
import rust_library
import seen_surface

_EACH = 0xFFFFFFFF              # names.rs: each triangle has a piece of its own


class _Job(ctypes.Structure):
    """names.rs, Job."""
    _fields_ = [("start", ctypes.c_size_t), ("stop", ctypes.c_size_t),
                ("piece", ctypes.c_uint32), ("mesh", ctypes.c_uint32),
                ("hides", ctypes.c_uint32)]


class _Named(ctypes.Structure):
    """lib.rs, Named."""
    _fields_ = [
        ("materials", ctypes.c_void_p), ("piece_of", ctypes.c_void_p),
        ("numbers", ctypes.c_void_p), ("triangles", ctypes.c_size_t),
        ("crowd", ctypes.c_void_p), ("crowd_count", ctypes.c_size_t),
        ("jobs", ctypes.c_void_p), ("job_count", ctypes.c_size_t),
        ("stories", ctypes.c_void_p), ("story_count", ctypes.c_size_t),
        ("cuts", ctypes.c_void_p), ("cut_count", ctypes.c_size_t),
        ("story_numbers", ctypes.c_void_p), ("story_number_count", ctypes.c_size_t),
        ("pieces", ctypes.c_size_t), ("around", ctypes.c_double * 6), ("cells", ctypes.c_double)]


def of(model, split, runs, around):
    """``(material -> surface of each piece, how many triangles each has, the materials of the
    crowd, material -> cells that show of each piece)``. *runs*: those of *model*, ``(first
    triangle, count, first triangle of the mesh it is a copy of or None)``; *around*: the box
    around all pieces."""
    library = joined_triangles.compiled()
    surface = getattr(model, "surface", None)
    numbers = split.things.numbers if split.crowd else split.piece_of
    if library is None or surface is None or {split.piece_of.typecode, numbers.typecode} != {"H"}:
        return None
    ranges, jobs, clothes = _jobs(surface, split, numbers, runs)
    blocks = [[block.material for block, *_ends in surface.between(start, start + count)]
              for start, count in ranges]
    kept, kinds = [], {}
    stretches = joined_triangles.stretches_of(
        surface, [(start, count, None) for start, count in ranges], kept)
    if stretches is None:
        return None
    ends = [0]
    for own in blocks:
        ends.append(ends[-1] + len(own))
    materials = array("I", (kinds.setdefault(material, len(kinds))
                            for material in chain.from_iterable(blocks)))
    given = (_Job * len(jobs))(*(
        (ends[own], ends[own + 1], piece, own, hides) for own, piece, hides in jobs))
    cuts, levels = array("d"), array("I")
    stories = array("I")
    for place, (piece, (heights, pieces)) in enumerate(split.stories.items()):
        stories.extend((piece, len(cuts), len(heights), place))
        cuts.extend(heights)
        levels.extend(pieces)
    crowd = array("H", sorted(split.crowd))

    def there(values):
        return values.buffer_info() if values else (None, 0)

    named = _Named(
        there(materials)[0], there(split.piece_of)[0], *there(numbers), *there(crowd),
        ctypes.addressof(given), len(jobs), there(stories)[0], len(split.stories), *there(cuts),
        *there(levels), len(split.boxes), (*around.low, *around.high), seen_surface.CELLS)
    found = _asked(library, stretches, named)
    return found and _told(found, len(split.boxes), list(kinds), clothes)


def _jobs(surface, split, numbers, runs):
    """``(the ranges of triangles to look at, [(number of its range, its piece or _EACH, whether
    it can hide something)], the materials of the copies that are of a crowd)``."""
    ranges, jobs, clothes = {}, [], set()
    for start, count, source in runs:
        piece = split.piece_of[start]
        if source is not None and numbers[start] in split.crowd:
            clothes.update(block.material for block, *_ends in surface.between(
                start, start + count))
        elif source is not None and piece not in split.stories and (
                split.piece_of[start:start + count].count(piece) == count):
            own = ranges.setdefault((source, count), len(ranges))
            jobs.append((own, piece, source == start))
        else:
            jobs.append((ranges.setdefault((start, count), len(ranges)), _EACH, True))
    return list(ranges), jobs, clothes


def _asked(library, stretches, named):
    answer, length = ctypes.c_void_p(), ctypes.c_size_t()
    if library.anno_crowd_names(
            (joined_triangles.Stretch * len(stretches))(*stretches),
            ctypes.c_size_t(len(stretches)), ctypes.byref(named), ctypes.byref(answer),
            ctypes.byref(length)) != rust_library.DONE:
        return None
    found = array("d", bytes(8 * length.value))
    done = library.anno_crowd_take(answer, ctypes.c_void_p(found.buffer_info()[0]))
    return found if done == rust_library.DONE else None


def _told(found, pieces, kinds, clothes):
    areas, cells = (3 * int(count) for count in found[:2])
    triangles = list(map(int, found[3:3 + pieces]))
    at = 3 + pieces
    surface, shown = ([Counter() for _piece in range(pieces)] for _which in "as")
    for piece, material, area in batched(found[at:at + areas], 3):
        surface[int(piece)][kinds[int(material)]] = area
    at += areas
    for piece, material, count in batched(found[at:at + cells], 3):
        shown[int(piece)][kinds[int(material)]] = int(count)
    clothes.update(kinds[int(material)] for material in found[at + cells:])
    return surface, triangles, clothes, shown
