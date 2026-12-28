"""The light around buildings as the games keep it: probe grids and their sum.

Both games ship, beside an object, a small grid that says from which side and
how much the object covers the sky (occlusion) and what it throws back of the
sun (irradiance red, green, blue): four numbers each, one plain and three along
the axes. The engine adds the grids of all objects into one volume that follows
the ground, one cell per metre, and every surface looks its darkening up there.

Proven in each game on its own; the addresses and every number are in
``probe_rules_1800`` and ``probe_rules_117``.
"""
from __future__ import annotations

import math
import struct
from array import array
from dataclasses import dataclass
from typing import NamedTuple

import filedb_tree

PARTS = ("Occlusion", "IrradianceRed", "IrradianceGreen", "IrradianceBlue")
_CELL = 4 * len(PARTS)          # numbers of one cell


class Grid(NamedTuple):
    size: tuple         # cells along x, y, z
    origin: tuple       # the grid's lowest corner, in the object
    cell: float         # width of a cell
    values: array       # _CELL numbers a cell; x runs fastest, then y, then z


class Placed(NamedTuple):
    grid: Grid
    world: tuple        # the object's matrix by columns; y counts from the ground


@dataclass(frozen=True)
class ProbeRules:
    """One game's numbers. Every one was read; none is a default."""
    game: str
    strength: float         # cLSAOFactor
    maximum: float          # cLSAOMaximum
    reflections: bool       # reflections are darkened too
    bounce: float           # cGIFactor; 0: this game never shows it
    fade: tuple             # cProbeFading: distance from the looked-at point, width
    layers: int
    ranges: tuple           # what the largest byte stands for, of the four numbers
    steps: float            # the largest byte
    rounds_grids: bool      # the grids are kept as bytes before they are added
    ground: tuple           # the four occlusion numbers of level ground
    skip_flag: int          # RenderPropertyFlags of an object that adds no grid
    least_height: float     # half the height an object needs to add one
    offset: float           # PROBE_SAMPLE_OFFSET
    lift: float             # what a sample is raised by
    boost: float            # weight of the three directional numbers in reflections
    bounce_shadow: tuple    # (radius in texels, samples) of the sun's shadow for it
    random: tuple           # the two numbers of RandomFromPos, which turns those samples


class Volume(NamedTuple):
    """What the graphics card gets: signed bytes, four a cell."""
    origin: tuple       # x and z of the first cell's corner, in the package's space
    size: tuple         # cells along x and z
    layers: int
    parts: tuple        # bytes of each of PARTS; x runs fastest, then z, then the layer
    grids: int


def ground_values(three, share, one):
    """The occlusion level ground puts into the lowest layer, from the numbers
    of the engine's own code: ``share`` along the inverted normal."""
    return (one / math.sqrt(three) * share, 0.0, -share, 0.0)


def read_grid(data, root):
    """The Grid in the FileDB bytes *data* under the tag *root*; None: it has
    none, or an empty one."""
    found = filedb_tree.children(filedb_tree.parse(data), root, "ProbeGrid")
    if not found:
        return None
    held = dict(found)
    if not {"Dimensions", "GridOriginRS", "VoxelSizeRS", "Data"} <= held.keys():
        return None
    size = struct.unpack("<3i", held["Dimensions"])
    cells = held["Data"]
    if min(size) <= 0:
        return None
    if len(cells) != size[0] * size[1] * size[2]:
        raise filedb_tree.BadFile(f"ProbeGrid of {size} holds {len(cells)} cells")
    values = array("f", bytes(4 * _CELL * len(cells)))
    for at, (_name, cell) in enumerate(cells):
        for name, numbers in cell:
            if name in PARTS and len(numbers) == 16:
                first = at * _CELL + 4 * PARTS.index(name)
                values[first:first + 4] = array("f", numbers)
    return Grid(size, struct.unpack("<3f", held["GridOriginRS"]),
                struct.unpack("<f", held["VoxelSizeRS"])[0], values)


def rounded(grid, rules):
    """*grid* after a stay in signed bytes."""
    scales = [reach / rules.steps for reach in rules.ranges] * len(PARTS)
    values = array("f", (_byte(value / scales[at % _CELL]) * scales[at % _CELL]
                         for at, value in enumerate(grid.values)))
    return grid._replace(values=values)


def uniform_scale(world):
    """How much *world* enlarges; objects are enlarged alike on every side."""
    return math.sqrt(sum(world[at] ** 2 for at in range(3)))


