"""What is joined corner to corner in a model, and the boxes of what moves together, worked out
by rust/crowd (joined.rs, boxes.rs).

It reads the vertices where they are, so only what a model has as meshes can be done there.
For all else, and without the library, both are None and model_parts does it itself.
"""
from __future__ import annotations

import ctypes
from array import array
from itertools import batched

import rust_library

VERSION = 11             # of the calls in rust/crowd/src/lib.rs
_BYTES = 4              # a number of a corner, and a coordinate


class Stretch(ctypes.Structure):
    """Triangles that follow each other on the vertices of one mesh."""
    _fields_ = [("x", ctypes.c_void_p), ("y", ctypes.c_void_p), ("z", ctypes.c_void_p),
                ("vertices", ctypes.c_size_t), ("corners", ctypes.c_void_p),
                ("triangles", ctypes.c_size_t), ("first", ctypes.c_uint32)]


class _Sizes(ctypes.Structure):
    _fields_ = [("triangles", ctypes.c_size_t), ("groups", ctypes.c_size_t),
                ("boxes", ctypes.c_size_t)]


def compiled():
    """The library of rust/crowd, None where Python has to do its work."""
    return rust_library.load("crowd", VERSION)


def of(model, runs, records=None):
    """``[(its triangles, {record: (low, high) of the corners it moves})]`` of each group in
    *runs*, ``(first triangle, count, placement)``, in the order of their first triangles.
    *records*: the joints and weights of every corner in *runs*; None for one record, None."""
    library = compiled()
    surface = getattr(model, "surface", None)
    if library is None or surface is None:
        return None
    kept = []               # the lists that the library reads: they have to outlive the call
    stretches = stretches_of(surface, runs, kept)
    if stretches is None:
        return None
    kinds, numbers = _numbered(records) if records else ((None,), None)
    triangles, ends, owners, boxes = _found(library, stretches, numbers) or (None,) * 4
    if triangles is None:
        return None
    triangles, start, found = triangles.tolist(), 0, []
    for end in ends:
        found.append((triangles[start:end], {}))
        start = end
    for (group, record), box in zip(batched(owners, 2), batched(boxes, 6)):
        found[group][1][kinds[record]] = box[:3], box[3:]
    return found


def boxes(model, start, count, records=None):
    """``{record: (low, high) of the corners it moves}`` in *count* triangles from *start* on.
    *records*: the joints and weights of their corners; None for one record, None."""
    library = compiled()
    surface = getattr(model, "surface", None)
    if library is None or surface is None:
        return None
    kept = []
    stretches = stretches_of(surface, [(start, count, None)], kept)
    if stretches is None:
        return None
    kinds, numbers = ((None,), None) if records is None else _numbered(records)
    address, size = numbers.buffer_info() if numbers else (None, 0)
    found = array("d", bytes(48 * len(kinds)))
    if library.anno_crowd_boxes(
            (Stretch * len(stretches))(*stretches), ctypes.c_size_t(len(stretches)),
            ctypes.c_void_p(address), ctypes.c_size_t(size),
            ctypes.c_void_p(found.buffer_info()[0]),
            ctypes.c_size_t(len(kinds))) != rust_library.DONE:
        return None
    return {kind: (box[:3], box[3:]) for kind, box in zip(kinds, batched(found, 6))
            if box[0] <= box[3]}


def stretches_of(surface, runs, kept, axes=None):
    """The meshes of *runs* for the library, None when some of it cannot be read there. *kept*
    gets the lists that it reads. *axes*: Vertices -> x, y and z of each, else their places."""
    found, whole = [], {}
    for start, count, _placement in runs:
        for block, first, last in surface.between(start, start + count):
            mesh = block.primitive
            if mesh is None:
                own = None if axes else _written_down(block, first, last, kept)
                if own is None:
                    return None
                found.append(own)
                continue
            corners = whole.get(id(mesh))
            if corners is None:
                corners = whole[id(mesh)] = (
                    mesh.corners if mesh.corners.typecode == "I" else array("I", mesh.corners))
                kept.append(corners)
            place = axes(mesh.vertices) if axes else mesh.vertices.place
            if (len({len(axis) for axis in place}) != 1
                    or any(getattr(axis, "typecode", "") != "f" for axis in place)):
                return None
            found.append(Stretch(
                *(axis.buffer_info()[0] for axis in place), len(place[0]),
                corners.buffer_info()[0] + 3 * _BYTES * (first - block.start), last - first,
                first))
    return found


def _written_down(block, first, last, kept):
    """The Stretch of triangles *first* to *last* of a *block* without a mesh, like finer cloth;
    None when a place has more digits than a mesh keeps."""
    corners = [corner for triangle in
               block.written("triangles")[first - block.start:last - block.start]
               for corner in triangle[0]]
    place = [array("f", axis) for axis in zip(*corners)]
    if any(tuple(own) != axis for own, axis in zip(place, zip(*corners))):
        return None
    numbers = array("I", range(len(corners)))
    kept += *place, numbers
    return Stretch(*(axis.buffer_info()[0] for axis in place), len(corners),
                   numbers.buffer_info()[0], last - first, first)


def _numbered(records):
    """``(the different ones of *records*, the number of each of *records* among them)``."""
    kinds, by_identity = {}, {}
    names = list(map(id, records))
    for name, record in zip(names, records):
        if name not in by_identity:
            by_identity[name] = kinds.setdefault(record, len(kinds))
    return tuple(kinds), array("I", map(by_identity.__getitem__, names))


def _found(library, stretches, numbers):
    """What anno_crowd_joined_take gives, None when the library cannot do it."""
    found, sizes = ctypes.c_void_p(), _Sizes()
    given = (Stretch * len(stretches))(*stretches)
    address, count = numbers.buffer_info() if numbers else (None, 0)
    if library.anno_crowd_joined(
            given, ctypes.c_size_t(len(stretches)), ctypes.c_void_p(address),
            ctypes.c_size_t(count), ctypes.byref(found),
            ctypes.byref(sizes)) != rust_library.DONE:
        return None
    lists = [array(kind, bytes(size * wide)) for kind, size, wide in (
        ("I", sizes.triangles, 4), ("I", sizes.groups, 4), ("I", sizes.boxes, 8),
        ("d", sizes.boxes, 48))]
    try:
        done = library.anno_crowd_joined_take(
            found, *(ctypes.c_void_p(own.buffer_info()[0]) for own in lists))
    finally:
        library.anno_crowd_joined_free(found)
    return lists if done == rust_library.DONE else None
