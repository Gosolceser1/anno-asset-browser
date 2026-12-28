"""Anno 1800's bloom: the numbers of default.pfx and posteffect_aa_bloom.fx.

PROVEN, PostEffect_RunFrame 0x141ee6030: the ambient's PostBlur goes to the
shader as written (cbPostEffect +0x0); BloomBias and BloomBrightness are raised
to the power it loads at 0x141ee60c8 (+0x4 and +0x8). Everything else is a
literal of the shipped shader. Its cUseEyeAdaptation needs CPostEffectManager
+0x330, which the constructor sets to 0 (0x141e8416e), so it is not used.
"""
from __future__ import annotations

import re
from typing import NamedTuple

import debug_tools
import engine_runtime
import shader_sources

GAME = "1800"
EFFECT = "data/shaders/fx/posteffect_aa_bloom.fx"
_POWER = (0x141EE60C8, "f30f1035")      # installed exe: instruction, its first bytes
_TAGS = ("BloomBias", "BloomBrightness", "PostBlur")
_NUMBER = r"([0-9.]+)f?"
_STEP = re.compile(rf"offsets\[\d+\]\s*=\s*dir\s*\*\s*\(texelSize\s*\*\s*{_NUMBER}\s*\*\s*scale")
_WEIGHT = re.compile(rf"weights\[\d+\]\s*=\s*{_NUMBER}")
_SCALE = re.compile(rf"psBlur\(float2\(\s*{_NUMBER}\s*,\s*{_NUMBER}\s*\)\s*,\s*{_NUMBER}\s*\)")
_LIMIT = re.compile(rf"MAX_BRIGHTNESS\s*=\s*{_NUMBER}")


class Bloom(NamedTuple):
    """What one ambient's bloom needs."""
    bias: float
    brightness: float
    post_blur: float
    limit: float            # the brightest light it takes
    steps: tuple            # texels between the blur's samples, one side
    weights: tuple          # the middle sample's, then one per step
    passes: tuple           # (x, y, scale) of each blur, in order
    factors: tuple          # scene, first blur, second blur


def shader_numbers(text):
    """``(limit, steps, weights, passes, bloom factors, blur factors)`` of the
    shipped shader's *text*, or None when it reads differently."""
    text = shader_sources.strip_comments(text)
    limit = _LIMIT.search(text)
    steps = tuple(float(value) for value in _STEP.findall(text))
    weights = tuple(float(value) for value in _WEIGHT.findall(text))
    passes = tuple(tuple(map(float, found)) for found in _SCALE.findall(text))
    bloom, blur = (_factors(text, name) for name in ("bloomFactors", "blurFactors"))
    # The shader writes both sides of the blur, each with its own weight.
    if (not limit or not steps or len(weights) != 1 + 2 * len(steps)
            or weights[1::2] != weights[2::2] or len(passes) != 4 or None in (bloom, blur)):
        return None
    return float(limit[1]), steps, weights[:1] + weights[1::2], passes, bloom, blur


def _factors(text, name):
    found = re.search(rf"\b{name}\s*=\s*float3\(([^)]*)\)", text)
    return tuple(float(part) for part in found[1].split(",")) if found else None


def of_ambient(ambient_text, read_text=None):
    """The :class:`Bloom` of an ambient document, or None (reported)."""
    values = [_tag(ambient_text, tag) for tag in _TAGS]
    source = shader_sources.source_text(GAME, EFFECT, read=read_text)
    numbers = shader_numbers(source) if source else None
    reader = engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    power = reader.rip_float(*_POWER, "BloomPower")
    if None in (*values, numbers, power):
        debug_tools.log("lighting", "Anno 1800 bloom NOT FOUND; it is not drawn", level="WARN",
                        code="NF-BLOOM-1800", power=str(power), shader=numbers is not None,
                        **dict(zip(_TAGS, map(str, values))))
        return None
    bias, brightness, post_blur = values
    limit, steps, weights, passes, bloom, blur = numbers
    return Bloom(abs(bias) ** power, abs(brightness) ** power, post_blur, limit, steps, weights,
                 passes, tuple(a + (b - a) * post_blur for a, b in zip(bloom, blur)))


def _tag(text, tag):
    found = re.search(rf"<{tag}>\s*([0-9.eE+-]+)\s*<", text or "")
    return float(found[1]) if found else None
