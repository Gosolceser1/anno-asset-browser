"""Anno 117 vegetation wind for the OpenGL viewer: the game's vertex-shader sway.

117 sways its plant models in ``model_common.fxh`` (:263-287) for the effects
that define ``ENABLE_WIND_MOVEMENT``: ``model_grass.fx``, ``model_plant.fx``
and ``model_tree.fx`` (CFG ShaderID 21, 22, 23; 12,900 materials). The term is
``functions_wind.fxh`` ``ComputeWind`` (:214-226), a SpeedTree-style chain:

* ``LeafRippleSpeedTree`` (:184): a small jitter away from the trunk,
  phase-shifted per vertex by ``TeaRand``;
* ``BranchWind`` (:168): ``Oscillate(t)`` along the wind, length-preserving
  around the trunk;
* ``GlobalWindSpeedTree`` (:137): the height-weighted bend of the whole plant.

All three are scaled by ``WindGustStrength`` (:61, 0.9..1.1 from
``cWindTex`` and ``cNoiseTex2``) and by the material's ``Wind [ModelPlant]``
block. Every plant effect defines ``ENABLE_WILDFIRE_EFFECT``, whose lerp keeps
``saturate(wildfire + 0.3)`` of the rest pose: without a fire the sway is
70 % of ComputeWind. ``ENABLE_RIVER_PLANT`` materials (256) take
``functions_vegetation.fxh`` ``ComputeRiverMovement`` (:68) instead.

The leaf mask is ``input.Color.r`` ("trunk/leaf mask", model_base.fxh :136)
where ``VERTEX_COLOR_ENABLED`` is defined, else 1. model_base.fxh defines it
for ``VERTEX_COLORED_TERRAIN_ADAPTION`` / ``_LOCAL_PIVOTS`` (:29) and for
``MODEL_TREE_SHADER``, ``APPLY_COLOR_ON_LEAFS_ONLY`` (every model_tree.fx),
``ENABLE_CAM_DEPEND_ALPHA``, ``PLANT_VERTEX_AO_ENABLED``,
``MATERIAL_BLEND_ENABLED`` and ``VERTEX_COLOR_WIND_RIPPLES_ENABLED`` (:35).
Bark carries 0 there, so a trunk only takes the global bend.

Two inputs have no shipped value, so the viewer states its choice:
``GetWindDistanceFactor`` fades the wind out between 30 and 100 FOV-scaled
metres from the camera, and the FOV scale is unknown, so the viewer treats
every plant as near (factor 1); and tree materials never author
``cWindColorBoost``, which is taken as 0 (no gust brightening).

This module holds the 117 formulas (GLSL and the CPU reference the tests
compare a GL readback against) and the per-material settings; the vertex
stream and uniforms are plant_wind_1800's, which dispatches modes 4 and 5 here.
"""
from __future__ import annotations

import math
import struct

try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics
    debug_tools = None

# The wind before the session's weather (weather_117) has turned it: the heading
# the game's constructor sets and the ambient document's <WindStrength> (set
# from game_lighting at render time).
WIND_DIRECTION = (1.0, 0.0)
WIND_STRENGTH = None
_AMBIENT_WIND = {}


def set_ambient_wind(game, strength):
    """Record the loaded ambient document's <WindStrength> (game data)."""
    _AMBIENT_WIND[str(game)] = float(strength) if strength is not None else None


def ambient_wind_strength(game="117"):
    """The ambient document's WindStrength for *game*, or None (NF)."""
    return _AMBIENT_WIND.get(str(game))

SHADER_EFFECTS = {21: "grass", 22: "plant", 23: "tree"}
GUST_TEXTURE = "data/base/graphics/engine/noise/wind_texture.dds"   # cWindTex

MODE_WIND = 4                   # ComputeWind (plant_wind_1800 a_wind1.y)
MODE_RIVER = 5                  # ComputeRiverMovement
WILDFIRE_REST_WEIGHT = 0.3      # model_common.fxh:283 saturate(0 + 0.3)

# CFG material field names (values/defaults come from ModelPlant.fxm via the
# shipped material schema; functions_wind.fxh GetDefaultModelPlantMaterial is
# only the shader's own hand-built struct fallback).
PLANT_FIELDS = ("cGlobalWindHeightExponent", "cGlobalWindMoveDistance",
                "cGlobalWindFrequency", "cGlobalWindDirectionalAdherence",
                "cBranchWindMoveDistance", "cLeafRipplesFrequency",
                "cLeafRipplesMoveDistance")
