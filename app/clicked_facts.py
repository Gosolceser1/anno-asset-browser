"""What a modder needs to know about the very thing that was clicked: the files
it is made of, as the object's CFG and the prop files name them."""
from __future__ import annotations

import html
import re
from pathlib import PurePosixPath
from typing import NamedTuple

import cfg_blocks
import model_triangles
import texture_facts


MOST_TEXTURES = 4       # lines of the card; a click copies them all
BLOCK = "CFG block"
LOD = re.compile(r"lod(\d)(?=[^/]*$)", re.IGNORECASE)


class Line(NamedTuple):
    """One line of the card. *copied*: what a click on it copies, in full."""
    label: str
    text: str
    copied: str = ""


def file_line(label, path):
    """The Line of one file: its name, and its whole path to copy."""
    path = (path or "").replace("\\", "/")
    return Line(label, PurePosixPath(path).name, path)


def model_file(model, material):
    """The path of the model file that *material* is on, "" for none."""
    return _info(model, material).get("model_path") or ""


def textures(model, material):
    """``(the CFG that names it, its path)`` of each texture file of *material*."""
    info = _info(model, material)
    return tuple((info.get("cfg_path") or "", path) for path in _textures(info))


def first_textures(model, materials):
    """The first of the ``textures`` of each of *materials*, its colours where it has any;
    a file that several have is there once."""
    first = (named for material in materials for named in textures(model, material)[:1])
    return tuple({path: (cfg, path) for cfg, path in first}.values())


def groups(model, material, entry=None, here=0, levels=(), bones=None, read=None):
    """The groups of Lines about *material* of *model* and the mesh it is on, placed
    by the CFG *entry* (cfg_entry.of): where it is, what it is made of, how it
    looks. *here*: the triangles of the part that is marked, when that is only a
    piece of the mesh. *levels*: the numbers of the LOD files that the mesh has;
    *bones*: texture_facts.density; *read*(path): the bytes of a game file."""
    entry = entry or {}
    container = entry.get("container") or {}
    info = _info(model, material)
    path = info.get("model_path") or ""
    name = html.unescape(info.get("material_name") or "")
    placed, triangles = _uses(model, path)
    copies = tuple(_from_the_cfg(info, read))
    count = f"{triangles:,}" if triangles else ""
    if 0 < here < triangles:
        count = f"{here:,} of the model's {count}"
    placing = (
        file_line("Model", path),
        file_line("Placed by", info.get("cfg_path")),
        Line("Entry", html.unescape(entry.get("name") or "")),
        Line("Attached to", entry.get("attached") or ""),
        Line("Wind", "its own (RENDERFLAG_TRANSFORM)" if entry.get("own_wind") else ""),
        _position("Position", entry),
        Line("Container", html.unescape(container.get("name") or "")),
        _position("Container at", container),
        Line("Used here", f"{placed} times" if placed > 1 else ""))
    mesh = (
        Line("Triangles", count),
        _lods(path, levels),
        Line("Vertices", info.get("vertex_format") or ""))
    look = (
        Line("Material", "" if name.startswith("anno_") else name),     # glb_materials' own
        Line("Shader", _shader(info), (info.get("shader_effect") or "").replace("\\", "/")),
        *copies,
        *_sharpness(model, material, bones))
    # Last, as a low picture has no room for the last group: this is the longest.
    files = _pictures(info, next((line.copied for line in copies if line.label == BLOCK), "")),
    return tuple(tuple(line for line in group if line.text)
                 for group in (placing, mesh, look, files))


def lines(model, material, entry=None):
    """The Lines of ``groups``, one after the other."""
    return tuple(line for group in groups(model, material, entry) for line in group)


def _pictures(info, block):
    """The Line of the textures. A part in one flat colour looks as if its picture
    did not load: the Line tells when the CFG's *block* of its material names none,
    or one that the game does not have."""
    textures = _textures(info)
    if not textures and block and not cfg_blocks.names_a_picture(block):
        return Line("Textures", "none in the game's file, only a colour")
    absent = info.get("colour_not_shipped") and info["diffuse_path"].replace("\\", "/")
    return Line("Textures", _some(PurePosixPath(texture).name
                                  + (" (not in the game's files)" if texture == absent else "")
                                  for texture in textures), "\n".join(textures))


