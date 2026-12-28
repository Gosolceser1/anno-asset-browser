"""The corners of a mesh's triangles, whole lists at a time.

A wonder has millions of them. Each function gives what a loop over the corners
would, but lets Python's own functions run the loop.
"""
from __future__ import annotations

from array import array
from itertools import chain, repeat

import columns


def in_turn(indices, vertices, turned):
    """``(the three corners of each triangle in turn, how many triangles were left
    out)``: those that name a vertex past the first *vertices* are. *indices*: an
    array; *turned*: the other way round."""
    corners = indices[:len(indices) // 3 * 3]
    left_out = 0
    if corners and columns.ends(corners)[1] >= vertices:
        good = [triple for triple in zip(corners[0::3], corners[1::3], corners[2::3])
                if max(triple) < vertices]
        left_out = len(corners) // 3 - len(good)
        corners = array(corners.typecode, chain.from_iterable(good))
    if turned:
        corners[1::3], corners[2::3] = corners[2::3], corners[1::3]
    return corners, left_out


def by_triangle(values, a, b, c):
    """A triangle's three *values* each, or None where there are none."""
    if not values or not a:
        return repeat(None, len(a))
    get = values.__getitem__
    if max(max(a), max(b), max(c)) < len(values):
        return zip(map(get, a), map(get, b), map(get, c))
    return [tuple(map(get, triple)) if max(triple) < len(values) else None
            for triple in zip(a, b, c)]


def some_by_triangle(axes, corners):
    """What ``by_triangle`` gives for the triangles of *corners*, a few of a mesh, straight
    from the columns *axes*: the rows of all its vertices are not made for them."""
    count = len(axes[0]) if axes else 0
    return [tuple([tuple([axis[vertex] for axis in axes]) for vertex in triple])
            if max(triple) < count else None
            for triple in zip(corners[0::3], corners[1::3], corners[2::3])]


def placed(matrix, axes):
    """The x, y and z columns *axes* of points, moved by the column-major *matrix*."""
    return columns.linear(axes, [matrix[row::4] for row in range(3)])


def turned(matrix, axes):
    """The x, y and z columns *axes* of normals, turned by the column-major *matrix*
    (rotation, even scale), one long."""
    return columns.unit(
        columns.linear(axes, [(*matrix[row:12:4], 0.0) for row in range(3)]), 1e-8)
