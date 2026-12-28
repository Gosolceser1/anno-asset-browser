"""What is worth looking at on a building, for the film camera: its tower or dome, a fire, a
group of people, lamps. All found from where these things are; the games name none of it.

Only reads, so it may run beside the drawing in a thread. The sizes are the viewer's own.
"""
from __future__ import annotations

import math
from typing import NamedTuple

from exploded_layout import box_around

TOWER, FIRE, PEOPLE, LAMPS = "tower", "fire", "people", "lamps"
WORTH = {TOWER: 1.0, FIRE: 0.9, PEOPLE: 0.8, LAMPS: 0.5}
MOST = 6                # so many are told at most
CELLS = 24              # the building seen from above, in so many squares along its longer side
LOOKED_AT = 60_000      # so many of its triangles are enough for that
HIGH = 0.72             # of its height: what reaches over this may be a tower,
NARROW = 0.35           # when it is no more than this share of the building seen from above
TOGETHER = 0.12         # of the building's diagonal: what is so near belongs to one group
LEAST = 0.06            # of it: the smallest radius that is looked at
FEW = 3                 # people from here on are a group; fewer are worth less


class Subject(NamedTuple):
    """*name*: one of the kinds above; *point*: its middle; *radius*: how far it reaches from
    there; *weight*: how much it is worth, up to 1."""
    name: str
    point: tuple
    radius: float
    weight: float


def find(split, model, people=frozenset(), lamps=(), fires=()):
    """The ``Subject``s of the *model* with the pieces of *split* (model_parts.Split), the best
    first. *people*: the numbers of the pieces that are one of them, those of a crowd are the
    split's own; *lamps*, *fires*: the points where they are."""
    whole = box_around(split.boxes)
    if whole is None or not whole.diagonal:
        return []
    size = whole.diagonal
    persons = [split.boxes[piece].middle for piece in people if piece < len(split.boxes)]
    persons += [split.things.box_of(thing).middle for thing in split.crowd]
    found = _towers(split, model, people | split.crowd, whole)
    for name, points, enough in ((FIRE, fires, 1), (PEOPLE, persons, FEW), (LAMPS, lamps, 1)):
        groups = _groups([tuple(point) for point in points], TOGETHER * size)
        most = max(map(len, groups), default=0)
        for group in groups:
            middle = tuple(sum(axis) / len(group) for axis in zip(*group))
            found.append(Subject(name, middle, max(LEAST * size, max(
                math.dist(middle, point) for point in group)), WORTH[name] * min(
                    1.0, len(group) / enough) * (0.5 + 0.5 * len(group) / most)))
    return _apart(sorted(found, key=lambda one: -one.weight))[:MOST]


def _apart(found):
    """*found* without what lies within a better one before it."""
    kept = []
    for one in found:
        if all(math.dist(one.point, other.point) > other.radius for other in kept):
            kept.append(one)
    return kept


def _groups(points, near):
    """The *points* that are *near* the first one of each group, the largest groups first."""
    groups = []
    for point in points:
        group = next((group for group in groups if math.dist(group[0], point) <= near), None)
        if group is None:
            groups.append([point])
        else:
            group.append(point)
    return sorted(groups, key=len, reverse=True)


def _towers(split, model, without, whole):
    """The narrow part of the building that reaches highest, or nothing."""
    ground = max(whole.low[1], min(0.0, whole.high[1]))
    high = whole.high[1] - ground
    cell = max(whole.high[axis] - whole.low[axis] for axis in (0, 2)) / CELLS
    if not cell or not high:
        return []
    tops, count = {}, len(model.triangles)
    for number in range(0, count, max(1, count // LOOKED_AT)):
        if split.piece_of[number] in without:
            continue
        corners = model.triangles[number][0]
        x, z = (sum(corner[axis] for corner in corners) / 3 for axis in (0, 2))
        at = int((x - whole.low[0]) / cell), int((z - whole.low[2]) / cell)
        tops[at] = max(tops.get(at, ground), max(corner[1] for corner in corners))
    built = [at for at, top in tops.items() if top > ground + 0.1 * high]
    tall = {at for at in built if tops[at] > ground + HIGH * high}
    if not tall:
        return []
    ends, seen = [max(tall, key=tops.get)], set()
    while ends:
        at = ends.pop()
        if at not in seen:
            seen.add(at)
            ends += [near for x in (-1, 0, 1) for z in (-1, 0, 1)
                     if (near := (at[0] + x, at[1] + z)) in tall]
    if len(seen) > NARROW * len(built):
        return []
    top = max(tops[at] for at in seen)
    low = ground + HIGH * (top - ground)
    middle = tuple(whole.low[axis] + cell * (sum(at[place] for at in seen) / len(seen) + 0.5)
                   for place, axis in enumerate((0, 2)))
    point = middle[0], (low + top) / 2, middle[1]
    radius = max(LEAST * whole.diagonal, (top - low) / 2, cell * math.sqrt(len(seen) / math.pi))
    return [Subject(TOWER, point, radius, WORTH[TOWER])]
