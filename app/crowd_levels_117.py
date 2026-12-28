"""Which of its meshes a person of Anno 117 is drawn with.

A person has up to five, ``_lod0`` the finest. The game takes one for each object that
stands by itself, as somebody who walks (selector 0x1424b4f70 of the analysed exe, called
through 0x1424bbb70), and one for a figure of an audience at all its places (through
0x1424bb810): by how much of the picture the ball around ONE person covers
(0x1424c0b90 leaves the places out of its box when there are several) and by how
far it is, both measured at the model's own position, not at its places.

The numbers are the engine settings' (``LODAreas``, ``LODMinDistances``,
``LODBias``); a mesh can bring areas of its own (0x142622070). The viewer takes
the best ViewDistance level. The game also stops drawing what is too small; the
viewer does not.
"""
from __future__ import annotations

import math
import re
import struct
from array import array
from dataclasses import dataclass
from xml.etree import ElementTree

import debug_tools
import figure_steps
import rdm_mesh
import rust_library
import shader_sources

GAME = "117"
_SETTINGS_FILE = "data/base/config/engine/enginesettings/default.xml"
LEVELS = 5
_OWN_AREAS = 0x1C           # in the root of a mesh file


@dataclass(frozen=True)
class Rules:
    areas: tuple            # below area i the figure may take mesh i + 1 ...
    distances: tuple        # ... when it is further away than this
    bias: float


@dataclass(frozen=True)
class Figure:
    """A person's meshes. *meshes*: level -> material slot -> its corners for
    bones numbered as in the finest one (gl_viewer.interleave_vertices)."""
    meshes: dict
    half: tuple             # half the size of its box
    areas: tuple


def rules():
    """The ``Rules``, or None (reported) when a number is NOT FOUND."""
    text = shader_sources.source_text(GAME, _SETTINGS_FILE)
    try:
        view = ElementTree.fromstring(text or "").find("ViewDistance")
        best = max((level for level in view if level.tag.startswith("QualityLevel")),
                   key=lambda level: int(level.tag[len("QualityLevel"):]))
        return Rules(*(tuple(float(view.findtext(f"{name}/LOD{level}"))
                             for level in range(LEVELS))
                       for name in ("LODAreas", "LODMinDistances")),
                     float(best.findtext("LODBias")))
    except (ElementTree.ParseError, TypeError, ValueError, AttributeError):
        debug_tools.log("viewer", "LOD numbers NOT FOUND; people keep their finest mesh",
                        level="WARN", code="NF-CROWD-LOD", path=_SETTINGS_FILE)
        return None


def figure(read, path, known):
    """The ``Figure`` of the mesh file *path* (``_lod0``), or None when it has no
    simpler mesh that fits. *read*: path -> bytes or None; *known*: the Rules."""
    head, number, tail = re.fullmatch(r"(.*_lod)(\d)(\.rdm)", path, re.I).groups() \
        if re.fullmatch(r".*_lod\d\.rdm", path, re.I) else ("", "", "")
    if number != "0":
        return None
    finest = rdm_mesh.parse(read(path))
    if finest.skeleton is None:
        return None
    slots = {slot for mesh in finest.meshes for slot, *_range in mesh.groups}
    meshes, areas = {}, known.areas
    for level in range(1, LEVELS):
        data = read(f"{head}{level}{tail}")
        if not data:
            continue
        found = corners(rdm_mesh.parse(data), finest.skeleton.names)
        if found is None or not set(found) <= slots:
            debug_tools.log("viewer", "simpler mesh does not fit the finest; left out",
                            level="WARN", path=path, lod=level)
            continue
        meshes[level] = found
        own = rdm_mesh.root_floats(data, _OWN_AREAS)    # those of the simplest count
        areas = (*own, *known.areas[len(own):])
    if not meshes:
        return None
    axes = [array("f") for _axis in range(3)]
    for mesh in finest.meshes:
        for axis, values in enumerate(axes):
            values.extend(mesh.positions[axis::3])
    return Figure(meshes, tuple((max(values) - min(values)) / 2 for values in axes), areas)


