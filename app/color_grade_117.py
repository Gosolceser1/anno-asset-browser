"""Anno 117's colour-grading table, read from the installed game.

Every ambient preset names a table (<LUTTexturePath>) that the game applies to
the scene-linear frame before exposure and tone mapping (default.pfx,
posteffect_colorgrade.fx). sub_142518900 gives the preset's table the preset's
full weight; a second table (<LUTTextureTwoPath>) only joins by time of day
behind an engine switch and is not used here.

The table is the strip at the top left of the image, as composite.fx writes it
for colour-grading screenshots: red = x % size, green = y, blue = x / size.
"""
from __future__ import annotations

from typing import NamedTuple

import shader_sources
from exr_image import ExrError, read_rgb_rows

GAME = "117"
EFFECT = "data/shaders/fx/posteffect_colorgrade.fx"
_SIZE = r"LinearColorToLUTCoords\(originalColor\.rgb\)\s*\+\s*\(0\.5\s*/\s*([0-9.]+)\)"
_RGB_HALF_BYTES = 6


class ColorTable(NamedTuple):
    size: int
    white_point: float   # nits of scene value 1.0
    texels: bytes        # half-float RGB, red fastest, then green, then blue


def load_table(path, read_entry):
    """The table at archive *path*, or None when something is missing (logged)."""
    size = shader_sources.source_number(GAME, EFFECT, _SIZE, "colour table size")
    white_point = shader_sources.compiled_define(GAME, "DEFAULT_HDR_WHITEPOINT")
    if not path or not size or not white_point:
        return _missing(path, "no table path, table size or white point")
    size = int(size)
    try:
        data = read_entry(path)
        if not data:
            return _missing(path, "file not found")
        rows = read_rgb_rows(data, size * size, size)
    except (OSError, ExrError) as exc:
        return _missing(path, str(exc))
    slice_bytes = size * _RGB_HALF_BYTES
    texels = b"".join(row[blue * slice_bytes:(blue + 1) * slice_bytes]
                      for blue in range(size) for row in rows)
    return ColorTable(size, float(white_point), texels)


def _missing(path, reason):
    shader_sources._log("shader.sources", "Anno 117 colour grading is off: " + reason,
                        level="WARN", code="NF-COLOR-TABLE-117", path=str(path))
