"""Anno 1800 plant wind for the OpenGL viewer: the game's vertex-shader sway.

The game moves every ``Plant``, ``Grass`` and ``Decal Detail`` prop vertex in
its vertex shader (1800 ``data/shaders``):

* ``prop_plant.fx`` ``vsPlant`` (:461-468): ``ComputeWind`` (``functions.fxh``
  :728-762) with ``leaf = 0.06 * scale.y * foliageMask`` and
  ``trunk = 0.25 * scale.y``; ``foliageMask`` is ``Attributes.x``, the first
  byte of the first C4b stream (``COLOR(0)``, GLB ``_ANNO_C4B_0``).
* ``prop_grass.fx`` over ``prop_terrain_object.fxh`` (:350-362): the same
  ``ComputeWind`` with the wind direction as jitter normal,
  ``leaf = 0.05 * scale.y * positionOS.y`` and ``trunk = 0.4 * scale.y * 8``.
* ``prop_decal_detail.fx`` (:253-262): the grass term unchanged, no field
  wind (it has no ``FARM_FIELD_WIND`` define).
* ``FARM_FIELD_WIND`` (plant or grass): ``ComputeFieldWind``
  (``functions_prop.fxh`` :230-301), a gust line drawn from ``cNoiseTex2``
  (``noise01``) that also brightens the albedo by ``cWindColorBoost``.

The ``.prp`` ``cTrunkWindDeflection`` / ``cLeafWindDeflection`` are not read
by the shader (it uses its own defines), so they are not used here either.

The per-vertex stream and uniforms here also carry Anno 117 vegetation wind
(plant_wind_117: modes 4 and 5, its own formulas and settings).

The same per-vertex stream carries the plant albedo tint (prop_plant.fx:578,
491-505): the foliage mask that gates cDiffuseColor and the
``PROP_TINT_ENABLED`` map colour, sampled on the CPU by apply_prop_tints.

The viewer draws 1800 meshes X-mirrored (package_glb.apply_anno_1800_mesh_mirror),
so the shader takes positions back into game space, adds the game's offset
and mirrors the result again. ``GLSL`` is the shader term every viewer vertex
shader includes; ``wind_offset`` / ``field_wind_offset`` are the same
formulas on the CPU, the reference the tests compare a GL readback against.
"""
from __future__ import annotations

import ctypes
import math

import banner_flaps
import moved_air
import plant_wind_117
import model_triangles
import shared_geometry
import shader_sources
import struct
import weather_1800

try:
    import debug_tools
except ImportError:  # pragma: no cover - the app always has it
    debug_tools = None

# The wind before the session's weather (weather_1800) has turned it: the heading
# the game's constructor sets and the ambient document's <WindStrength> from
# game_lighting. No shipped render reader uses the ambient <WindDirection> tag.
WIND_DIRECTION = weather_1800.CONSTRUCTED
WIND_STRENGTH = None
_AMBIENT_WIND = {}


def set_ambient_wind(game, strength):
    """Record the loaded ambient document's <WindStrength> (game data)."""
    _AMBIENT_WIND[str(game)] = float(strength) if strength is not None else None


def ambient_wind_strength(game="1800"):
    return _AMBIENT_WIND.get(str(game))


PLANT_TRUNK_DEFLECTION = 0.25   # prop_plant.fx:37 TRUNK_WIND_DEFLECTION
PLANT_LEAF_DEFLECTION = 0.06    # prop_plant.fx:38 LEAF_WIND_DEFLECTION
GRASS_TRUNK_DEFLECTION = 0.4    # prop_terrain_object.fxh:34
GRASS_LEAF_DEFLECTION = 0.05    # prop_terrain_object.fxh:35
GRASS_TRUNK_FACTOR = 8.0        # prop_terrain_object.fxh:361 "objectScale.y * 8.0"

# PRP <Type>s whose effect moves vertices (prop_plant.fx, prop_grass.fx,
# prop_decal_detail.fx define ENABLE_PROP_WIND_MOVEMENT or call ComputeWind;
# prop_terrain.fx / prop_pebble.fx do not), and those with a FARM_FIELD_WIND
# branch.
WIND_EFFECTS = ("plant", "grass", "decal detail")
FIELD_WIND_EFFECTS = ("plant", "grass")
# Effects whose albedo uses cDiffuseColor: prop_plant.fx:578 on foliage only;
# prop_terrain_object.fxh:423 (grass) and prop_decal_detail.fx:289 ignore it.
TINTED_EFFECTS = ("plant",)
# prop_decal_detail.fx: albedo = diffuse * vertex colour * this number, lit by
# the ground's normal (up) instead of the card's own.
VERTEX_TINTED_EFFECT = "decal detail"
_VERTEX_TINT_SOURCE = (
    "data/shaders/fx/prop_decal_detail.fx",
    r"diffuseMap\.rgb\s*\*\s*input\.ObjectColor\.rgb\s*\*\s*([0-9]*\.?[0-9]+)")

