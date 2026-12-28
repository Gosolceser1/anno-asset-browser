"""Anno 1800's noise against colour banding (posteffect_aa_bloom.fx FixBanding).

PROVEN: after the tone map, and before the colour table, the shader adds
``(noise * 2 - 1) / 128`` to the colour (SHADER_QUALITY 1 and up). The noise is
the small picture that 0x141e66874 loads as cBlueNoiseTex (named .png, shipped
as _0.dds like every texture), repeated over the screen without filtering. INFERRED: its values are used as stored, not as sRGB;
the shader needs them to average one half.
"""
from __future__ import annotations

import io
import posixpath
import re
from typing import NamedTuple

from PIL import Image

import debug_tools
import engine_runtime
import shader_sources

GAME = "1800"
EFFECT = "data/shaders/fx/posteffect_aa_bloom.fx"
_PICTURE = 0x14520A9C0      # installed exe: the path, read by the lea at 0x141e66874
_DIVISOR = re.compile(r"\(noise\s*\*\s*2\s*-\s*1\)\s*/\s*([0-9.]+)")


class Banding(NamedTuple):
    size: tuple             # width, height
    texels: bytes           # one byte each, the top row first
    strength: float         # the most it adds or takes away


def load(read_entry, reader=None, read_text=None):
    """The :class:`Banding` of the installed game, or None (reported)."""
    reader = reader or engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    path = reader.wide_string(_PICTURE, "blue noise picture")
    source = shader_sources.source_text(GAME, EFFECT, read=read_text)
    divisor = _DIVISOR.search(shader_sources.strip_comments(source)) if source else None
    try:
        data = read_entry(posixpath.splitext(path)[0] + "_0.dds") if path else None
        if data and divisor:
            with Image.open(io.BytesIO(data)) as image:
                red = image.convert("RGB").getchannel("R")
                return Banding(red.size, red.tobytes(), 1.0 / float(divisor[1]))
    except (OSError, ValueError, ZeroDivisionError) as exc:
        path = f"{path}: {exc}"
    debug_tools.log("lighting", "Anno 1800 banding noise NOT FOUND; it is not drawn",
                    level="WARN", code="NF-BANDING-1800", path=str(path),
                    shader=divisor is not None)
    return None
