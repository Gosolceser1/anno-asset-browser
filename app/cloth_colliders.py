"""What a cloth hangs on: the shapes of a CFG's <Collisions>, in both games.

The kinds, in the order of the name table: Plane, Cylinder, Sphere, Box. A CLOTH
names them by <CollisionIndex>, their number in the CFG. Each frame behind the
pins the step puts every shape into the cloth's space and asks it to push the
particles out. A particle inside goes a little past the surface and stands still
there (its last position is set too):

* Sphere: the radius is the shape's scale;
* Cylinder: Length along its y axis, round ends, Radius;
* Box: Extents to either side; the nearest point of the box counts, so a particle
  in its middle has no way out: the numbers break and the next step starts the
  cloth over at rest, as shipped;
* Plane: everything below its y axis comes up to it.

PROVEN in each exe on its own:

Anno117.exe (analysed copy): reader 0x14231d610, name table 0x145568478, use of
the index 0x1425332f0, space 0x142312bb0, slot 4 of the vtables 0x145568578
(Sphere 0x142313b80), 0x1455685c0 (Cylinder 0x142312090), 0x1455684a0 (Box
0x142311370), 0x1455684e8 (Plane 0x142313140).

Anno1800.exe: reader 0x141c949a0, name table 0x1451f0840, index 0x141c931b0 (kept
at +0xd0) and its use at 0x141d88420, space 0x141c87d70, slot 4 of the vtables
0x1451f0868 (Sphere 0x141c890a0), 0x1451f0500 (Cylinder 0x141c86f70), 0x1451f0548
(Box 0x141c85f90), 0x1451f0470 (Plane 0x141c88430). A shape can be off there (bit 0
of +0x38); that a CFG's own is on from the start is INFERRED.

Left out: a shape or cloth that hangs on a bone alone (5 cloths and 2 shapes of
117's files do, none of 1800's), because the two then move against each other.
"""
from __future__ import annotations

import itertools
import math
import re

import cfg_text
import debug_tools
import package_glb
import transform_steps

_SIZES = {"plane": (), "sphere": (), "cylinder": ("Length", "Radius"),
          "box": ("Extents.x", "Extents.y", "Extents.z")}


def records(text, block):
    """The shapes the CLOTH *block* of the CFG *text* hangs on, in its space:
    ``{"kind", "turn" (quaternion xyzw), "at", "scale", "size"}`` each."""
    named = [int(value) for value in _all(block, "CollisionIndex") if value.isdigit()]
    if not named:
        return []
    shapes = cfg_text.config_blocks(cfg_text.cfg_section(text, "Collisions") or "", "COLLISION")
    frame = package_glb.orient_components(block)
    found = []
    for index in named:
        shape = _shape(shapes[index]) if index < len(shapes) else None
        if shape is None:
            _left_out("no such shape", index)
        elif _hangs(block) != _hangs(shapes[index]):
            _left_out("one of the two hangs on a bone", index)
        elif frame["uniform_scale"] == 0.0:
            _left_out("the cloth has no size", index)
        else:
            found.append(_seen_from(frame, shape))
    return found


def _all(block, tag):
    return re.findall(rf"<{tag}>\s*([^<]*?)\s*</{tag}>", block, re.I)


def _hangs(block):
    link = transform_steps.bone_link(block)
    return None if link is None else transform_steps.bone_fields(link)


def _shape(block):
    kind = (cfg_text.cfg_field(block, "CollisionType") or "").strip().lower()
    if kind not in _SIZES:
        return None
    try:
        size = [float(cfg_text.cfg_field(block, tag)) for tag in _SIZES[kind]]
    except (TypeError, ValueError):
        return None
    placed = package_glb.orient_components(block)
    return {"kind": kind, "turn": placed["rotation"], "at": placed["position"],
            "scale": placed["uniform_scale"], "size": size}


def _left_out(why, index):
    debug_tools.log("cloth", f"cloth collider left out: {why}", level="WARN",
                    code="NF-CLOTH-COLLIDER", index=index)


def _seen_from(frame, shape):
    back = _conjugate(frame["rotation"])
    away = [p - q for p, q in zip(shape["at"], frame["position"])]
    scale = frame["uniform_scale"]
    return {"kind": shape["kind"], "turn": list(_product(back, shape["turn"])),
            "at": [value / scale for value in _turned(back, away)],
            "scale": shape["scale"] / scale, "size": shape["size"]}


def _conjugate(turn):
    return -turn[0], -turn[1], -turn[2], turn[3]