def _some(names):
    """*names* below each other, of many only the first."""
    names = list(names)
    more = len(names) - MOST_TEXTURES
    return "\n".join(names if more <= 1 else [*names[:MOST_TEXTURES], f"and {more} more"])


def _lods(path, levels):
    """The LOD files of the model *path*, all their paths to copy."""
    at = LOD.search(path)
    if at is None or not levels:
        return Line("LODs", "")
    numbers = ", ".join(map(str, levels))
    return Line("LODs", f"{len(levels)} files: {numbers}" if len(levels) > 1
                else f"only lod{numbers}",
                "\n".join(f"{path[:at.start(1)]}{level}{path[at.end(1):]}" for level in levels))


def _from_the_cfg(info, read):
    """The whole block of the material, which a new one is made from, and the
    animations of the mesh: they have to go from a CFG whose mesh stands still."""
    path = (info.get("cfg_path") or "").replace("\\", "/")
    data = read(path) if read and path.lower().endswith(".cfg") else None
    if not data:
        return
    block, clips = cfg_blocks.of(data.decode("utf-8", "replace"), info.get("model_path"),
                                 html.unescape(info.get("material_name") or ""))
    if block:
        yield Line(BLOCK, f"copy this material, {len(block.splitlines())} lines", block)
    if clips:
        first = PurePosixPath(clips[0]).name
        yield Line("Animations", first if len(clips) == 1 else f"{len(clips)} files, as {first}",
                   "\n".join(clips))


def _sharpness(model, material, bones):
    pixels = texture_facts.size(model, material)
    if pixels is None:
        return
    yield Line("Texture size", "{} × {}".format(*pixels))
    fine = texture_facts.density(model, material, bones)
    if fine is not None:
        yield Line("Sharpness", f"{fine:,.0f} pixels per tile")


def _position(label, entry):
    return Line(label, ", ".join(map(_short, entry.get("position") or ())),
                entry.get("text") or "")


def _short(number):
    """*number* as the file writes it, to three places."""
    try:
        return f"{float(number):.3f}"
    except ValueError:
        return number


def _info(model, material):
    return (getattr(model, "material_info", None) or {}).get(material) or {}


def _shader(info):
    """The shader's name, and the ShaderID that a CFG material selects it with."""
    name, number = info.get("shader_name") or "", info.get("shader_id")
    if number is None or number < 0:            # props name theirs by a type
        return name
    return f"{name} (ShaderID {number})" if name else f"ShaderID {number}"


def _textures(info):
    """The texture files that the material names, the shipped file where that is
    known; without the games' own neutral ones, which every material has."""
    named = [info.get("diffuse_path") or ""]
    named += [shipped or path for _field, path, shipped in
              info.get("prp_texture_references") or ()]
    named = [path.replace("\\", "/") for path in named]
    return [path for path in dict.fromkeys(named)
            if path and "/engine/" not in path
            and not PurePosixPath(path).name.startswith("default_")]


def _uses(model, path):
    """``(how often the object places the mesh *path*, its triangles)``."""
    if path and "_mesh_uses" not in model.__dict__:
        model._mesh_uses = _all_uses(model)
    return model._mesh_uses.get(path, (0, 0)) if path else (0, 0)


def _all_uses(model):
    """path -> ``_uses`` of it. Thousands of placed parts are looked at, once for a model."""
    triangles = {}              # path -> placement -> how many
    parts = sorted(part for part in getattr(model, "part_runs", None) or () if part[1])
    stretches = model_triangles.between(model, 0, len(model.triangles)) if parts else ()
    material, end = None, 0
    for start, count, placement in parts:
        while end <= start:
            material, _first, end = next(stretches)
        placed = triangles.setdefault(model_file(model, material), {})
        placed[placement] = placed.get(placement, 0) + count
    return {path: (len(placed), max(placed.values())) for path, placed in triangles.items()}
