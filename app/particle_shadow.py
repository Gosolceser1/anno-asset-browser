"""Which particles the sun's shadow falls on, and how much, in both games.

A CFG entry asks for it with ReceiveShadows. Additive, scene-bending and wave
materials never take it: Anno1800.exe 0x141cb7150-0x141cb7197 defines
PARTICLE_USE_SHADOWMAP (entry +0xd0), Anno117.exe 0x1425a3380 sets
PCF_USE_SHADOWMAP (0x800, entry +0xf8). particle.fx psMain and
functions_particles.fxh ParticleShading then weaken the sun, before
Anno 117 adds its lamps. The numbers are read from those shaders.
"""
from __future__ import annotations

from dataclasses import dataclass

import shader_sources

_SHADING = {"1800": "data/shaders/fx/particle.fx",
            "117": "data/shaders/include/functions_particles.fxh"}
_CALL = {"1800": "psShadow2Obj", "117": "GetShadow"}
_NUMBER = r"([0-9]*\.?[0-9]+)f?"


@dataclass(frozen=True)
class Rules:
    """One game's numbers, read from its shader."""
    influence: float     # SHADOWMAP_INFLUENCE
    radius: float        # filterRadius, texels
    samples: int


def rules(game, read=None):
    """*game*'s :class:`Rules`, or None when one is NOT FOUND."""
    game = str(game)
    if game not in _SHADING:
        return None

    def number(pattern, name, group=1):
        return shader_sources.source_number(game, _SHADING[game], pattern, name,
                                            read=read, group=group)

    call = rf"=\s*{_CALL[game]}\(\s*{_NUMBER}\s*,\s*(\d+)\s*,"
    influence = number(rf"#define\s+SHADOWMAP_INFLUENCE\s+{_NUMBER}", "SHADOWMAP_INFLUENCE")
    radius, samples = number(call, "ParticleShadowRadius"), number(call, "ParticleShadowSamples", 2)
    if None in (influence, radius, samples):
        return None
    return Rules(influence, radius, int(samples))


def falls_on(record, material):
    """True when the shadow falls on *material*'s particles of the entry *record*."""
    return bool(record.get("shadows")) and not material.additive and material.draws_colour \
        and not material.bends_scene


def sun_left(found, shadow):
    """The share of the sun that *shadow* (1: none) leaves; the shaders follow this."""
    return (1.0 - found.influence) * (1.0 - shadow) + shadow