# Per-vertex wind mode (a_wind1.y).
MODE_NONE = 0
MODE_PLANT = 1
MODE_GRASS = 2
MODE_FIELD = 3
MODE_117_WIND = plant_wind_117.MODE_WIND      # 4
MODE_117_RIVER = plant_wind_117.MODE_RIVER    # 5
MODE_C4B = 6                    # 117/1800 non-plant C4b carrier (no sway)

FLOATS_PER_CORNER = 16          # a_wind0..a_wind3 (vec4 each)
WIND0_LOCATION = 5
WIND1_LOCATION = 6
WIND2_LOCATION = 7
WIND3_LOCATION = 8
WIND_LOCATIONS = (WIND0_LOCATION, WIND1_LOCATION, WIND2_LOCATION, WIND3_LOCATION)
_NO_TINT = (1.0, 1.0, 1.0)
_NO_WIND3 = (0.0,) * 4          # a_wind3: 117 only
# Texture slots of their own: gl_viewer uses 0-32. Flat maps in the slot of a
# cube map make OpenGL refuse the draw (NVIDIA lets it pass).
NOISE_UNIT = 33
GUST_UNIT = 34
_WIND_ROW = struct.Struct(f"{FLOATS_PER_CORNER * 3}f")      # a triangle's corners
_NO_WIND = (0.0,) * (FLOATS_PER_CORNER * 3)

UNIFORMS = ("u_wind_on", "u_wind_time", "u_wind", "u_wind_way", "u_wind_noise", "u_wind_has_noise",
            "u_wind_gust", "u_wind_has_gust",
            "u_ripple_on", "u_wind_ripple", "u_ripple_tiling", "u_ripple_speed",
            "u_ripple_mesh_intensity", "u_ripple_normal_intensity",
            "u_ripple_vertex_color", "u_ripple_scroll", *moved_air.UNIFORMS,
            *banner_flaps.UNIFORMS)
# What a shadow pass reads of them: it draws no surface normal, so the driver
# drops the ripple's normal strength from both shadow programs.
SHADOW_UNIFORMS = tuple(name for name in UNIFORMS if name not in (
    "u_ripple_normal_intensity", "u_ripple_scroll"))

