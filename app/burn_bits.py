"""Bits that break off the edge of the burning hole and fall.

Each is a piece of the model itself: a small slab with the texture of the wall or
roof it was part of, from the very place it leaves a gap in. It tumbles down, lands
on what lies below, and crumbles. A look of the viewer, not something the games do.
"""
from __future__ import annotations

import math
from array import array
from typing import NamedTuple

CORNERS = 5             # of a bit
# Of the hole's radius:
SIZES = 0.035, 0.10     # from the middle to a corner, the smallest and the largest
THICK = 0.25            # of its size
PUSH = 0.35             # how fast it leaves the wall, a second
GRAVITY = 3.2           # of the hole's radius, a second and second
SPIN = 1.5, 5.0         # turns by so much a second (radians)
RESTS = 0.5, 1.3        # seconds it lies there while it crumbles
FLOATS = 25             # of a corner, see vertices


class Bit(NamedTuple):
    material: int
    place: tuple
    facing: tuple
    outline: tuple      # its corners from *place*, around *facing*
    uvs: tuple          # of the middle, then of the corners
    size: float
    push: tuple
    axis: tuple
    spin: float
    starts: float       # seconds after the hole was lit
    rests: float
    floor: float = -math.inf
    falls: float = 0.0  # seconds until it lands


def _across(way):
    """Two directions of length 1 across *way* and each other."""
    other = (0.0, 1.0, 0.0) if abs(way[1]) < 0.9 else (1.0, 0.0, 0.0)
    first = _cross(other, way)
    long = math.hypot(*first)
    first = tuple(x / long for x in first)
    return first, _cross(way, first)


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def texture_at(corners, uvs, point):
    """The texture's place at *point* in the plane of a triangle, None for a
    triangle without an area."""
    a, b, c = corners
    u, v, w = ([q - p for p, q in zip(a, end)] for end in (b, c, point))
    uu, uv, vv, wu, wv = _dot(u, u), _dot(u, v), _dot(v, v), _dot(w, u), _dot(w, v)
    area = uu * vv - uv * uv
    if area <= 1e-18:
        return None
    second, third = (vv * wu - uv * wv) / area, (uu * wv - uv * wu) / area
    return tuple(p + (q - p) * second + (r - p) * third for p, q, r in zip(*uvs))


def broken(place, facing, corners, triangle, radius, starts, chance):
    """A Bit out of *triangle* of the model, whose corners are at *corners* now;
    None where its texture has no direction."""
    _points, uvs, material = triangle
    size = radius * (SIZES[0] + (SIZES[1] - SIZES[0]) * chance.random() ** 1.5)
    right, up = _across(facing)
    outline = []
    for number in range(CORNERS):
        turn = math.tau * (number + chance.uniform(-0.3, 0.3)) / CORNERS
        far = size * chance.uniform(0.6, 1.0)
        outline.append(tuple(far * (math.cos(turn) * x + math.sin(turn) * y)
                             for x, y in zip(right, up)))
    points = [place, *(tuple(x + y for x, y in zip(place, way)) for way in outline)]
    found = [texture_at(corners, uvs, point) for point in points] if uvs else [None]
    if None in found:
        return None
    speed = radius * PUSH * chance.uniform(0.3, 1.0)
    push = (facing[0] * speed + radius * chance.uniform(-0.1, 0.1),
            facing[1] * speed * 0.4,
            facing[2] * speed + radius * chance.uniform(-0.1, 0.1))
    axis, _other = _across(tuple(chance.gauss(0.0, 1.0) + 1e-6 for _ in range(3)))
    return Bit(material, tuple(place), facing, tuple(outline), tuple(found), size, push,
               axis, chance.uniform(*SPIN), starts, chance.uniform(*RESTS))


def _fall(bit, floor, radius):
    """*bit* as it lands on the height *floor*."""
    gravity, way = GRAVITY * radius, max(bit.place[1] - floor, 0.0)
    falls = (bit.push[1] + math.sqrt(bit.push[1] ** 2 + 2.0 * gravity * way)) / gravity
    return bit._replace(floor=floor, falls=falls)


def landing(bit, radius):
    """Where it comes down, seen from above: near enough, whatever it lands on."""
    seconds = math.sqrt(2.0 / GRAVITY)
    return bit.place[0] + bit.push[0] * seconds, bit.place[2] + bit.push[2] * seconds


def landed(bits, triangles, hole, ground):
    """Goes through *triangles* (burn_points.triangles_near) for what lies under each
    of *bits*; gives None now and then, and the bits with their floors at the end."""
    floors = [ground] * len(bits)
    spots = [landing(bit, hole.radius) for bit in bits]
    for found in triangles:
        if found is None:
            yield None
            continue
        a, b, c = found[0]
        area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])
        if abs(area) < 1e-12:
            continue                                    # upright: nothing lies on it
        left, right = min(a[0], b[0], c[0]), max(a[0], b[0], c[0])
        near, far = min(a[2], b[2], c[2]), max(a[2], b[2], c[2])
        for number, (x, z) in enumerate(spots):
            if not (left <= x <= right and near <= z <= far):
                continue
            second = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / area
            third = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / area
            if second < 0.0 or third < 0.0 or second + third > 1.0:
                continue
            height = a[1] + (b[1] - a[1]) * second + (c[1] - a[1]) * third
            if (floors[number] < height < bits[number].place[1] - 2.0 * bits[number].size
                    and found[1] <= height <= found[2]
                    and hole.burnt_away((x, height, z)) > 0.0):
                floors[number] = height
    yield [_fall(bit, floor, hole.radius) for bit, floor in zip(bits, floors)]


def vertices(bit):
    """The corners of its triangles, FLOATS each: from its middle (3), texture (2),
    normal (3), 1 on what was inside the wall, 1 at its rim, then what all have:
    place (3), axis (3), push (3), spin, when it starts, how long it falls and
    rests, floor, size."""
    same = (*bit.place, *bit.axis, *bit.push, bit.spin, bit.starts, bit.falls, bit.rests,
            bit.floor, bit.size)
    depth = tuple(-x * bit.size * THICK for x in bit.facing)
    behind = tuple(-x for x in bit.facing)
    back = [tuple(x + y for x, y in zip(way, depth)) for way in bit.outline]
    found = array("f")

    def corner(at, uv, normal, inner, rim):
        found.extend((*at, *uv, *normal, inner, rim, *same))

    for number in range(CORNERS):
        after = (number + 1) % CORNERS
        here, there = bit.outline[number], bit.outline[after]
        uv, uv_after = bit.uvs[number + 1], bit.uvs[after + 1]
        corner((0.0, 0.0, 0.0), bit.uvs[0], bit.facing, 0.0, 0.0)
        corner(here, uv, bit.facing, 0.0, 1.0)
        corner(there, uv_after, bit.facing, 0.0, 1.0)
        corner(depth, bit.uvs[0], behind, 1.0, 0.0)
        corner(back[after], uv_after, behind, 1.0, 1.0)
        corner(back[number], uv, behind, 1.0, 1.0)
        side = _cross([q - p for p, q in zip(here, there)], bit.facing)
        long = math.hypot(*side) or 1.0
        side = tuple(x / long for x in side)
        for at, place in ((here, uv), (back[number], uv), (back[after], uv_after),
                          (here, uv), (back[after], uv_after), (there, uv_after)):
            corner(at, place, side, 1.0, 1.0)
    return found
