"""Which objects place a CFG that assets.xml does not name itself.

A building can be made of others: Anno 117's residence_tier04_estate02.cfg, which
assets.xml names, places residence_tier04_02.cfg. What the game says about the
first is then what there is to say about the second.
"""
from __future__ import annotations

import re
from pathlib import PurePosixPath

import cfg_twins

PLACED = re.compile(r"<FileName>\s*([^<]+\.cfg)\s*</FileName>", re.IGNORECASE)
LABEL = "Part of"


def index(named, read, game):
    """``{CFG: the CFGs of *named* that place it}``, also through others in
    between: the nearest ones only. *read*(path) gives a file's text, "" without one."""
    placed, away = {}, {}

    def placed_by(file):
        if file not in placed:
            placed[file] = list(dict.fromkeys(
                _key(name, game) for name in PLACED.findall(read(file))))
        return placed[file]

    for host in named:
        level, seen, steps = [host], {_key(host, game)}, 0
        while level:
            steps += 1
            level = [own for own in dict.fromkeys(
                own for file in level for own in placed_by(file)) if own not in seen]
            seen.update(level)
            for own in level:
                nearest, hosts = away.get(own, (steps, []))
                if steps < nearest:
                    nearest, hosts = steps, []
                if steps == nearest:
                    away[own] = nearest, [*hosts, host]
    return {own: hosts for own, (_steps, hosts) in away.items()}


def of(known, cfg, game):
    """The CFGs that place *cfg* in what ``index`` found."""
    return known.get(_key(cfg, game), [])


def lines(host, name, others):
    """The card's lines about *host*, which the game calls *name*, one of
    1 + *others* objects."""
    file, more = PurePosixPath(host).name, f" and {others} more" if others else ""
    if not name:
        return ((LABEL, file + more, host),)
    return (LABEL, name + more, name), ("Placed by", file, host)


def _key(path, game):
    return cfg_twins.source_name(path.replace("\\", "/").lower(), game)
