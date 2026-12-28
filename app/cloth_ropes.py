"""The ropes of a cloth (washing lines, the seams of sun sails), drawn as the
line technique of the game's own cloth.fx does: a strip along each rope edge
that faces the camera (117 gsClothLine, 1800 gsLine, read in each file on its
own; the same formula in both).

Its numbers stand in the shader text and are read from there. Without them the
ropes are not drawn (NF-SHADER-CONSTANT in the log).
"""
from __future__ import annotations

import math
from typing import NamedTuple

import shader_sources

EFFECT = "data/shaders/fx/cloth.fx"
_NUMBER = r"([\d.]+)"
_PATTERNS = {
    "width": rf"float\s+LINE_WIDTH\s*=\s*{_NUMBER}\s*;",
    "size": rf"sizeFactor\s*=\s*lerp\(\s*sizeFactor\s*,\s*{_NUMBER}\s*,\s*[\d.]+\s*\)",
    "share": rf"sizeFactor\s*=\s*lerp\(\s*sizeFactor\s*,\s*[\d.]+\s*,\s*{_NUMBER}\s*\)",
    "longer": rf"stretchWS\s*=\s*{_NUMBER}\s*\*\s*lineDirWS",
    "round": rf"lerp\(\s*vecNormal\s*,\s*vecUp\s*,\s*{_NUMBER}\s*\)",
}
# The strip's points in the order of its two triangles, and the end each is at.
CORNERS = (0, 1, 2, 2, 1, 3)


class Numbers(NamedTuple):
    width: float
    size: float     # the fixed part of the width, in metres
    share: float    # how much of the width is that part; the rest is one pixel
    longer: float   # each end is longer by this many widths
    round: float    # turn of the edges' normals, for the look of a cylinder


class Look(NamedTuple):
    """The camera a strip faces."""
    eye: tuple
    tan_half: float     # cFOV.z = tan(FOV / 2)
    height: float       # cViewport.w, pixels


def numbers(game):
    """The Numbers of *game*'s cloth.fx, or None (NF)."""
    found = [shader_sources.source_number(game, EFFECT, _PATTERNS[name], f"cloth line {name}")
             for name in Numbers._fields]
    return None if None in found else Numbers(*found)


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _unit(v):
    length = math.hypot(*v)
    return tuple(x / length for x in v) if length else (0.0, 0.0, 0.0)


def _lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def strip(start, end, look, rules):
    """The four (point, normal) of the rope edge *start* - *end*."""
    along = tuple(b - a for a, b in zip(start, end))
    way = _unit(along)
    pixel = math.dist(start, look.eye) * look.tan_half / look.height
    thick = rules.width * (pixel + (rules.size - pixel) * rules.share)
    up = _cross(tuple(-x for x in look.eye), way)
    towards = _cross(up, way)
    normals = [_unit(_lerp(towards, tuple(side * x for x in up), rules.round))
               for side in (1.0, -1.0)]
    points = []
    for at, stretch in ((start, -rules.longer), (end, rules.longer)):
        across = _unit(_cross(tuple(e - p for e, p in zip(look.eye, at)), along))
        for side, normal in zip((1.0, -1.0), normals):
            points.append((tuple(p + (side * a + stretch * w) * thick
                                 for p, a, w in zip(at, across, way)), normal))
    return points
