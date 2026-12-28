"""The manner.Manner of the game that a model is from, read once from its files."""
from __future__ import annotations

import debug_tools
import manner
import manner_117
import manner_1800

READERS = {"117": manner_117.read, "1800": manner_1800.read}
_known = {}


def of(engine_files):
    """*engine_files*: ``(the game, what reads a file of it)`` as the viewer has it, or None."""
    game, read_entry = engine_files or (None, None)
    reader = READERS.get(str(game))
    if reader is None or read_entry is None:
        return manner.PLAIN
    if game not in _known:
        found = _known[game] = reader(read_entry)
        strongest = found.throws[-1] if found.throws else None
        debug_tools.log("effects", "how this game's buildings break", level="INFO", game=game,
                        throws=len(found.throws), floor_by_floor=found.floor_by_floor,
                        strongest=strongest and [round(value, 2) for value in strongest])
    return _known[game]
