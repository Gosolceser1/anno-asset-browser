"""Where the camera stands so that an object just fills the picture.

A perspective camera shows what is near it larger, so the middle of an object's
box is not the middle of its picture. ``Outline`` keeps the few points that can
touch an edge of the picture; ``view`` finds the nearest place from which they
all are inside, with the same room left and right and above and below.
"""
from __future__ import annotations

import math
from operator import itemgetter, mul

import columns

MARGIN = 1e-6       # of the size; far more than rounding can make
ROUGH = 1e-5        # the same where columns.py reckons in single floats
SAMPLES = 2000      # of one shape, to see how far its slices reach
SLICES = 256        # of the depth, to leave out what cannot touch an edge


def turned(columns, middle, yaw, pitch, with_nears=True):
    """``(rights, ups, nears)`` of points from *middle*, as a camera at *yaw* and
    *pitch* sees them; None for the last without *with_nears*. *columns*: all x,
    all y and all z, as a wonder has a million points."""
    xs, ys, zs = ([value - at for value in axis] for axis, at in zip(columns, middle))
    cy, sy, cp, sp = math.cos(yaw), math.sin(yaw), math.cos(pitch), math.sin(pitch)
    rights = [x * cy - z * sy for x, z in zip(xs, zs)]
    depths = [x * sy + z * cy for x, z in zip(xs, zs)]
    ups = [y * cp - z * sp for y, z in zip(ys, depths)]
    nears = [y * sp + z * cp for y, z in zip(ys, depths)] if with_nears else None
    return rights, ups, nears


def _rim(points, columns, rights, ups):
    """Those of *points* that lie at the edge of their box or of the picture, and
    all so near to the picture's edge that rounding could make them the outermost."""
    found = [points[axis.index(end(axis))] for axis in columns for end in (min, max)]
    left, right, bottom, top = min(rights), max(rights), min(ups), max(ups)
    spare = MARGIN * max(right - left, top - bottom)
    left, right, bottom, top = left + spare, right - spare, bottom + spare, top - spare
    found += [point for point, x, y in zip(points, rights, ups)
              if x >= right or x <= left or y >= top or y <= bottom]
    return found


def _outermost(rights, ups, nears, points):
    """The *points* as (right, up, near, point), in their order, without most of
    those that some point nearer to the camera outdoes on all four sides."""
    if len(nears) < 4 * SLICES:
        return list(zip(rights, ups, nears, points))
    furthest, nearest = min(nears), max(nears)
    scale = (SLICES - 1) / ((nearest - furthest) or 1.0)
    slices = [int((near - furthest) * scale) for near in nears]
    # How far some points of each slice reach, then of all nearer slices.
    own = [[-math.inf] * 4 for _slice in range(SLICES)]
    for number, x, y in zip(slices[::16], rights[::16], ups[::16]):
        own[number] = list(map(max, own[number], (x, -x, y, -y)))
    beyond, reach = [()] * SLICES, [-math.inf] * 4
    for number in range(SLICES - 1, -1, -1):
        right, left, top, bottom = reach
        beyond[number] = -left, right, -bottom, top
        reach = list(map(max, reach, own[number]))
    lefts, right_ends, bottoms, tops = zip(*beyond)
    return [(x, y, near, point) for x, y, near, point, at
            in zip(rights, ups, nears, points, slices)
            if x > right_ends[at] or x < lefts[at] or y > tops[at] or y < bottoms[at]]


def outer(axes, yaw, pitch):
    """``Outline.outer`` of the points with the x, y and z columns *axes* (columns.py)."""
    return Outline(_mattering(axes, yaw, pitch), yaw, pitch).outer


