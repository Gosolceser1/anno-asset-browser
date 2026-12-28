"""The numbers of the probe lookup that only the games' shipped shaders have.

Each game's own files are read; the two texts are alike but not taken for so.
"""
from __future__ import annotations

import re

import shader_sources

LIGHTING = "data/shaders/include/functions_lighting_base.fxh"
PROBE = "data/shaders/include/functions_probe.fxh"
RANDOM = "data/shaders/include/functions_random.fxh"

_FORMS = {      # name -> (file, pattern of the numbers)
    "offset": (PROBE, r"#define\s+PROBE_SAMPLE_OFFSET\s+([\d.]+)"),
    "ranges": (PROBE, r"#define\s+OCCLUSION_SH_RANGE\s+float4\(([^)]*)\)"),
    "bounce_ranges": (PROBE, r"#define\s+IRRADIANCE_SH_RANGE\s+float4\(([^)]*)\)"),
    "lift": (LIGHTING, r"terrainHeight\s*=\s*SampleTerrainHeightMap\([^;]*\)\s*-\s*([\d.]+)\s*;"),
    "boost": (LIGHTING, r"\bdirBoost\s*=\s*([\d.]+)\s*;"),
    "radius": (LIGHTING, r"#define\s+GI_SHADOW_RADIUS\s+([\d.]+)"),
    "samples": (LIGHTING, r"#define\s+GI_SHADOW_SAMPLES\s+(\d+)"),
    "random_scale": (RANDOM, r"RandomFromPos\(float3 p3\)\s*\{\s*p3\s*=\s*frac\(p3 \* ([\d.]+)\)"),
    "random_shift": (RANDOM, r"RandomFromPos\(float3 p3\)[^}]*?dot\(p3, p3\.yzx \+ ([\d.]+)\)"),
}


def read(game, not_found):
    """name -> tuple of numbers, or None (reported) when one is missing."""
    texts = {path: shader_sources.strip_comments(shader_sources.source_text(game, path) or "")
             for path in (LIGHTING, PROBE, RANDOM)}
    found = {}
    for name, (path, form) in _FORMS.items():
        match = re.search(form, texts[path])
        if match is None:
            not_found(f"{name} in {path}")
            return None
        found[name] = tuple(float(number) for number in match[1].split(","))
    if found["ranges"] != found["bounce_ranges"]:
        not_found("one range for OCCLUSION_SH_RANGE and IRRADIANCE_SH_RANGE")
        return None
    return found

