"""Anno 117's lava rivers: which island holds them, their course and their mesh.

A River asset has no model. Its rivers lie in the islands: gamedata.data keeps
each as an object with the asset's GUID, a BezierPath (position ``p``, width
``w`` and the three flow speeds ``u0`` of each point) and River/RenderFlags,
whose IWF_LAVA bit makes it lava. rd3d.data holds the island's terrain heights.

The mesh follows the engine's builder (analysed 0x142512560, called from
0x142510ae0): between two points of a lava river it cuts straight lines (the
Bezier handles are not used), IWF_REVERSE turns the order and swaps the shores,
and the vertices lie half a width to both sides, across the horizontal course.

NOT PRESENT here: the engine groups rivers that lie close together and gives
every group a flow picture of its own (0x142513c40). One picture for all lava
rivers of the island has the same texels, since its grid is whole world units.
"""
from __future__ import annotations

import math
import re
import struct
from array import array
from typing import NamedTuple

import anno_rda_extract as core
import file_db
import shader_sources

FLAGS_SOURCE = "data/shaders/include/functions_inland_water.fxh"
CORNERS_SOURCE = "data/shaders/include/functions_water.fxh"
_MARK = b"LavaFlowOffset\0"      # only islands with a delayed or lasting lava river name it
# position 3, normal, tangent, bitangent 4 each, uv 2, speeds 3, flags
VERTEX_FLOATS = 21


class Flags(NamedTuple):
    lava: int               # InlandWaterFlag, of a river
    reverse: int
    right_shore: int        # InlandWaterVertexFlag, of a vertex
    start: int
    end: int


class River(NamedTuple):
    flags: int
    offset: float           # cIWLavaFlowOffset, metres the front starts behind
    order: int
    points: tuple           # (position, width, speeds)


class Terrain(NamedTuple):
    size: float             # metres along each side
    texels: int             # along each side
    heights: bytes          # rows of int16, from the lowest to the highest height there is


class Island(NamedTuple):
    path: str
    rivers: tuple
    terrain: Terrain
    places: dict            # GUID -> (position, orientation) of the objects asked for


def read_flags(read):
    """The bits the shipped shaders name, or None (logged by shader_sources)."""
    rivers = shader_sources.source_text("117", FLAGS_SOURCE, read=read) or ""
    corners = shader_sources.source_text("117", CORNERS_SOURCE, read=read) or ""
    found = [re.search(pattern, text) for pattern, text in (
        (r"\bIWF_LAVA\s*=\s*(\w+)", rivers), (r"\bIWF_REVERSE\s*=\s*(\w+)", rivers),
        (r"#define\s+IVF_IS_RIGHT_SHORE\s+(\w+)", corners),
        (r"#define\s+IVF_IS_START\s+(\w+)", corners), (r"#define\s+IVF_IS_END\s+(\w+)", corners))]
    return Flags(*(int(match[1], 0) for match in found)) if all(found) else None


def find_islands(paths, read_bytes, river_guids, place_guids, flags):
    """Every Island among the ``.a7m`` *paths* with lava rivers of the assets
    *river_guids*, and where its objects *place_guids* stand."""
    for path in sorted(paths):
        data = read_bytes(path)
        if not data:
            continue
        archive = core.Reader(data=data, name=path)
        entries = {entry.path.lower().rsplit("/", 1)[-1]: entry
                   for entry in core.parse_rda(archive, path).entries.values()}
        if "gamedata.data" not in entries or "rd3d.data" not in entries:
            continue
        document = core.entry_bytes(archive, entries["gamedata.data"])
        if _MARK not in document:
            continue
        rivers, places = _objects(file_db.read(document), river_guids, place_guids, flags)
        if rivers:
            yield Island(path, tuple(rivers),
                         _terrain(core.entry_bytes(archive, entries["rd3d.data"])), places)


def _objects(tree, river_guids, place_guids, flags):
    rivers, places = [], {}
    for node in file_db.nodes(tree):
        guid = node.get("guid")
        if not isinstance(guid, bytes) or len(guid) != 4:
            continue
        guid, = struct.unpack("<I", guid)
        if guid in place_guids and "Position" in node:
            turned = file_db.at(node.get("Mesh"), "Orientation")
            places[guid] = (struct.unpack("<3f", node["Position"]),
                            struct.unpack("<4f", turned) if turned else (0.0, 0.0, 0.0, 1.0))
        if guid in river_guids and isinstance(node.get("River"), list):
            river = _river(node, flags)
            if river is not None:
                rivers.append(river)
    rivers.sort(key=lambda river: river.order)
    return rivers, places


