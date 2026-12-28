"""How a refractive particle bends the picture behind it (both games).

particle.fx ``psRefractive`` (Anno 1800) and particle_bindless.fx
``ParticleShadingRefractive`` (Anno 117) are the same code: the particle's
alpha moves the place it samples a copy of the scene colour, and it covers
the scene with that sample. Every number is read from the game's own shader
source; one that is missing means the material is not drawn (NF).
"""
from __future__ import annotations

from dataclasses import dataclass

import shader_sources

EFFECTS = {"1800": "data/shaders/fx/particle.fx",
           "117": "data/shaders/fx/particle_bindless.fx"}
_NUMBER = r"([0-9.]+)f?"
_PATTERNS = {
    "alpha_power": rf"alpha\s*=\s*AbsPow\(\s*refractionFactor\s*,\s*{_NUMBER}",
    "alpha_clip": rf"clip\(\s*alpha\s*-\s*{_NUMBER}",
    "strength": rf"REFRACTION_STRENGTH\s*=\s*{_NUMBER}",
    "far_strength": rf"minRefractionStrength\s*=\s*{_NUMBER}",
    "far_distance": rf"maxRefractionDistVS\s*=\s*{_NUMBER}",
}
_DIRECTION = r"REFRACT_DIRECTION_TS\s*=\s*float2\s*\([^)]*\)"


@dataclass(frozen=True)
class RefractionRules:
    alpha_power: float      # cover = (texture alpha x particle alpha) ^ this
    alpha_clip: float
    strength: float         # largest shift, in screen widths / heights
    far_strength: float     # share of it left at far_distance and beyond
    far_distance: float     # view depth in metres
    direction: tuple        # Direct3D screen direction (v runs down)


def rules(game, read=None):
    """*game*'s RefractionRules, or None when a number was not found."""
    effect = EFFECTS.get(str(game))
    if effect is None:
        return None
    numbers = {name: shader_sources.source_number(game, effect, pattern, name, read=read)
               for name, pattern in _PATTERNS.items()}
    direction = shader_sources.source_numbers(
        game, effect, _DIRECTION, "REFRACT_DIRECTION_TS", read=read, count=2)
    if direction is None or None in numbers.values():
        return None
    return RefractionRules(direction=direction, **numbers)


def bend(found, alpha, depth):
    """``(cover, (right, down))`` for a fragment whose texture x particle
    alpha is *alpha*, *depth* metres from the camera: how much it covers the
    scene and where it samples the copy, in shares of the screen. The
    reference for gl_refraction's shader; None where the game clips."""
    cover = abs(alpha) ** found.alpha_power
    if cover < found.alpha_clip:
        return None
    share = min(max(depth / found.far_distance, 0.0), 1.0)
    shift = found.strength * alpha * (1.0 + (found.far_strength - 1.0) * share)
    return cover, (found.direction[0] * shift, found.direction[1] * shift)
