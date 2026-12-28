"""Where on the model the edge of the burning hole lies: places for its flames.

Goes through the model's triangles once, a little in every frame, so that a large
building does not hold the picture up. Only what stands still counts: people, flags
and wheels get char but no flames.
"""
from __future__ import annotations

import math

import shared_geometry
import triangle_blocks

FINE = 0.10             # of the hole's radius: how closely the edge is followed
COARSE = 0.20           # the same for what lies in the hole and burns away
SKIPPED = 60            # blocks that are far away, between two looks at the clock
_WHOLE = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
_NO_WAY = (0.0, 0.0, 0.0)
_NONE = frozenset()
_UNCUT = ((-math.inf, math.inf),)


def _still(bones):
    """The joints that leave what hangs on them where the file has it."""
    return {slot for slot, matrix in enumerate(bones or ())
            if all(abs(a - b) < 1e-4 for a, b in zip(matrix, _WHOLE))}


def _ways(explosion, piece):
    """``(lowest, highest, its way)`` of what is shown of *piece*, story by story."""
    stories = explosion.split.stories
    if piece in stories:
        cuts, own = stories[piece]
        ends = (-math.inf, *cuts, math.inf)
        shown = [(low, high, number) for low, high, number in zip(ends, ends[1:], own)]
    else:
        shown = [(*_UNCUT[0], piece)]
    return [(low, high, explosion.offsets[number]) for low, high, number in shown
            if explosion.faded[number] < 0.5]


def _posed(corner, joints, weights, bones):
    """Where *corner* is drawn: its *joints* move it."""
    whole = sum(weights)
    if not whole:
        return corner
    x, y, z = corner
    found = [0.0, 0.0, 0.0]
    for joint, weight in zip(joints, weights):
        if weight > 0.0:
            m = bones[joint]
            for i in range(3):
                found[i] += (x * m[i] + y * m[4 + i] + z * m[8 + i] + m[12 + i]) * weight / whole
    return tuple(found)


def triangles_near(model, bones, materials, centre, reach, explosion=None, moving=False):
    """The triangles of *materials* in the box *reach* around *centre* (*reach*: also
    one for each direction), where they are now: ``(corners, lowest, highest, number,
    moved)``, the heights between which they are drawn, which of the model's triangles
    it is and whether joints put it there.
    *moving*: also those, and the copies of what is there more than once.
    None now and then, to let the caller look at the clock."""
    skins = getattr(model, "vertex_skin", None) if bones else None
    still = _still(bones) if skins else None
    reach = reach if isinstance(reach, tuple) else (reach,) * 3
    (left, under, near), (right, over, far) = (
        [c - r for c, r in zip(centre, reach)], [c + r for c, r in zip(centre, reach)])
    apart = explosion is not None and any(map(any, explosion.offsets))
    moving = moving and bool(skins)
    known = {}                  # a corner's joints and weights -> whether they move it

    def moves(skin):
        found = known.get(skin)
        if found is None:
            found = known[skin] = any(w > 0.0 and j not in still for j, w in zip(*skin))
        return found

    ranges = [(0, len(model.triangles))] if moving else shared_geometry.own_ranges(model)
    skipped = 0
    for block in triangle_blocks.blocks(model):
        if not apart and not block.is_near((left, under, near), (right, over, far),
                                           bones if skins else (), still if skins else _NONE):
            skipped += 1
            if skipped % SKIPPED == 0:
                yield None
            continue
        for start, stop in ranges:
            first, last = max(start, block.start), min(stop, block.stop)
            if first >= last:
                continue
            records = shared_geometry.corner_skins(skins, first * 3, last * 3) if skins else None
            for number, triangle in enumerate(model.triangles[first:last]):
                if triangle[2] not in materials:
                    continue
                corners, moved = triangle[0], False
                if skins:
                    own = [skin and (tuple(skin[0]), tuple(skin[1]))
                           for skin in records[number * 3:number * 3 + 3]]
                    moved = any(skin and moves(skin) for skin in own)
                    if moved and not moving:
                        continue
                    if moved:
                        corners = [_posed(corner, *skin, bones) if skin else corner
                                   for corner, skin in zip(corners, own)]
                for bottom, top, way in (_ways(explosion, explosion.split.piece_of[first + number])
                                         if apart else ((*_UNCUT[0], _NO_WAY),)):
                    a, b, c = (corners if way == _NO_WAY else
                               [tuple(x + y for x, y in zip(p, way)) for p in corners])
                    # Most are far away: the first line is enough for them.
                    if ((a[0] > right and b[0] > right and c[0] > right)
                            or (a[0] < left and b[0] < left and c[0] < left)
                            or (a[2] > far and b[2] > far and c[2] > far)
                            or (a[2] < near and b[2] < near and c[2] < near)
                            or (a[1] > over and b[1] > over and c[1] > over)
                            or (a[1] < under and b[1] < under and c[1] < under)):
                        continue
                    yield (a, b, c), bottom + way[1], top + way[1], first + number, moved
            yield None


