"""Which probe grids of a package count, and their sum (probe_volume).

As both games do it (1800 0x141e88e10 and 0x141e89810, 117 0x14ad46dd0): an
object whose CFG has the skip flag or is too low adds nothing, and neither does
anything its file holds; else it adds the grid in the ``.bfg`` beside its CFG,
and so does every CFG it is made of. Props inside a CFG add none.
"""
from __future__ import annotations

from typing import NamedTuple

import cfg_text
import clip_pose
import filedb_tree
import probe_rules_117
import probe_rules_1800
import probe_volume

_RULES = {module.GAME: module for module in (probe_rules_1800, probe_rules_117)}
# Assets that swim or fly. INFERRED: the seabed lies further below them than the
# volume is high, so they are lit by none of it. The word is the games' own.
_NO_GROUND = "Ship"


class PlacedCfg(NamedTuple):
    path: str
    world: tuple        # its matrix by columns
    depth: int          # 0 the package's own CFG, 1 a file of that, ...
    ground: float       # the ground's height seen from it


def rules(game):
    """The ProbeRules of *game*, or None (reported by its own module)."""
    module = _RULES.get(str(game))
    return module.read() if module else None


def without_ground(templates):
    """Whether assets with these *templates* are never on the ground."""
    return any(name.startswith(_NO_GROUND) or name.endswith(_NO_GROUND)
               for name in templates if name)


def grids(placed, wanted, read_text, read_bytes, tell):
    """The probe_volume.Placed of the PlacedCfg *placed*, in the walk's order (a
    file after the CFG that holds it). *read_text* gives a normalized CFG,
    *read_bytes* a file or None, ``tell(message, **fields)`` a line in the log."""
    found, kept = [], {}
    skipped = None              # depth of the CFG whose files are left out
    for item in placed:
        if skipped is not None and item.depth > skipped:
            continue
        skipped = None
        text = read_text(item.path) or ""
        if not _takes_part(text, probe_volume.uniform_scale(item.world), wanted):
            skipped = item.depth
            continue
        path = item.path.rsplit(".", 1)[0] + ".bfg"
        if path not in kept:
            kept[path] = _grid(path, wanted, read_bytes, tell)
        if kept[path] is not None:
            world = list(item.world)
            world[13] = -item.ground
            found.append(probe_volume.Placed(kept[path], tuple(world)))
    return found


def _takes_part(text, scale, wanted):
    if (clip_pose.render_flags(text) or 0) & wanted.skip_flag:
        return False
    head = text.split("<Config>", 2)
    height = cfg_text.cfg_field(head[1], "Extent.y") if len(head) > 1 else None
    return float(height or 0.0) * scale >= wanted.least_height


def _grid(path, wanted, read_bytes, tell):
    data = read_bytes(path)
    if not data:
        return None
    try:
        grid = probe_volume.read_grid(data, "Config")
    except filedb_tree.BadFile as wrong:
        tell("probe grid is not readable", path=path, error=str(wrong))
        return None
    if grid is not None and wanted.rounds_grids:
        grid = probe_volume.rounded(grid, wanted)
    return grid
