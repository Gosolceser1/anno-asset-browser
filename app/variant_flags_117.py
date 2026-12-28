"""Anno 117 parts that belong to one variant of a building (``VisibleFlags``).

Every entry of a CFG carries ``VisibleFlags`` (0x14a34c730, +0x30). An object
has a mask of its own for them, beside the one Conditions are tested against. In
each of the five step loops (0x14232b720 FILE, 0x142323ff0 MODEL and DECAL,
0x1424c5460 PARTICLE, 0x14231b550 CLOTH, 0x14232e760 LIGHT; addresses of the
analysed copy) an entry is drawn when its flags are 0 or share a bit with that
mask, and the FILE loop hands the mask on to the parts of the file it places. So
it is the object's as a whole: the houses inside an estate show the variant of
the estate, not one of their own.

The mask starts as 0 (0x14255b160). A building whose asset has
``UseRandomVariationVisibleFlags`` raises one bit (Mesh, read by 0x1429ae380 to
+0x5f, the names in ``UsableVariationVisibleFlags`` to +0x60; their numbers are
in the data set ``VariationVisibleFlag`` of datasets.xml). 0x14337d260 lists the
usable numbers, mixes the asset's GUID with the place on the map into one number
and takes that modulo the length of the list. The building keeps the bit
(0x1433787c0, +0x98), its mesh hands it to the drawn object (0x1437580c0,
0x14fe82120, 0x1424aacb0).

A preview has no place on a map, so it takes the first usable variant: the
viewer's own choice, always one the game could have made. The same choice serves
a file that no asset names, such as the inner house of an estate opened alone.

The pieces of a field are drawn objects of their own (their asset names a folder
of CFGs in ``Polygon``). The field is made with the mask 0 (0x142c75f80), and the
one message that changes it (0x142c7a990) never sets the bit for a new mask that
0x142635ff0 asks for. So the workers that stand in the grape pieces under 512,
1024 and 2048 never show: the people on a field are placed by its own asset.
"""
from __future__ import annotations

import posixpath
import re

import shader_sources

GAME = "117"
DATASETS = "data/base/config/game/datasets.xml"
_FLAGS = re.compile(r"<VisibleFlags>\s*(\d+)\s*</VisibleFlags>")
_RANDOM = re.compile(
    r"<UseRandomVariationVisibleFlags>\s*1\s*</UseRandomVariationVisibleFlags>\s*"
    r"<UsableVariationVisibleFlags>\s*([^<]*?)\s*<")
_CFG = re.compile(r">\s*([^<>]+?\.cfg)\s*<", re.I)
_DATA_SET = re.compile(r"<Name>VariationVisibleFlag</Name>.*?</DataSet>", re.S)
_ITEM = re.compile(r"<Item>\s*<Name>([^<]+)</Name>\s*<Id>(\d+)</Id>")


def _key(cfg):
    """One name for a CFG under data/ and its baked copy under shared/."""
    return str(cfg).replace("\\", "/").lower().partition("/")[2]


class Variants:
    """The variant the viewer shows of each object, from the game's assets.xml and
    datasets.xml."""

    def __init__(self, assets_xml="", datasets_xml=""):
        listed = _DATA_SET.search(datasets_xml)
        numbers = {name: int(number)
                   for name, number in _ITEM.findall(listed.group(0) if listed else "")}
        self.first = 1 << min(numbers.values()) if numbers else 0
        self.masks = {_key(cfg): 0 for cfg in _CFG.findall(assets_xml)}
        for found in _RANDOM.finditer(assets_xml):
            usable = [numbers[name] for name in found.group(1).split(";") if name in numbers]
            if usable:
                end = assets_xml.find("</Asset>", found.end())
                self.masks.update((_key(cfg), 1 << usable[0])
                                  for cfg in _CFG.findall(assets_xml, found.end(), end))

    def mask_of(self, cfg):
        """The bits that the object *cfg* raises."""
        return self.masks.get(_key(cfg), self.first)


def hidden_reason(block, whole, mask_of):
    """Why the object *whole*, whose bits are *mask_of* it, leaves its entry *block*
    out, or ""."""
    if shader_sources.current_game() != GAME:
        return ""
    found = _FLAGS.search(block or "")
    flags = int(found.group(1)) if found else 0
    if not flags or flags & mask_of(whole):
        return ""
    return f"VisibleFlags {flags}: not shown by {posixpath.basename(str(whole))}"