def _river(node, flags):
    settings = dict(node["River"])
    number, = struct.unpack("<I", settings.get("RenderFlags", bytes(4)))
    curve = file_db.at(node.get("BezierPath"), "Path", "BezierCurve")
    if not number & flags.lava or not curve:
        return None
    points = []
    for _name, point in curve:
        if isinstance(point, list):
            point = dict(point)
            # The format leaves out what is 0.
            points.append((struct.unpack("<3f", point.get("p", bytes(12))),
                           struct.unpack("<f", point.get("w", bytes(4)))[0],
                           struct.unpack("<3f", point.get("u0", bytes(12)))))
    if len(points) < 2:
        return None
    return River(number, float(struct.unpack("<i", settings.get("LavaFlowOffset", bytes(4)))[0]),
                 struct.unpack("<i", settings.get("RenderOrder", bytes(4)))[0], tuple(points))


def _terrain(document):
    ground = file_db.at(file_db.read(document), "Terrain")
    grid, scale = file_db.at(ground, "GridWidth"), file_db.at(ground, "UnitScale")
    heights = file_db.at(ground, "CoarseHeightMap", "map")
    across, = struct.unpack("<I", file_db.at(ground, "CoarseHeightMap", "width"))
    size = struct.unpack("<I", grid)[0] * struct.unpack("<f", scale)[0]
    # The last row and column repeat the edge; the shader's texture lacks them.
    texels = across - 1
    return Terrain(size, texels, b"".join(
        heights[2 * across * row:2 * (across * row + texels)] for row in range(texels)))


# -- the mesh -------------------------------------------------------------
def strip(river, pieces, flags):
    """``(vertices, patches)`` of *river*: an array of VERTEX_FLOATS floats per
    vertex, left and right shore in turn, and the vertex numbers of the quads."""
    knots = _cut(river.points, pieces)
    if river.flags & flags.reverse:
        knots.reverse()
    vertices, along = array("f"), 0.0
    last = len(knots) - 1
    for number, (place, width, speeds) in enumerate(knots):
        before, after = knots[max(0, number - 1)][0], knots[min(last, number + 1)][0]
        if number:
            along += math.dist(before, place)
        tangent = _unit(_minus(after, before))
        ahead, behind = _level(place, after), _level(before, place)
        course = _unit(tuple(a + b for a, b in zip(ahead, behind)))
        side = (course[2], 0.0, -course[0])
        normal = _unit(_cross(tangent, side))
        end = (flags.start if number == 0 else 0) | (flags.end if number == last else 0)
        for sign, across in ((0.5, 0.0), (-0.5, width)):
            right = (sign < 0.0) != bool(river.flags & flags.reverse)
            vertices.extend(p + sign * width * s for p, s in zip(place, side))
            for axis in (normal, tangent, side):
                vertices.extend(_packed(axis))
            vertices.extend((along, across, *speeds,
                             float(end | (flags.right_shore if right else 0))))
    patches = array("I")
    for first in range(0, 2 * last, 2):
        patches.extend((first, first + 1, first + 3, first + 2))
    return vertices, patches


def _cut(points, pieces):
    knots = []
    for (p, w, u), (p2, w2, u2) in zip(points, points[1:]):
        for piece in range(pieces):
            t = piece / pieces
            knots.append((_mix(p, p2, t), w + (w2 - w) * t, _mix(u, u2, t)))
    knots.append(points[-1])
    return knots


def length(river):
    """Metres from the first to the last point of *river*."""
    return sum(math.dist(a[0], b[0]) for a, b in zip(river.points, river.points[1:]))


def _packed(axis):
    """A unit vector as the vertex's four bytes, blue first, read back as 0..1."""
    x, y, z = (math.floor((value * 0.5 + 0.5) * 255.0 + 0.5) / 255.0 for value in axis)
    return z, y, x, 0.0


def _level(a, b):
    return _unit((b[0] - a[0], 0.0, b[2] - a[2]))


def _mix(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def _minus(a, b):
    return tuple(x - y for x, y in zip(a, b))


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _unit(v):
    size = math.hypot(*v)
    return tuple(value / size for value in v) if size else (0.0, 0.0, 0.0)
