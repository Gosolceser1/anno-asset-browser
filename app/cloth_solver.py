"""The particles of one cloth and its step (cloth.py says where it is from in each game).

``of`` lets rust/cloth do it; Listed does the same in Python, number for number. The forces, and
what else is a game's own, come from outside. Both have ``residual``, how far the edges are from
their lengths, ``particles()``, ``step()``, ``reset()`` and ``show()``.
"""
from __future__ import annotations

import ctypes
import math
from array import array
from functools import cache
from itertools import batched, chain
from operator import itemgetter

import rust_library

VERSION = 2


def of(mesh, half, slack, colliders=()):
    """The solver of the cloth.ClothMesh *mesh*, at rest. *half*, *slack*: of cloth.Rules;
    *colliders*: what it hangs on (cloth_colliders.prepared)."""
    library = _library()
    try:
        return (Listed if library is None else _Compiled)(mesh, half, slack, colliders)
    except _Refused:
        return Listed(mesh, half, slack, colliders)


def compiled():
    """Whether rust/cloth is there."""
    return _library() is not None


class Listed:
    def __init__(self, mesh, half, slack, colliders):
        self._mesh, self._half, self._slack = mesh, half, slack
        self._colliders = colliders
        self._free = [1.0] * len(mesh.rest)
        for index in mesh.pinned:
            self._free[index] = 0.0
        self._from = {}     # what show was asked for -> what picks it out
        self.reset()

    def __getstate__(self):
        """For cloth_worker: what picks out is made again there."""
        return {**self.__dict__, "_from": {}}

    def reset(self):
        self._pos = [list(p) for p in self._mesh.rest]
        self._prev = [list(p) for p in self._mesh.rest]
        self.residual = 0.0
        self._normal = self._normals()

    def particles(self):
        """(the positions, the unit normals) of the particles, in the space of the mesh."""
        return self._pos, self._normal

    def step(self, dt, gravity, wind, weight, passes):
        """Go on by *dt* seconds with the forces *gravity* and *wind*. *weight*: the share of a
        correction that is taken in each of the *passes*."""
        pos, prev = self._pos, self._prev
        gx, gy, gz = (g * dt for g in gravity)
        wx, wy, wz = wind
        for index, (p, q, n, free) in enumerate(zip(pos, prev, self._normal, self._free)):
            push = (n[0] * wx + n[1] * wy + n[2] * wz) * dt
            nx = p[0] + (p[0] - q[0]) + (gx + n[0] * push) * free
            ny = p[1] + (p[1] - q[1]) + (gy + n[1] * push) * free
            nz = p[2] + (p[2] - q[2]) + (gz + n[2] * push) * free
            prev[index] = p
            pos[index] = [nx, ny, nz]
        self._tether()
        self._relax(weight, passes)
        pos, rest = self._pos, self._mesh.rest
        for index in self._mesh.pinned:
            pos[index] = [p + (r - p) for p, r in zip(pos[index], rest[index])]
        for push in self._colliders:
            push(pos, self._prev)
        self._normal = self._normals()

    def _tether(self):
        pos, slack = self._pos, self._slack
        for index, (anchor, path) in enumerate(zip(self._mesh.tether_anchor,
                                                   self._mesh.tether_len)):
            if path == math.inf:
                continue
            p, a = pos[index], pos[anchor]
            dx, dy, dz = a[0] - p[0], a[1] - p[1], a[2] - p[2]
            length = math.sqrt(dx * dx + dy * dy + dz * dz)
            over = length - slack * path
            if over > 0.0 and length > 0.0:
                k = over / length
                pos[index] = [p[0] + dx * k, p[1] + dy * k, p[2] + dz * k]

    def _relax(self, weight, passes):
        """Jacobi passes with Jakobsen's square-root-free correction."""
        mesh, pos, half = self._mesh, self._pos, self._half
        if not mesh.edges:
            return
        count = len(pos)
        # One list per axis: this loop is nearly all of a step's time.
        xs, ys, zs = ([p[axis] for p in pos] for axis in range(3))
        links = [(a, b, rest2) for (a, b), rest2 in zip(mesh.edges, mesh.rest_len2)]
        squares = 0.0
        for _ in range(passes):
            mx, my, mz = [0.0] * count, [0.0] * count, [0.0] * count
            squares = 0.0
            for a, b, rest2 in links:
                dx = xs[b] - xs[a]
                dy = ys[b] - ys[a]
                dz = zs[b] - zs[a]
                s = (half - rest2 / (dx * dx + dy * dy + dz * dz + rest2)) * half
                squares += s * s
                dx *= s
                dy *= s
                dz *= s
                mx[a] += dx
                my[a] += dy
                mz[a] += dz
                mx[b] -= dx
                my[b] -= dy
                mz[b] -= dz
            xs = [p + d * weight for p, d in zip(xs, mx)]
            ys = [p + d * weight for p, d in zip(ys, my)]
            zs = [p + d * weight for p, d in zip(zs, mz)]
        self.residual = math.sqrt(squares / mesh.vertex_count)
        self._pos = [list(p) for p in zip(xs, ys, zs)]

    def _normals(self):
        """Face normals summed per particle, normalised."""
        pos, sums = self._pos, [[0.0, 0.0, 0.0] for _ in self._pos]
        for face in self._mesh.faces:
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = (pos[index] for index in face)
            bx, by, bz, cx, cy, cz = bx - ax, by - ay, bz - az, cx - ax, cy - ay, cz - az
            x, y, z = by * cz - bz * cy, bz * cx - bx * cz, bx * cy - by * cx
            length = math.sqrt(x * x + y * y + z * z)
            if length <= 0.0:
                continue
            for index in face:
                own = sums[index]
                own[0] += x / length
                own[1] += y / length
                own[2] += z / length
        out = []
        for x, y, z in sums:
            length = math.sqrt(x * x + y * y + z * z)
            out.append((x / length, y / length, z / length) if length > 0.0
                       else (0.0, 0.0, 0.0))
        return out

    def show(self, place, corners, stride, data):
        """Write the position and the normal of each of the *corners* into *data*, which has
        *stride* numbers for one: its position first, its normal behind that and the two of its
        uv. A corner is the number of a particle, or this and all particles for its normal
        turned round. *place*: the Place it stands in, or None."""
        pick = self._from.get(id(corners))
        if pick is None:
            count = len(self._pos)
            pick = self._from[id(corners)] = (
                corners, itemgetter(*(corner % count for corner in corners)),
                itemgetter(*corners))
        _corners, positions, normals = pick
        points, ways = self.particles() if place is None else place.of(self)
        for axis, (values, turned) in enumerate(zip(zip(*points), zip(*ways))):
            data[axis::stride] = array("f", positions(values))
            data[axis + 5::stride] = array(
                "f", normals([*turned, *(-value for value in turned)]))


