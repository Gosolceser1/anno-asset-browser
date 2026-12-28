"""What the open game's assets say about a gun: which shell it fires, at what angle that flies,
and when it leaves the barrel. Each game says it in its own way:

- Anno 1800: the asset with the gun's ``Turrets/Item/TurretCfg`` has ``ProjectileAsset`` and
  ``EmitProjectileTimeAfterStartAnimation``; the projectile's asset ``ShotAngle`` and its model.
- Anno 117: the asset with the gun's ``ModelPath`` has ``ProjectileGUID``; what the projectile's
  asset leaves out, its ``BaseAssetGUID`` says.

The assets are bytes, in Anno 1800 many of them: they are looked through bit by bit, so that
the picture goes on beside it.
"""
from __future__ import annotations

import re
from typing import NamedTuple

STEP = 8 << 20          # bytes that are looked through in one go
LONGEST = 4 << 20       # no asset is longer


class Fires(NamedTuple):
    """The *model* of the shell, the *angle* in degrees at which it is shot, how many seconds
    *after* the gun's clip began (None: the clip itself says it), and the model of what the gun
    *stands* on (None: on nothing)."""
    model: str
    angle: float
    after: float | None
    stands: str | None


def find(data, wanted, start=0):
    """Where *wanted* is in the bytes *data*, -1 when it is not there."""
    while start < len(data):
        at = data.find(wanted, start, start + STEP + len(wanted))
        if at >= 0:
            return at
        start += STEP
    return -1


def around(data, at):
    """The text of the <Asset> in which the place *at* is, "" when it is in none."""
    start = data.rfind(b"<Asset>", max(0, at - LONGEST), at)
    end = data.find(b"</Asset>", at, at + LONGEST)
    return data[start:end].decode("utf-8", "replace") if 0 <= start < end else ""


def value(asset, name):
    found = re.search(rf"<{name}>\s*([^<]+?)\s*</{name}>", asset)
    return found.group(1) if found else None


def _path(text):
    return text.replace("\\", "/").lower() if text else None


def _projectile(data, guid):
    """``(model, angle)`` of the projectile with that GUID, None when a part is missing."""
    model = angle = None
    seen = set()
    while guid and guid not in seen:
        seen.add(guid)
        at = find(data, b"<GUID>%s</GUID>" % guid.encode("ascii", "replace"))
        asset = around(data, at) if at >= 0 else ""
        model = model or _path(value(asset, "Filename"))
        angle = angle or value(asset, "ShotAngle")
        guid = value(asset, "BaseAssetGUID")
    try:
        angle = float(angle)
    except (TypeError, ValueError):
        return None
    return (model, angle) if model and 0.0 < angle < 90.0 else None


def fires_1800(data, turret):
    """The Fires of the first asset that has the CFG *turret*, None: NOT FOUND."""
    at = find(data, b"<TurretCfg>%s</TurretCfg>" % turret.encode())
    asset = around(data, at) if at >= 0 else ""
    shell = _projectile(data, value(asset, "ProjectileAsset"))
    try:
        after = float(value(asset, "EmitProjectileTimeAfterStartAnimation"))
    except (TypeError, ValueError):
        return None
    return Fires(*shell, after, _path(value(asset, "Filename"))) if shell else None


def fires_117(data, gun):
    """The same for the CFG *gun* of an Anno 117 soldier."""
    at = find(data, b"<ModelPath>%s</ModelPath>" % gun.encode())
    asset = around(data, at) if at >= 0 else ""
    shell = _projectile(data, value(asset, "ProjectileGUID"))
    return Fires(*shell, None, None) if shell else None