RIVER_FIELDS = ("cMoveFrequency", "cMoveAmount")
# Material flags that make model_base.fxh read the vertex colour (:29, :35).
_VERTEX_COLOR_FLAGS = ("VERTEX_COLORED_TERRAIN_ADAPTION", "VERTEX_COLORED_LOCAL_PIVOTS",
                       "ENABLE_CAM_DEPEND_ALPHA", "PLANT_VERTEX_AO_ENABLED",
                       "MATERIAL_BLEND_ENABLED", "VERTEX_COLOR_WIND_RIPPLES_ENABLED")
_FLAG_FIELDS = ("ENABLE_RIVER_PLANT", *_VERTEX_COLOR_FLAGS)
# Effects whose .fx defines MODEL_TREE_SHADER / APPLY_COLOR_ON_LEAFS_ONLY.
_VERTEX_COLOR_EFFECTS = ("tree",)
CFG_FIELDS = (*PLANT_FIELDS, *RIVER_FIELDS, "cWindColorBoost",
              "cPlantAOIntensity", "cPlantAoOnAlbedo", *_FLAG_FIELDS)

# Settings keys in a_wind order (corner_floats) -> ModelPlant field names.
_PLANT_KEYS = ("heightExponent", "moveDistance", "frequency", "adherence",
               "branchDistance", "rippleFrequency", "rippleDistance")
_PLANT_FIELDS_BY_KEY = dict(zip(_PLANT_KEYS, PLANT_FIELDS))
_RIVER_FIELDS_BY_KEY = {"riverFrequency": "cMoveFrequency",
                        "riverAmount": "cMoveAmount"}

GLSL = """
uniform sampler2D u_wind_gust;          // cWindTex (wind_texture.dds, R)
uniform int u_wind_has_gust;

vec4 wind_gust_tex(vec2 uv) {
    return u_wind_has_gust == 1 ? textureLod(u_wind_gust, uv, 0.0) : vec4(0.5);
}

// functions.fxh:1046 TeaRand (one TEA round).
uint wind117_tea(uint v0, uint v1) {
    v0 += ((v1 << 4u) + 0xa341316cu) ^ (v1 + 0x9e3779b9u) ^ ((v1 >> 5u) + 0xc8013ea4u);
    v1 += ((v0 << 4u) + 0xad90777du) ^ (v0 + 0x9e3779b9u) ^ ((v0 >> 5u) + 0x7e95761eu);
    return v1;
}

// normalize() that returns 0 for a zero vector (HLSL gives NaN there).
vec3 wind117_unit(vec3 v) {
    float l = length(v);
    return l > 0.0 ? v / l : vec3(0.0);
}

vec2 wind117_unit2(vec2 v) {
    float l = length(v);
    return l > 0.0 ? v / l : vec2(0.0);
}

// functions_wind.fxh:61 WindGustStrength: 0.9..1.1 (1 without textures).
float wind117_gust(vec3 p, vec2 acc) {
    vec2 lf = (p.xz - acc * 0.9) / 53.0;
    vec2 sx = (p.xz + acc * 0.16) / 13.0;
    vec2 sy = (p.xz * 0.97 + acc * 0.16 * 1.13) / 13.0;
    vec2 offset = vec2(wind_noise(sx).g, wind_noise(sy).b) * 2.0;
    lf += offset / 53.0;
    float sample_lf = wind_gust_tex(lf).r * 2.0 - 1.0;
    float sample_vlf = wind_noise(p.xz / 500.0 + acc * 0.01).g * 2.0 - 1.0;
    return 1.0 + 0.1 * clamp(2.0 * sample_lf * sample_vlf, 0.0, 1.0);
}

// ComputeWind (functions_wind.fxh:214) in game space, then the wildfire lerp.
// a = (height exponent, -, -, colour boost) from a_wind1; b / c the rest of
// Wind [ModelPlant] (corner_floats). Sets g_wind_boost.
vec3 wind117_move(vec3 rest, float pos_os_y, vec2 centre, float leaf, vec4 a, vec4 b, vec4 c) {
    float t = u_wind_time;
    vec2 dir = g_wind.xy;
    float strength = g_wind.z;                   // x GetWindDistanceFactor = 1
    vec3 trunk = vec3(centre.x, rest.y - pos_os_y, centre.y);
    float gust = wind117_gust(rest, u_wind_way);
    g_wind_boost = 1.0 + (gust - 1.0) * a.w * strength * 0.5;
    vec3 p = rest;
    // LeafRippleSpeedTree
    float seed = float(wind117_tea(uint(int((p.x + p.y) * 100.0)), uint(int(p.z * 100.0)))) / 10000.0;
    float ripple = 0.01 * c.y * sin((t + seed) * 10.0 * c.x);
    p += wind117_unit(p - trunk) * ripple * leaf;
    // BranchWind
    float keep = length(p.xz - trunk.xz);
    float osc = sin(t) + sin(0.689 * t) * sin(t);
    p += wind117_unit(vec3(dir.x, 0.0, dir.y)) * (osc * gust * strength * leaf * b.w);
    p.xz = wind117_unit2(p.xz - trunk.xz) * keep + trunk.xz;
    // GlobalWindSpeedTree
    float length_ws = length(p - trunk);
    float height = p.y - trunk.y;
    float adherence = b.z;
    float bend = pow(abs(max(0.0, height - (1.0 / adherence) * 0.25) * adherence), a.x);
    vec2 waves = sin(6.28318530718 * b.y * vec2(trunk.x + t, trunk.z + t * 0.8));
    float move = (b.x * (waves.x + waves.y * waves.y) + 0.1 / adherence) * bend;
    p.xz += wind117_unit2(dir) * clamp(gust * strength * 0.25, 0.0, 1.0) * move;
    p = wind117_unit(p - trunk) * length_ws + trunk;
    return mix(p, rest, WILDFIRE_REST_WEIGHT);
}

// functions_vegetation.fxh:68 ComputeRiverMovement in game space.
vec3 wind117_river(vec3 p, vec2 river, float mask, float frequency, float amount) {
    float t = u_wind_time;
    float offset = dot(vec3(river.x, 0.0, river.y), p) * frequency;
    vec2 waves = sin(vec2(t + offset, t * 0.8127687481 + offset) * frequency);
    float side = (waves.x + waves.y * waves.y) * amount * mask;
    return p + vec3(river.y, 0.0, -river.x) * side;
}
""".replace("WILDFIRE_REST_WEIGHT", repr(WILDFIRE_REST_WEIGHT))