# Declarations plus ``plant_wind(position, normal)`` (which also sets
# g_wind_boost and the v_wind_tint output); included after the ``in`` /
# ``uniform`` lines of a vertex shader that has ``a_normal`` bound (or passes
# a zero normal). The @NAME@ tokens are the deflection constants above.
_GLSL_TEMPLATE = """
layout(location = 5) in vec4 a_wind0;   // plant centre x, z (game space), object-space y, foliage mask
layout(location = 6) in vec4 a_wind1;   // plant scale y, mode, X mirror sign, cWindColorBoost
layout(location = 7) in vec4 a_wind2;   // PROP_TINT_ENABLED colour (rgb; 1 without), unused
layout(location = 8) in vec4 a_wind3;   // 117 only (plant_wind_117.corner_floats)
uniform int u_wind_on;                  // 1: Anno 1800 plants sway
uniform float u_wind_time;              // cTimer.x: viewer playback seconds
uniform vec3 u_wind;                    // cWindDirection.xy, cWindStrength
uniform vec2 u_wind_way;                // cAccumulatedWind
uniform sampler2D u_wind_noise;         // cNoiseTex2 (noise01)
uniform int u_wind_has_noise;
float g_wind_boost = 1.0;
// Fragment tint of prop_plant.fx:578: where the interpolated foliage mask
// (.a) is > 0, albedo *= cDiffuseColor * prop tint (.rgb); .a = 1 off plants.
out vec4 v_wind_tint;
// Raw C4b vertex data (model_base.fxh:129-143): R = trunk/leaf mask, A =
// tree per-vertex AO / material blend / wind-ripple weight.  Carried in
// a_wind3.zw for 117 materials (corner_floats); unused by 1800 modes.
out float v_color_leaf;
out float v_color_alpha;
out float v_wind_mirror;
out vec2 v_wind_centre;
uniform int u_ripple_on;                // WIND_RIPPLES_ENABLED
uniform sampler2D u_wind_ripple;        // cWindRippleTex
uniform float u_ripple_tiling;          // cWindRippleTiling
uniform float u_ripple_speed;           // cWindRippleSpeed
uniform float u_ripple_mesh_intensity;  // cWindRippleMeshIntensity
uniform float u_ripple_normal_intensity; // cWindRippleNormalIntensity
uniform int u_ripple_vertex_color;      // 117 VERTEX_COLOR_WIND_RIPPLES_ENABLED
uniform vec2 u_ripple_scroll;           // cloth only (cloth_ripples)

@WAVES@
@FLAPS@
float wind_rand(float seed1, float seed2) {
    return fract(sin(dot(vec2(seed1, seed2), vec2(12.9898, 78.233))) * 43758.5453);
}

// functions.fxh:728 ComputeWind (game space).
vec3 compute_wind(vec3 p, float pos_os_y, vec2 centre, vec3 normal, float leaf, float trunk) {
    float t = u_wind_time;
    vec2 dir = g_wind.xy;
    float intensity = pow(clamp(pos_os_y / 3.5, 0.0, 1.0), 1.5);
    float r = wind_rand(centre.x, centre.y) * centre.x * centre.y;
    vec2 local_dir = normalize(dir + vec2(fract(r) - 0.5));
    float strength = g_wind.z + pow(clamp(sin(t * 0.4 + p.x * -dir.x * 0.01
                                                + p.z * -dir.y * 0.01), 0.0, 1.0), 1.5) * 4.0;
    vec3 q = p + normal * (leaf * sin(t * 10.0 + r + (p.x + p.y + p.z) * 10.0) * strength * 0.01);
    vec2 swing = local_dir * (trunk * sin(t + r * 0.1) * intensity * max(0.5, strength) * 0.15);
    vec2 lean = local_dir * (trunk * intensity * strength * 0.15);
    q.xz += swing + lean;
    q.y -= length(swing + lean) * 0.15;
    return q;
}

vec4 wind_noise(vec2 uv) {
    return u_wind_has_noise == 1 ? textureLod(u_wind_noise, uv, 0.0) : vec4(0.5);
}

// functions_prop.fxh:230 ComputeFieldWind (game space); sets g_wind_boost.
vec3 compute_field_wind(vec3 p, float scale_y, float pos_os_y, float color_boost) {
    float t = u_wind_time;
    vec2 displacement = vec2(0.0);
    float height = pow(clamp(pos_os_y / 3.5, 0.0, 1.0), 1.5);
    vec2 line_dir = normalize(vec2(1.0, 1.0));
    float pos_value = p.x * line_dir.x + p.z * line_dir.y;
    float line_offset = wind_noise(p.xz * 0.01).a * 2.0 - 1.0;
    vec2 noise_sample = wind_noise(vec2(t * 0.1, 0.0)).ga * 0.5 + 1.0;
    float line_variation = 7.0 * noise_sample.y;
    float size = 10.0 * noise_sample.x;
    float cur = mod(abs(pos_value + line_offset * line_variation - 4.0 * t), 16.0);
    float bounce_centre = size * 0.25;
    float bounce_size = size * 0.25;
    float back_centre = size * 0.5;
    float back_size = size * 0.4;
    if (cur < back_centre + back_size) {
        float local_strength = wind_noise(p.xz * 0.25).g;
        float bounce = clamp((abs(cur - bounce_centre) - bounce_size) / -bounce_size, 0.0, 1.0);
        bounce = bounce * bounce * (3.0 - 2.0 * bounce);
        float back = clamp((abs(cur - back_centre) - back_size) / -back_size, 0.0, 1.0);
        back = back * back * (3.0 - 2.0 * back);
        vec2 total = height * 5.0 * g_wind.xy * g_wind.z;
        displacement += (bounce * total - back * total * 0.5) * local_strength;
    }
    displacement += height * g_wind.xy * sin(t * 7.0) * g_wind.z * 0.15;
    displacement *= clamp(max(scale_y, 0.01), 0.0, 1.0);
    float travel = length(displacement);
    g_wind_boost = 1.0 + travel * color_boost;
    return vec3(p.x + displacement.x, p.y - travel * 0.15, p.z + displacement.y);
}

// functions_environment.fxh ApplyWindRipplesVS in game space.
vec3 wind_ripple_move(vec3 p, float pos_os_y, float vertex_alpha) {
    float strength = g_wind.z * (u_ripple_vertex_color == 1 ? vertex_alpha : 1.0);
    vec2 ripple0 = p.xz * u_ripple_tiling + u_ripple_speed * -u_wind_way * 0.05;
    vec2 ripple1 = p.xz * u_ripple_tiling + u_ripple_speed * -u_wind_way * -0.015;
    vec4 s0 = textureLod(u_wind_ripple, ripple0 * 0.5, 2.0);
    vec4 s1 = textureLod(u_wind_ripple, ripple1 * 0.5, 2.0);
    float offset = (s0.g * 2.0 - 1.0) * (s1.g * 2.0 - 1.0);
    offset *= clamp(pos_os_y / 0.3, 0.0, 1.0);
    vec3 wind_dir_ws = vec3(g_wind.x, 0.0, g_wind.y);
    p += wind_dir_ws * offset * u_ripple_mesh_intensity * min(strength, 1.5);
    return p;
}

@GLSL_117@
// Viewer-space position of a vertex after the game's wind.
vec3 plant_wind(vec3 position, vec3 normal) {
    int mode = int(a_wind1.y + 0.5);
    if (mode == 7) {            // no plant: the piece data of vertex_animation_117
        v_wind_tint = vec4(1.0);
        v_color_leaf = 0.0;
        v_color_alpha = 1.0;
        v_wind_mirror = 0.0;
        v_wind_centre = vec2(0.0);
        return position;
    }
    bool c4b_mode = mode >= 4 || mode == 6;
    // The 1800 plant tint is 1800 only: 117 modes keep cDiffuseColor as is.
    v_wind_tint = (mode == 0 || mode >= 4) ? vec4(1.0) : vec4(a_wind2.rgb, a_wind0.w);
    v_color_leaf = c4b_mode ? a_wind3.z : a_wind0.w;
    v_color_alpha = c4b_mode ? a_wind3.w : 1.0;
    v_wind_mirror = a_wind1.z;
    v_wind_centre = a_wind0.xy;
    if (mode == 0) {
        return position;
    }
    float mirror = a_wind1.z;
    vec3 p = vec3(position.x * mirror, position.y, position.z);
    vec3 n = vec3(normal.x * mirror, normal.y, normal.z);
    // A plant leans as one; fields and ripples have no centre.
    feel_waves(mode == 3 || mode >= 5 ? p.xz : a_wind0.xy);
    if (u_ripple_on == 1) {
        p = wind_ripple_move(p, a_wind0.z, v_color_alpha);
    }
    if (mode == 6) {
        if (u_ripple_on == 1)           // of a Show effect, not the game's
            p += banner_flaps(vec4(a_wind0.xy, a_wind2.z, a_wind1.w), a_wind2.xy, a_wind2.w)
                * (u_ripple_vertex_color == 1 ? v_color_alpha : 1.0);
        return vec3(p.x * mirror, p.y, p.z);
    }
    if (u_wind_on == 0) {
        return position;
    }
    float scale_y = a_wind1.x;
    vec3 q;
    if (mode == 5) {
        q = wind117_river(p, a_wind0.xy, a_wind0.z, a_wind2.x, a_wind2.y);
    } else if (mode == 4) {
        q = wind117_move(p, a_wind0.z, a_wind0.xy, a_wind0.w, a_wind1, a_wind2, a_wind3);
    } else if (mode == 3) {
        q = compute_field_wind(p, scale_y, a_wind0.z, a_wind1.w);
    } else if (mode == 2) {
        q = compute_wind(p, a_wind0.z, a_wind0.xy, vec3(g_wind.x, 0.0, g_wind.y),
                         @GRASS_LEAF@ * scale_y * a_wind0.z,
                         @GRASS_TRUNK@ * scale_y * @GRASS_TRUNK_FACTOR@);
    } else {
        q = compute_wind(p, a_wind0.z, a_wind0.xy, n,
                         @PLANT_LEAF@ * scale_y * a_wind0.w, @PLANT_TRUNK@ * scale_y);
    }
    return vec3(q.x * mirror, q.y, q.z);
}
"""
GLSL = (_GLSL_TEMPLATE
        .replace("@GRASS_LEAF@", repr(GRASS_LEAF_DEFLECTION))
        .replace("@GRASS_TRUNK_FACTOR@", repr(GRASS_TRUNK_FACTOR))
        .replace("@GRASS_TRUNK@", repr(GRASS_TRUNK_DEFLECTION))
        .replace("@PLANT_LEAF@", repr(PLANT_LEAF_DEFLECTION))
        .replace("@PLANT_TRUNK@", repr(PLANT_TRUNK_DEFLECTION))
        .replace("@WAVES@", moved_air.GLSL)
        .replace("@FLAPS@", banner_flaps.GLSL)
        .replace("@GLSL_117@", plant_wind_117.GLSL))