def build(placed, rules):
    """The Volume of the *placed* grids on level ground, with a rim of cells
    that only have the ground in them: it stands for the endless ground."""
    boxes = [_columns(item) for item in placed]
    left = min((box[0] for box in boxes), default=0) - 1
    near = min((box[1] for box in boxes), default=0) - 1
    wide = max((box[2] for box in boxes), default=0) + 1 - left
    deep = max((box[3] for box in boxes), default=0) + 1 - near
    cells = wide * deep
    sums = array("d", bytes(8 * _CELL * cells * rules.layers))
    for at in range(cells):
        sums[at * _CELL:at * _CELL + 4] = array("d", rules.ground)
    for item, box in zip(placed, boxes):
        _add(sums, item, box, left, near, wide, deep, rules.layers)
    factors = [rules.steps / reach for reach in rules.ranges]
    parts = []
    for part in range(len(PARTS)):
        packed = array("b", bytes(4 * cells * rules.layers))
        for number in range(4):
            factor = factors[number]
            packed[number::4] = array("b", (
                _byte(value * factor) for value in sums[4 * part + number::_CELL]))
        parts.append(packed.tobytes())
    return Volume((left, near), (wide, deep), rules.layers, tuple(parts), len(placed))


def _byte(value):
    """Rounded to even and held in a signed byte, as cvtps2dq and packsswb do.
    What fits no 32-bit number becomes the lowest one there: 253 shipped grids of
    Anno 1800 have directions of their bounced light that are no number."""
    if not -2.0 ** 31 <= value < 2.0 ** 31:
        return -128
    return max(-128, min(127, round(value)))


def _columns(item):
    """First and last (exclusive) column of cells under a placed grid, x and z."""
    grid, world = item
    low = grid.origin
    high = tuple(low[axis] + grid.size[axis] * grid.cell for axis in range(3))
    corners = [_at(world, x, y, z) for x in (low[0], high[0]) for y in (low[1], high[1])
               for z in (low[2], high[2])]
    across, along = [corner[0] for corner in corners], [corner[2] for corner in corners]
    return (math.floor(min(across)), math.floor(min(along)),
            math.floor(max(across)) + 1, math.floor(max(along)) + 1)


def _at(matrix, x, y, z):
    return tuple(matrix[row] * x + matrix[4 + row] * y + matrix[8 + row] * z + matrix[12 + row]
                 for row in range(3))


def _inverse(world, scale):
    """The way back of a matrix that turns, enlarges alike and moves."""
    turn = [[world[4 * column + row] / scale ** 2 for row in range(3)] for column in range(3)]
    moved = [-sum(turn[column][row] * world[12 + row] for row in range(3)) for column in range(3)]
    return turn, moved


def _add(sums, item, box, left, near, wide, deep, layers):
    """Add one grid: read between its cells at the middle of every column of the
    volume, at each layer's height; its directions turn with the object.

    Both games work the eight shares out once, for the first cell of the first
    grid after their start, and keep them (1800 0x141efb340, 117 0x1424556d0,
    analysed addresses). No single object shows what they were: here every cell
    has its own. A share of zero counts too, for a cell that is no number."""
    grid, world = item
    scale = uniform_scale(world)
    if scale <= 0.0:
        return
    turn = [world[at] / scale for at in (0, 1, 2, 4, 5, 6, 8, 9, 10)]
    back, moved = _inverse(world, scale)
    cell, values = grid.cell, grid.values
    size_x, size_y, size_z = grid.size
    shift = [moved[axis] - grid.origin[axis] for axis in range(3)]
    floor = math.floor
    for layer in range(layers):
        for z in range(box[1], box[3]):
            middle = z + 0.5
            fixed = [back[axis][1] * layer + back[axis][2] * middle + shift[axis]
                     for axis in range(3)]
            for x in range(box[0], box[2]):
                across = x + 0.5
                gx = (back[0][0] * across + fixed[0]) / cell - 0.5
                gy = (back[1][0] * across + fixed[1]) / cell - 0.5
                gz = (back[2][0] * across + fixed[2]) / cell - 0.5
                if not (-1.0 < gx < size_x and -1.0 < gy < size_y and -1.0 < gz < size_z):
                    continue
                x0, y0, z0 = floor(gx), floor(gy), floor(gz)
                fx, fy, fz = gx - x0, gy - y0, gz - z0
                found = [0.0] * _CELL
                for cz, share_z in ((z0, 1.0 - fz), (z0 + 1, fz)):
                    if not 0 <= cz < size_z:
                        continue
                    for cy, share_y in ((y0, 1.0 - fy), (y0 + 1, fy)):
                        if not 0 <= cy < size_y:
                            continue
                        for cx, share_x in ((x0, 1.0 - fx), (x0 + 1, fx)):
                            share = share_x * share_y * share_z
                            if not 0 <= cx < size_x:
                                continue
                            first = ((cz * size_y + cy) * size_x + cx) * _CELL
                            found = [total + share * value for total, value in
                                     zip(found, values[first:first + _CELL])]
                at = ((layer * deep + z - near) * wide + x - left) * _CELL
                for part in range(0, _CELL, 4):
                    plain, a, b, c = found[part:part + 4]
                    sums[at + part] += plain
                    sums[at + part + 1] += turn[0] * a + turn[3] * b + turn[6] * c
                    sums[at + part + 2] += turn[1] * a + turn[4] * b + turn[7] * c
                    sums[at + part + 3] += turn[2] * a + turn[5] * b + turn[8] * c