# --- per-material settings --------------------------------------------------

def cfg_record(chunk, field, schema=None):
    """The ``Wind`` / ``RiverPlant`` fields a CFG MATERIAL *chunk* authors
    (``field(chunk, name)`` reads one, cfg_text.cfg_field).

    With the shipped .fxm *schema*, declared ModelPlant defaults fill fields
    the CFG omits (the engine's material interface defaults), so the viewer
    no longer types them into Python for real 117 materials.
    """
    record = {}
    for name in CFG_FIELDS:
        value = field(chunk, name)
        if value is not None and str(value).strip() != "":
            record[name] = str(value).strip()
    # ModelPlant declares the wind/river fields; shared flags and
    # cWindColorBoost are declared by ModelCommon (shipped .fxm classes).
    if schema is not None:
        for material_name in ("ModelPlant", "ModelCommon"):
            definition = schema.material(material_name)
            if definition is None:
                continue
            for name, parameter in definition.parameters.items():
                if name in record or name not in CFG_FIELDS:
                    continue
                default = parameter.default
                if isinstance(default, bool):
                    record[name] = "1" if default else "0"
                elif isinstance(default, (int, float)):
                    record[name] = str(default)
    return record


def _number(record, name):
    try:
        return float(record.get(name))
    except (TypeError, ValueError):
        return None


def material_settings(game, shader_id, record):
    """The ``plantWind`` record glb_materials stores for a 117 plant
    material (ShaderID 21-23), or None for any other material."""
    if str(game) != "117":
        return None
    try:
        effect = SHADER_EFFECTS.get(int(shader_id))
    except (TypeError, ValueError):
        effect = None
    if effect is None:
        return None
    record = dict(record or ())
    flags = {name: str(record.get(name, "0")).strip() == "1" for name in _FLAG_FIELDS}
    settings = {"game": "117", "effect": effect, "farmField": False, "diffuseTint": False,
                "river": flags["ENABLE_RIVER_PLANT"],
                "leafMaskFromColor": (effect in _VERTEX_COLOR_EFFECTS
                                      or any(flags[name] for name in _VERTEX_COLOR_FLAGS)),
                "camDepAlpha": flags["ENABLE_CAM_DEPEND_ALPHA"],
                "plantVertexAO": flags["PLANT_VERTEX_AO_ENABLED"],
                "materialBlend": flags["MATERIAL_BLEND_ENABLED"],
                "windRipplesVertexColor": flags["VERTEX_COLOR_WIND_RIPPLES_ENABLED"]}
    missing = []

    def setting(key, field):
        value = _number(record, field)
        if value is None:
            missing.append(field)
        else:
            settings[key] = round(value, 6)

    for key, field in (("plantAOIntensity", "cPlantAOIntensity"),
                       ("plantAOOnAlbedo", "cPlantAoOnAlbedo"),
                       ("colorBoost", "cWindColorBoost")):
        setting(key, field)
    for key, field in _PLANT_FIELDS_BY_KEY.items():
        setting(key, field)
    for key, field in _RIVER_FIELDS_BY_KEY.items():
        setting(key, field)
    if missing:
        if debug_tools is not None:
            debug_tools.log("plant_wind",
                            "ModelPlant settings missing from CFG and shipped schema; "
                            "plant wind disabled (no typed defaults)",
                            level="WARN", code="NF-MATERIAL-DEFAULT", fields=missing,
                            game=str(game), shaderId=shader_id)
        return None
    return settings


