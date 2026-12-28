"""Anno 1800's colour-grading table, read from the installed game.

An ambient names a table (<LUTTexturePath>) that the game looks every finished,
tone mapped colour up in (default.pfx: after BloomCombineAA;
posteffect_colorgrade.fx psColorGrade). An ambient without one is not graded.

PROVEN in Anno1800.exe, class CPostColorGrading: 0x141ee47e0 makes the 3D
texture (format 6, not sRGB in the format list 0x1451ebf40; one mip level) and
0x141ee49d0 copies the bytes of the image's top left strip into it unchanged:
red = column within a tile, green = row, blue = tile. The shipped
color_reference.png read this way gives every colour back.

0x141e95bc0 gives the table the share min(1, value / 100) of the picture. The
session starts the value at 100 (0x141dbaf40) and only a script changes it, so
<LUTTexturePath1>, which gets the rest, takes no part.
"""
from __future__ import annotations

import io
from typing import NamedTuple

from PIL import Image

import engine_runtime
import shader_sources

GAME = "1800"
_WIDTH_HEIGHT = (0x141EE48C7, "c745d3", 4)      # two 16-bit numbers
_DEPTH = (0x141EE48CE, "c745d7", 2)
_TILE_SHIFT = (0x141EE4C4B, "c1e0", 1)          # shl eax, 5: from tile to tile
_START_VALUE = (0x141DBB0DB, "c786284d0000")
_FULL_VALUE = (0x141E95C35, "f30f5e05")
_LARGEST_SHARE = (0x141E95C47, "f30f101d")


class ColorTable(NamedTuple):
    size: int
    weight: float        # share of the graded colour in the picture
    texels: bytes        # 8-bit RGB, red fastest, then green, then blue


class _Rules(NamedTuple):
    size: int
    tile: int            # columns from one blue step to the next
    weight: float


def load_table(path, read_entry, reader=None):
    """The table at archive *path*; None without one or when something is
    missing (logged)."""
    if not path:
        return None
    rules = _rules(reader or engine_runtime.open_reader(
        GAME, engine_runtime.installed_root(GAME)))
    if rules is None:
        return _missing(path, "table size or share NOT FOUND in Anno1800.exe")
    try:
        data = read_entry(path)
        if not data:
            return _missing(path, "file not found")
        with Image.open(io.BytesIO(data)) as image:
            strip = _strip(image, rules)
    except (OSError, ValueError) as exc:
        return _missing(path, str(exc))
    if strip is None:
        return _missing(path, "the image is smaller than the table")
    return ColorTable(rules.size, rules.weight, strip)


def _strip(image, rules):
    size, tile = rules.size, rules.tile
    if image.width < (size - 1) * tile + size or image.height < size:
        return None
    return b"".join(
        image.crop((blue * tile, 0, blue * tile + size, size)).convert("RGB").tobytes()
        for blue in range(size))


def _rules(reader):
    packed = reader.immediate(*_WIDTH_HEIGHT, "colour table width and height")
    depth = reader.immediate(*_DEPTH, "colour table depth")
    shift = reader.immediate(*_TILE_SHIFT, "colour table tile step")
    start = reader.immediate_float(*_START_VALUE, "colour table value at the start")
    full = reader.rip_float(*_FULL_VALUE, "colour table value for the whole picture")
    largest = reader.rip_float(*_LARGEST_SHARE, "largest share of the colour table")
    if None in (packed, depth, shift, start, full, largest) or not full:
        return None
    width, height = packed & 0xFFFF, packed >> 16
    if not width == height == depth:
        return None
    return _Rules(width, 1 << shift, min(largest, start / full))


def _missing(path, reason):
    shader_sources._log("shader.sources", "Anno 1800 colour grading is off: " + reason,
                        level="WARN", code="NF-COLOR-TABLE-1800", path=str(path))
