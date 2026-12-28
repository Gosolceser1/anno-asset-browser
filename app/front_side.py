"""Which side of a building is its front. The files of both games do not say it, and their
buildings do not all face the same way. But the steps of a foundation go down where one goes in,
so the front is a side with steps: of those the widest one that the sun shines on.

A guess of the viewer from the model, not something the games do.
"""
from __future__ import annotations

import ctypes
import itertools
import math
import time
from array import array
from typing import NamedTuple

import figure_steps
import passing_triangles
import rust_library

LOW = 0.12, 0.003       # of the height: steps begin lower than that over the ground, and they go
                        # at least so far into it, for the game may stand them on a slope
SLOPES = 0.45, 0.88     # how far up they look: less is a wall or its foot, more is flat ground
FEW = 0.005             # of the square of the building's width: smaller ones are no entrance
SQUARE = 0.95           # so squarely it goes down to one side
MANY = 0.5              # of the steps of the side with the most: so many make an entrance
SHADE = 0.35            # what a side in the shade counts beside one in the sun
CALM, RESTS = 1000, 0.001  # after so many triangles so many seconds for the drawing beside it
CORNER = 0.42           # radians from straight before it to where one sees two sides of it

SIDES = tuple((math.sin(yaw), math.cos(yaw)) for yaw in
              (0.0, 0.5 * math.pi, math.pi, 1.5 * math.pi))     # to where a camera is with that yaw


class Sides(NamedTuple):
    """For each of the four SIDES how large its *steps* are, and how *wide* it is."""
    steps: tuple
    wide: tuple


def sides_of(triangles, box, ground):
    """The Sides of a model in that *box* (exploded_layout.Box) that stands on that *ground*."""
    steps = array("d", [0.0] * 4)
    low, deep = (ground + share * (box.high[1] - ground) for share in (LOW[0], -LOW[1]))
    rules = array("d", (low, deep, *SLOPES, SQUARE, *itertools.chain.from_iterable(SIDES)))
    for _first, mesh, own in passing_triangles.pieces(triangles):
        if mesh is None or figure_steps.library_calls()["steps_down"](
                ctypes.byref(mesh), figure_steps.address(rules),
                figure_steps.address(steps)) != rust_library.DONE:
            _add_steps(own, low, deep, steps)
    across, along = (box.high[axis] - box.low[axis] for axis in (0, 2))
    if max(steps) < FEW * across * along:
        steps = [0.0] * 4
    return Sides(tuple(steps), (across, along, across, along))


def _add_steps(triangles, low, deep, steps):
    """Add to *steps*, one for each of SIDES, those among *triangles* that go down there; the
    compiled library does the same (rust/picture steps_down.rs)."""
    for number, triangle in enumerate(triangles, 1):
        if number % CALM == 0:
            time.sleep(RESTS)
        a, b, c = triangle[0]
        if max(a[1], b[1], c[1]) > low or min(a[1], b[1], c[1]) > deep or max(
                a[1], b[1], c[1]) < deep:
            continue
        u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
        x, y, z = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        area = math.hypot(x, y, z)
        if not area or not SLOPES[0] < abs(y) / area < SLOPES[1]:
            continue
        down = math.copysign(1.0 / math.hypot(x, z), y)       # however it is wound, it looks up
        for side, (east, north) in enumerate(SIDES):
            if (x * east + z * north) * down > SQUARE:
                steps[side] += area


def yaw(sides, sun):
    """The yaw of the camera that sees the front and a part of the side that the *sun* (the way to
    it) shines on."""
    flat = math.hypot(sun[0], sun[2]) or 1.0
    most, widest = max(sides.steps), max(sides.wide) or 1.0

    def worth(side):
        lit = (SIDES[side][0] * sun[0] + SIDES[side][1] * sun[2]) / flat
        return (sides.steps[side] >= MANY * most,
                sides.wide[side] / widest * (SHADE + max(0.0, lit)))
    side = max(range(4), key=worth)
    towards = math.remainder(math.atan2(sun[0], sun[2]) - 0.5 * math.pi * side, math.tau)
    return math.remainder(0.5 * math.pi * side + math.copysign(CORNER, towards), math.tau)