def corner_floats(settings, *, centre, scale_y, position, color_r, river_direction, mirror,
                  color_a=None):
    """a_wind0..a_wind3 (16 floats) of one corner of a 117 plant.

    *position* is the object-space POSITION, *centre* the placement's game
    (x, z), *river_direction* its game-space +x axis (x, z), *color_r* the
    first C4b channel (leaf mask / trunk mask) and *color_a* its alpha
    (plant per-vertex AO / material blend / wind-ripple weight), or None.
    a_wind3.z carries the effective leaf mask (C4b R, or 1 without vertex
    colours) and a_wind3.w the raw C4b A for the fragment shader
    (model_common.fxh:576/658/660, functions_pbr.fxh:221); wind117_move
    itself uses only a_wind3.x/.y.
    """
    leaf = float(color_r) if settings.get("leafMaskFromColor") and color_r is not None else 1.0
    color_a_value = float(color_a) if color_a is not None else 0.0
    if settings.get("river"):
        mask = min(1.0, math.sqrt(sum(float(v) ** 2 for v in position[:3])))
        return (river_direction[0], river_direction[1], mask, 0.0,
                0.0, float(MODE_RIVER), mirror, 0.0,
                float(settings["riverFrequency"]), float(settings["riverAmount"]), 0.0, 0.0,
                0.0, 0.0, leaf, color_a_value)
    return (centre[0], centre[1], float(position[1]) * scale_y, leaf,
            float(settings["heightExponent"]), float(MODE_WIND), mirror,
            float(settings["colorBoost"]),
            float(settings["moveDistance"]), float(settings["frequency"]),
            float(settings["adherence"]), float(settings["branchDistance"]),
            float(settings["rippleFrequency"]), float(settings["rippleDistance"]),
            leaf, color_a_value)


# --- CPU reference (the formulas of GLSL above) ---------------------------

def _f32(value):
    return struct.unpack("f", struct.pack("f", value))[0]


_MASK32 = 0xFFFFFFFF


def _tea_mix(value, k0, k1):
    return (((value << 4) + k0) ^ (value + 0x9E3779B9) ^ ((value >> 5) + k1)) & _MASK32


def tea_rand(v0, v1):
    """functions.fxh ``TeaRand`` (one TEA round) on 32-bit unsigned values."""
    v0, v1 = v0 & _MASK32, v1 & _MASK32
    v0 = (v0 + _tea_mix(v1, 0xA341316C, 0xC8013EA4)) & _MASK32
    return (v1 + _tea_mix(v0, 0xAD90777D, 0x7E95761E)) & _MASK32


def unit_vector(vector):
    length = math.sqrt(sum(c * c for c in vector))
    return tuple(c / length for c in vector) if length > 0.0 else tuple(0.0 for _ in vector)


def gust_strength(position, accumulated, noise=None, gust=None, sampler=None):
    """``WindGustStrength``; *noise* (cNoiseTex2) / *gust* (cWindTex) are
    textures read by *sampler*, or None for the shader's flat 0.5."""
    def read(texture, u, v):
        return sampler(texture, u, v) if texture is not None else (0.5,) * 4

    x, _y, z = position
    ax, az = accumulated
    lf_u, lf_v = (x - ax * 0.9) / 53.0, (z - az * 0.9) / 53.0
    off_x = read(noise, (x + ax * 0.16) / 13.0, (z + az * 0.16) / 13.0)[1] * 2.0
    off_z = read(noise, (x * 0.97 + ax * 0.16 * 1.13) / 13.0,
                 (z * 0.97 + az * 0.16 * 1.13) / 13.0)[2] * 2.0
    sample_lf = read(gust, lf_u + off_x / 53.0, lf_v + off_z / 53.0)[0] * 2.0 - 1.0
    sample_vlf = read(noise, x / 500.0 + ax * 0.01, z / 500.0 + az * 0.01)[1] * 2.0 - 1.0
    return 1.0 + 0.1 * min(1.0, max(0.0, 2.0 * sample_lf * sample_vlf))