def _dbg(message, **fields):
    if debug_tools is not None:
        debug_tools.log("plant_wind", message, **fields)


# --- CPU reference (the formulas of GLSL above) ---------------------------

def _fract(value):
    return value - math.floor(value)


def _saturate(value):
    return min(1.0, max(0.0, value))


def _normalize2(x, z):
    length = math.hypot(x, z)
    return (x / length, z / length) if length > 0.0 else (0.0, 0.0)


def wind_rand(seed1, seed2):
    """functions.fxh ``Rand``."""
    return _fract(math.sin(seed1 * 12.9898 + seed2 * 78.233) * 43758.5453)


def wind_offset(position, pos_os_y, centre, normal, leaf, trunk, seconds,
                direction=WIND_DIRECTION, strength=None):
    """``ComputeWind`` in game space: the moved *position*.

    *centre* is the plant's (x, z); *normal* the jitter direction.
    """
    if strength is None:
        strength = ambient_wind_strength("1800")
        if strength is None:
            _dbg("1800 WindStrength NOT FOUND; wind disabled", code="NF-LIGHTING")
            return tuple(position)
    x, y, z = position
    dir_x, dir_z = direction
    intensity = _saturate(pos_os_y / 3.5) ** 1.5
    rand = wind_rand(centre[0], centre[1]) * centre[0] * centre[1]
    deflection = _fract(rand) - 0.5
    local_x, local_z = _normalize2(dir_x + deflection, dir_z + deflection)
    gust = _saturate(math.sin(seconds * 0.4 + x * -dir_x * 0.01 + z * -dir_z * 0.01))
    wind_strength = strength + gust ** 1.5 * 4.0
    jitter = leaf * math.sin(seconds * 10.0 + rand + (x + y + z) * 10.0) * wind_strength * 0.01
    swing = trunk * math.sin(seconds + rand * 0.1) * intensity * max(0.5, wind_strength) * 0.15
    lean = trunk * intensity * wind_strength * 0.15
    move_x = local_x * (swing + lean)
    move_z = local_z * (swing + lean)
    return (x + normal[0] * jitter + move_x,
            y + normal[1] * jitter - math.hypot(move_x, move_z) * 0.15,
            z + normal[2] * jitter + move_z)


