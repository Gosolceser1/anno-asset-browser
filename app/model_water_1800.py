"""The parts of Anno 1800's model_water.fx its water settings did not cover.

* The local environment box (``cUseLocalEnvironmentBox``,
  ``cEnvironmentBoundingBox``): functions_pbr_lighting.fxh ``GetCubemapDirection``
  takes the ordinary sky cube as if it were painted on a box around the model.
  The box stands at the model's own origin (model_common.fxh:200 ``Center``).
* The detail map (``DETAIL_MAP_ENABLED``, model_water.fx:496-507): algae or dirt
  that floats on the water.
* The sun direction of the water's highlight (functions_water.fxh:442).

Anno 1800 only; every default comes from the shipped effect.
"""
from __future__ import annotations

import copy
import math

import shader_sources

GAME = "1800"
EFFECT = "data/shaders/fx/model_water.fx"
_FUNCTIONS_WATER = "data/shaders/include/functions_water.fxh"
_BOX = tuple("cEnvironmentBoundingBox." + axis for axis in "xyzw")
# record field -> (texture slot in the material's extras, viewer role)
DETAIL_TEXTURES = {"detail": ("detailTexture", "water_detail"),
                   "detail_normal": ("detailNormalTexture", "water_detail_normal")}


def record(chunk, schema, field):
    """``box`` ([x, y, z, half size]), ``detail`` and ``detail_normal`` (paths)
    of the material *chunk*, each only where the material uses it. *field* is
    cfg_text.cfg_field; what neither the CFG nor the shipped effect sets is
    left out."""
    if shader_sources.current_game() != GAME:
        return {}
    template = schema.effect_template(EFFECT) if schema is not None else {}

    def value(name):
        return (field(chunk, name) or "").strip() or template.get(name) or ""

    found = {}
    if value("cUseLocalEnvironmentBox") == "1":
        try:
            found["box"] = [float(value(name)) for name in _BOX]
        except ValueError:
            shader_sources._log("water.box", "cEnvironmentBoundingBox NOT FOUND; the water "
                                "reflects without its box", level="WARN",
                                code="NF-MATERIAL-DEFAULT")
    if value("DETAIL_MAP_ENABLED") == "1":
        found["detail"] = value("cWaterDetailTex")
        found["detail_normal"] = value("cWaterDetailNormTex")
    return found


def place_boxes(document, world_of):
    """Give every boxed water material of the glTF *document* the origin of its
    model, ``water["boxCenter"]``. *world_of*: node -> world matrix. A material
    that several models share is copied for each other origin."""
    materials = document.get("materials") or []
    boxed = {index for index, material in enumerate(materials)
             if (_water(material) or {}).get("box")}
    if not boxed:
        return
    placed = {}         # (material, origin) -> its index
    taken = set()
    for index, node in enumerate(document.get("nodes") or []):
        if "mesh" not in node or index not in world_of:
            continue
        mesh = document["meshes"][node["mesh"]]
        if not any(part.get("material") in boxed for part in mesh.get("primitives", ())):
            continue
        origin = tuple(round(value, 6) for value in world_of[index][12:15])
        parts = []
        for part in mesh["primitives"]:
            material = part.get("material")
            if material in boxed:
                key = (material, origin)
                if key not in placed:
                    placed[key] = _own_material(materials, material, taken)
                    _water(materials[placed[key]])["boxCenter"] = list(origin)
                if placed[key] != material:
                    part = {**part, "material": placed[key]}
            parts.append(part)
        if any(new is not old for new, old in zip(parts, mesh["primitives"])):
            document["meshes"].append({**mesh, "primitives": parts})
            node["mesh"] = len(document["meshes"]) - 1


def surface(water, maps, index):
    """The viewer's settings of one water material: ``box`` (middle in the
    viewer's space, half size), ``detail`` and ``detail_normal`` (1: loaded)."""
    if shader_sources.current_game() != GAME:
        return {}
    settings = {name: 1 for name, (_slot, role) in DETAIL_TEXTURES.items()
                if (maps.get(role) or {}).get(index) is not None}
    if water.get("box") and water.get("boxCenter"):
        x, y, z, half = water["box"]
        origin = water["boxCenter"]
        # The package root mirrors the game's X, and the box with it.
        settings["box"] = (origin[0] - x, origin[1] + y, origin[2] + z, half)
    return settings


def sun_direction(capped, uncapped):
    """Toward the sun of the water's highlight, from the lighting's sun and the
    one that may stand lower; None when the shipped rule is NOT FOUND."""
    share = shader_sources.source_number(
        GAME, _FUNCTIONS_WATER,
        r"-\s*normalize\(\s*cLgtDirectionUncapped\s*\+\s*cLgtDirection\s*\*\s*([0-9.]+)\s*\)",
        "water sun share")
    if share is None:
        return None
    total = [low + high * share for low, high in zip(uncapped, capped)]
    length = math.hypot(*total)
    return tuple(value / length for value in total) if length else None


def _water(material):
    extra = (material.get("extras") or {}).get("annoRda") or {}
    water = extra.get("water")
    return water if isinstance(water, dict) else None


def _own_material(materials, index, taken):
    """*index* the first time, then a copy of that material."""
    if index not in taken:
        taken.add(index)
        return index
    materials.append(copy.deepcopy(materials[index]))
    return len(materials) - 1
