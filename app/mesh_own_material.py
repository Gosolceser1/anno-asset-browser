"""Textures for a mesh that no .cfg and no .prp names.

Every .rdm carries a material table: a name, the texture path the artist used
and a colour. Anno 1800 reads all three (reader 0x144287560, allocation
0x144288f40) but its model and prop managers upload only the vertices and
indices: what the game draws with always comes from the .cfg or .prp that names
the mesh. A mesh nothing names is therefore never drawn by the game, and the
path in its own file is the only record of what it looked like.

For such a mesh this module finds a shipped material that uses the same
texture, preferring one whose mesh has the same vertex layout, so the alpha
cut-out, normal map and the rest are the game's values and not a guess. When no
shipped material uses the texture, the texture alone is shown.
"""
from __future__ import annotations

import posixpath
import re
from dataclasses import dataclass, field
from typing import Callable

import cfg_text
import rdm_mesh

_DIFFUSE_TAG = re.compile(
    rb"<c(?:Prop|Model|Cloth)Diff(?:use)?Tex>\s*([^<]+?)\s*<", re.I)
_MESH_NAME = re.compile(r"<FileName>\s*([^<]+\.(?:rdm|fbx))\s*<", re.I)


@dataclass(frozen=True)
class Shipped:
    """What the finder needs of the open archive."""
    entries: dict
    read: Callable            # path -> bytes
    resolve: Callable         # texture reference -> shipped path or ""
    prop_assets: Callable     # .prp -> [(mesh, diffuses, records)]
    cfg_records: Callable     # (.cfg, mesh) -> material records
    pick_mesh: Callable       # mesh reference -> shipped .rdm or ""


@dataclass
class OwnMaterials:
    """Per material slot: the diffuse texture and its record."""
    diffuses: list = field(default_factory=list)
    records: list = field(default_factory=list)
    donors: list = field(default_factory=list)    # .prp / .cfg the values came from

    @property
    def note(self):
        named = [posixpath.basename(donor) for donor in dict.fromkeys(self.donors) if donor]
        if not named:
            return "texture named by the mesh file itself; no shipped material uses it"
        more = f" and {len(named) - 1} more" if len(named) > 1 else ""
        return (f"texture named by the mesh file itself, material settings from "
                f"{named[0]}{more}, which uses the same texture")


def _plain(path):
    return path.strip().replace("\\", "/").lower()


def _texture_key(path):
    """One key for a texture however it is spelled: ``x_diff.psd`` in a
    material, ``x_diff.tga`` in a mesh and the shipped ``x_diff_0.dds``."""
    stem, extension = posixpath.splitext(_plain(path))
    return re.sub(r"_\d+$", "", stem) if extension == ".dds" else stem


def nearest_first(paths, home):
    """*paths* by the length of the folder path they share with *home*."""
    home = _plain(home).split("/")

    def rank(path):
        shared = 0
        for ours, theirs in zip(home, path.split("/")):
            if ours != theirs:
                break
            shared += 1
        return -shared, path
    return sorted(paths, key=rank)


def texture_users(entries, read):
    """Texture key -> the .prp and .cfg files whose materials use it."""
    users = {}
    for path in sorted(entries):
        if not path.endswith((".prp", ".cfg")) or path.startswith("shared/"):
            continue
        for raw in set(_DIFFUSE_TAG.findall(read(path))):
            found = users.setdefault(_texture_key(raw.decode("utf-8", "replace")), [])
            if not found or found[-1] != path:
                found.append(path)
    return users


def _uses(record, texture):
    return texture in (_texture_key(record.get("diffuse_requested") or ""),
                       _texture_key(record.get("diffuse") or ""))


def _materials_of(path, texture, shipped):
    """``(mesh, record)`` of each material in *path* that uses *texture*."""
    if path.endswith(".prp"):
        for mesh, _diffuses, records in shipped.prop_assets(path):
            for record in records:
                if _uses(record, texture):
                    yield mesh, dict(record)
        return
    text = shipped.read(path).decode("utf-8", "replace")
    for name in dict.fromkeys(_MESH_NAME.findall(text)):
        for record in shipped.cfg_records(path, name):
            if _uses(record, texture):
                yield shipped.pick_mesh(name), dict(record)


def _layouts(path, shipped):
    if not path or path.lower() not in shipped.entries:
        return set()
    try:
        return {mesh.format for mesh in rdm_mesh.parse(shipped.read(path.lower())).meshes}
    except rdm_mesh.RdmError:
        return set()


def _shipped_material(rdm_path, rdm, texture, users, shipped):
    """``(donor file, record)``: same vertex layout first, else the nearest one."""
    wanted = {mesh.format for mesh in rdm.meshes}
    nearest = ("", {})
    # Props before models, each nearest first.
    candidates = sorted(nearest_first(users.get(texture, ()), rdm_path),
                        key=lambda path: not path.endswith(".prp"))
    for path in candidates:
        for mesh, record in _materials_of(path, texture, shipped):
            if wanted & _layouts(mesh, shipped):
                return path, record
            if not nearest[0]:
                nearest = (path, record)
    return nearest


def _plain_record(name, texture):
    """The record of a material that states at most its diffuse texture."""
    records = cfg_text.material_records(
        "<Materials><Config><cModelDiffTex>" + texture
        + "</cModelDiffTex></Config></Materials>")
    return {**records[0], "name": name}


def find(rdm_path, rdm, users, shipped):
    """The materials *rdm*'s own table leads to, or None when it names no
    shipped texture."""
    found = OwnMaterials()
    for name, raw in zip(rdm.materials, rdm.textures):
        diffuse = shipped.resolve(raw) if raw else ""
        donor, record = "", None
        if diffuse:
            donor, record = _shipped_material(rdm_path, rdm, _texture_key(diffuse), users, shipped)
        record = record or _plain_record(name, raw if diffuse else "")
        record["diffuse"] = diffuse
        found.diffuses.append(diffuse)
        found.records.append(record)
        found.donors.append(donor)
    return found if any(found.diffuses) else None