class Place:
    """Where one piece of cloth stands: the glTF 4x4 *matrix*, and *inverse*, that of its 3x3
    (rows)."""

    def __init__(self, matrix, inverse):
        self._matrix = tuple(matrix)
        self._normals = tuple(zip(*inverse))
        self.given = (ctypes.c_double * 25)(*self._matrix, *chain.from_iterable(self._normals))

    def __reduce__(self):
        return Place, (self._matrix, tuple(zip(*self._normals)))

    def of(self, solver):
        """(positions, unit normals) of the particles of *solver* here."""
        points, ways = solver.particles()
        m = self._matrix
        placed = [tuple(x * m[axis] + y * m[4 + axis] + z * m[8 + axis] + m[12 + axis]
                        for axis in range(3)) for x, y, z in points]
        (a, b, c), (d, e, f), (g, h, i) = self._normals
        turned = []
        for x, y, z in ways:
            x, y, z = x * a + y * d + z * g, x * b + y * e + z * h, x * c + y * f + z * i
            length = math.sqrt(x * x + y * y + z * z)
            length = length if length > 0.0 else 1.0
            turned.append((x / length, y / length, z / length))
        return placed, turned


def step_all(cloths):
    """Go on with ``[(a solver, what its step is given)]``, all of a picture at once."""
    if cloths and all(isinstance(own, _Compiled) for own, _given in cloths):
        _Compiled.step_all(cloths)
        return
    for own, given in cloths:
        own.step(*given)


# -- rust/cloth ---------------------------------------------------------
class _Refused(Exception):
    """The library does not take this cloth."""


class _Given(ctypes.Structure):
    """lib.rs, Given."""
    _fields_ = [(name, kind) for kind, names in (
        (ctypes.c_void_p, "rest anchors paths"), (ctypes.c_size_t, "particles"),
        (ctypes.c_void_p, "edges squares"), (ctypes.c_size_t, "edge_count"),
        (ctypes.c_void_p, "faces"), (ctypes.c_size_t, "face_count"),
        (ctypes.c_void_p, "pinned"), (ctypes.c_size_t, "pinned_count"),
        (ctypes.c_void_p, "colliders"), (ctypes.c_size_t, "collider_count"),
        (ctypes.c_double, "vertices half slack")) for name in names.split()]


