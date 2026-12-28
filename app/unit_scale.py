"""How large the games draw people, animals and quest objects at a distance.

Both games ship a table of CFG folders whose objects grow with their distance
from the camera (``unit_scales.xml``: ScaleStart from DistanceStart on,
ScaleEnd up to DistanceEnd, a straight line over the squared distance in
between). Anno 1800's people are drawn 1.3 times their modelled size close by
and twice that size far away.

Decoded from the executables; the squared distance *d* already holds the
camera factor F once, and the rule multiplies it in again:

* 1800: table match 0x141d06fb0, rule 0x141ca61d0, distance 0x141d14520
  (centre of the CFG's Center/Extent box minus its half diagonal), camera
  factor ``F = (tan(fov * a) / tan(b)) ** 2`` 0x141c7b882.
* 117: table match 0x14a725340, rule 0x14a24e530, distance 0x14252edf0 (to the
  nearest point of the box), camera factor 0x1423065e1.

Only whole objects are looked up: the asset itself and each feedback actor. A
file nested in a CFG has no object of its own (its root is loaded as kind 0, not
as a MAIN: 1800 0x141ca14e4 and 0x141e59210, 117 0x14232c223 and 0x14255716b)
and grows with its parent. Not reproduced: the up to 10% by which both games
lengthen the distance from an object's position on the island.

A DISTANCESCALE_TRANSFORM sizes one part of an object by the same rule, over the
distance of the whole object, unless the table names that object (117 0x14232b190,
1800 0x141ca0770). An object mounted on another takes over its distance (117
0x1424ae35e, 1800 0x141ca6590).
"""
from __future__ import annotations

import math
import re
from typing import NamedTuple

import cfg_text as cfg_reader
import engine_runtime

_TABLES = {
    "1800": "data/config/engine/unit_scales/unit_scales.xml",   # 0x141e55bb0
    "117": "data/base/config/engine/unit_scales.xml",           # 0x14ac592ee
}
# (instruction, bytes before the RIP-relative address) of the factor's a and b;
# 117's are those of the installed build, 0x1423065e9/0x1423065fd in the
# analysed one.
_CAMERA = {
    "1800": ((0x141C7B88A, "f30f5905"), (0x141C7B8AA, "f30f1005")),
    "117": ((0x142307719, "c5f25905"), (0x14230772D, "c5fa1005")),
}
_FACTORS = {}        # (game, camera angle) -> F
STEP = "DISTANCESCALE_TRANSFORM"
_FIELDS = ("ScaleStart", "ScaleEnd", "DistanceStart", "DistanceEnd")


class Rule(NamedTuple):
    """One entry of the table, its distances squared as the engine keeps them."""
    start: float
    end: float
    start_sq: float
    end_sq: float

    def scale(self, distance_sq):
        if distance_sq <= self.end_sq:
            return self.end
        if distance_sq > self.start_sq:
            return self.start
        share = (distance_sq - self.end_sq) / (self.start_sq - self.end_sq)
        return share * (self.start - self.end) + self.end


def rule_of(block):
    """The Rule *block* writes out, an entry of the table or a STEP; None when a
    number of it is missing."""
    values = [cfg_reader.cfg_field(block, name) for name in _FIELDS]
    if None in values:
        return None
    start, end, far, near = map(float, values)
    return Rule(start, end, far * far, near * near)


class Eye(NamedTuple):
    """The viewer's camera: where it stands and its vertical angle (radians)."""
    position: tuple
    fov: float


class Table:
    """The shipped table of one game."""

    def __init__(self, game, text):
        self.game = str(game)
        self._paths = []        # (path, Rule), the one that wins a tie first
        blocks = re.findall(r"<UnitScale>(.*?)</UnitScale>", text or "", re.S)
        if self.game == "117":
            blocks.reverse()    # 117 searches from the last entry on
        for block in blocks:
            rule = rule_of(block)
            if rule is None:
                continue
            self._paths.extend((path.strip().lower(), rule)
                               for path in re.findall(r"<Path>([^<]*)</Path>", block))

    def rule(self, cfg_path):
        """The Rule of the longest path *cfg_path* starts with, or None."""
        name = cfg_path.replace("\\", "/").lower()
        found = max((entry for entry in self._paths if name.startswith(entry[0])),
                    key=lambda entry: len(entry[0]), default=None)
        return found[1] if found else None

    def record(self, cfg_path, cfg_text, world):
        """What the viewer needs to size the object *cfg_path* placed at
        *world*, as JSON; None when the table does not name it or its size
        never changes from the modelled one."""
        rule = self.rule(cfg_path)
        if rule is None or rule.start == rule.end == 1.0:
            return None
        return {**self._object(cfg_text, world), "rule": list(rule)}

    def measure(self, cfg_path, cfg_text, world, carrier=None):
        """What the STEPs in the object *cfg_path* placed at *world* go by: its
        ``record`` without a rule, or None when the table names it, for its parts
        keep their size then. *carrier*: that of the object it is mounted on."""
        if self.rule(cfg_path) is not None:
            return None
        return carrier or self._object(cfg_text, world)

    def _object(self, cfg_text, world):
        head = cfg_text.split("<Config>", 2)
        own = head[1] if len(head) > 1 else ""      # MAIN's fields, before its entries
        box = [[float(cfg_reader.cfg_field(own, f"{name}.{axis}") or 0.0) for axis in "xyz"]
               for name in ("Center", "Extent")]
        return {"game": self.game, "center": box[0], "extent": box[1], "world": list(world)}


