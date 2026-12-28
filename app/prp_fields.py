"""What the viewer does with each PRP material setting.

A PRP material carries ~50 settings. Most are switched off, neutral at their
shipped value, or only mean something inside a game scene (terrain, shadows,
wind, reflections). Reporting all of them as "uninterpreted" hid the few that
really change how the asset looks and are not drawn here.

Kinds, in the order ``classify`` checks them:

* ``rendered``  - the viewer reads it (shader input, texture slot, alpha mode).
* ``label``     - a section header written as a field (``<Common>Common``).
* ``neutral``   - off, or at the value where it changes nothing.
* ``ignored``   - the engine never reads it (absent from every effect template),
  or loads it for a shader that does not use it.
* ``scene``     - needs the game world: terrain, shadow maps, wind, SSR, probes,
  model revive/culling distance.
* ``unmapped``  - changes the asset's look and the viewer does not draw it.
"""
from __future__ import annotations

from typing import Iterable

import shader_sources


def texture_switched_off(name, field):
    """Whether the material's own switch turns texture *name* off; *field*
    returns a tag's text. The switch of each texture is the ``define = ...`` of
    its Texture2D in the shipped shaders (shader_sources.texture_switches):
    with it off the shader never samples the map (InitPbr keeps metallic 0 and
    aoFactor 1; bound anyway, the atlas's AO alpha drew 1800
    large_wooden_box_01 black). A material without the switch keeps its map."""
    switches = shader_sources.texture_switches(shader_sources.current_game()).get(
        str(name).lower(), ())
    return any((field(switch) or "").strip() == "0" for switch in switches)


RENDERED = frozenset({
    "Name", "DIFFUSE_ENABLED", "cPropDiffuseTex", "cModelDiffTex",
    "cClothDiffTex", "cDiffuseColor.r", "cDiffuseColor.g", "cDiffuseColor.b",
    "cAlphaRef", "DOUBLE_SIDED", "FORCE_ALPHA_BLEND", "ALPHA_BLEND_ENABLED",
    "NORMAL_ENABLED", "NORMAL_MAP_ENABLED", "METALLIC_TEX_ENABLED",
    "cModelNormalTex", "cModelMetallicTex", "cPropNormalTex", "cPropMetallicTex",
    "GLOW_ENABLED", "NIGHT_GLOW_ENABLED", "cNightGlowMap",
    "cEmissiveColor.r", "cEmissiveColor.g", "cEmissiveColor.b",
    "Glossiness", "cGlossiness", "cGlossinessFactor", "DISABLE_PLANT_GLOSSINESS",
    "cMetallic", "METALLIC",
    "DYE_MASK_ENABLED", "MULTI_DYE_ENABLED", "cDyeMask", "cClothDyeMask",
    "cModelDyeMask", "cOpacity",
    "SEPARATE_AO_TEXTURE", "cSeparateAOTex",
    "SPEC_OCCLUSION_TEX_ENABLED", "cModelSpecOcclusionTex",
    "WIND_RIPPLES_ENABLED", "cWindRippleTiling", "cWindRippleSpeed",
    "cWindRippleNormalIntensity", "cWindRippleMeshIntensity", "cWindRippleTex",
    # terrain_stone_1800
    "ENABLE_TERRAIN_MATERIAL", "cPropTerrainDiffuseTex", "cPropTerrainNormalTex",
    "cTerrainTexRepetition", "ENABLE_ARCTIC_SHADING", "cPropArcticSpecTex",
    "cPropTerrainArcticSpecTex", "cSubSurfaceTex", "cSubSurfaceTiling",
    "cSubSurfaceDistortion", "cSubSurfaceDepth",
})

