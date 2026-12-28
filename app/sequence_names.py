"""Readable names for CFG <SequenceID>s.

An id packs an action, an info and a variant:
``action = id >> 24``, ``info = ((id >> 8) & 0xffff) - 52`` (or ``- 204``, see
INFO_OFFSETS), ``variant = id & 0xff``,
named through the game's generated Lua tables (anno-editor
``src/model/mod.rs`` ``SequenceNames::name``). 100691457 reads
"Neutral Idle 1". Older ids such as 1800's plain 1000 decode to no table
entry; Anno 1800 names those in its assets.xml (``<SequenceIDs>``,
cfg_text.parse_sequence_ids): 1000 reads "Idle 1 · 1000". What neither names
reads "Sequence 1000 · <animation it plays>".
"""
from __future__ import annotations

import re

ACTIONS_LUA = "data/script/types/generated/datasets/sequence_action.lua"
INFOS_LUA = "data/script/types/generated/datasets/sequence_info.lua"


def parse_lua_table(text: str) -> dict[int, str]:
    """``{value: Name}`` from generated ``Name = 12,`` lines."""
    table = {}
    for line in text.splitlines():
        name, sep, value = line.strip().rstrip(",").partition("=")
        name = name.strip()
        if not sep or not name or not all(c.isalnum() or c == "_" for c in name):
            continue
        try:
            table.setdefault(int(value.strip()), name)
        except ValueError:
            continue
    return table


# The info field is ``info + 52`` for most ids but ``info + 204`` for others
# (117 only uses the second for infos 87..108: raw 291..312). Measured on every
# 117 CFG: each such id plays a matching animation, e.g. raw 299 = 95 Broom
# (work_clean_broom_01), 309 = 105 Captured (story_caught_walk_01), 312 = 108
# Saw (work_saw_01), 303/304 = Open/Close (gate doors). With only +52, 111 of
# 365 distinct 117 ids read "Sequence N". The two ranges cannot overlap
# (the table holds infos -1..109).
INFO_OFFSETS = (52, 204)


def _info_name(raw: int, infos: dict[int, str]) -> str | None:
    for offset in INFO_OFFSETS:
        name = infos.get(raw - offset)
        if name:
            return name
    return None


def type_name(name: str) -> str:
    """ "idle01" as "Idle 1", the way the tables' names read."""
    word, number = re.fullmatch(r"(.*?)0*(\d*)", name).groups()
    return f"{word[:1].upper()}{word[1:]} {number}".rstrip()


def sequence_name(sequence_id: int, actions: dict[int, str], infos: dict[int, str],
                  animation: str = "", types: dict[str, int] | None = None) -> str:
    """The table name, else the one in *types* (1800's ``<SequenceIDs>``) with
    the id, else "Sequence N" followed by the animation it plays.

    1800 ships no tables and uses plain ids (1000, 2000, 1071, ...). For one
    that ``<SequenceIDs>`` leaves out, the clip file the sequence plays in this
    CFG says what it is (m_resident_normal_idle_01, ..._fishing_01).
    """
    action = actions.get(sequence_id >> 24)
    info = _info_name((sequence_id >> 8) & 0xFFFF, infos)
    if action and info:
        return f"{action} {info} {sequence_id & 0xFF}"
    # Its name for 0 is "default", which here would read as the asset's own.
    named = next((name for name, ident in (types or {}).items()
                  if ident == sequence_id and ident), "")
    if named:
        return f"{type_name(named)} · {sequence_id}"
    if animation:
        return f"Sequence {sequence_id} · {animation}"
    return f"Sequence {sequence_id}"


def clip_animation_name(clips, animation_entries_for) -> str:
    """Leaf name (no extension) of the first clip whose animation resolves.

    *animation_entries_for(model_index)* returns that model's animation
    entries as cfg_text.animation_entries does.
    """
    for clip in clips:
        entries = animation_entries_for(clip["model"])
        if 0 <= clip["animation"] < len(entries):
            leaf = entries[clip["animation"]][0]
            return leaf.rsplit(".", 1)[0] if "." in leaf else leaf
    return ""

def sequence_label(name: str, *, default: bool = False, still: bool = False) -> str:
    """Picker label: *name* plus "(default)", "(no motion)" or both.

    "no motion" marks a sequence whose clips hold every bone still (1800
    electricity_02's default el_idle01), so a playing timeline with nothing
    moving is not mistaken for a broken preview.
    """
    marks = [mark for mark, on in (("default", default), ("no motion", still)) if on]
    return f"{name} ({', '.join(marks)})" if marks else name