def _mattering(axes, yaw, pitch):
    """The points of *axes* without most of those that cannot be in the outline."""
    count = len(axes[0])
    if count < 4 * SLICES or not columns.quick(count):
        return list(zip(*axes))
    limits = [columns.ends(axis) for axis in axes]
    middle = [(low + high) * 0.5 for low, high in limits]
    cy, sy, cp, sp = math.cos(yaw), math.sin(yaw), math.cos(pitch), math.sin(pitch)
    # The same as ``turned``.
    rights, ups, nears = columns.linear(axes, [
        (*row, -sum(map(mul, row, middle)))
        for row in ((cy, 0.0, -sy), (-sy * sp, cp, -cy * sp), (sy * cp, sp, cy * cp))])
    (left, right), (bottom, top) = columns.ends(rights), columns.ends(ups)
    furthest, nearest = columns.ends(nears)
    scale = (SLICES - 1) / ((nearest - furthest) or 1.0)
    slices, = columns.linear([nears], [(scale, -furthest * scale)])
    sides = [rights, *columns.linear([rights], [(-1.0, 0.0)]),
             ups, *columns.linear([ups], [(-1.0, 0.0)])]
    # How far some points of each slice reach, then of all nearer slices.
    own = [[-math.inf] * 4 for _slice in range(SLICES)]
    step = max(1, count // SAMPLES)
    for number, *reached in zip(slices[::step], *(side[::step] for side in sides)):
        at = min(max(int(number), 0), SLICES - 1)
        own[at] = list(map(max, own[at], reached))
    spare = ROUGH * max(right - left, top - bottom)
    beyond, reach = [()] * SLICES, [-math.inf] * 4
    for number in range(SLICES - 1, -1, -1):
        beyond[number] = [value - spare for value in reach]
        reach = list(map(max, reach, own[number]))
    found = set(columns.beyond(sides, slices, list(zip(*beyond))))
    found.update(columns.find(axis, end) for axis, ends in zip(axes, limits) for end in ends)
    xs, ys, zs = axes
    return [(xs[at], ys[at], zs[at]) for at in found]


def extent(points, yaw, pitch):
    """``(low, high, across, up)`` of *points*: their box, and how far they reach
    from its middle in the picture of a camera at *yaw* and *pitch*."""
    try:
        # Each vertex is a corner of several triangles; extremes do not
        # depend on repeats (the dam package: 316k corners, 84k points).
        points = set(points)
    except TypeError:
        pass
    axes = list(zip(*points))
    low, high = [min(axis) for axis in axes], [max(axis) for axis in axes]
    middle = [(low[i] + high[i]) * 0.5 for i in range(3)]
    # Against every vertex. Sampling can miss both extrema on thin, repeated,
    # or sparsely indexed meshes and choose a zoom that clips them.
    rights, ups, _nears = turned(axes, middle, yaw, pitch, with_nears=False)
    return (low, high, max(0.001, max(map(abs, rights))), max(0.001, max(map(abs, ups))))


def directions(yaw, pitch):
    """To the right and up in the picture of a camera at *yaw* and *pitch*."""
    cos_yaw, sin_yaw = math.cos(yaw), math.sin(yaw)
    cos_pitch, sin_pitch = math.cos(pitch), math.sin(pitch)
    return ((cos_yaw, 0.0, -sin_yaw),
            (-sin_yaw * sin_pitch, cos_pitch, -cos_yaw * sin_pitch))


class Within:
    """What changes nothing about *seen*, an ``extent`` at *yaw* and *pitch*."""

    def __init__(self, seen, yaw, pitch):
        low, high, across, up = seen
        spare = MARGIN * max(across, up)
        self._low, self._high = [at + spare for at in low], [at - spare for at in high]
        middle = [(bottom + top) * 0.5 for bottom, top in zip(low, high)]
        self._sides = [
            (*axis, sum(map(mul, axis, middle)), sum(map(abs, axis)), reach - spare)
            for axis, reach in zip(directions(yaw, pitch), (across, up))]

    def __call__(self, cubes):
        """Whether that is true of anything in *cubes*: (x, y, z, half the size)."""
        (left, bottom, back), (right, top, front) = self._low, self._high
        for x, y, z, r in cubes:
            if not (left <= x - r and x + r <= right and bottom <= y - r and y + r <= top
                    and back <= z - r and z + r <= front):
                return False
            for a, b, c, at, wide, reach in self._sides:
                if not abs(a * x + b * y + c * z - at) + r * wide < reach:
                    return False
        return True


class Outline:
    """*points* as a camera at *yaw* and *pitch* sees them. ``rim``: the few of
    them that alone give the ``extent`` of all, ``outer``: those that give this
    outline, both also together with others."""

    def __init__(self, points, yaw, pitch):
        points = list(set(points))
        columns = list(zip(*points))
        self.middle = [(min(axis) + max(axis)) * 0.5 for axis in columns]
        self.right, self.up = directions(yaw, pitch)
        # Only a point further out than all that are nearer to the camera
        # can touch that edge.
        rights, ups, nears = turned(columns, self.middle, yaw, pitch)
        self.rim = _rim(points, columns, rights, ups)
        seen = _outermost(rights, ups, nears, points)
        seen.sort(key=itemgetter(2), reverse=True)
        self.edges = edges = ([], [], [], [])      # right, left, top, bottom
        reach = [-math.inf] * 4
        outer = set(self.rim)
        for x, y, near, point in seen:
            for side, out in enumerate((x, -x, y, -y)):
                if out > reach[side]:
                    reach[side] = out
                    edges[side].append((out, near))
                    outer.add(point)
        self.outer = list(outer)

    def view(self, across, up):
        """``(right, up, distance)`` of the camera from ``middle``. *across*, *up*:
        how far the used part of the picture reaches at distance 1."""
        right, left = (max(out + across * near for out, near in edge)
                       for edge in self.edges[:2])
        top, bottom = (max(out + up * near for out, near in edge)
                       for edge in self.edges[2:])
        distance = max((right + left) / (2 * across), (top + bottom) / (2 * up))
        return (right - left) / 2, (top - bottom) / 2, distance

    def moved(self, point, right, up):
        """*point* moved to the *right* and *up* in the picture."""
        return [at + right * a + up * b for at, a, b in zip(point, self.right, self.up)]