# Meaningful only in a game scene; a lone asset has no terrain, wind field,
# shadow cascade, screen-space reflection or local environment probe.
SCENE = frozenset({
    "cUseTerrainTinting", "cTerrainTintIntensity", "cBoostTerrainTinting",
    "cUseTerrainGrit", "cAlignToTerrainNormal", "USE_TERRAIN_TINT",
    "cAdaptToTerrainNormal", "cNormalSkirtHeight",
    "VERTEX_COLORED_TERRAIN_ADAPTION", "ABSOLUTE_TERRAIN_ADAPTION",
    "VERTEX_COLORED_LOCAL_PIVOTS",
    "cModelShadowBias", "cShadowAlphaRef", "cShadowDensity",
    "ENABLE_SHADOW_NOISE", "cShadowNoise", "cShadowNoiseNear",
    "cShadowNoiseNearDistance", "cShadowNoiseSize", "FADE_OUT_SHADOW",
    "LINEAR_SHADOW_INTERPOLATION_ENABLED",
    "EXCLUDE_FROM_SSR_ENABLED", "LATE_PRE_DEPTH", "DISABLE_ALPHA_TO_COVERAGE",
    "DISABLE_PLANT_SSAO",
    "cDynamicEnvironment", "cUseLocalEnvironmentBox",
    "cEnvironmentBoundingBox.x", "cEnvironmentBoundingBox.y",
    "cEnvironmentBoundingBox.z", "cEnvironmentBoundingBox.w",
    "cLeafWindDeflection", "cTrunkWindDeflection", "FARM_FIELD_WIND",
    "cWindColorBoost",
    # Material reader 0x141ec99b0 reads DisableReviveDistance as bit 5 of
    # material+0x70 (ANNO1800-READER-INVENTORY: 0x141ec99b0, string
    # 0x14520df58). It is an engine model revive/culling-distance policy
    # flag, not a shader/effect parameter: no pixel-shader consumer exists in
    # the 156 shipped 1800 .fx/.fxh files, and a lone asset has no world
    # revive/distance pass. Recorded in the material record, not drawn.
    "DisableReviveDistance",
})

# 1800 prop_decal.fx and cloth.fx declare it and never use it; no other shipped
# shader of either game names it.
UNUSED_BY_SHADERS = frozenset({
    "cSpecularColor.r", "cSpecularColor.g", "cSpecularColor.b",
})

KINDS = ("rendered", "label", "neutral", "ignored", "scene", "unmapped")


def _number(value: str) -> float | None:
    try:
        return float(value)
    except (TypeError, ValueError):
        return None


def _same_value(value: str, default: str) -> bool:
    """A PRP value equals its shipped effect-template default."""
    left = value.strip()
    right = default.strip()
    if left.lower() in ("true", "false") or right.lower() in ("true", "false"):
        truthy = lambda text: text.lower() in ("1", "true", "yes")
        return truthy(left) == truthy(right)
    a, b = _number(left), _number(right)
    if a is not None and b is not None:
        return a == b
    return left == right


def classify(name: str, value: str, settings: dict[str, str] | None = None,
             template: dict | None = None) -> str:
    """Kind of one PRP setting (see the module docstring).

    *template* is the shipped effect-template map (key -> default text read
    from the effect source by material_params): a document key absent from the
    template is never read by the engine material reader (ignored), and a
    value equal to the template default is neutral.  No typed default table.
    """
    if name in RENDERED:
        return "rendered"
    if name in UNUSED_BY_SHADERS:
        return "ignored"
    if value.strip() == name:
        return "label"
    if name in SCENE:
        return "scene"
    if template is not None:
        if name not in template:
            return "ignored"
        default = template.get(name)
        if default is not None and _same_value(value, str(default)):
            return "neutral"
    return "unmapped"


def classify_fields(fields: Iterable[tuple[str, str]],
                    template: dict | None = None) -> dict[str, tuple[str, ...]]:
    """Field names grouped by kind, each group sorted and de-duplicated."""
    settings = dict(fields)
    groups: dict[str, set[str]] = {kind: set() for kind in KINDS}
    for name, value in settings.items():
        groups[classify(name, value, settings, template)].add(name)
    return {kind: tuple(sorted(names)) for kind, names in groups.items()}


