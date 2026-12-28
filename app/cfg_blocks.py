"""The blocks of a CFG that belong to one mesh and its material, word for word as
the file has them: a new material is made by copying one that works."""
from __future__ import annotations

import html
import re
from pathlib import PurePosixPath

import cfg_text

SECTIONS = ("Models", "MODEL"), ("Clothes", "CLOTH")
PICTURES = cfg_text.IMAGE_EXTS | {".psd"}
MATERIALS = re.compile(r"<Materials>(.*?)</Materials>", re.DOTALL | re.IGNORECASE)


def of(text, model_path, name):
    """``(the <Config> of the material *name*, the animation files)`` of the mesh
    *model_path* in the CFG *text*. No block when the file has several of that
    name that differ: which one is meant is not known then."""
    entries = _entries(text, model_path)
    found = {block for entry in entries for block in _materials(entry)
             if html.unescape(cfg_text.cfg_field(block, "Name") or "") == name}
    clips = [raw for entry in entries for _leaf, raw, *_rest in cfg_text.animation_entries(
        cfg_text.cfg_section(entry, "Animations") or "") if raw]
    return (_from_the_margin(found.pop()) if len(found) == 1 else "",
            tuple(dict.fromkeys(clip.replace("\\", "/") for clip in clips)))


def names_a_picture(block):
    """Whether the material *block* names any texture file."""
    return any(PurePosixPath(value.strip().replace("\\", "/")).suffix.lower() in PICTURES
               for value in re.findall(r">([^<>]+)<", block))


def _entries(text, model_path):
    """The MODEL and CLOTH entries whose own file is *model_path*."""
    wanted = _leaf(model_path)
    return [entry for section, kind in SECTIONS
            for entry in cfg_text.config_blocks(cfg_text.cfg_section(text, section), kind)
            if wanted and _leaf(cfg_text.model_block_filename(entry)) == wanted]


def _materials(entry):
    section = MATERIALS.search(entry)
    return cfg_text.config_blocks(section[1]) if section else ()


def _leaf(path):
    """The file name of the first LOD, which is the one that a CFG names."""
    return re.sub(r"_lod\d+$", "", PurePosixPath((path or "").replace("\\", "/")).stem.lower())


def _from_the_margin(block):
    """*block* without the depth that it stands at in the file."""
    lines = block.splitlines()
    deep = len(lines[-1]) - len(lines[-1].lstrip())
    return "\n".join(line[deep:] if not line[:deep].strip() else line for line in lines)
