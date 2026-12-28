"""Each game's parallax mapping numbers, read from its shipped shaders.

Both games step through the height map the same way, with different sample
counts and a different camera fade (functions_parallax.fxh; 1800 keeps its
fade in model_pbr.fx):

* 1800: ``MAX * scale`` samples, gone at 60 units: ``(60 - d) / 16``;
* 117: ``max(MAX, MAX * scale)`` view and ``min(MAX, MAX * scale)`` shadow
  samples, and a fade written as ``60 - d / 16``, so it only ends at 960.

117's HIGH_QUALITY_PARALLAX branch is left out: 20 compiled variants of one
effect define it, none of them a building material.
"""
from __future__ import annotations

from collections import namedtuple

import shader_sources

PARALLAX = "data/shaders/include/functions_parallax.fxh"
MODEL_PBR_1800 = "data/shaders/fx/model_pbr.fx"
_NUMBER = r"([0-9]*\.?[0-9]+)"
_VIEW = r"#ifndef\s+HIGH_QUALITY_PARALLAX\b.*?"
_SHADOW = r"float\s+ParallaxSelfShadowing\b.*?"

# view/shadow: (fewest, most) samples; fade: (start, length) in world units.
Rules = namedtuple("Rules", "view shadow fade")


def rules(game):
    """The game's ``Rules``, or None when a number is NOT FOUND (logged by
    shader_sources): the surface is then drawn flat."""
    game = str(game)
    fade_source = PARALLAX if game == "117" else MODEL_PBR_1800

    def number(path, before, name):
        return shader_sources.source_number(
            game, path, rf"(?s){before}const\s+float\s+{name}\s*=\s*{_NUMBER}", name)

    view = _VIEW if game == "117" else ""
    found = Rules(
        (number(PARALLAX, view, "MIN_SAMPLES"), number(PARALLAX, view, "MAX_SAMPLES")),
        (number(PARALLAX, _SHADOW, "MIN_SAMPLES"), number(PARALLAX, _SHADOW, "MAX_SAMPLES")),
        (number(fade_source, "", "maxParallaxDistance"),
         number(fade_source, "", "(?i:parallaxFadeDistance)")))
    return None if any(value is None for pair in found for value in pair) else found
