"""Blender's viewport lighting controls: their values, and what they do to a
studio world.

Names, ranges and defaults follow Blender 5.3 (makesrna/intern/rna_space.cc,
the viewport of its factory startup file). The studio world and its settings
are one set for both shading modes; only Scene Lights and Scene World are kept
per mode (View3DShading.flag / prop flags *_RENDER).
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field

import daytime
from studio_worlds import DEFAULT_WORLD, WORLDS

GAME_WORLD = "Game"  # Blender's Scene World: the game's own light
# The same at the game's other times of day; "Game" itself is the day.
GAME_WORLDS = (GAME_WORLD, *(f"{GAME_WORLD} {name}" for name in daytime.TIMES
                             if name != "Day"))
IDENTITY = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)


def game_time(world):
    """The time of day a world of the game is held at ("" for its day and for
    the studio worlds)."""
    name = (world or "").strip().title()
    return name[len(GAME_WORLD):].strip() if name in GAME_WORLDS else ""


def night_in(world, game_light):
    """Whether it is night in *world*: the game's own Moment (daytime) when the
    shown *game_light* has one, else True or False."""
    moment = (game_light or {}).get("moment") if game_time(world) else None
    return (world or "").strip().lower().endswith("night") if moment is None else moment


@dataclass
class StudioSettings:
    """The settings of a studio world. *rotation* is in radians."""
    rotation: float = 0.0
    strength: float = 1.0
    opacity: float = 0.0
    blur: float = 0.5
    world_space: bool = True


@dataclass
class ShadingState:
    """What the viewport shows, kept from one opened asset to the next."""
    mode: str = "rendered"
    studio_world: str = DEFAULT_WORLD.title()
    game_world: str = GAME_WORLD
    settings: StudioSettings = field(default_factory=StudioSettings)
    scene_lights: dict = field(default_factory=lambda: {"material": False, "rendered": True})
    scene_world: dict = field(default_factory=lambda: {"material": False, "rendered": True})

    @property
    def world(self):
        """The world the current mode is lit by."""
        return self.game_world if self.scene_world[self.mode] else self.studio_world

    def choose_world(self, name):
        self.scene_world[self.mode] = name in GAME_WORLDS
        if name in GAME_WORLDS:
            self.game_world = name
        else:
            self.studio_world = name


def to_picture(settings, view):
    """3x3 (rows) from a world direction to one in the studio picture.

    *view* is the camera's column-major 4x4. eevee_lookdev.cc turns the
    picture about the up axis; without World Space Lighting it first takes the
    direction into the camera's axes, so the light follows the camera.
    """
    c, s = math.cos(settings.rotation), math.sin(settings.rotation)
    turn = (c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c)
    if settings.world_space:
        return turn
    camera = tuple(view[column * 4 + row] for row in range(3) for column in range(3))
    return tuple(sum(turn[row * 3 + k] * camera[k * 3 + column] for k in range(3))
                 for row in range(3) for column in range(3))


def _turned_sky(sky, m):
    """The sky polynomial f(m n) as coefficients of n (order: studio_worlds)."""
    channels = []
    for band in zip(*sky):
        mean, y, z, x, xz, yz, upright, xy, across = band
        linear = (x, y, z)
        # f = n^T q n, with 3y^2-1 written as 2y^2-x^2-z^2 on the unit sphere.
        q = ((across - upright, xy / 2.0, xz / 2.0),
             (xy / 2.0, 2.0 * upright, yz / 2.0),
             (xz / 2.0, yz / 2.0, -across - upright))
        x, y, z = (sum(m[k * 3 + i] * linear[k] for k in range(3)) for i in range(3))
        t = [[sum(m[a * 3 + i] * q[a][b] * m[b * 3 + j] for a in range(3) for b in range(3))
              for j in range(3)] for i in range(3)]
        channels.append((mean, y, z, x, 2.0 * t[0][2], 2.0 * t[1][2], t[1][1] / 2.0,
                         2.0 * t[0][1], (t[0][0] - t[2][2]) / 2.0))
    return tuple(zip(*channels))


def studio_light(world, settings, view):
    """The light of studio world *world* (its key in WORLDS) under *settings*:
    ``sh``, ``sun_dir``, ``sun_col`` as in studio_worlds, and ``to_picture``."""
    source = WORLDS[world]
    m = to_picture(settings, view)
    sun = source["sun_dir"]
    return {
        "sh": tuple(tuple(value * settings.strength for value in band)
                    for band in _turned_sky(source["sh"], m)),
        "sun_dir": tuple(sum(m[k * 3 + i] * sun[k] for k in range(3)) for i in range(3)),
        "sun_col": tuple(value * settings.strength for value in source["sun_col"]),
        "to_picture": m,
    }