def sample_bilinear(texture, u, v):
    """Bilinear, wrapped sample of *texture* = (width, height, rows of RGBA
    0..1 tuples), as a GL_REPEAT / GL_LINEAR fetch of mip 0."""
    width, height, texels = texture
    fx, fy = u * width - 0.5, v * height - 0.5
    x0, y0 = math.floor(fx), math.floor(fy)
    tx, ty = fx - x0, fy - y0

    def texel(x, y):
        return texels[y % height][x % width]

    top = [a * (1 - tx) + b * tx for a, b in zip(texel(x0, y0), texel(x0 + 1, y0))]
    bottom = [a * (1 - tx) + b * tx for a, b in zip(texel(x0, y0 + 1), texel(x0 + 1, y0 + 1))]
    return tuple(a * (1 - ty) + b * ty for a, b in zip(top, bottom))


def sample_nearest(texture, u, v):
    """Wrapped nearest-texel sample of *texture* (GL_NEAREST, GL_REPEAT)."""
    width, height, texels = texture
    return texels[math.floor(v * height) % height][math.floor(u * width) % width]


def field_wind_offset(position, pos_os_y, scale_y, color_boost, seconds, noise=None,
                      direction=WIND_DIRECTION, strength=None,
                      sampler=sample_bilinear):
    """``ComputeFieldWind`` in game space: ``(moved position, colour boost)``.

    *noise* is the cNoiseTex2 texture read by *sampler*; None samples a flat
    0.5 like the shader without the texture.
    """
    if strength is None:
        strength = ambient_wind_strength("1800")
        if strength is None:
            _dbg("1800 WindStrength NOT FOUND; field wind disabled", code="NF-LIGHTING")
            return tuple(position), 1.0

    def sample(u, v):
        return sampler(noise, u, v) if noise is not None else (0.5,) * 4

    x, y, z = position
    height = _saturate(pos_os_y / 3.5) ** 1.5
    line_x, line_z = _normalize2(1.0, 1.0)
    pos_value = x * line_x + z * line_z
    line_offset = sample(x * 0.01, z * 0.01)[3] * 2.0 - 1.0
    noise_time = sample(seconds * 0.1, 0.0)
    size = 10.0 * (noise_time[1] * 0.5 + 1.0)
    line_variation = 7.0 * (noise_time[3] * 0.5 + 1.0)
    cur = abs(pos_value + line_offset * line_variation - 4.0 * seconds) % 16.0
    move_x = move_z = 0.0
    if cur < size * 0.5 + size * 0.4:
        local_strength = sample(x * 0.25, z * 0.25)[1]

        def bump(centre, half_width):
            value = _saturate((abs(cur - centre) - half_width) / -half_width)
            return value * value * (3.0 - 2.0 * value)

        factor = (bump(size * 0.25, size * 0.25) - bump(size * 0.5, size * 0.4) * 0.5)
        factor *= height * 5.0 * strength * local_strength
        move_x += direction[0] * factor
        move_z += direction[1] * factor
    steady = height * math.sin(seconds * 7.0) * strength * 0.15
    move_x += direction[0] * steady
    move_z += direction[1] * steady
    damping = _saturate(max(scale_y, 0.01))
    move_x, move_z = move_x * damping, move_z * damping
    travel = math.hypot(move_x, move_z)
    return (x + move_x, y - travel * 0.15, z + move_z), 1.0 + travel * color_boost


# --- per-vertex data --------------------------------------------------------

def material_settings(prop_type, prp_settings):
    """The ``plantWind`` record glb_materials stores for an 1800 prop
    material, or None when its effect does not move vertices."""
    effect = str(prop_type or "").strip().lower()
    if effect not in WIND_EFFECTS:
        return None
    settings = dict(prp_settings or ())
    field = (effect in FIELD_WIND_EFFECTS
             and str(settings.get("FARM_FIELD_WIND", "0")).strip() not in ("", "0"))
    try:
        boost = float(settings.get("cWindColorBoost"))
    except (TypeError, ValueError):
        boost = None
    if boost is None:
        _dbg("cWindColorBoost not present in PRP or shipped effect template; no boost",
             code="NF-MATERIAL-DEFAULT", propType=str(prop_type or ""))
    return {"effect": effect, "farmField": field,
            "colorBoost": round(boost, 6) if boost is not None else None,
            "diffuseTint": effect in TINTED_EFFECTS,
            "vertexTint": (shader_sources.source_number(
                "1800", *_VERTEX_TINT_SOURCE, "DecalDetailTint")
                if effect == VERTEX_TINTED_EFFECT else None)}


