"""Which of the game's two clip pose paths a CFG selects, for the add-on.

The app reads the deciding ``RenderPropertyFlags`` bit from the installed
Anno1800.exe (``app/clip_pose.py``) and hands it over in ``MASK_ENV``. Without
it (the add-on used on its own) 1800 falls back to the baked path, the game's
default, and the log says so.
"""
import logging
import os
import re

MASK_ENV = "ANNO_RDA_LIVE_POSE_MASK"
LIVE_POSE_KEY = "anno_live_pose"  # custom property on a MAIN_FILE object

_FLAGS = re.compile(r"<RenderPropertyFlags>\s*(-?\d+)\s*</RenderPropertyFlags>")
log = logging.getLogger(__name__)


def uses_live_pose(cfg_text, game):
    """True when the game poses this CFG's clips live instead of from a table.

    117's pose code is not decoded; it keeps the live rule (INFERRED).
    """
    if game == "117":
        return True
    flags = _FLAGS.search(cfg_text or "")
    if flags is None:
        return False
    mask = os.environ.get(MASK_ENV, "").strip()
    if not mask.isdigit():
        log.warning("%s is not set: clips use the game's default (baked) pose path", MASK_ENV)
        return False
    return bool(int(flags.group(1)) & int(mask))


def stored_live_pose(obj, default):
    """The pose path stored on the nearest file object above ``obj``."""
    while obj is not None:
        if LIVE_POSE_KEY in obj:
            return bool(obj[LIVE_POSE_KEY])
        obj = obj.parent
    return default
