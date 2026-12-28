"""Which of the parts that an object places was clicked, and where on it: many barrels share
one mesh and one material, but each has an entry of its own in the CFG."""
from __future__ import annotations

import math
from bisect import bisect_left

import model_triangles
import shared_geometry
from rdm_skin import mat_inverse

NEAR = 0.05         # units from the clicked point: beyond it, it is another part
SAME = 1e-4         # as near as the nearest: figures share the place they are made at


def hit(model, split, number, material, point, bones=None):
    """``(placements, point)`` of a click on the *material* of *number*, a piece or small thing
    of *split* (model_parts.Split), at *point* of the closed model. The point it returns is
    where the file has it, before the joints that stand in *bones* move it: a sail or a man
    is somewhere else in every picture."""
    own = model_triangles.of_material(model, drawn_with(split, number), material)
    point = _at_rest(model, own, point, bones)
    return placements(model, material, point, own), point


def drawn_with(split, number):
    """The numbers of the triangles, in rising order, that a piece or small thing of *split*
    is drawn with; for one story of a wall that is cut, those of the whole wall."""
    lowest = next((piece for piece, (_cuts, stories) in split.stories.items()
                   if number in stories), number)
    return split.things.triangles_of(lowest)


def placements(model, material, point, own=None):
    """The placements whose *material* is at *point* (``hit``): one, several in the very same
    place, or none. *own*: the triangles that may be meant, None for all of that material."""
    if own is None:
        own = list(triangles(model, None, {material}))
    every = places_of(model, own)
    if len(every) < 2 or point is None:
        return every if len(every) == 1 else set()
    return places_of(model, [number for _away, number in near(model, point, own, most=NEAR)])


def near(model, point, numbers, more=SAME, most=math.inf):
    """``(how far, its number)`` of the triangle that is nearest to *point*, of those with one
    of *numbers*, and of all at most *more* further away; none if it is beyond *most*."""
    found, nearest = [], most
    for number in numbers:
        corners = model.triangles[number][0]
        if not _box_away(corners, point, nearest + more):
            distance = _distance(corners, point)
            nearest = min(nearest, distance)
            found.append((distance, number))
    return [one for one in found if one[0] <= nearest + more]


def triangles(model, places=None, materials=None):
    """The numbers of the triangles of *places* that have one of *materials*; None: of all."""
    for start, count, own in runs(model):
        if places is None or own in places:
            for its, first, last in model_triangles.between(model, start, start + count):
                if materials is None or its in materials:
                    yield from range(first, last)


def places_of(model, numbers):
    """The placements that the triangles with *numbers*, a list in rising order, are of."""
    firsts = ((bisect_left(numbers, start), start + count, own)
              for start, count, own in runs(model))
    return {own for at, end, own in firsts if at < len(numbers) and numbers[at] < end}


def runs(model):
    """``(first triangle, count, placement)`` of all that is in *model*, in turn; one that
    no CFG placed is a single part without a number."""
    return getattr(model, "part_runs", None) or [(0, len(model.triangles), None)]


def _at_rest(model, own, point, bones):
    """Where the *point* on one of the triangles *own* is before the joints move that."""
    skins = getattr(model, "vertex_skin", None) if bones else None
    if point is None or skins is None:
        return point
    by_joint = {}
    for number, (joints, weights) in zip(own, _first_corners(skins, own)):
        joint = joints[weights.index(max(weights))] if joints else len(bones)
        if joint < len(bones):
            by_joint.setdefault(joint, []).append(number)
    by_way = {}                 # most joints of a building stand still: they are one
    for joint, moved in by_joint.items():
        by_way.setdefault(tuple(bones[joint]), []).extend(moved)
    there = [(_through(mat_inverse(way), point), moved) for way, moved in by_way.items()]
    if len(there) < 2:
        return there[0][0] if there else point
    return min(((near(model, rest, moved)[0][0], rest) for rest, moved in there))[1]


def _first_corners(skins, numbers):
    """The ``(joints, weights)`` of the first corner of each triangle in *numbers*."""
    start = 0
    while start < len(numbers):         # one search for all that follow each other
        end = start + 1
        while end < len(numbers) and numbers[end] == numbers[end - 1] + 1:
            end += 1
        yield from shared_geometry.corner_skins(
            skins, numbers[start] * 3, numbers[end - 1] * 3 + 1)[::3]
        start = end


def _through(matrix, point):
    """*point* after *matrix* (column-major)."""
    x, y, z = point
    return tuple(matrix[k] * x + matrix[4 + k] * y + matrix[8 + k] * z + matrix[12 + k]
                 for k in range(3))


def entry(model, places):
    """The CFG entry (cfg_entry.of) of the part that was clicked, one of *places*
    (``placements``), {} for none and where parts with different entries are there."""
    entries = getattr(model, "part_entries", None) or {}
    found = [entries.get(own) or {} for own in places]
    return found[0] if found and all(one == found[0] for one in found) else {}


def _box_away(corners, point, limit):
    return any(min(values) - limit > at or max(values) + limit < at
               for values, at in zip(zip(*corners), point))


def _distance(corners, point):
    """From *point* to the triangle *corners*."""
    first, second, third = corners
    along, across, out = (_minus(end, start) for end, start in
                          ((second, first), (third, first), (point, first)))
    a, b, c = _dot(along, along), _dot(along, across), _dot(across, across)
    d, e = _dot(out, along), _dot(out, across)
    area = a * c - b * b
    if area > 0.0:
        u, v = (c * d - b * e) / area, (a * e - b * d) / area
        if u >= 0.0 and v >= 0.0 and u + v <= 1.0:
            return math.dist(point, [start + u * s + v * t for start, s, t
                                     in zip(first, along, across)])
    return min(_to_edge(start, end, point) for start, end in
               ((first, second), (second, third), (third, first)))


def _to_edge(start, end, point):
    way = _minus(end, start)
    length = _dot(way, way)
    part = _dot(_minus(point, start), way) / length if length else 0.0
    part = min(max(part, 0.0), 1.0)
    return math.dist(point, [a + part * b for a, b in zip(start, way)])


def _minus(a, b):
    return [x - y for x, y in zip(a, b)]


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))
