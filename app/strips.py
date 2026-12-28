"""Strips: long, thin bits of a building, like the board at the edge of a roof.

They reach far, but have hardly any surface, and flew off alone when a building was
opened. They go with what they lie against, also through other strips. A fence rail that
lies against nothing goes alone, and so do the beams of a crane, which is made of nothing
else. The shares below are the viewer's choice, not game rules.
"""
from __future__ import annotations

import math
from itertools import accumulate, chain

import triangle_faces

SURFACE = 0.015         # of its part's: a bit with less is a strip
SOLID = 0.2             # of the large bits' surface: with less of it in others, the part is
#                         made of strips (the walls of 117's temple_isis have 0.28)
# Of the strip's own length: with a wider gap it lies against nothing, unless it hardly
# sticks out of the other's box.
TOUCHES, STICKS_OUT = 0.05, 0.25


def surfaces(model, bits):
    """How much surface each of *bits* has, ``(box, its triangles)``, numbers of such of
    *model*."""
    own = [triangles for _box, triangles in bits]
    faces = triangle_faces.of(model, list(chain.from_iterable(own)))
    return faces.areas(accumulate(map(len, own)))


def outside(box, other):
    """How far *box* sticks out of *other*, then how far their middles are apart."""
    out = math.hypot(*(max(low - a, b - high, 0.0) for a, b, low, high in zip(
        box.low, box.high, other.low, other.high)))
    return round(out, 3), math.dist(box.middle, other.middle)


def gap(box, other):
    """How much room is between *box* and *other*, 0 where they touch."""
    return math.hypot(*(max(low - b, a - high, 0.0) for a, b, low, high in zip(
        box.low, box.high, other.low, other.high)))


def find(model, bits, least):
    """number of each strip among *bits*, ``(box, triangles)`` of one part -> that of the
    solid bit it goes with; only bits at least *least* across would go alone at all."""
    large = [number for number, (box, _own) in enumerate(bits) if box.diagonal >= least]
    if len(large) < 2:
        return {}
    sizes = surfaces(model, bits)
    solid = [number for number in large if sizes[number] >= SURFACE * sum(sizes)]
    if sum(sizes[number] for number in solid) < SOLID * sum(sizes[number] for number in large):
        return {}
    found, new, left = {}, {number: number for number in solid}, {*large} - {*solid}
    while new and left:         # a rail lies against its posts, and those against the wall
        carriers, new = new, {}
        for number in sorted(left):
            box = bits[number][0]
            near = [other for other in carriers if _lies_against(box, bits[other][0])]
            if near:
                new[number] = carriers[min(near, key=lambda other: outside(box, bits[other][0]))]
        found.update(new)
        left.difference_update(new)
    return found


def _lies_against(box, other):
    return (gap(box, other) <= TOUCHES * box.diagonal
            or outside(box, other)[0] <= STICKS_OUT * box.diagonal)
