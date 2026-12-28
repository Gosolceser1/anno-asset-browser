"""Which of Anno 117's materials are drawn into its shared surface pictures.

Anno 117 first draws the scene's surfaces (normal, colour, gloss) and lights
them afterwards in one go, ambient_ssao.fx reading the depth and the normals in
between. A material takes part when its effect has a "Deferred" technique with a
shader in it; the shader either fills the picture or blends into it
(PackGBufferAlphaBlend: decals and streets). Read from the shipped text.
"""
from __future__ import annotations

import functools
import re

import shader_sources

GAME = "117"
FILLS = "fills"
BLENDS = "blends"

_PIXEL_SHADER = re.compile(r"SetPixelShader\s*\(\s*(\w+)")


def way(effect):
    """FILLS, BLENDS or None: how *effect* (a file name) gets into the pictures."""
    return _way(str(effect).lower(), shader_sources._source_version()) if effect else None


@functools.lru_cache(maxsize=256)
def _way(effect, _version):
    text = _whole(shader_sources.effect_path_for_basename(effect), set())
    for technique in re.finditer(r"\btechnique\s+\w*Deferred\s*\{", text):
        shader = _PIXEL_SHADER.search(_block(text, technique.end() - 1))
        if shader:
            return BLENDS if _blends(text, shader.group(1), set()) else FILLS
    return None


def _blends(text, name, seen):
    """Whether function *name*, or one it calls, packs for blending."""
    if name in seen:
        return False
    seen.add(name)
    if "AlphaBlend" in name:
        return True
    found = re.search(rf"\b{name}\s*\([^;{{}}]*\)[^;{{}}]*\{{", text)
    if found is None:
        return False
    body = _block(text, found.end() - 1)
    return any(_blends(text, called, seen)
               for called in re.findall(r"\b(ps\w+|PackGBuffer\w*)\s*\(", body))


def _block(text, start):
    """The braces that open at *start*, with what is in them."""
    depth = 0
    for end in range(start, len(text)):
        depth += {"{": 1, "}": -1}.get(text[end], 0)
        if depth == 0:
            return text[start:end + 1]
    return text[start:]


def _whole(path, seen):
    """A shader file's text with that of its includes, or ''."""
    if not path or path in seen:
        return ""
    seen.add(path)
    text = shader_sources.source_text(GAME, path)
    if text is None:
        return ""
    text = shader_sources.strip_comments(text).replace("\r", "")
    parts = [_whole(shader_sources.effect_path_for_basename(
        name.replace("\\", "/").rsplit("/", 1)[-1]), seen)
        for name in shader_sources.INCLUDE.findall(text)]
    return "\n".join((text, *parts))