def corners(rdm, bones):
    """Material slot -> the corners of *rdm* as the viewer's skinned vertex buffer
    has them, its joints numbered by their names in *bones*. None: other bones."""
    if rdm.skeleton is None or set(rdm.skeleton.names) != set(bones):
        return None
    number = [float(bones.index(name)) for name in rdm.skeleton.names]
    found = {}
    for mesh in rdm.meshes:
        if None in (mesh.uvs, mesh.normals, mesh.joints, mesh.weights) or mesh.more_influences:
            return None
        rows = []
        for at in range(len(mesh.positions) // 3):
            weights = mesh.weights[at * 4:at * 4 + 4]
            total = sum(weights) or 1
            rows.append((
                *mesh.positions[at * 3:at * 3 + 3], *mesh.uvs[at * 2:at * 2 + 2],
                *mesh.normals[at * 3:at * 3 + 3],
                *(number[joint] if weight else 0.0 for joint, weight in zip(
                    mesh.joints[at * 4:at * 4 + 4], weights)),
                *(weight / total for weight in weights)))
        for slot, first, count in mesh.groups:
            out = found.setdefault(slot, array("f"))
            for at in mesh.indices[first:first + count]:
                out.extend(rows[at])
    return found


class Chooser:
    """Picks the meshes of the audience of one model. *figures*: mesh path in
    lower case -> ``Figure``."""

    def __init__(self, known, figures):
        self.rules, self.figures = known, figures

    def level(self, name, world, view, proj, distance=None):
        """The level of the figure *name* placed by the matrix *world* in the
        picture of the camera *view*, *proj*; *distance*: for a camera without
        one of its own. All matrices by columns."""
        made = self.figures[name]
        centre = [sum(view[axis + 4 * k] * value for k, value in enumerate((*world[12:15], 1.0)))
                  for axis in range(3)]
        size = [math.hypot(*world[4 * k:4 * k + 3]) for k in range(3)]
        radius = math.hypot(*(half * scale for half, scale in zip(made.half, size)))
        area = picture_area(centre, radius, proj, flat=distance is not None)
        return choose(self.rules, made.areas, area,
                      math.hypot(*centre) if distance is None else distance, made.meshes)


    def rows(self, names):
        """The ``Rows`` of people with the figures *names*, for ``levels``."""
        return Rows(self, names)


class Rows:
    """Many people whose levels are asked for together, by the compiled library if it is there
    (rust/picture people_levels.rs)."""

    _FLOATS = 24            # a person's: matrix, half the box, areas, which meshes there are

    def __init__(self, chooser, names):
        self._chooser, self._names = chooser, names
        self._calls = figure_steps.library_calls()
        self._numbers = array("d")
        for name in names:
            made = chooser.figures[name]
            self._numbers.extend((*bytes(16), *made.half, *made.areas[:LEVELS - 1],
                                  sum(1 << level for level in made.meshes)))
        self._found = array("B", bytes(len(names)))
        known = chooser.rules
        self._rules = array("d", (*known.distances[:LEVELS - 1], known.bias))

    def place(self, number, world):
        """Person *number* stands at the matrix *world* now."""
        at = number * self._FLOATS
        self._numbers[at:at + 16] = array("d", world)

    def levels(self, view, proj, distance=None):
        """``Chooser.level`` of each."""
        numbers = self._numbers
        if self._calls is not None:
            camera = array("d", (*view, *proj, math.nan if distance is None else distance))
            if self._calls["people_levels"](
                    figure_steps.address(numbers), len(numbers), figure_steps.address(camera),
                    figure_steps.address(self._rules),
                    figure_steps.address(self._found)) == rust_library.DONE:
                return self._found.tolist()
        return [self._chooser.level(name, numbers[at:at + 16], view, proj, distance)
                for name, at in zip(self._names, range(0, len(numbers), self._FLOATS))]


def picture_area(centre, radius, proj, flat=False):
    """How much of the picture (4 is all of it) the rectangle around a ball
    covers (0x14242d150); *flat*: for a camera without perspective."""
    x, y, z = centre
    room = z * z - radius * radius
    if flat:
        return 4 * radius * radius * proj[0] * proj[5]
    if room <= 0:
        return math.inf         # it reaches the eye
    return (proj[0] * proj[5] * 4 * radius * radius
            * math.sqrt((x * x + room) * (y * y + room)) / (room * room))


def choose(known, areas, area, distance, there):
    """The level for *area* and *distance*; what is not *there* gives way to the
    next simpler one, at last to the finest."""
    area, level = area * known.bias, 0
    for finer in range(LEVELS - 1):
        if areas[finer] > area and distance > known.distances[finer] * known.bias:
            level = finer + 1
    return next((simpler for simpler in range(level, LEVELS) if simpler in there),
                max(there)) if level else 0
