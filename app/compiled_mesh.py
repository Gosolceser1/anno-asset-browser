"""Triangles of a mesh for the compiled library, straight from the columns of its vertices
(rust/picture mesh.rs): nothing of them is written out in Python."""
from __future__ import annotations

import ctypes
from array import array

import figure_steps


class Mesh(ctypes.Structure):
    """Some triangles; ``kept`` holds the arrays that it points into."""
    _fields_ = [("vertices", ctypes.c_size_t), ("axes", ctypes.c_void_p * 3),
                ("corners", ctypes.c_void_p), ("numbers", ctypes.c_size_t)]


def of(primitive, first=0, last=None):
    """The triangles *first* to *last* of the model_triangles.Primitive *primitive*; None where
    the library is not there or cannot read them."""
    place = primitive.vertices.place
    if figure_steps.library_calls() is None or any(
            axis.typecode != "f" or len(axis) != len(place[0]) for axis in place):
        return None
    corners = primitive.corners
    if first or last is not None:
        corners = corners[3 * first:None if last is None else 3 * last]
    if corners.typecode != "I":
        corners = array("I", corners)
    found = Mesh(len(place[0]), (ctypes.c_void_p * 3)(*map(figure_steps.address, place)),
                 figure_steps.address(corners), len(corners))
    found.kept = place, corners
    return found