def prop_tint_source(prp_settings):
    """``{"path", "tiling", "intensity"}`` of a PRP's PROP_TINT_ENABLED map
    (prop_plant.fx:491-505), or None when the material has none."""
    settings = dict(prp_settings or ())
    path = str(settings.get("cPropTintTex", "")).strip()
    if str(settings.get("PROP_TINT_ENABLED", "0")).strip() in ("", "0") or not path:
        return None
    def number(name):
        try:
            return float(settings.get(name))
        except (TypeError, ValueError):
            return None
    tiling, intensity = number("cPropTintTiling"), number("cPropTintIntensity")
    if tiling is None or intensity is None:
        _dbg("PROP_TINT map tiling/intensity not in PRP or effect template; tint ignored",
             code="NF-MATERIAL-DEFAULT", path=path)
        return None
    return {"path": path, "tiling": tiling, "intensity": intensity}


def prop_tint(texture, size, tiling, intensity, game_x, game_z):
    """prop_plant.fx:491-505 at one rigid (pre-wind) game-space position:
    ``lerp(1, sample, intensity)`` of the map tiled ``size / tiling`` metres
    with v flipped. *texture* is sample_bilinear's (width, height, rows)."""
    u = game_x / size[0] * tiling
    v = 1.0 - game_z / size[1] * tiling
    sample = sample_bilinear(texture, u, v)
    return tuple(1.0 + (channel - 1.0) * intensity for channel in sample[:3])


def texture_rows(image):
    """sample_bilinear's (width, height, rows of 0..1 RGBA) of a PIL image."""
    rgba = image.convert("RGBA")
    width, height = rgba.size
    data = rgba.tobytes()
    rows = []
    for y in range(height):
        start = y * width * 4
        line = data[start:start + width * 4]
        rows.append([tuple(c / 255.0 for c in line[x * 4:x * 4 + 4]) for x in range(width)])
    return width, height, rows


def _mode(settings):
    if settings.get("farmField"):
        return MODE_FIELD
    return MODE_PLANT if settings.get("effect") == "plant" else MODE_GRASS


