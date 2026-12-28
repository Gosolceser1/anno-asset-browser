"""How much sharper Anno 117 samples a material's colour texture.

The game's GetDiffuseColor (model_common.fxh) shrinks the texture gradients,
which picks a more detailed mip level than usual: "Sample next more detailed
mip". The factor depends on the effect: buildings and decals use the value of
the deferred pass that draws them, trees override it with 1, skin has its own,
and effects with their own sampling (glass, cloth, water) have none.
All factors are read from the shipped shader sources. Anno 1800 has no such rule.
"""
from __future__ import annotations

import posixpath
import re

import shader_sources

GAME = "117"
PLAIN = 1.0
MODEL_COMMON = "data/shaders/include/model_common.fxh"
OVERRIDE = "OVERRIDE_ALBEDO_MIP_BIAS_FACTOR"
_NUMBER = r"([0-9]*\.?[0-9]+)"
_DEFERRED_FACTOR = (r"#ifdef\s+USING_DEFERRED_SHADING\s+float\s+mipBiasFactor\s*=\s*" + _NUMBER)
_OWN_FACTOR = re.compile(r"\bconst\s+float\s+mipBiasFactor\s*=\s*" + _NUMBER)
_SHARED_SAMPLING = re.compile(r"\b(?:GetDiffuseColor|psBaseDiffuse)\s*\(")
_INCLUDE = re.compile(r'#include\s+"([^"]+)"')


def colour_gradient_scale(effect):
    """Factor on the colour texture's gradients for a shipped Anno 117 effect.

    ``PLAIN`` when the effect samples normally or its source is NOT FOUND
    (shader_sources logs that).
    """
    path = shader_sources.effect_path_for_basename(effect)
    source = shader_sources.source_text(GAME, path) if path else None
    if source is None:
        return PLAIN
    source = shader_sources.strip_comments(source)
    override = shader_sources.parse_effect_define(source, OVERRIDE)
    if override:
        return float(override.rstrip("fF"))
    own = _OWN_FACTOR.search(source)
    if own:
        return float(own.group(1))
    if not _uses_shared_sampling(path, source, set()):
        return PLAIN
    factor = shader_sources.source_number(GAME, MODEL_COMMON, _DEFERRED_FACTOR, "mipBiasFactor")
    return PLAIN if factor is None else factor


def _uses_shared_sampling(path, source, seen):
    """True when the effect, or a file it includes, calls the game's sampler.

    model_common.fxh itself is left out: it defines the sampler for everyone.
    """
    if _SHARED_SAMPLING.search(source):
        return True
    for name in _INCLUDE.findall(source):
        included = posixpath.normpath(posixpath.join(posixpath.dirname(path), name)).lower()
        if included == MODEL_COMMON or included in seen:
            continue
        seen.add(included)
        text = shader_sources.source_text(GAME, included)
        if text and _uses_shared_sampling(included, shader_sources.strip_comments(text), seen):
            return True
    return False