def _leaf_ripple(p, trunk, t, leaf, settings):
    """LeafRippleSpeedTree (functions_wind.fxh:184)."""
    seed = _f32(float(tea_rand(int(_f32((p[0] + p[1]) * 100.0)), int(_f32(p[2] * 100.0)))))
    ripple = (0.01 * settings["rippleDistance"]
              * math.sin((t + seed / 10000.0) * 10.0 * settings["rippleFrequency"]))
    away = unit_vector([p[i] - trunk[i] for i in range(3)])
    return [p[i] + away[i] * ripple * leaf for i in range(3)]


def _branch_wind(p, trunk, t, direction, strength, leaf, settings):
    """BranchWind (:168): along the wind, keeping the horizontal trunk distance."""
    keep = math.hypot(p[0] - trunk[0], p[2] - trunk[2])
    oscillation = math.sin(t) + math.sin(0.689 * t) * math.sin(t)
    along = unit_vector((direction[0], 0.0, direction[1]))
    amount = oscillation * strength * leaf * settings["branchDistance"]
    p = [p[i] + along[i] * amount for i in range(3)]
    flat = unit_vector((p[0] - trunk[0], p[2] - trunk[2]))
    return [flat[0] * keep + trunk[0], p[1], flat[1] * keep + trunk[2]]


def _global_bend(p, trunk, t, direction, strength, settings):
    """GlobalWindSpeedTree (:137): the height-weighted bend, length-preserving."""
    keep = math.sqrt(sum((p[i] - trunk[i]) ** 2 for i in range(3)))
    adherence = settings["adherence"]
    height = p[1] - trunk[1]
    bend = abs(max(0.0, height - (1.0 / adherence) * 0.25) * adherence) ** settings["heightExponent"]
    wave_x = math.sin(2.0 * math.pi * settings["frequency"] * (trunk[0] + t))
    wave_z = math.sin(2.0 * math.pi * settings["frequency"] * (trunk[2] + t * 0.8))
    move = (settings["moveDistance"] * (wave_x + wave_z * wave_z) + 0.1 / adherence) * bend
    push = min(1.0, max(0.0, strength * 0.25)) * move
    unit = unit_vector(direction)
    p = [p[0] + unit[0] * push, p[1], p[2] + unit[1] * push]
    out = unit_vector([p[i] - trunk[i] for i in range(3)])
    return [out[i] * keep + trunk[i] for i in range(3)]


def wind_offset(position, pos_os_y, centre, leaf, settings, seconds, noise=None, gust=None,
                sampler=None, direction=WIND_DIRECTION, strength=None, way=None):
    """``ComputeWind`` plus the wildfire lerp in game space:
    ``(moved position, colour boost)``. *pos_os_y* is the scaled object-space
    height, so the trunk base sits at ``y - pos_os_y`` under *centre*. *way*:
    cAccumulatedWind; None for a wind that never changed."""
    if strength is None:
        strength = ambient_wind_strength("117")
        if strength is None:
            if debug_tools is not None:
                debug_tools.log("plant_wind", "117 WindStrength NOT FOUND; wind disabled",
                                level="WARN", code="NF-LIGHTING", game="117")
            return tuple(position), 1.0
    t = seconds
    accumulated = way or (direction[0] * strength * t, direction[1] * strength * t)
    rest = tuple(position)
    trunk = (centre[0], rest[1] - pos_os_y, centre[1])
    gust_value = gust_strength(rest, accumulated, noise, gust, sampler)
    boost = 1.0 + (gust_value - 1.0) * settings["colorBoost"] * strength * 0.5
    gusty = gust_value * strength
    p = _leaf_ripple(list(rest), trunk, t, leaf, settings)
    p = _branch_wind(p, trunk, t, direction, gusty, leaf, settings)
    p = _global_bend(p, trunk, t, direction, gusty, settings)
    moved = tuple(p[i] * (1.0 - WILDFIRE_REST_WEIGHT) + rest[i] * WILDFIRE_REST_WEIGHT
                  for i in range(3))
    return moved, boost


def river_offset(position, river_direction, mask, frequency, amount, seconds):
    """``ComputeRiverMovement`` in game space: the moved *position*."""
    x, y, z = position
    rx, rz = river_direction
    offset = (rx * x + rz * z) * frequency
    wave_x = math.sin((seconds + offset) * frequency)
    wave_z = math.sin((seconds * 0.8127687481 + offset) * frequency)
    side = (wave_x + wave_z * wave_z) * amount * mask
    return x + rz * side, y, z - rx * side
