"""The gun that fires at a building in the Show menu, with its crew and its shell: each game's
own (artillery_1800, artillery_117). That it stands there and fires is a look of the viewer; the
models, how they move, what they fire and when it leaves the barrel are the game's.
"""
from __future__ import annotations

import math
from array import array
from typing import NamedTuple

import figures
import gun_ground

MOST_JOINTS = 128       # gl_figures.MOST_JOINTS: a gun with its crew has more
CLIP = 6.0              # seconds of the clip that are shown: then the camera is far away


class Part(NamedTuple):
    """A figures.Figure of the gun or its crew, and the figures.Clip it plays."""
    figure: object
    clip: object


class Shell(NamedTuple):
    """The *figure* of the shell, its *middle*, how *long* it is, half as *thick* as it is, on
    which side of x its *tip* is, and whether it is *round*: that one tumbles."""
    figure: object
    pose: object
    middle: tuple
    long: float
    thick: float
    tip: float
    round: bool


class Artillery(NamedTuple):
    """The Parts while it *waits* and those while it *fires*, for what is there and who holds what
    is not the same; the shell *leaves* that many seconds after the clip began, at the place
    *muzzle* and the unit *way*, both in the gun's own space, with the model of a Shell and the
    *angle* in radians; *box*: the (low, high) of the gun; *ground*: what it stands on."""
    waits: tuple
    fires: tuple
    shell: Shell
    leaves: float
    muzzle: tuple
    way: tuple
    angle: float
    box: tuple
    ground: gun_ground.Ground = gun_ground.Ground()

    @property
    def size(self):
        return math.dist(*self.box)

    def stands(self, place, toward):
        """The matrix of the gun at *place* that fires in the level unit way *toward* (x, z)."""
        x, z = self.way[0], self.way[2]
        flat = math.hypot(x, z) or 1.0
        x, z = x / flat, z / flat
        turn, spin = x * toward[0] + z * toward[1], z * toward[0] - x * toward[1]
        return (turn, 0.0, -spin, 0.0, 0.0, 1.0, 0.0, 0.0, spin, 0.0, turn, 0.0, *place, 1.0)

    def muzzle_at(self, place, toward):
        return moved(self.stands(place, toward), self.muzzle)

    def middle_at(self, place, toward):
        low, high = self.box
        return moved(self.stands(place, toward), [0.5 * (a + b) for a, b in zip(low, high)])

    def way_at(self, toward):
        return moved(self.stands((0.0, 0.0, 0.0), toward), self.way)

    def posed(self, seconds):
        """``[(figure, pose)]`` so many seconds after it began to fire; before that it waits."""
        if seconds < 0.0:
            return [(part.figure, part.clip.at(seconds % part.clip.seconds))
                    for part in self.waits]
        return [(part.figure, part.clip.poses[min(
            int(seconds * figures.STEPS), len(part.clip.poses) - 1)]) for part in self.fires]


def moved(matrix, place):
    x, y, z = place
    return tuple(matrix[i] * x + matrix[4 + i] * y + matrix[8 + i] * z + matrix[12 + i]
                 for i in range(3))


def limits(places):
    return tuple(tuple(pick(place[axis] for place in places) for axis in range(3))
                 for pick in (min, max))


def without(figure, materials):
    """The Figure without what has one of the *materials*."""
    return figure._replace(runs=tuple(run for run in figure.runs if run[0] not in materials))


def only(figure, materials):
    """The Figure with nothing but what has one of the *materials*."""
    return figure._replace(runs=tuple(run for run in figure.runs if run[0] in materials))


def split(figure, most=MOST_JOINTS):
    """``[(a Figure with no more than so many joints, the numbers of its joints in the whole)]``.
    Each triangle is in one of them."""
    found = []
    size = figures.FLOATS
    for material, first, count in figure.runs:
        for at in range(first, first + count, 3):
            corners = figure.corners[at * size:(at + 3) * size]
            joints = {int(corners[c * size + 8 + i]) for c in range(3) for i in range(4)
                      if corners[c * size + 12 + i] > 0.0}
            for own, runs in found:
                if len(own.keys() | joints) <= most:
                    break
            else:
                own, runs = {}, {}
                found.append((own, runs))
            for joint in sorted(joints):
                own.setdefault(joint, len(own))
            for c in range(3):
                for i in range(4):
                    corners[c * size + 8 + i] = own.get(int(corners[c * size + 8 + i]), 0)
            runs.setdefault(material, array("f")).extend(corners)
    made = []
    for own, by_material in found:
        corners, runs = array("f"), []
        for material, several in by_material.items():
            runs.append((material, len(corners) // size, len(several) // size))
            corners.extend(several)
        used = {run[0] for run in runs}
        made.append((figures.Figure(
            corners, tuple(runs), {name: image for name, image in figure.images.items()
                                   if name in used},
            figure.factors, figure.masked, max(1, len(own)), figure.surfaces,
            {role: {name: image for name, image in images.items() if name in used}
             for role, images in figure.maps.items()}), tuple(own)))
    return made


def clip_of(clip, joints):
    """The figures.Clip of those *joints* alone."""
    poses = []
    for pose in clip.poses:
        own = array("f")
        for joint in joints:
            own.extend(pose[16 * joint:16 * joint + 16])
        poses.append(own)
    return figures.Clip(tuple(poses), clip.seconds)


def parts_of(figure, clip):
    """The Parts of a gun whose whole *figure* plays the *clip*."""
    return tuple(Part(own, clip_of(clip, joints)) for own, joints in split(figure))


def box_of(parts):
    """The (low, high) of all *parts* when their clips begin."""
    return limits([place for part in parts
                   for place in figures.posed(part.figure.corners, part.clip.poses[0])])


def shell_of(model, round_one):
    """The Shell of a GlbModel."""
    figure = figures.figure(model)
    pose = array("f", list(figures.STILL.poses[0]) * figure.joints)
    low, high = limits([tuple(figure.corners[at:at + 3])
                        for at in range(0, len(figure.corners), figures.FLOATS)])
    across = [b - a for a, b in zip(low, high)]
    return Shell(figure, pose, tuple(0.5 * (a + b) for a, b in zip(low, high)), across[0],
                 0.5 * max(across[1:]), -1.0 if getattr(model, "mirror_x", False) else 1.0,
                 round_one)
