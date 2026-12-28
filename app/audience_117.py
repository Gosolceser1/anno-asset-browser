"""The spectators of Anno 117's wonders: who sits where.

A crowd CFG has a few animated figures. The ``.bfg`` beside it holds, for each
of its MODEL entries in order, every place the figure is drawn at
(``EntityTransforms``, 48 bytes each: reader 0x1424bdde0 of the analysed exe).
The colours beside them (``EntityColors``) multiply the figure's own, twice and
cut at 1 (model_base.fxh ApplyModelEntityColor).

The Coliseum's CFGs hold their crowd themselves. The Hippodrome's stands are in
its asset: pools of crowd CFGs by the building's rank (``CfgPools``), and the
``.ifo`` dummies they are put on (``DummyPlacements``; 0x143636b30 takes the
pool with the highest rank reached). The viewer has no rank, so it shows the
full house, the highest pool. The race that also empties stands is not shown.
"""
from __future__ import annotations

import posixpath
import struct

import filedb_tree
import ifo_markers
import turret_mounts

GAME = "117"
_PLACE_BYTES = 48
_NEUTRAL = 127.5            # a colour from here on, twice, is 1 or more
_SOLID = 255


def places(data):
    """Per MODEL entry of a CFG with the ``.bfg`` *data*: its places as the
    file has them (b"" for a model that is drawn once), and how many of them
    have a colour that would show."""
    models = filedb_tree.children(filedb_tree.parse(data), "Config", "Models") or ()
    found, tinted = [], 0
    for _name, held in models:
        fields = dict(held) if isinstance(held, list) else {}
        rows = fields.get("EntityTransforms") or b""
        found.append(rows if len(rows) % _PLACE_BYTES == 0 else b"")
        tinted += sum(min(red, green, blue) < _NEUTRAL or alpha < _SOLID
                      for red, green, blue, alpha in struct.iter_unpack(
                          "4B", fields.get("EntityColors") or b""))
    return found, tinted


def _name(node):
    return str(node.tag).rsplit("}", 1)[-1].lower()


def _texts(node, tag):
    return [(child.text or "").strip() for child in node.iter() if _name(child) == tag]


def stands(asset):
    """The stands of an asset's XML node: ``((dummy names), ((rank, (cfg, ...)), ...))``
    each; () for nearly every asset."""
    found = []
    for item in asset.iter():
        if len(item) < 2:       # it needs both of them
            continue
        parts = {_name(child): child for child in item}
        if "cfgpools" not in parts or "dummyplacements" not in parts:
            continue
        pools = tuple(
            (int((_texts(pool, "minbuildingrank") or ["0"])[0] or 0), tuple(
                posixpath.normpath(path.replace("\\", "/")).lstrip("/").lower()
                for path in _texts(pool, "filepath") if path))
            for pool in parts["cfgpools"])
        found.append((tuple(filter(None, _texts(parts["dummyplacements"], "dummyname"))), pools))
    return tuple(found)


def full_house(ifo_text, found):
    """``[(crowd cfg, placement block, dummy name)]`` of the stands *found*
    with the pool of the highest rank, and the dummies the ``.ifo`` lacks."""
    dummies = {box["name"].lower(): box for box in ifo_markers.parse_ifo(ifo_text)["boxes"]
               if box["kind"] == "Dummy"}
    seated, missing = [], []
    for names, pools in found:
        cfgs = max(pools, default=(0, ()), key=lambda pool: pool[0])[1]
        for name in names:
            dummy = dummies.get(name.lower())
            if dummy is None or not cfgs:
                missing.append(name)
                continue
            seated.append((cfgs[0], turret_mounts.placement_block(dummy), dummy["name"]))
    return seated, missing
