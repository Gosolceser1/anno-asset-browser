"""The floor an Anno 1800 building gives to those who walk on it.

The MeshHeightmap of its .ifo (read by 0x140ca9660 into the object info's
+0x3e8), sampled as 0x140c11790 does. It counts only inside the rectangle
around all the BuildBlockers (+0x80, tested by 0x14028a230). That sampling and
that rectangle came out as in Anno 117, so its Floor is used. Unlike there, a
cell holds its number itself: <i>0.3</i>.
"""
from __future__ import annotations

import xml.etree.ElementTree as ET

from building_floor_117 import Floor, floor_of


def read(text: str) -> "Floor | None":
    """The Floor of an .ifo's XML *text*, None when it has no usable grid.

    Raises ET.ParseError or ValueError when the text is damaged.
    """
    root = ET.fromstring(text.lstrip("\ufeff").strip())
    return floor_of(root, [float(cell.text) for cell in
                           root.findall("MeshHeightmap/Heightmap/Map/i")])
