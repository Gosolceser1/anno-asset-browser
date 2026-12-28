"""Anno 117 material section markers (``<Common [ModelCommon]></Common [ModelCommon]>``).

Every shipped 117 cfg writes these empty markers with a bracket suffix naming
the shader component that owns the fields after it (547,337 markers, none
plain). The suffix is not valid XML, so import strips it
(utils.strip_invalid_brackets) and export used to write a plain ``<Common>``,
a form the game never ships. Export puts the suffix back: from the source
file's own markers when it was imported, else from this table, built from
every shipped 117 cfg (marker + next field; ShaderID settles the three keys
whose suffix depends on the shader). 1800 files have no such markers.
"""
from __future__ import annotations

import bisect
import json
import re

# Custom property on the MAIN object: the source file's own markers (JSON).
SOURCE_PROPERTY = "anno_section_suffixes"

# "Marker|NextField" -> suffix, from the shipped 117 data.
SUFFIX_BY_NEXT = {
    "AdjustDecalToGrid|cEnableBorderFadeout": "ModelDecal",
    "AlphaTexture|ALPHA_TEXTURE_ENABLED": "ModelCommon",
    "Atlas|LOGO_ATLAS_ENABLED": "Cloth",
    "BackFace|DOUBLE_SIDED": "ModelCommon",
    "Common|CUT_OUT_TERRAIN": "CutOut",
    "Common|DIFFUSE_ENABLED": "ModelCommon",
    "Common|FLIPBOOK_ENABLED": "Flipbook",
    "Common|METALLIC_TEX_ENABLED": "PhysicallyBasedSubstance",
    "Common|cDiffuseColor": "LowPoly",
    "Common|cFlowNormalIntensity": "ModelWater",
    "Common|cModelDiffTex": "TerrainDecal",
    "Damage|cApplyDamageDirt": "ModelCommon",
    "DepthBias|cDisableDepthBias": "ModelDecal",
    "DepthBias|cHigherDepthBias": "ModelDecal",
    "DetailMap|DETAIL_MAP_ENABLED": "ModelWater",
    "DyeMask|DYE_MASK_ENABLED": "ModelCommon",
    "Experimental|cEnableWorldSpaceTiling": "ModelCommon",
    "FarmField|FARM_FIELD_WIND": "ModelCommon",
    "FlowMap|FLOW_MAP_ENABLED": "ModelWater",
    "GBufferBlending|cDontRenderDiffuse": "ModelDecal",
    "GlossFactor|cGlossinessFactor": "ModelCommon",
    "Glow|GLOW_ENABLED": "ModelCommon",
    "HeightMap|HEIGHT_MAP_ENABLED": "ModelCommon",
    "HighQualitySelfShadow|HIGH_QUALITY_SELF_SHADOW": "PhysicallyBasedSubstance",
    "Houdini_VAT_2|VTX_ANIMATION_TEXTURES_ENABLED": "ModelVAT2",
    "Icon|ENABLE_ICON_VISIBILITY": "ModelCommon",
    "MaterialBlending|MATERIAL_BLEND_ENABLED": "ModelCommon",
    "NightGlow|NIGHT_GLOW_ENABLED": "ModelCommon",
    "Normal|NORMAL_ENABLED": "ModelCommon",
    "OceanWaveTexture|USE_SMALL_WAVE_TEXTURE": "ModelWater",
    "Opacity|cOpacity": "ModelCommon",
    "PlantAO|PLANT_VERTEX_AO_ENABLED": "ModelPlant",
    "RenderBeforeDecals|RENDER_BEFORE_DECALS": "ModelCommon",
    "RenderOrder|RENDER_BEFORE_CUTOUTS": "ModelCommon",
    "RimEffect|cRimColor": "Cloth",
    "Ripples|RIPPLES_ENABLED": "Cloth",
    "RiverPlant|ENABLE_RIVER_PLANT": "ModelPlant",
    "Sheen|SHEEN_ENABLED": "ModelCommon",
    "SplatMap|SPLAT_MAP_ENABLED": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT": "ModelCommon",
    "TerrainAdaption|cAdjustToTerrainHeight": "CutOut",
    "TerrainTinting|cUseTerrainTinting": "ModelCommon",
    "TextureAtlas|TEXTURE_ATLAS_ENABLED": "ModelDecal",
    "TextureScrolling|cTexScrollSpeed": "ModelCommon",
    "Transparency|cShadowAlphaRef": "ModelCommon",
    "UVMappingTransform|ENABLE_UV_TRANSFORM": "ModelCommon",
    "VAT2_Soft_Cloth|VAT2_Rigid_Debries": "ModelVAT2",
    "VAT2_Troubleshooting|VTX_ANIM_AXIS_MODE": "ModelVAT2",
    "Vegetation|cSunLitSpot": "ModelCommon",
    "WaterCutout|WATER_CUTOUT_ENABLED": "ModelCommon",
    "WindRipples|WIND_RIPPLES_ENABLED": "ModelCommon",
    "Wind|cWindRipplesMode": "ModelPlant",
    "WorldSpaceTiling|cEnableWorldSpaceTiling": "ModelCommon",
}

