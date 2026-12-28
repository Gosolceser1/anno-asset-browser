"""A small model for the picture beside the one on show: the archers and their arrows.

Everything slow is done here, once and away from the drawing: its corners in one
buffer and the poses of its clips, one for every step.
"""
from __future__ import annotations

import math
from array import array
from typing import NamedTuple

import gl_figure_surface

FLOATS = 16             # a corner: place, picture, normal, joints, weights
STEPS = 30              # poses a second
_WHOLE = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)


class Clip(NamedTuple):
    """The poses of a sequence, each the 16 numbers of all joints in a row."""
    poses: tuple
    seconds: float

    def at(self, seconds):
        """The pose *seconds* into it; it starts again at its end."""
        return self.poses[min(int(seconds % self.seconds * STEPS), len(self.poses) - 1)]


class Figure(NamedTuple):
    """*corners* (FLOATS each), *runs* ``(material, first corner, corners)``, the
    *images* and *factors* of the materials, those that are cut *masked*, and the
    number of *joints*. *surfaces* and *maps* (role -> material -> image): what each material is
    made of, see gl_figure_surface."""
    corners: array
    runs: tuple
    images: dict
    factors: dict
    masked: frozenset
    joints: int
    surfaces: dict = {}
    maps: dict = {}


STILL = Clip((array("f", _WHOLE),), 1.0)


def _normals(triangles):
    """The direction every place on *triangles* looks: the mean of what meets there."""
    found = {}
    for places, *_rest in triangles:
        a, b, c = places
        u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
        way = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2],
               u[0] * v[1] - u[1] * v[0])
        for place in places:
            total = found.setdefault(place, [0.0, 0.0, 0.0])
            for i in range(3):
                total[i] += way[i]
    for way in found.values():
        long = math.hypot(*way) or 1.0
        way[:] = [part / long for part in way]
    return found


def figure(model):
    """The Figure of a GlbModel."""
    normals, skins = _normals(model.triangles), model.vertex_skin or None
    shipped = getattr(model, "triangle_normals", None)
    joints = len(model.skin.names) if model.skin is not None else 1
    by_material = {}
    for number, triangle in enumerate(model.triangles):
        by_material.setdefault(triangle[2], []).append(number)
    corners, runs = array("f"), []
    for material, numbers in sorted(by_material.items()):
        first = len(corners) // FLOATS
        for number in numbers:
            places, pictures = model.triangles[number][:2]
            looks = shipped[number] if shipped else None
            for corner, (place, picture) in enumerate(zip(places, pictures)):
                skin = skins[number * 3 + corner] if skins else None
                own, weights = skin or ((joints - 1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))
                way = looks[corner] if looks else normals[place]
                corners.extend((*place, *picture[:2], *way, *own, *weights))
        runs.append((material, first, len(corners) // FLOATS - first))
    alphas = getattr(model, "material_alpha", None) or {}
    return Figure(corners, tuple(runs), dict(getattr(model, "embedded_textures", None) or {}),
                  dict(getattr(model, "material_factors", None) or {}),
                  frozenset(name for name, kind in alphas.items() if kind == "MASK"), joints,
                  dict(getattr(model, "material_surfaces", None) or {}), _maps(model))


def _maps(model):
    found = getattr(model, "material_maps", None) or {}
    return {role: {material: image for material, image in (found.get(role) or {}).items()
                   if image is not None} for role in gl_figure_surface.MAPS}


def clip(model, animation, seconds):
    """The Clip of *animation* (rdm_skin.PackageAnimation), *seconds* long."""
    poses = []
    for step in range(max(1, round(seconds * STEPS))):
        pose = array("f")
        for matrix in model.skin.sample(animation, step / STEPS):
            pose.extend(matrix)
        poses.append(pose)
    return Clip(tuple(poses), seconds)


def posed(corners, pose):
    """The places of *corners* (Figure.corners, three to a triangle) in *pose*."""
    found = []
    for at in range(0, len(corners), FLOATS):
        x, y, z = corners[at:at + 3]
        place = [0.0, 0.0, 0.0]
        for joint, weight in zip(corners[at + 8:at + 12], corners[at + 12:at + 16]):
            if weight > 0.0:
                m = pose[int(joint) * 16:int(joint) * 16 + 16]
                for i in range(3):
                    place[i] += (x * m[i] + y * m[4 + i] + z * m[8 + i] + m[12 + i]) * weight
        found.append(tuple(place))
    return found


def vanishes(corners, before, after):
    """The places in the pose *before* of the triangles that *after* no longer shows:
    the arrow that left the bow."""
    here, there = posed(corners, before), posed(corners, after)
    found = []
    for at in range(0, len(here), 3):
        if _side(here[at:at + 3]) > 1e-6 and _side(there[at:at + 3]) < 1e-6:
            found += here[at:at + 3]
    return found


def _side(places):
    return max(math.dist(a, b) for a, b in zip(places, (*places[1:], places[0])))
