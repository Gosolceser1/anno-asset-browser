"""The two names of one Anno 117 CFG.

117 ships a baked shared/ copy of nearly every data/ CFG: its engine opens the
copy, assets.xml names the source. Anno 1800 has no shared/ files, so there a
path only ever names itself.
"""
from __future__ import annotations

GAME = "117"
_SOURCE, _COPY = "data/", "shared/"


def source_name(path, game):
    """The data/ name of *path*, the same for both copies."""
    if game != GAME:
        return path
    low = path.replace("\\", "/").lower()
    return _SOURCE + low[len(_COPY):] if low.startswith(_COPY) else low


def engine_name(path, game):
    """The shared/ name of *path*, whether or not that copy ships."""
    source = source_name(path, game)
    if game != GAME or not source.startswith(_SOURCE):
        return source
    return _COPY + source[len(_SOURCE):]
