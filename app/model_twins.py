"""MODEL entries of one CFG that use the same mesh.

A CFG may list one mesh several times: two gunners, a row of palace walls.
Each entry has its own clips (a sequence names them by ModelID, the entry's
number) and its own materials, so the mesh file alone does not say which entry
a placed part is.
"""
from __future__ import annotations

import re
from collections import Counter
from typing import NamedTuple

import cfg_text

_LOOK_RE = re.compile(r"<(Materials|MaterialLODInfos)>.*?</\1>", re.S | re.I)


class OwnMaterials(NamedTuple):
    """The entry whose materials a part wears, in the place of a package
    instance's material overrides: read when the part's LOD is known."""
    block: str


def _look(block):
    """What makes two entries of one mesh look different."""
    return tuple(found.group(0) for found in _LOOK_RE.finditer(block))


def choice(mesh, number):
    """The picker's name for entry *number* of a CFG, one that shares *mesh*."""
    return f"{mesh}#{number}"


def split_choice(chosen):
    """``(mesh path, entry number)`` of a picker name; None when it is a plain
    path, which stands for the first entry that uses the mesh."""
    mesh, mark, number = (chosen or "").rpartition("#")
    return (mesh, int(number)) if mark and number.isdigit() else (chosen, None)


def _plays(text, number):
    """What entry *number* does in the CFG's sequences."""
    clips = tuple(cfg_text.cfg_model_animation_entries(text, number))
    return clips, tuple(
        (sequence["id"], clip["animation"], clip["start"], clip["end"])
        for sequence in cfg_text.cfg_sequences(text)
        for clip in sequence["clips"] if clip["model"] == number) if clips else ()


def choices(text, meshes):
    """What to offer for a CFG whose MODEL entries show *meshes* ("" for none):
    ``{mesh: [names]}``, one name for every entry that looks or moves
    differently. The first entry goes by the plain path."""
    blocks = cfg_text.config_blocks(cfg_text.cfg_section(text, "Models"), "MODEL")
    uses = Counter(mesh.lower() for mesh in meshes if mesh)
    seen, found = set(), {}
    for number, (mesh, block) in enumerate(zip(meshes, blocks)):
        if uses[mesh.lower()] < 2:
            continue
        kind = (mesh.lower(), _look(block), _plays(text, number))
        if kind in seen:
            continue
        seen.add(kind)
        names = found.setdefault(mesh, [])
        names.append(choice(mesh, number) if names else mesh)
    return found


def entry_materials(text, number):
    """The OwnMaterials of the CFG's MODEL entry *number*."""
    return OwnMaterials(cfg_text.config_blocks(
        cfg_text.cfg_section(text, "Models"), "MODEL")[number])


def own_materials(text, entries):
    """For each ``(mesh path, block)`` of *entries*: its OwnMaterials, or None
    when the mesh's plain lookup (cfg_text.model_chunk) finds the same ones."""
    uses = Counter(mesh.lower() for mesh, _block in entries)
    plain, shared, found = {}, {}, []
    for mesh, block in entries:
        key = mesh.lower()
        if uses[key] < 2:
            found.append(None)
            continue
        if key not in plain:
            plain[key] = _look(cfg_text.model_chunk(text, mesh))
        look = _look(block)
        found.append(None if look == plain[key]
                     else shared.setdefault((key, look), OwnMaterials(block)))
    return found
