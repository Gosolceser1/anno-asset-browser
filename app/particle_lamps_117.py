"""Lamps on Anno 117's smoke with 6-way light maps.

Of the point lights around an effect the two that are strongest at its centre
light it (functions_lighting_base.fxh GetPointLights6WayLighting, called by
particle_bindless.fx ProcessVertex); each adds its colour x attenuation x the light
maps' answer to its direction (functions_particles.fxh ParticleShading). Spot
lights and further lamps reach only the materials with ComplexLighting.
"""
from __future__ import annotations

import math

import lamp_steps
import scene_markers
import shader_sources

GAME = "117"
MOST = 2        # GetPointLights6WayLighting keeps idMax1 and idMax2
_SOURCE = "data/shaders/include/functions_lighting_base.fxh"


def radius_share(read=None):
    """LIGHT_RADIUS_RANGE_FACTOR: a lamp's own size, of its reach; None: NOT FOUND."""
    return shader_sources.source_number(
        GAME, _SOURCE, r"#define\s+LIGHT_RADIUS_RANGE_FACTOR\s+([0-9.]+)",
        "LIGHT_RADIUS_RANGE_FACTOR", read=read)


def attenuation(reach, radius, distance):
    """functions_light.fxh GetPointLightAttenuation."""
    r2, d2 = radius * radius, distance * distance
    left = min(max(1.0 - d2 / (reach * reach), 0.0), 1.0)
    return 2.0 / (r2 + d2 + distance * math.sqrt(d2 + r2)) * left


class Shining:
    """The shining *lamps* of a picture; called with a place it gives the ``strongest`` there.
    *share*: ``radius_share``."""

    def __init__(self, lamps, seconds, share):
        self._lamps, self._seconds, self._share, self._points = lamps, seconds, share, None

    def __call__(self, place):
        return self.at((place,))[0]

    def at(self, places):
        """The lamps for each of *places*."""
        rows = lamp_steps.rows_of(self._lamps, GAME, self._seconds)
        found = rows.strongest(self._share, places, MOST)
        if found is None:               # without the library
            if self._points is None:
                self._points = points(self._lamps, self._seconds)
            found = [strongest(self._points, self._share, place) for place in places]
        return found


def points(lamps, seconds):
    """``(place, reach, colour)`` of the shining *lamps* that are point lights."""
    return [(scene_markers.light_position_at(lamp, seconds), reach,
             scene_markers.light_color_at(lamp, GAME, seconds))
            for lamp in lamps
            if scene_markers.light_spot(lamp) is None
            and (reach := scene_markers.light_reach(lamp, GAME)) > 0.0]


def strongest(lamps, share, place):
    """The lamps (points) that light an effect centred at *place*: ``(place,
    reach, colour, radius)``, the strongest first."""
    found = []
    x, _y, z = place
    for at, reach, colour in lamps:
        # Hundreds of effects and lamps in every frame: most are far apart.
        if not (-reach < at[0] - x < reach and -reach < at[2] - z < reach):
            continue
        distance = math.dist(at, place)
        if distance < reach:
            radius = share * reach
            found.append((attenuation(reach, radius, max(distance, 1e-6)),
                          (tuple(at), reach, tuple(colour), radius)))
    found.sort(key=lambda item: -item[0])
    return tuple(lamp for _strength, lamp in found[:MOST])