def _product(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def _turned(turn, vector):
    return _product(_product(turn, (*vector, 0.0)), _conjugate(turn))[:3]


def margin(edge, half, growth, most, level):
    """How far a particle stays off: *half* the longest *edge*, less on finer levels."""
    return min(half * edge, most / growth ** (level - 1))


def prepared(shapes, margin, clear):
    """The Collider of every record in *shapes*. *margin*: how far a particle stays off;
    *clear*: what it goes further, in shares of its way from the shape (metres for a plane)."""
    makers = {"plane": _plane, "sphere": _sphere, "cylinder": _cylinder, "box": _box}
    return [makers[shape["kind"]](shape, margin, clear) for shape in shapes]


class Collider:
    """Pushes the particles of a cloth out of one shape: what is closer than *radius* to the
    point ``nearest(p)`` of it goes there. *numbers*: what rust/cloth needs of the shape."""

    kind: int                   # solver.rs, Collider::of
    _MOST = 15                  # numbers that a shape has

    def __init__(self, radius, clear, numbers):
        self._radius, self._clear, self._numbers = radius, clear, tuple(numbers)

    def row(self):
        return (self.kind, self._radius, self._clear, *self._numbers,
                *(0.0,) * (self._MOST - len(self._numbers)))

    def placed(self, matrix):
        """This shape where the column-major glTF *matrix* (one size for all axes) puts it."""
        size = math.hypot(*matrix[:3])
        return type(self)(self._radius * size, self._clear * self._grows(size),
                          self._moved(matrix, size))

    def _grows(self, _size):
        return 1.0

    def _moved(self, matrix, size):
        raise NotImplementedError

    def __call__(self, positions, previous):
        for index, p in enumerate(positions):
            to = self.pushed(p)
            if to is not None:
                positions[index], previous[index] = to, list(to)

    def pushed(self, p):
        """Where a particle at *p* goes; None when it may stay."""
        x, y, z = self.nearest(*p)
        dx, dy, dz = p[0] - x, p[1] - y, p[2] - z
        square = dx * dx + dy * dy + dz * dz
        if not square < self._radius * self._radius:
            return None
        share = self._radius / math.sqrt(square) + self._clear if square > 0.0 else math.nan
        return [x + dx * share, y + dy * share, z + dz * share]

    def nearest(self, x, y, z):
        raise NotImplementedError


def _way(matrix, vector):
    x, y, z = vector
    return tuple(x * matrix[axis] + y * matrix[4 + axis] + z * matrix[8 + axis]
                 for axis in range(3))


def _point(matrix, point):
    return tuple(way + matrix[12 + axis] for axis, way in enumerate(_way(matrix, point)))


class _Plane(Collider):
    kind = 0

    def _grows(self, size):
        return size                 # it clears by a length, the others by a share

    def _moved(self, matrix, size):
        *up, height = self._numbers
        at = _point(matrix, [value * height for value in up])
        up = [value / size for value in _way(matrix, up)]
        return (*up, up[0] * at[0] + up[1] * at[1] + up[2] * at[2])

    def pushed(self, p):
        (x, y, z), (nx, ny, nz, height) = p, self._numbers
        above = x * nx + y * ny + z * nz
        if not above < height:
            return None
        rise = height - above - self._clear
        return [x + nx * rise, y + ny * rise, z + nz * rise]


class _Sphere(Collider):
    kind = 1

    def _moved(self, matrix, _size):
        return _point(matrix, self._numbers)

    def nearest(self, _x, _y, _z):
        return self._numbers


class _Cylinder(Collider):
    kind = 2

    def _moved(self, matrix, size):
        *start, dx, dy, dz, whole = self._numbers
        return (*_point(matrix, start), *_way(matrix, (dx, dy, dz)), whole * size * size)

    def nearest(self, x, y, z):
        a, b, c, dx, dy, dz, whole = self._numbers
        share = (x - a) * dx + (y - b) * dy + (z - c) * dz
        share = 0.0 if share <= 0.0 else 1.0 if share >= whole else share / whole
        return a + dx * share, b + dy * share, c + dz * share


class _Box(Collider):
    kind = 3

    def _moved(self, matrix, size):
        at, axes, reach = self._numbers[:3], self._numbers[3:12], self._numbers[12:]
        turned = (_way(matrix, axes[first:first + 3]) for first in (0, 3, 6))
        return (*_point(matrix, at), *(value / size for axis in turned for value in axis),
                *(value * size for value in reach))

    def nearest(self, x, y, z):
        a, b, c, *axes = self._numbers
        x, y, z = x - a, y - b, z - c
        for axis, reach in enumerate(axes[9:]):
            dx, dy, dz = axes[3 * axis:3 * axis + 3]
            share = max(-reach, min(reach, x * dx + y * dy + z * dz))
            a, b, c = a + dx * share, b + dy * share, c + dz * share
        return a, b, c


def _sphere(shape, margin, clear):
    return _Sphere(shape["scale"] + margin, clear, shape["at"])


def _cylinder(shape, margin, clear):
    length, radius = shape["size"]
    reach = length * 0.5 * shape["scale"]
    along = _turned(shape["turn"], (0.0, reach, 0.0))
    start = (p - d for p, d in zip(shape["at"], along))
    way = [2.0 * d for d in along]
    return _Cylinder(radius * shape["scale"] + margin, clear,
                     (*start, *way, sum(d * d for d in way)))


def _box(shape, margin, clear):
    axes = (_turned(shape["turn"], axis) for axis in
            ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)))
    return _Box(margin, clear, (*shape["at"], *itertools.chain.from_iterable(axes),
                                *(size * shape["scale"] for size in shape["size"])))


def _plane(shape, _margin, clear):
    up = _turned(shape["turn"], (0.0, 1.0, 0.0))
    return _Plane(0.0, clear, (*up, sum(n * v for n, v in zip(up, shape["at"]))))