def table(game, read_text):
    """The Table of *game*; *read_text(path)* reads a file of the archives."""
    path = _TABLES.get(str(game))
    return Table(game, read_text(path) if path else "")


def scaling(size, about):
    """The matrix that makes everything *size* times as large, seen from the
    point *about*."""
    rest = [value * (1.0 - size) for value in about]
    return [size, 0.0, 0.0, 0.0, 0.0, size, 0.0, 0.0, 0.0, 0.0, size, 0.0, *rest, 1.0]


def mirrored(record):
    """*record* on the other side of the X mirror (M * P * M)."""
    world = [-value if (index % 4 == 0) != (index // 4 == 0) else value
             for index, value in enumerate(record["world"])]
    center = [-record["center"][0], *record["center"][1:]]
    return {**record, "world": world, "center": center}


def camera_factor(game, fov):
    """F of a camera of vertical angle *fov*, or None when a number of it is
    NOT FOUND in the executable."""
    if (game, fov) not in _FACTORS:
        reader = engine_runtime.open_reader(game, engine_runtime.installed_root(game))
        half, reference = (
            reader.rip_float(at, form, "UnitScaleCamera" + name)
            for (at, form), name in zip(_CAMERA[game], ("Half", "Reference")))
        _FACTORS[game, fov] = (None if half is None or reference is None else
                               (math.tan(fov * half) / math.tan(reference)) ** 2)
    return _FACTORS[game, fov]


class UnitScale:
    """Sizes one object of a package as the camera and the object move."""

    def __init__(self, record):
        self.game = record["game"]
        self.rule = Rule(*record["rule"])
        self.world = record["world"]
        self._center, self._extent = record["center"], record["extent"]
        self._box = self._box_at(self.world)
        self._last = (None, None, None)     # eye, move and what sized() gave

    def scale(self, eye, move=None):
        """The factor for *eye*, with the object *move*d from its place."""
        factor = camera_factor(self.game, eye.fov)
        if factor is None:
            return 1.0
        # Its own factor and the one its distance already holds.
        center, reach = (self._box if move is None
                         else self._box_at(self._placed(move)))
        return self.rule.scale(self._distance_sq(eye, center, reach) * factor * factor)

    def matrix(self, eye, move=None):
        """The matrix that sizes the *move*d object about its origin, or None
        when it keeps its size."""
        size = self.scale(eye, move)
        return None if size == 1.0 else scaling(size, self._placed(move)[12:15])

    def sized(self, eye, move):
        """*move* (None: stands as placed) followed by the sizing."""
        from rdm_skin import mat_mul
        if move is not None and not any(move):
            return move                                 # hidden
        if eye is None:
            return move
        # All parts of one person ask the same in turn.
        last_eye, last_move, result = self._last
        if eye is not last_eye or move != last_move:
            matrix = self.matrix(eye, move)
            result = (move if matrix is None else
                      matrix if move is None else mat_mul(matrix, move))
            self._last = (eye, move, result)
        return result

    def _placed(self, move):
        from rdm_skin import mat_mul
        return self.world if move is None else mat_mul(move, self.world)

    def _box_at(self, world):
        """``(centre, half size)`` of the object's upright box at *world*."""
        x, y, z = self._center
        a, b, c = self._extent
        return ([world[i] * x + world[4 + i] * y + world[8 + i] * z + world[12 + i]
                 for i in range(3)],
                [abs(world[i]) * a + abs(world[4 + i]) * b + abs(world[8 + i]) * c
                 for i in range(3)])

    def _distance_sq(self, eye, center, reach):
        """Squared distance to the object's box, as its game measures it."""
        offset = [abs(at - middle) for at, middle in zip(eye.position, center)]
        if self.game == "117":
            return sum(max(off - half, 0.0) ** 2 for off, half in zip(offset, reach))
        return max(sum(off * off for off in offset) - sum(half * half for half in reach), 0.0)


def viewer_eye(viewer, width, height):
    """The Eye of the viewer's orbit camera; its orthographic view uses the
    camera the perspective one would have."""
    from gl_viewer import perspective_camera
    from rdm_skin import mat_inverse
    projection, view, _scale = perspective_camera(viewer, width, height)
    return Eye(tuple(mat_inverse(view)[12:15]), 2.0 * math.atan(1.0 / projection[5]))