class _Step(ctypes.Structure):
    """solver.rs, Step."""
    _fields_ = [("fall", ctypes.c_double * 3), ("wind", ctypes.c_double * 3),
                ("seconds", ctypes.c_double), ("weight", ctypes.c_double),
                ("passes", ctypes.c_uint32)]


class _Compiled:
    """The same as Listed; its particles are in the library."""

    def __init__(self, mesh, half, slack, colliders):
        self._cloth, self._library = ctypes.c_void_p(), _library()
        self._count, self._corners = len(mesh.rest), {}
        self.residual, self._told = 0.0, ctypes.c_double()
        self._to_residual = ctypes.byref(self._told)
        kept = []

        def listed(kind, values):
            kept.append(array(kind, values))
            return kept[-1].buffer_info()[0]

        flat = chain.from_iterable
        given = _Given(
            rest=listed("d", flat(mesh.rest)), anchors=listed("I", mesh.tether_anchor),
            paths=listed("d", mesh.tether_len), particles=self._count,
            edges=listed("I", flat(mesh.edges)), squares=listed("d", mesh.rest_len2),
            edge_count=len(mesh.edges),
            faces=listed("I", flat(mesh.faces)), face_count=len(mesh.faces),
            pinned=listed("I", mesh.pinned), pinned_count=len(mesh.pinned),
            colliders=listed("d", flat(collider.row() for collider in colliders)),
            collider_count=len(colliders),
            vertices=mesh.vertex_count, half=half, slack=slack)
        if self._library.anno_cloth_new(ctypes.byref(given), ctypes.byref(self._cloth)):
            raise _Refused

    def __del__(self):
        self._library.anno_cloth_free(self._cloth)

    def reset(self):
        self._go_on(None)

    def step(self, dt, gravity, wind, weight, passes):
        self._go_on(ctypes.byref(self.told(dt, gravity, wind, weight, passes)))

    @staticmethod
    def told(dt, gravity, wind, weight, passes):
        """What ``step`` is given, as the library reads it."""
        return _Step(tuple(g * dt for g in gravity), tuple(wind), dt, weight, passes)

    @staticmethod
    def step_all(cloths):
        """``step`` for ``[(a _Compiled, what it is given)]``, on several cores."""
        count = len(cloths)
        steps = (_Step * count)(*(own.told(*given) for own, given in cloths))
        residuals = (ctypes.c_double * count)()
        _Compiled._done(_library().anno_cloth_step_all(
            (ctypes.c_void_p * count)(*(own._cloth.value for own, _given in cloths)), steps,
            residuals, ctypes.c_size_t(count)))
        for (own, _given), residual in zip(cloths, residuals):
            own.residual = residual

    def _go_on(self, step):
        self._done(self._library.anno_cloth_step(self._cloth, step, self._to_residual))
        self.residual = self._told.value

    def particles(self):
        points, normals = (array("d", bytes(24 * self._count)) for _ in range(2))
        self._done(self._library.anno_cloth_particles(
            self._cloth, ctypes.c_size_t(self._count), *(
                ctypes.c_void_p(values.buffer_info()[0]) for values in (points, normals))))
        return [list(point) for point in batched(points, 3)], list(batched(normals, 3))

    def show(self, place, corners, stride, data):
        given = self._corners.get(id(corners))
        if given is None:
            given = self._corners[id(corners)] = corners, array("I", corners)
        address, length = data.buffer_info()
        self._done(self._library.anno_cloth_show(
            self._cloth, None if place is None else place.given,
            ctypes.c_void_p(given[1].buffer_info()[0]), ctypes.c_size_t(len(corners)),
            ctypes.c_size_t(stride), ctypes.c_void_p(address), ctypes.c_size_t(length)))

    @staticmethod
    def _done(told):
        if told != rust_library.DONE:
            raise RuntimeError(f"anno_cloth said {told}")


@cache
def _library():
    """rust/cloth, None without it. Its calls take microseconds: they keep Python's lock, as
    another thread could otherwise make the picture wait at each of them."""
    library = rust_library.load("cloth", VERSION)
    return None if library is None else ctypes.PyDLL(library._name, handle=library._handle)