def kept(triangles, there):
    """Hands *triangles* on, without what joints move, and puts all in the list *there*:
    reading a large model takes long, and more than one wants to know."""
    for found in triangles:
        there.append(found)
        if found is None or not found[4]:
            yield found


def _facing(a, b, c):
    """The direction the front of a triangle looks, of length 1."""
    u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
    way = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    long = math.hypot(*way)
    return tuple(part / long for part in way) if long else (0.0, 1.0, 0.0)


def places(triangles, hole, enough=()):
    """Places on *triangles* (triangles_near): ``("edge", point, facing, source)`` where
    the burning slice_hole.Hole has its edge, ``("inside", ...)`` for what it takes away.
    *source*: the triangle's ``(corners, number)``. *enough*: the kinds of which the
    caller wants no more; it may add to them."""
    centre, radius = hole.centre, hole.radius
    fine, coarse, ragged = FINE * radius, COARSE * radius, hole.burn.ragged
    known = {}

    def outside(point):
        found = known.get(point)
        if found is None:
            found = known[point] = hole.burnt_away(point)
        return found

    for found in triangles:
        if found is None:
            yield None
            continue
        corners, bottom, top, number = found[:4]
        source = corners, number
        waiting, facing = [corners], _facing(*corners)
        while waiting:
            a, b, c = waiting.pop()
            sides = math.dist(a, b), math.dist(b, c), math.dist(c, a)
            longest = max(sides)
            middle = tuple((x + y + z) / 3.0 for x, y, z in zip(a, b, c))
            away = math.dist(middle, centre) - radius
            if away > longest + ragged:
                continue
            inside = away < -longest - ragged
            if inside and "inside" in enough:
                continue
            if longest > (coarse if inside else fine):
                # Its longest side in two: any triangle gets small and stays plump.
                if longest == sides[1]:
                    a, b, c = b, c, a
                elif longest == sides[2]:
                    a, b, c = c, a, b
                half = tuple((x + y) * 0.5 for x, y in zip(a, b))
                waiting += (a, half, c), (half, b, c)
                continue
            if not bottom <= middle[1] <= top:
                continue
            if inside:
                yield "inside", middle, facing, source
                continue
            values = outside(a), outside(b), outside(c)
            for p, q, here, there in ((a, b, *values[:2]), (b, c, *values[1:])):
                if (here < 0.0) != (there < 0.0):
                    share = here / (here - there)
                    place = tuple(x + (y - x) * share for x, y in zip(p, q))
                    yield "edge", place, facing, source
                    break
            else:
                yield None


class Spread:
    """Places picked so that no two are closer than *apart*, *most* at the most."""

    def __init__(self, apart, most):
        self.apart, self.most = apart, most
        self.points = []
        self._cells = {}

    def offer(self, point):
        if len(self.points) >= self.most:
            return False
        cell = tuple(math.floor(x / self.apart) for x in point)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for other in self._cells.get((cell[0] + dx, cell[1] + dy, cell[2] + dz), ()):
                        if math.dist(point, other) < self.apart:
                            return False
        self._cells.setdefault(cell, []).append(point)
        self.points.append(point)
        return True