# "Marker|NextField|ShaderID" for keys whose suffix depends on the shader.
SUFFIX_BY_SHADER = {
    "Common|CUT_OUT_TERRAIN|4": "VolumeCutout",
    "Common|CUT_OUT_TERRAIN|5": "CutOut",
    "Common|DIFFUSE_ENABLED|0": "Cloth",
    "Common|DIFFUSE_ENABLED|1": "ModelCommon",
    "Common|DIFFUSE_ENABLED|14": "ModelCommon",
    "Common|DIFFUSE_ENABLED|19": "ModelCommon",
    "Common|DIFFUSE_ENABLED|20": "ModelCommon",
    "Common|DIFFUSE_ENABLED|21": "ModelCommon",
    "Common|DIFFUSE_ENABLED|22": "ModelCommon",
    "Common|DIFFUSE_ENABLED|23": "ModelCommon",
    "Common|DIFFUSE_ENABLED|24": "ModelCommon",
    "Common|DIFFUSE_ENABLED|6": "ModelCommon",
    "Common|DIFFUSE_ENABLED|7": "ModelCommon",
    "Common|DIFFUSE_ENABLED|8": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|0": "Cloth",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|1": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|14": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|19": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|20": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|21": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|22": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|23": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|24": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|6": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|7": "ModelCommon",
    "TerrainAdaption|ADJUST_TO_TERRAIN_HEIGHT|8": "ModelCommon",
}

_ANY_MARKER = re.compile(r"<\w+ \[\w+\]>")
_MARKER_WITH_SUFFIX = re.compile(r"<(\w+) \[(\w+)\]>\s*</\1 \[\2\]>\s*<(\w+)")
_EMPTY_MARKER = re.compile(r"<(\w+)\s*/>|<(\w+)>\s*</\2>")
# Most shipped markers carry their own full name as text
# (<Common [ModelCommon]>Common [ModelCommon]</Common [ModelCommon]>, as in
# anno-editor's cfg tests); import keeps that text, so it names the suffix.
_NAMED_MARKER = re.compile(r"<(\w+)>(\1 \[(\w+)\])</\1>")
_NEXT_TAG = re.compile(r"\s*<(\w+)")
_SHADER_ID = re.compile(r"<ShaderID>\s*(\d+)\s*</ShaderID>")
_CONFIG_START = re.compile(r"<ConfigType>")


def detect_game(raw_text, path="", hint=""):
    """``"117"`` or ``"1800"`` for a cfg *raw_text* read from *path*.

    Order: the file's own section markers (every 117 cfg with materials writes
    them, 1800 never does), then the virtual path (117 keeps configurations in
    ``data/base/`` and ``shared/``; 1800's live in ``data/graphics/``), then the
    caller's *hint* (the app knows the game; standalone users can set the
    add-on's Game preference). A 117 feedback-only cfg can carry no marker and
    live under ``data/dlc*``; that is what the hint is for.
    """
    if _ANY_MARKER.search(raw_text or ""):
        return "117"
    low = (path or "").replace("\\", "/").lower()
    if "/shared/" in low or low.startswith("shared/"):
        return "117"
    if "/data/base/" in low:
        return "117"
    if "/data/graphics/" in low:
        return "1800"
    hint = (hint or "").strip()
    if hint in ("117", "1800"):
        return hint
    return "1800"


class _ShaderLookup:
    """ShaderID of the <Config> holding a text position, found by bisection.

    A material's fields sit between its own <ConfigType> and the next one, so
    the ShaderID in that span (before or after the marker) is its shader."""

    def __init__(self, text):
        self.starts = [m.start() for m in _CONFIG_START.finditer(text)]
        self.shaders = [(m.start(), m.group(1)) for m in _SHADER_ID.finditer(text)]
        self.shader_positions = [position for position, _sid in self.shaders]

    def at(self, position):
        index = bisect.bisect_right(self.starts, position)
        start = self.starts[index - 1] if index else 0
        end = self.starts[index] if index < len(self.starts) else float("inf")
        first = bisect.bisect_left(self.shader_positions, start)
        if first < len(self.shaders) and self.shaders[first][0] < end:
            return self.shaders[first][1]
        return ""


def source_suffixes(raw_text):
    """The file's own empty markers as JSON ("Marker|Next|ShaderID" -> suffix).

    "{}" for a file whose markers are all named ones (they carry their suffix
    in their text), "" for a file without markers (Anno 1800): export restores
    markers only for a non-empty result."""
    if not _ANY_MARKER.search(raw_text):
        return ""
    found = {}
    shaders = _ShaderLookup(raw_text)
    for match in _MARKER_WITH_SUFFIX.finditer(raw_text):
        shader = shaders.at(match.start())
        found.setdefault(f"{match.group(1)}|{match.group(3)}|{shader}", match.group(2))
    return json.dumps(found, sort_keys=True)


def restore_suffixes(xml_text, source_json=""):
    """Put the bracket suffix back on every section marker.

    Named markers (text "Common [ModelCommon]") carry their own suffix; empty
    ones get it from the source file, else from the shipped-data table."""
    xml_text = _NAMED_MARKER.sub(r"<\1 [\3]>\2</\1 [\3]>", xml_text)
    own = json.loads(source_json) if source_json else {}
    shaders = _ShaderLookup(xml_text)

    def suffix_for(marker, position, end):
        following = _NEXT_TAG.match(xml_text, end)
        if following is None:
            return None
        next_tag = following.group(1)
        shader = shaders.at(position)
        return (own.get(f"{marker}|{next_tag}|{shader}")
                or SUFFIX_BY_SHADER.get(f"{marker}|{next_tag}|{shader}")
                or SUFFIX_BY_NEXT.get(f"{marker}|{next_tag}"))

    pieces = []
    last = 0
    for match in _EMPTY_MARKER.finditer(xml_text):
        marker = match.group(1) or match.group(2)
        suffix = suffix_for(marker, match.start(), match.end())
        if not suffix:
            continue
        pieces.append(xml_text[last:match.start()])
        pieces.append(f"<{marker} [{suffix}]></{marker} [{suffix}]>")
        last = match.end()
    pieces.append(xml_text[last:])
    return "".join(pieces)
