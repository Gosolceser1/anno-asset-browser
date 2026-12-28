"""What the triangles of a model lack, counted without writing them all out.

The people of a large building are few meshes that stand there hundreds of times. A
list of all their triangles was 2 million objects that stayed in memory, and to go
through it held the pictures up for seconds: here each mesh is looked at once and
counts as often as it is there.
"""
from __future__ import annotations

import ctypes
import time
from array import array
from collections import Counter
from dataclasses import dataclass, field

FLAT = 1e-14            # a triangle with a smaller squared normal has no area
AT_ONCE = 500           # so many triangles are looked at between two rests
WORK_SHARE = 0.25       # of one processor core, when it is to go gently
SHORTEST = 0.002        # seconds of work before a rest is worth it
LONGEST_REST = 0.1      # seconds


@dataclass
class Census:
    triangles: int = 0
    with_normals: int = 0
    without_uvs: int = 0
    flat: Counter = field(default_factory=Counter)      # material -> triangles without area
    materials: Counter = field(default_factory=Counter)     # material -> triangles

    def add(self, material, times, found):
        count, normals, without_uvs, flat = found
        self.triangles += count * times
        self.with_normals += normals * times
        self.without_uvs += without_uvs * times
        self.materials[material] += count * times
        if flat:
            self.flat[material] += flat * times


class Rests:
    """Leaves the processor to the pictures for the greater part of the time."""

    def __init__(self, share=WORK_SHARE):
        self._share, self._since = share, time.perf_counter()

    def __call__(self):
        worked = time.perf_counter() - self._since
        if worked >= SHORTEST:
            time.sleep(min(worked * (1.0 / self._share - 1.0), LONGEST_REST))
            self._since = time.perf_counter()


def _never():
    """No rest."""


def of_model(model, rest=_never):
    """The Census of *model*; *rest* is called again and again meanwhile."""
    found, surface = Census(), getattr(model, "surface", None)
    if surface is None:
        triangles = list(getattr(model, "triangles", None) or ())
        normals = list(getattr(model, "triangle_normals", None) or ())
        by_material = {}
        for number, triangle in enumerate(triangles):
            own = by_material.setdefault(triangle[2], ([], []))
            own[0].append(triangle)
            own[1].append(normals[number] if number < len(normals) else None)
        for material, (own, facing) in by_material.items():
            found.add(material, 1, _looked_at(own, facing, rest))
        return found
    for block, times in surface.meshes():
        if block.primitive is None:
            found.add(block.material, times, _looked_at(
                block.written("triangles"), block.written("normals"), rest))
            continue
        counted = _counted(block.primitive)
        if counted is not None:
            found.add(block.material, times, counted)
            rest()
            continue
        # A few at a time: written() would keep them, and make all without a rest.
        for first in range(0, block.count, AT_ONCE):
            last = min(first + AT_ONCE, block.count)
            found.add(block.material, times, _looked_at(
                block.primitive.triangles(block.material, first, last),
                block.primitive.normals(first, last), rest))
    return found


def _counted(primitive):
    """What ``_looked_at`` finds for all of *primitive*, by the compiled library
    (rust/picture census.rs); None without it."""
    # Not above: debug_tools has this module, and nearly all that these need has debug_tools.
    import compiled_mesh
    import figure_steps
    import rust_library
    mesh, found = compiled_mesh.of(primitive), array("Q", bytes(3 * 8))
    if mesh is None:
        return None
    textured, faced = (len(axes[0]) if axes else 0 for axes in (
        primitive.vertices.texture, primitive.vertices.facing))
    if figure_steps.library_calls()["census"](
            ctypes.byref(mesh), textured, faced, FLAT,
            figure_steps.address(found)) != rust_library.DONE:
        return None
    normals, without_uvs, flat = found
    return len(primitive), normals, without_uvs, flat


def _looked_at(triangles, normals, rest):
    """``(triangles, those with normals, those without texture corners, flat ones)``."""
    without_uvs = flat = 0
    for first in range(0, len(triangles), AT_ONCE):
        for points, uvs, _material in triangles[first:first + AT_ONCE]:
            without_uvs += not uvs
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = points
            ux, uy, uz = bx - ax, by - ay, bz - az
            vx, vy, vz = cx - ax, cy - ay, cz - az
            nx, ny, nz = uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx
            flat += nx * nx + ny * ny + nz * nz < FLAT
        rest()
    return len(triangles), sum(map(bool, normals)), without_uvs, flat
