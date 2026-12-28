"""The grass Anno 1800 grows on a CFG's ground decals.

A DECAL with ``HasDetails`` owns a mesh the game built beforehand and ships
beside the CFG. sub_141c9cb80 loads it for ``Terrain`` decals (type 0) with
``HasDetails`` set and ``DetailMeshEmpty`` clear, and sub_141dff110 names it
after the decal's place among the CFG's decals, counted from one. It is drawn
at the decal's position, rotation and scale, without its Extents
(sub_141c9d0f0), standing on the ground (prop_decal_detail.fx PlaceOnTerrain).
"""
from __future__ import annotations

import cfg_text
import engine_runtime
import package_glb

_NAME_FORMAT = 0x145202AD0      # "{}_decal_detail{:0>2}"
_CACHE = {}


def _name_format(install_root=None):
    root = install_root or engine_runtime.installed_root("1800")
    if root not in _CACHE:
        reader = engine_runtime.open_reader("1800", root)
        _CACHE[root] = reader.wide_string(_NAME_FORMAT, "DecalDetailName")
    return _CACHE[root]


def _flag(block, name):
    return (cfg_text.cfg_field(block, name) or "0").strip() not in ("", "0")


def prop_path(cfg_path, block, index, install_root=None):
    """The detail .prp of the decal at *index* (from 0), or ""."""
    if (not _flag(block, "HasDetails") or _flag(block, "DetailMeshEmpty")
            or package_glb.decal_type(block) != "terrain"):
        return ""
    name = _name_format(install_root)
    if not name:
        return ""
    return name.format(cfg_path.rsplit(".", 1)[0], index + 1) + ".prp"


def placement(block):
    """The detail mesh's matrix in the CFG: the decal's own, on the ground."""
    matrix = list(package_glb.orient_matrix(block))
    matrix[13] = 0.0
    return matrix
