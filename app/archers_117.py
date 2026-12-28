"""Anno 117's archer with burning arrows, out of the game's own files.

The archer of the Roman towers shoots at ships with them: its asset's
AttackBehaviorTorch names the projectile, whose asset has the speed, the angle and
the model. The archer's file says when the arrow leaves the bow: its hand holds one
only while the shooting sequence raises that part's condition.
"""
from __future__ import annotations

import re
from typing import NamedTuple

import cfg_text

GAME = "117"
ARCHER = "data/base/graphics/roman/units/army/archer_stationary_01/archer_stationary_01.cfg"
ASSETS = "data/base/config/export/assets.xml"
SHOOTS, WAITS = "Ranged Attack", "Ranged Idle"      # the names in the game's tables


class Shot(NamedTuple):
    """The projectile: its *speed* over the ground, *angle* in degrees and *model*."""
    speed: float
    angle: float
    model: str


def _around(text, at):
    """The <Asset> that *at* is in."""
    start, end = text.rfind("<Asset>", 0, at), text.find("</Asset>", at)
    return text[start:end] if 0 <= start < end else ""


def _asset(text, guid):
    at = text.find(f"<GUID>{guid}</GUID>")
    return _around(text, at) if at >= 0 else ""


def _value(asset, name):
    found = re.search(rf"<{name}>\s*([^<]+?)\s*</{name}>", asset)
    return found.group(1) if found else None


def burning_shot(text):
    """The Shot of ARCHER's burning arrows in *text*, the assets; None: NOT FOUND."""
    at = text.find(ARCHER)
    while at >= 0:
        torch = re.search(r"<AttackBehaviorTorch>.*?</AttackBehaviorTorch>",
                          _around(text, at), re.S)
        projectile = _value(torch.group(0), "ProjectileGUID") if torch else None
        if projectile:
            return _shot(text, projectile)
        at = text.find(ARCHER, at + 1)
    return None


def _shot(text, guid):
    values, seen = {}, set()
    while guid and guid not in seen:        # what an asset leaves out, its base says
        seen.add(guid)
        asset = _asset(text, guid)
        for name in ("ProjectileSpeed", "ShotAngle", "Filename"):
            value = _value(asset, name)
            if value and name not in values:
                values[name] = value
        guid = _value(asset, "BaseAssetGUID")
    try:
        shot = Shot(float(values["ProjectileSpeed"]), float(values["ShotAngle"]),
                    values["Filename"].replace("\\", "/").lower())
    except (KeyError, ValueError):
        return None
    return shot if shot.speed > 0.0 and 0.0 < shot.angle < 90.0 else None


def sequence(text, name, named):
    """The first of *name* among the sequences of the CFG *text* (cfg_text's form),
    None without one. *named(id)*: the game's name of a sequence."""
    found = [item for item in cfg_text.cfg_sequences(text)
             if re.sub(r"\s*\d+$", "", named(item["id"])) == name]
    return min(found, key=lambda item: item["id"], default=None)


def leaves_bow(text, shooting, what="/arrow/"):
    """The second of the sequence *shooting* at which the arrow leaves the hand, or *what* else
    is in that folder."""
    section = re.search(r"<Files>(.*?)</Files>", text, re.S | re.I)
    for block in cfg_text.config_blocks(section.group(1), "FILE") if section else ():
        if what not in (cfg_text.cfg_field(block, "FileName") or "").lower():
            continue
        needs = 0
        for part in cfg_text.transform_configs(block):
            if (cfg_text.cfg_field(part, "ConfigType") or "").upper() == "VISIBILITY_TRANSFORM":
                needs |= cfg_text.condition_bits(cfg_text.cfg_field(part, "Conditions"))
        ends = [window["end"] for window in shooting["condition_windows"]
                if window["bits"] & needs]
        if ends:
            return min(ends) / shooting["speed"]
    return None