def vertex_data_role(prop_type: str, settings: dict[str, str], cloth: bool = False,
                     shader=None, plant_wind: dict | None = None) -> str:
    """What an asset's C4b vertex streams carry, when the engine's use is known.

    Anno's C4b streams are data, not paint: plant wind weights, terrain
    adaption rigidity (blue) and local pivots (green), cloth pin flags
    (anno-editor formats/src/model.rs TerrainAdapt, formats/src/cloth.rs).
    117 ModelCommon/ModelPlant .fxm + model_base.fxh:29-38/129-143:
      * VERTEX_COLORED_TERRAIN_ADAPTION / _LOCAL_PIVOTS -> B = variable
        terrain-adaption intensity (or pivot offset), G = pivot offset X;
      * ShaderID 21-23 (model_grass/plant/tree.fx, MODEL_TREE_SHADER /
        ENABLE_WIND_MOVEMENT) -> R = trunk/leaf mask (wind leaf weight,
        APPLY_COLOR_ON_LEAFS_ONLY, camera-angle alpha, wildfire clip);
      * PLANT_VERTEX_AO_ENABLED -> A = plant per-vertex AO
        (functions_pbr.fxh:215-226);
      * model_pbr.fx (ShaderID 8) with every vertex-colour flag false does not
        declare VSInModel.Color at all: a C4b stream in its RDM vertex format
        is simply unused by the shader.
    Returns "" when the stream has a real engine use the viewer does not draw
    yet (material blend / wind ripples) or nothing identifies the role.
    """
    settings = settings or {}
    plant_wind = plant_wind or {}
    if cloth:
        return "cloth pin flags"

    def enabled(name):
        return (str(settings.get(name, "")).strip() == "1"
                or bool(plant_wind.get(name)))

    terrain = enabled("VERTEX_COLORED_TERRAIN_ADAPTION") or enabled("VERTEX_COLORED_LOCAL_PIVOTS")
    cam_alpha = enabled("ENABLE_CAM_DEPEND_ALPHA") or bool(plant_wind.get("camDepAlpha"))
    vertex_ao = enabled("PLANT_VERTEX_AO_ENABLED") or bool(plant_wind.get("plantVertexAO"))
    material_blend = enabled("MATERIAL_BLEND_ENABLED") or bool(plant_wind.get("materialBlend"))
    wind_color = (enabled("VERTEX_COLOR_WIND_RIPPLES_ENABLED")
                  or bool(plant_wind.get("windRipplesVertexColor")))
    # VERTEX_COLOR_WIND_RIPPLES_ENABLED only matters inside the shader's
    # WIND_RIPPLES_ENABLED block (functions_pbr.fxh:258-265).  When the caller
    # knows the material's ripple flag it is passed explicitly; absent, the
    # flag alone implies the ripple weight use (synthetic callers/tests).
    wind_active = (enabled("WIND_RIPPLES_ENABLED")
                   if "WIND_RIPPLES_ENABLED" in settings
                   else bool(plant_wind.get("windRippleEnabled", True)))
    wind_ripples = wind_color and wind_active
    try:
        shader_id = int(shader) if shader is not None else None
    except (TypeError, ValueError):
        shader_id = None

    effect = plant_wind.get("effect")
    foliage = shader_id in (21, 22, 23) or effect in {"grass", "plant", "tree"}
    tree = shader_id == 23 or effect == "tree"
    river = enabled("ENABLE_RIVER_PLANT")
    prop_kind = (prop_type or "").strip().lower()
    parts = []
    if terrain:
        parts.append("terrain adaption weights")
    if not foliage and prop_kind in {"plant", "grass"}:
        # 1800 prop_plant/prop_grass wind reads the first C4b byte as foliage
        # mask (plant_wind_1800 module docstring).
        parts.append("plant wind weights")
    # model_common.fxh:247-283 reads input.Color.r as leafMask only in the
    # ENABLE_WIND_MOVEMENT branch, which ENABLE_RIVER_PLANT excludes (river
    # plants take ComputeRiverMovement and never read Color.r there).  A
    # tree still uses R in vsBase APPLY_COLOR_ON_LEAFS_ONLY, and
    # ENABLE_CAM_DEPEND_ALPHA reads R in the pixel shader for any foliage.
    leaf_mask_read = foliage and (
        tree or cam_alpha
        or (not river and (terrain or vertex_ao or material_blend or wind_ripples
                           or bool(plant_wind.get("leafMaskFromColor")))))
    if leaf_mask_read:
        parts.append("tree leaf mask" if tree else "plant leaf mask")
        if vertex_ao:
            parts.append("per-vertex AO")
    elif vertex_ao:
        parts.append("plant per-vertex AO")
    elif cam_alpha:
        parts.append("leaf mask (camera-angle alpha)")
    # Material blending (c2ndModelDiffTex, functions_pbr.fxh
    # GetMaterialBlendFactor) and wind ripples (functions_environment.fxh
    # ApplyWindRipplesVS/PS) are drawn by the viewer.
    if material_blend:
        parts.append("material blend weights")
    if wind_ripples:
        parts.append("wind-ripple weights")
    if parts:
        return " + ".join(parts)
    if shader_id in (8, 21, 22, 23):
        # model_pbr.fx / model_grass.fx / model_plant.fx without any of the
        # model_base.fxh:29-38 vertex-colour defines declare no VSInModel.Color.
        return "unused by material shader"
    return ""
