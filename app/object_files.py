"""What belongs to an object besides its CFG: the files of the same name that a
modder has to copy with it, the sequences that its .ifo has to have as well, and
the particle effects that it plays."""
from __future__ import annotations

import re
from pathlib import PurePosixPath

import cfg_text
import cfg_twins
from clicked_facts import Line

BESIDE = ".ifo", ".fc", ".cf7", ".bfg"
MOST_NUMBERS = 4        # named in the line; a click copies them all
EFFECT = re.compile(r"<FileName>\s*([^<]+\.rdp)\s*</FileName>", re.IGNORECASE)


def lines(path, game, exists, read):
    """The Lines about the CFG *path* of *game*. *exists*(path): whether the game
    has the file; *read*(path): its bytes, None without one."""
    path = path.replace("\\", "/")
    # Anno 117 has the CFG twice, with its other files beside the one or the other.
    names = dict.fromkeys((path, cfg_twins.source_name(path, game),
                           cfg_twins.engine_name(path, game)))
    files = [name[:-len(".cfg")] + ending for ending in BESIDE for name in names
             if exists(name[:-len(".cfg")] + ending)]
    beside = dict.fromkeys(PurePosixPath(file).suffix for file in files)
    text = (read(path) or b"").decode("utf-8", "replace")
    numbers = list(dict.fromkeys(str(sequence["id"]) for sequence in cfg_text.cfg_sequences(text)))
    effects = list(dict.fromkeys(name.replace("\\", "/") for name in EFFECT.findall(text)))
    found = (
        Line("Goes with", ", ".join(beside), "\n".join([path, *files])),
        Line("Sequences", _some(numbers), "\n".join(numbers)),
        Line("Effects", _files(effects), "\n".join(effects)))
    return tuple(line for line in found if line.text)


def _some(numbers):
    more = len(numbers) - MOST_NUMBERS
    return ", ".join(numbers[:MOST_NUMBERS]) + (f" and {more} more" if more > 0 else "")


def _files(paths):
    if not paths:
        return ""
    first = PurePosixPath(paths[0]).name
    return first if len(paths) == 1 else f"{first} and {len(paths) - 1} more"
