"""How far the ground under an Anno 117 building may lie from its own height.

PROVEN (Anno117.exe, the analysed copy): a building stands at the highest ground
under its footprint (0x1435278c0), so the ground is never above it. Placing it
fails (0x142fdd040) when the ground at the footprint's four corners and middle
differs by more than the asset's Building/SteepnessMaxHeightDiff (0x143527d40);
0, or no value, means no such test (0x142fdd036). Only a few large buildings
have the value. For the others the game knows no lowest ground.
"""
from __future__ import annotations

import re

GAME = "117"
ASSETS_PATH = "data/base/config/export/assets.xml"
_LIMIT = re.compile(r"<SteepnessMaxHeightDiff>\s*([0-9.]+)\s*</SteepnessMaxHeightDiff>")
_GUID = re.compile(r"<GUID>\s*(\d+)\s*</GUID>")


def limits(assets_text):
    """``{guid: greatest height difference}`` of the assets that have their own."""
    found = {}
    for match in _LIMIT.finditer(assets_text):
        start = assets_text.rfind("<Asset>", 0, match.start())
        guid = _GUID.search(assets_text, max(start, 0), match.start())
        if guid and float(match.group(1)) > 0.0:
            found[int(guid.group(1))] = float(match.group(1))
    return found


def deepest(guids, own, parents):
    """The greatest difference the assets *guids*, which share a model, allow;
    None when one of them has no limit. *own*: ``limits()``, *parents*:
    ``{guid: BaseAssetGUID}``."""
    values = [_inherited(guid, own, parents) for guid in guids]
    return max(values) if values and None not in values else None


def _inherited(guid, own, parents):
    seen = set()
    while guid is not None and guid not in seen:
        if guid in own:
            return own[guid]
        seen.add(guid)
        guid = parents.get(guid)
    return None