def note_triangles(model, *, settings, triangle_start, corners, positions, attributes,
                   matrix):
    """Record the wind data of one primitive's triangles on *model*.

    ``corners`` is the rdm vertex of each corner appended from
    ``triangle_start`` on; ``positions`` the object-space POSITIONs;
    ``attributes`` the normalised ``_ANNO_C4B_0`` values (foliage mask in .x)
    or None; ``matrix`` the column-major placement (with the viewer mirror).
    A ``propTint`` material's corners keep their rigid game-space x/z for
    apply_prop_tints, run once the whole model is read.
    """
    mirror = -1.0 if getattr(model, "mirror_x", False) else 1.0
    scale_y = math.sqrt(matrix[4] ** 2 + matrix[5] ** 2 + matrix[6] ** 2)
    centre_x, centre_z = matrix[12] * mirror, matrix[14]
    if settings.get("game") == "117":
        _note_117(model, settings, triangle_start, corners, positions, attributes, matrix,
                  mirror, scale_y, (centre_x, centre_z))
        return
    mode = float(_mode(settings))
    boost_value = settings.get("colorBoost")
    boost = float(boost_value) if boost_value is not None else 0.0
    table = model.__dict__.setdefault("plant_wind", {})
    tint = settings.get("propTint")
    pending = model.__dict__.setdefault("plant_tint_pending", {}) if tint else None
    vertex_tint = settings.get("vertexTint")
    # prop_terrain_object.fxh:423 colours grass whole; its wind has no leaf mask.
    whole = settings.get("effect") == "grass"
    for slot in range(0, len(corners) - 2, 3):
        floats = []
        rigid = []
        for vertex in corners[slot:slot + 3]:
            foliage = float(attributes[vertex][0]) if attributes and vertex < len(attributes) else 0.0
            if whole:
                foliage = 1.0
            colour = _NO_TINT
            if vertex_tint and attributes and vertex < len(attributes):
                # functions.fxh GetColor: the stream is stored B, G, R, A.
                blue, green, red = attributes[vertex][:3]
                colour = (red * vertex_tint, green * vertex_tint, blue * vertex_tint)
                foliage = 1.0  # tinted everywhere; grass wind has no leaf mask
            floats += (centre_x, centre_z, float(positions[vertex][1]), foliage,
                       scale_y, mode, mirror, boost, *colour, 0.0, *_NO_WIND3)
            if pending is not None:
                x, y, z = positions[vertex][:3]
                rigid.append(((matrix[0] * x + matrix[4] * y + matrix[8] * z + matrix[12]) * mirror,
                              matrix[2] * x + matrix[6] * y + matrix[10] * z + matrix[14]))
        table[triangle_start + slot // 3] = tuple(floats)
        if pending is not None:
            pending[triangle_start + slot // 3] = (tint, rigid)


def note_c4b_triangles(model, *, triangle_start, corners, positions, attributes,
                       matrix, sheets=None):
    """Record a non-plant material's C4b vertex data and wind-ripple carrier.

    Used for 117 MATERIAL_BLEND_ENABLED / material properties and both games'
    WIND_RIPPLES_ENABLED materials (ShaderID 8 etc).  Mode 6 in plant_wind
    does not sway the mesh; it carries a_wind0.z = positionOS.y (ripple ground
    fade), a_wind1.z = viewer mirror, a_wind3.z = C4b R and a_wind3.w = C4b A.
    *sheets*: vertex -> (banner_flaps.Sheet, its height) of what hangs; it fills
    a_wind0.xy (its place), a_wind1.w (against a wall) and a_wind2 (the way
    across it, how long it is, how far down the corner is).
    """
    mirror = -1.0 if getattr(model, "mirror_x", False) else 1.0
    scale_y = math.sqrt(matrix[4] ** 2 + matrix[5] ** 2 + matrix[6] ** 2)
    table = model.__dict__.setdefault("plant_wind", {})
    for slot in range(0, len(corners) - 2, 3):
        floats = []
        for vertex in corners[slot:slot + 3]:
            if attributes and vertex < len(attributes):
                leaf = float(attributes[vertex][0])
                alpha = float(attributes[vertex][3])
            else:
                leaf, alpha = 1.0, 0.0
            place, walled, hangs = (0.0, 0.0), 0.0, (1.0, 1.0, 1.0, 0.0)
            if sheets and vertex in sheets:
                sheet, height = sheets[vertex]
                place, walled = sheet.place, float(sheet.walled)
                hangs = (*sheet.way, sheet.long, sheet.share(height))
            floats += (*place, float(positions[vertex][1]), leaf,
                       scale_y, float(MODE_C4B), mirror, walled, *hangs,
                       0.0, 0.0, leaf, alpha)
        table[triangle_start + slot // 3] = tuple(floats)


def _note_117(model, settings, triangle_start, corners, positions, attributes, matrix,
              mirror, scale_y, centre):
    """note_triangles for a 117 plant material (plant_wind_117.corner_floats).

    The river direction is the placement's +x axis in game space
    (functions_vegetation.fxh:75). The viewer matrix is S M (the
    Anno1800MirrorX root S above the placement M, as centre_x assumes), whose
    column 0 is (-M00, M10, M20) when mirrored: un-mirror x only.
    """
    river = plant_wind_117.unit_vector((matrix[0] * mirror, matrix[2]))
    table = model.__dict__.setdefault("plant_wind", {})
    for slot in range(0, len(corners) - 2, 3):
        floats = []
        for vertex in corners[slot:slot + 3]:
            color_r = (float(attributes[vertex][0])
                       if attributes and vertex < len(attributes) else None)
            color_a = (float(attributes[vertex][3])
                       if attributes and vertex < len(attributes) else None)
            floats += plant_wind_117.corner_floats(
                settings, centre=centre, scale_y=scale_y, position=positions[vertex],
                color_r=color_r, river_direction=river, mirror=mirror, color_a=color_a)
        table[triangle_start + slot // 3] = tuple(floats)


def apply_prop_tints(model, images):
    """Fill a_wind2 of the corners note_triangles left for a tint map.

    ``images`` maps material -> decoded propTint image (mesh_viewer's
    ``prop_tint`` maps); a material without one keeps the neutral tint.
    """
    pending = model.__dict__.pop("plant_tint_pending", None)
    if not pending:
        return
    table = model.plant_wind
    rows = {}
    tinted = 0
    for index, (tint, rigid) in pending.items():
        material = model_triangles.material_at(model, index)
        if material not in rows:
            image = (images or {}).get(material)
            rows[material] = texture_rows(image) if image is not None else None
        texture = rows[material]
        if texture is None:
            continue
        floats = list(table[index])
        for corner, (game_x, game_z) in enumerate(rigid):
            start = corner * FLOATS_PER_CORNER + 8
            floats[start:start + 3] = prop_tint(
                texture, tint["size"], float(tint["tiling"]), float(tint["intensity"]),
                game_x, game_z)
        table[index] = tuple(floats)
        tinted += 1
    _dbg("prop tint applied", triangles=tinted, materials=sorted(
        material for material, texture in rows.items() if texture is not None))


def vertex_data(model, blocks):
    """a_wind0/a_wind1/a_wind2 of every corner the renderer uploaded, in its block
    order (``blocks`` from GLMeshRenderer.upload), or None without plants.

    It starts as zeros and only materials with wind are written: a wonder has a
    million corners without."""
    table = getattr(model, "plant_wind", None)
    if not table:
        return None
    # The corners of these materials differ from copy to copy, so none of
    # their triangles is a repeated one (GlbModel._varies).
    stretches = [stretch for start, stop in shared_geometry.own_ranges(model)
                 for stretch in model_triangles.between(model, start, stop)]
    rows = {material: [] for material, first, last in stretches
            if not table.keys().isdisjoint(range(first, last))}
    for material, first, last in stretches:
        if material in rows:
            rows[material] += [table.get(index, _NO_WIND) for index in range(first, last)]
    data = memoryview(bytearray(sum(block["count"] for block in blocks) * _WIND_ROW.size // 3))
    start = 0
    for block in blocks:
        stop = start + block["count"] * _WIND_ROW.size // 3
        if block["material"] in rows:
            data[start:stop] = b"".join(
                [_WIND_ROW.pack(*floats) for floats in rows[block["material"]]])
        start = stop
    return data.cast("f")


def wind_game(model, game=""):
    """The game whose wind blows on *model*: *game*, or without one 117 when any
    of its plant materials is a 117 one, else 1800. A model of cloth alone has
    no plant to ask."""
    if game == "117":
        return game
    infos = (getattr(model, "material_info", None) or {}).values()
    if any((info.get("plant_wind") or {}).get("game") == "117" for info in infos):
        return "117"
    return "1800"


def model_wind(model, game=""):
    """(direction, strength) of the wind on *model* before the session's weather
    has turned it. Strength is None (NF) until game_lighting sets the ambient
    document's."""
    if wind_game(model, game) == "117":
        return plant_wind_117.WIND_DIRECTION, plant_wind_117.ambient_wind_strength("117")
    return WIND_DIRECTION, ambient_wind_strength("1800")


class WindState:
    """GL side of the plant wind: the attribute buffer and the uniforms."""

    def __init__(self):
        self.vbo = 0
        self.enabled = False
        self.seconds = 0.0
        self.noise_texture = 0
        self.gust_texture = 0
        # (direction, strength): 1800 or 117 ambient wind of the loaded model.
        self.wind = (WIND_DIRECTION, WIND_STRENGTH)
        self.way = (0.0, 0.0)       # cAccumulatedWind
        self.air = moved_air.STILL  # in the game's space
        self.gale = None            # effect_wind.Gale

    def upload(self, gl, model, data, gl_float, array_buffer, static_draw):
        """Fill the wind buffer with *data* (``vertex_data``) and point
        attributes 5-8 of the bound VAO at it."""
        self.enabled = data is not None
        self.wind = model_wind(model)
        if not self.enabled:
            for location in WIND_LOCATIONS:
                gl.glDisableVertexAttribArray(location)
            return
        if not self.vbo:
            handle = ctypes.c_uint()
            gl.glGenBuffers(1, ctypes.byref(handle))
            self.vbo = handle.value
        gl.glBindBuffer(array_buffer, self.vbo)
        gl.glBufferData(array_buffer, data.nbytes, ctypes.c_void_p(
            ctypes.addressof(ctypes.c_char.from_buffer(data)) if data.nbytes else None),
            static_draw)
        stride = FLOATS_PER_CORNER * 4
        for location, offset in zip(WIND_LOCATIONS, (0, 16, 32, 48)):
            gl.glEnableVertexAttribArray(location)
            gl.glVertexAttribPointer(location, 4, gl_float, 0, stride, ctypes.c_void_p(offset))
        _dbg("plant wind uploaded", corners=len(data) // FLOATS_PER_CORNER,
             triangles=len(model.plant_wind), mirror_x=bool(getattr(model, "mirror_x", False)),
             wind_direction=self.wind[0], wind_strength=self.wind[1])

    def release(self, gl):
        """Delete the wind buffer (the renderer is going away)."""
        if self.vbo:
            gl.glDeleteBuffers(1, ctypes.byref(ctypes.c_uint(self.vbo)))
            self.vbo = 0
        self.enabled = False

    def bind(self, gl, locations, texture_2d, texture0, white):
        """Set the wind uniforms of the current program; a name the program
        lacks (location -1, or absent) is skipped by GL."""
        def location(name):
            return locations.get(name, -1)

        gl.glUniform1i(location("u_wind_on"), 1 if self.enabled else 0)
        gl.glUniform1f(location("u_wind_time"), float(self.seconds))
        (direction_x, direction_z), strength = self.wind
        gl.glUniform3f(location("u_wind"), direction_x, direction_z,
                       float(strength) if strength is not None else 0.0)
        gl.glUniform2f(location("u_wind_way"), *self.way)
        self.air.bind(gl, location)
        banner_flaps.bind(gl, location, self.air.flaps, self.air.size, self.gale)
        gl.glUniform1i(location("u_wind_has_noise"), 1 if self.noise_texture else 0)
        gl.glUniform1i(location("u_wind_has_gust"), 1 if self.gust_texture else 0)
        for unit, texture, name in ((NOISE_UNIT, self.noise_texture, "u_wind_noise"),
                                    (GUST_UNIT, self.gust_texture, "u_wind_gust")):
            gl.glActiveTexture(texture0 + unit)
            gl.glBindTexture(texture_2d, texture or white)
            gl.glUniform1i(location(name), unit)
        gl.glActiveTexture(texture0)
