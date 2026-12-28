"""The floor an Anno 117 building gives to those who walk on it.

The MeshHeightmap of its .ifo, sampled as 0x14339ecd0 does (bilinear, the
neighbours held at the edge). It counts only inside the rectangle around all
the BuildBlockers (0x142d24be0 tests 0x14f167270's box, built by 0x14229d4c0).
Addresses are those of the analysed Anno117.exe database.

The asset's Blocking switches ProvideLocalHeightFor... are taken as on: they
are by default, and only an editor placeholder ships with them off.
"""
from __future__ import annotations

import math
import xml.etree.ElementTree as ET
from dataclasses import dataclass


@dataclass(frozen=True)
class Floor:
    start: tuple        # (x, z) of the first cell
    step: tuple
    width: int
    heights: list       # row by row along z
    box: tuple          # (low x, low z, high x, high z) of the BuildBlockers

    def height(self, x: float, z: float) -> "float | None":
        """The floor above the building's origin, None outside its box."""
        low_x, low_z, high_x, high_z = self.box
        if not (low_x <= x <= high_x and low_z <= z <= high_z):
            return None
        across, along = (x - self.start[0]) / self.step[0], (z - self.start[1]) / self.step[1]
        column, row = math.floor(across), math.floor(along)
        right, down = across - column, along - row
        return ((1.0 - down) * ((1.0 - right) * self._cell(column, row)
                                + right * self._cell(column + 1, row))
                + down * ((1.0 - right) * self._cell(column, row + 1)
                          + right * self._cell(column + 1, row + 1)))

    def _cell(self, column, row):
        last_row = len(self.heights) // self.width - 1
        return self.heights[min(max(row, 0), last_row) * self.width
                            + min(max(column, 0), self.width - 1)]


def read(text: str, no_floor: float) -> "Floor | None":
    """The Floor of an .ifo's XML *text*, None when it has no usable grid.

    *no_floor*: the height of a cell the file leaves empty (0x14244d9d0).
    Raises ET.ParseError or ValueError when the text is damaged.
    """
    root = ET.fromstring(text.lstrip("\ufeff").strip())
    return floor_of(root, [_number(cell, "Height", no_floor) for cell in
                           root.findall("MeshHeightmap/Heightmap/Map/i")])


def floor_of(root, heights: list) -> "Floor | None":
    """The Floor of the .ifo *root* whose cells have these *heights*."""
    grid = root.find("MeshHeightmap")
    points = [(_number(point, "xf"), _number(point, "zf"))
              for point in root.findall("BuildBlocker/Position")]
    if grid is None or not points:
        return None
    width = int(_number(grid, "Heightmap/Width"))
    step = _number(grid, "StepSize/x"), _number(grid, "StepSize/y")
    if not heights or len(heights) != width * int(_number(grid, "Heightmap/Height")) or 0.0 in step:
        return None         # 0x14a804590 drops a grid of another size
    across, along = zip(*points)
    return Floor((_number(grid, "StartPos/x"), _number(grid, "StartPos/y")), step, width,
                 heights, (min(across), min(along), max(across), max(along)))


def _number(node, path, default=0.0):
    text = (node.findtext(path) or "").strip()
    return float(text) if text else default
