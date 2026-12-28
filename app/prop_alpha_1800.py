"""Which texels of an Anno 1800 prop are cut away: in the picture, at leaves
seen from the side, and in the sun's shadow.

Every prop effect tests its texture's alpha itself, in two ways. With edge
smoothing (MSAA_ENABLED) plants, grass and ground details show in as many of a
pixel's samples as their alpha gives (SoftwareAlphaToCoverage); without it a
pixel is there or not, and prop_terrain_object.fxh (Grass, Pebble) raises the
.prp's cAlphaRef to look alike. prop_plant.fx also drops leaves seen from the
side and has a limit of its own for shadows, cShadowAlphaRef; prop_grass.fx and
prop_decal_detail.fx leave ENABLE_PROP_SHADOW_CASTING out, so they cast none.
Anno1800.exe agrees: the prop category function 0x141d82b70 withholds its first
bit from the types 2, 5 and 7 (Grass, Decal, Decal Detail).

Everything is read from the shipped shaders. Pollution (cAirQuality, a
scenario's) is taken as none.
"""
from __future__ import annotations

import functools
import posixpath
import re
from typing import NamedTuple

import shader_sources
import ssao_glsl

GAME = "1800"
_FLOAT = r"([0-9]*\.?[0-9]+)f?"


class EffectAlpha(NamedTuple):
    """What an effect does with alpha limits; None: not at all."""
    raise_by: float | None      # Grass unsmoothed: min(cAlphaRef * raise_by, most)
    most: float | None
    early: float | None         # smoothed: below cAlphaRef * early nothing is drawn
    gain: float | None          # smoothed: shown share = lerp(cAlphaRef, alpha, gain)
    edge_power: float | None    # Plant: alpha * edge is what the early test takes
    shadow_field: str           # the .prp field with the shadow's limit, "" the picture's
    casts: bool


class Tests(NamedTuple):
    """The alpha tests of one material."""
    limit: float                # in the picture
    single: float               # where a pixel has one sample: depth, picking
    edge: tuple                 # (smallest alpha * |normal . to eye| ^ (power * leaf mask), power)
    soft: tuple                 # (cAlphaRef, gain) of the shown share; (0, 0): all or nothing
    casts: bool                 # into the sun's shadow map
    shadow: float


def tests(info, limit, smooth):
    """The :class:`Tests` of a material; *limit*: its own, *smooth*: the
    picture has several samples a pixel."""
    info = info or {}
    rule = _effect(info.get("shader_effect")) if info.get("prop_type") else None
    if rule is None:
        return Tests(limit, limit, (0.0, 0.0), (0.0, 0.0), True, limit)
    own = _number(info, "cAlphaRef")
    edge = ((own * rule.early, rule.edge_power)
            if own is not None and rule.edge_power is not None else (0.0, 0.0))
    shadow = _number(info, rule.shadow_field) if rule.shadow_field else None
    shadow = limit if shadow is None else shadow
    if smooth and own is not None and rule.gain:
        # The first sample is there once the share is above 0.
        first = max(own * (1.0 - 1.0 / rule.gain), own * rule.early)
        return Tests(own * rule.early, first, edge, (own, rule.gain), rule.casts, shadow)
    if own is not None and rule.raise_by is not None:
        limit = min(own * rule.raise_by, rule.most)
    return Tests(limit, limit, edge, (0.0, 0.0), rule.casts, shadow)


def _number(info, field):
    try:
        return float(dict((info or {}).get("prp_settings") or ()).get(field))
    except (TypeError, ValueError):
        return None


def _effect(path):
    return _read(str(path), shader_sources._source_version()) if path else None


@functools.lru_cache(maxsize=64)
def _read(path, _version):
    """The :class:`EffectAlpha` of a prop effect, None when it is unreadable."""
    path = path.replace("\\", "/").lower()
    if "/" not in path:
        path = shader_sources.effect_path_for_basename(path) or ""
    text = shader_sources.source_text(GAME, path) if path else None
    if text is None or not posixpath.basename(path).startswith("prop_"):
        return None
    text = shader_sources.strip_comments(text)
    # The effects of the terrain's plants are one shared file with switches.
    for include in shader_sources.INCLUDE.findall(text):
        if not posixpath.basename(include).startswith("prop_"):
            continue
        shared = shader_sources.source_text(
            GAME, posixpath.normpath(posixpath.join(posixpath.dirname(path), include)))
        if shared is None:
            return None
        text += shader_sources.strip_comments(shared)
    raised = re.search(rf"AlphaTest\([^;]*min\(\s*cAlphaRef\s*\*\s*(\w+)\s*,\s*{_FLOAT}\s*\)", text)
    by = raised and re.search(rf"#define\s+{raised[1]}\s+{_FLOAT}", text)
    if raised and not by:
        return None
    early = re.search(rf"AlphaTest\([^;]*\b(?:cA|a)lphaRef\s*\*\s*{_FLOAT}\s*\)", text)
    gain = re.search(rf"lerp\(\s*(?:cA|a)lphaRef\s*,[^;,]*,\s*{_FLOAT}\s*\)", text)
    if bool(early) != bool(gain):
        return None
    edge = early and "cameraAlpha" in early[0]
    power = edge and re.search(rf"edgeAlphaIntensity\s*=\s*{_FLOAT}\s*;", text)
    if edge and not power:
        return None
    shadow = re.search(r"technique\s+\w*Shadow\b", text)
    body = ssao_glsl.function_text(text, r"technique\s+\w*Shadow\b") if shadow else ""
    switch = re.search(r"#\s*ifdef\s+(\w+)", body)
    casts = "SetVertexShader" in body and (
        switch is None or bool(re.search(rf"(?m)^\s*#\s*define\s+{switch[1]}\b", text)))
    test = ssao_glsl.function_text(text, r"\bvoid\s+ps\w*Shadow\s*\(")
    field = re.search(r"\bc(?:Shadow)?AlphaRef\b", test)
    return EffectAlpha(by and float(by[1]), raised and float(raised[2]),
                       early and float(early[1]), gain and float(gain[1]),
                       float(power[1]) if power else None,
                       field[0] if field else "", casts)
