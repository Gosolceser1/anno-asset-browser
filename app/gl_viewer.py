"""GPU mesh renderer for the app's 3D preview (Windows OpenGL via ctypes).

The mesh is uploaded once to a vertex buffer; each frame only the camera
matrix and material uniforms change and one glDrawArrays per material is
issued, the same split Blender's draw manager uses (persistent GPU batches,
per-draw uniforms). No third-party packages: OpenGL comes from opengl32.dll
and the Tk canvas provides the window handle.
"""
from __future__ import annotations

import back_faces
import contextlib
import ctypes
import functools
import struct
import time
import math
import os
import re
from array import array
from dataclasses import dataclass
from itertools import chain, groupby
from operator import itemgetter

import gbuffer_effects_117
from cfg_text import GateRun
import water_ripples_117
import terrain_stone_1800
import vertex_animation_117
import window_interior_117
import weather_1800
from water_gradients_1800 import GradientPass
from water_waves import engine_water_file, read_wave_volume, wave_clock
import gl_calls
import gl_bundles
import gl_copies
import gl_corners
import gl_influences
import gl_least_alpha
import gl_place_levels
import gl_ambient_occlusion_117
import gl_ambient_occlusion_1800
import burn_edge
import card_clock
import gl_exploded
import gl_figure_surface
import gl_ground_grid
import gl_limits
import depth_groups
import gl_material_states
import gl_depth_table
import gl_material_table
import gl_cloud_shadow_1800
import gl_probe_volume
import gl_ahead
import gl_shader_versions
import gl_screen_shadow_117
import gl_name_tags
import gl_programs
import gl_shadow_partitions
import gl_sun_shadow
import gl_slice
import hologram
import prop_alpha_1800
import gl_water_reflections
import lamp_grid
import lamp_shadow_glsl_117
import lamp_shadow_rules_117
import light_volumes
import live_ground
import model_places
import model_triangles
import parallax_rules
import plant_wind_1800
import moved_air
import plant_wind_117
from rdm_skin import mat_mul as _mat_mul
import scene_markers
import screen_beat
import screen_pace
import screen_refresh
import session_winds
import shader_defines
import shader_rules
import shader_sources
import scene_light
import shadow_partitions
import shadow_partitions_117
import shadow_partitions_1800
import shadow_rules
import shards
import shared_geometry
import slice_plane
import studio_lighting
from studio_worlds import DEFAULT_WORLD, WORLDS as STUDIO_WORLDS
import texture_detail_117
import engine_sampler
import dds_mips

try:  # optional diagnostics sink; the renderer works without it
    import debug_tools as _debug_tools
except Exception:  # noqa: BLE001
    _debug_tools = None


def _dbg_viewer(message, **fields):
    if _debug_tools is None:
        return
    try:
        _debug_tools.log("viewer", message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a frame
        pass


# Bone palette: a float texture read with texelFetch (4 RGBA32F texels per
# mat4, 256 bones a row). The old mat4[] uniform array was capped by the
# driver's uniform budget (240 here), so a 250-joint ship hull lost its
# animation; portrait rigs reach 189 joints.
# 1,024 texture rows of 256 bones: every OpenGL 3.3 driver takes a texture of
# 1,024 x 1,024 texels (the least GL_MAX_TEXTURE_SIZE the specification allows).
BONE_TEXTURE_LIMIT = 256 * 1024
GL_RGBA32F = 0x8814
DYE_UNIT = 5
MAIN_ARRAY, LEVELS_ARRAY = "model", "simpler meshes"        # vertex arrays, for gl_copies
BONE_TEXTURE_UNIT = 7
SUN_STEP, SUN_TURN = 0.05, 0.004        # the camera's step of its reach, and its turn (1 - the
# cosine), up to which the next picture shows nearly the same: larger ones wait for the card
SUN_MEASURED_AGAIN = 0.1        # seconds after which a view that stands still is measured anew
# Per-material maps besides the base colour, each uploaded and bound by role.
# SPLAT_MAP_ENABLED grounds add the blend map and one tiled diffuse per mask
# channel (R, G, B, A); they take texture units 8-12 (0-6 are the base maps,
# 7 the bone palette).
SPLAT_LAYER_ROLES = ("splat_r", "splat_g", "splat_b", "splat_a")
# SPLAT_MAP_ENABLED normal maps (XY + gloss in alpha), units 25-28.
SPLAT_NORMAL_ROLES = ("splat_n_r", "splat_n_g", "splat_n_b", "splat_n_a")
# ALPHA_TEXTURE_ENABLED decals add their fade texture and, for the height-based
# fade, the height map: units 13-14.
ALPHA_FADE_ROLES = ("alpha_fade", "height_fade")
# model_water.fx materials: the flow map and the engine foam map, units 16-17;
# unit 18 is the opaque scene's depth (shoreline foam and soft edge).
WATER_ROLES = ("water_flow", "water_foam", "water_noise", "water_detail", "water_detail_normal")
MATERIAL_MAP_ROLES = (("normal", "metallic_roughness", "occlusion", "dye", "glow",
                       "night_glow", "splat_map", "second_diffuse",
                       "second_normal", "wind_ripple", "window_wall", "window_mask",
                       "piece_position", "piece_rotation",
                       *terrain_stone_1800.TEXTURES) + SPLAT_LAYER_ROLES
                      + SPLAT_NORMAL_ROLES + ALPHA_FADE_ROLES + WATER_ROLES)
SPLAT_MAP_UNIT = 8
ALPHA_FADE_UNIT = 13
TERRAIN_CUTOUT_UNIT = 15
WATER_FLOW_UNIT = 16
WATER_FOAM_UNIT = 17
WATER_DEPTH_UNIT = 18
WATER_NOISE_UNIT = 19
WATER_WAVES_UNIT = 20
WATER_MIRROR_UNIT = SPLAT_MAP_UNIT      # water is no splat ground
NIGHT_GLOW_UNIT = 24
SPLAT_NORMAL_UNIT = 25
SECOND_DIFFUSE_UNIT = 29
SECOND_NORMAL_UNIT = 30
WIND_RIPPLE_UNIT = 31
OCCLUSION_UNIT = 32   # past the per-stage 32: OpenGL 3.3 has 48 units over all stages
PROBE_UNIT = 36
LAMP_ATLAS_UNIT = 37     # the lamps' shadow maps of Anno 117
CONTACT_UNIT = 38        # its contact shadows
CLOUD_UNIT = 39          # the cloud shadows of Anno 1800
WINDOW_WALL_UNIT = 40    # the rooms behind windows of Anno 117
WINDOW_MASK_UNIT = 41
PIECE_POSITION_UNIT = 42 # the flying pieces of Anno 117
PIECE_ROTATION_UNIT = 43
STONE_UNIT = SPLAT_MAP_UNIT              # four; a rock is no splat ground
STONE_SUN_UNIT = 45      # the sun's map as depths, for the ice of Anno 1800
# What a version of the scene shader is made for, beside the plain picture.
LAMP_SHADOWS = "with lamp shadows"
SURFACE_NORMALS = "drawing surface normals"
LAST_TEXTURE_UNIT = max(OCCLUSION_UNIT, plant_wind_1800.NOISE_UNIT, plant_wind_1800.GUST_UNIT,
                        gl_exploded.UNIT, PROBE_UNIT, LAMP_ATLAS_UNIT, CONTACT_UNIT,
                        CLOUD_UNIT, WINDOW_MASK_UNIT, PIECE_ROTATION_UNIT, model_places.UNIT,
                        STONE_SUN_UNIT)
GL_TEXTURE_CUBE_MAP = 0x8513
GL_TEXTURE_CUBE_MAP_POSITIVE_X = 0x8515
GL_RGBA16F = 0x881A
GL_HALF_FLOAT = 0x140B
GL_RGB16F = 0x881B
GL_RG16F = 0x822F
GL_RG = 0x8227
GL_TEXTURE_WRAP_R = 0x8072
GL_TEXTURE_2D_ARRAY = 0x8C1A
ENV_DIFFUSE_UNIT = 21
ENV_SPECULAR_UNIT = 22
ENV_BRDF_UNIT = 23
ENVIRONMENT_BRDF_PATHS = {
    "1800": "data/graphics/effects/brdf/prefiltered_environment_brdf.dds",
    "117": "data/base/graphics/engine/brdf/prefiltered_environment_brdf.dds",
}
ENVIRONMENT_BRDF_PATH = ENVIRONMENT_BRDF_PATHS["1800"]
GL_COMPRESSED_RGB_BPTC_SIGNED_FLOAT = 0x8E8E
GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT = 0x8E8F
GL_REPEAT = 0x2901
GL_TEXTURE_COMPARE_MODE = 0x884C
GL_TEXTURE_COMPARE_FUNC = 0x884D
GL_COMPARE_REF_TO_TEXTURE = 0x884E
GL_LEQUAL = 0x0203
GL_LINEAR = 0x2601
TERRAIN_CUTOUT_MASK_SIZE = 256


def terrain_cutout_mask(triangles, size=TERRAIN_CUTOUT_MASK_SIZE):
    """Top-down mask of CUT_OUT_TERRAIN volumes, or None without any.

    The engine cuts the terrain inside these volumes (pools, pits, docks), and
    a terrain decal only paints terrain, so it never covers what sits in the
    hole. Here decals are planes: without this mask the aqua farm's ground
    decal (alpha 255 over the pool) hid the whole pool.
    Returns (L image, (min_x, min_z, 1/width, 1/depth)); image row 0 is min_z.
    """
    points = [corner for triangle in triangles for corner in triangle]
    if not points:
        return None
    from PIL import Image, ImageDraw
    min_x = min(x for x, _z in points)
    min_z = min(z for _x, z in points)
    width = max(max(x for x, _z in points) - min_x, 1e-4)
    depth = max(max(z for _x, z in points) - min_z, 1e-4)
    image = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(image)
    for triangle in triangles:
        draw.polygon([((x - min_x) / width * (size - 1), (z - min_z) / depth * (size - 1))
                      for x, z in triangle], fill=255)
    return image, (min_x, min_z, 1.0 / width, 1.0 / depth)

# ANNO_VIEWER_DEBUG values: unlit outputs for measuring the viewer against a
# reference computed from the game data (scratch tools, never set by the app).
# The games whose sun shadow is divided over the view, each by its own rules.
_SUN_PARTS = {rules.GAME: rules for rules in (shadow_partitions_1800, shadow_partitions_117)}
_DEBUG_OUTPUTS = {"splat-albedo": 1, "fade-alpha": 2}
WIREFRAME_COLOR = (0.24, 0.49, 0.65)  # Wireframe toggle
GUIDE_COLOR = (0.45, 0.62, 0.82)        # of the exploded view: around what was clicked
WAY_COLOR = (0.24, 0.35, 0.49)          # from where a part was to where it is: they stay behind
NAME_COLOR = (0.62, 0.64, 0.66)         # its lines to the names, unlike those between the parts
CUT_COLOR = (1.0, 0.66, 0.2)            # where that view itself cut a wall
HOVER_COLOR = (0.78, 0.8, 0.84)         # around what the mouse is over there
SELECTION_COLOR = (0.35, 0.72, 1.0)   # selected part: same blue, brighter (orange was hard to see)
_IDENTITY_MAT4 = [1.0, 0.0, 0.0, 0.0,
                  0.0, 1.0, 0.0, 0.0,
                  0.0, 0.0, 1.0, 0.0,
                  0.0, 0.0, 0.0, 1.0]
IDENTITY_MAT4 = _IDENTITY_MAT4

GL_LINES = 0x0001
GL_TRIANGLES = 0x0004
GL_UNSIGNED_BYTE = 0x1401
GL_FLOAT = 0x1406
GL_COLOR_BUFFER_BIT = 0x4000
GL_DEPTH_BUFFER_BIT = 0x0100
GL_DEPTH_TEST = 0x0B71
GL_SCISSOR_TEST = 0x0C11
GL_LESS = 0x0201
GL_BLEND = 0x0BE2
GL_CULL_FACE = 0x0B44
GL_SRC_ALPHA = 0x0302
GL_ZERO = 0
GL_ONE = 1
GL_ONE_MINUS_SRC_ALPHA = 0x0303
GL_ARRAY_BUFFER = 0x8892
GL_STATIC_DRAW = 0x88E4
GL_VERTEX_SHADER = 0x8B31
GL_FRAGMENT_SHADER = 0x8B30
GL_COMPILE_STATUS = 0x8B81
GL_LINK_STATUS = 0x8B82
GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE0 = 0x84C0
GL_TEXTURE1 = 0x84C1
GL_TEXTURE2 = 0x84C2
GL_TEXTURE3 = 0x84C3
GL_TEXTURE4 = 0x84C4
GL_TEXTURE5 = 0x84C5
GL_RGB = 0x1907
GL_RGBA = 0x1908
GL_RGBA8 = 0x8058
GL_DEPTH_COMPONENT = 0x1902
GL_TEXTURE_MIN_FILTER = 0x2801
GL_TEXTURE_MAX_LEVEL = 0x813D
GL_TEXTURE_MAG_FILTER = 0x2800
GL_NEAREST = 0x2600
GL_LINEAR = 0x2601
GL_LINEAR_MIPMAP_LINEAR = 0x2703
GL_TEXTURE_WRAP_S = 0x2802
GL_TEXTURE_WRAP_T = 0x2803
GL_REPEAT = 0x2901
GL_CLAMP_TO_EDGE = 0x812F
GL_NONE = 0
GL_TEXTURE_MAX_ANISOTROPY_EXT = 0x84FE
GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT = 0x84FF
# The engine's MAX_ANISOTROPY comes from the loaded game's shipped
# defines.fxh (1800: MAX_ANISOTROPY 8) or, for 117 where it is not in shader
# text, from the installed exe's static sampler table (engine_sampler).  The
# GL driver maximum is queried and the engine value clamps it.
GL_FRAMEBUFFER = 0x8D40
GL_COLOR_ATTACHMENT0 = 0x8CE0
GL_DEPTH_ATTACHMENT = 0x8D00
GL_RENDERBUFFER = 0x8D41
GL_DEPTH_COMPONENT24 = 0x81A6
GL_FRAMEBUFFER_COMPLETE = 0x8CD5
GL_POLYGON_MODE = 0x0B40
GL_FRONT_AND_BACK = 0x0408
GL_FILL = 0x1B02
GL_LINE = 0x1B01
GL_POLYGON_OFFSET_LINE = 0x2A02
GL_POLYGON_OFFSET_FILL = 0x8037
GL_DITHER = 0x0BD0
GL_UNPACK_ALIGNMENT = 0x0CF5
GL_PACK_ALIGNMENT = 0x0D05
GL_FALSE = 0
GL_TRUE = 1
GL_NO_ERROR = 0
GL_VENDOR = 0x1F00
GL_RENDERER = 0x1F01
GL_VERSION = 0x1F02
GL_EXTENSIONS = 0x1F03
GL_NUM_EXTENSIONS = 0x821D

def studio_effect_light(studio):
    """The light smoke and dust take in a studio world: its average sky and
    its sun. *studio* is studio_lighting.studio_light's, None for no such world."""
    if studio is None:
        return None
    return {"ambient": tuple(studio["sh"][0]), "diffuse": tuple(studio["sun_col"]),
            "sun_dir": tuple(studio["sun_dir"])}


# Titles of the studio worlds, in Blender's order.
EYE_PAUSE = 0.5     # seconds without a frame after which the eye is adapted at once
EYE_LOOK = 0.05     # seconds between two looks at a moving picture
STUDIO_WORLD_NAMES = tuple(name.title() for name in STUDIO_WORLDS)

_CASTER_OFFSET = """
// functions_shadow.fxh vsObj2ShadowNormalOffsetBiasEx: a face the sun grazes
// casts from a little further along the light, so it does not shade itself.
uniform vec3 u_light_travel;    // the way the sunlight goes
uniform float u_caster_offset;  // maxScaling * normalOffsetScale
uniform float u_slope_power;
uniform float u_flatten;         // 1: LinearStep of vsObj2Shadow; nothing lies before or behind the map
vec3 caster_position(vec3 position, vec3 normal) {
    if (v_ghost > 0.8) return vec3(0.0);    // faded in the exploded view: no shadow
    float slope = clamp(1.0 - dot(normal, -u_light_travel), 0.0, 1.0);
    return u_caster_offset > 0.0
        ? position + u_light_travel * pow(slope, u_slope_power) * u_caster_offset : position;
}
"""

_SHADOW_VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 4) in vec3 a_normal;
uniform mat4 u_light_vp;
""" + plant_wind_1800.GLSL + vertex_animation_117.GLSL + live_ground.GLSL + _CASTER_OFFSET + """
out vec2 v_uv;
out vec3 v_world;
out float v_opacity;
void main() {
    v_uv = a_uv;
    v_opacity = 1.0;
    vec3 rest = a_pos, rest_normal = a_normal;
    fly(rest, rest_normal);
    vec3 position = on_ground(plant_wind(rest, rest_normal));
    position = caster_position(position, turned_apart(rest_normal));
    v_world = position;
    gl_Position = u_light_vp * vec4(position, 1.0);
    if (u_flatten > 0.5) gl_Position.z = clamp(gl_Position.z, -1.0, 1.0);
}
"""

# The shadow pass for a skinned model: the same blend as
# _SKINNED_VERTEX_SHADER, so an animated character casts its posed shadow
# rather than the bind pose's.
_SKINNED_SHADOW_VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec4 a_joints;
layout(location = 3) in vec4 a_weights;
layout(location = 4) in vec3 a_normal;
uniform mat4 u_light_vp;
uniform sampler2D u_bone_tex;   // bone palette: 4 RGBA32F texels per mat4 column, 256 bones a row
uniform int u_bone_count;
""" + gl_influences.GLSL + plant_wind_1800.GLSL + vertex_animation_117.GLSL + live_ground.GLSL + model_places.GLSL + _CASTER_OFFSET + """
mat4 bone(int slot) {
    ivec2 at = ivec2((slot % 256) * 4, slot / 256);
    return mat4(texelFetch(u_bone_tex, at, 0),
                texelFetch(u_bone_tex, at + ivec2(1, 0), 0),
                texelFetch(u_bone_tex, at + ivec2(2, 0), 0),
                texelFetch(u_bone_tex, at + ivec2(3, 0), 0));
}
out vec2 v_uv;
out vec3 v_world;
out float v_opacity;
void main() {
    v_opacity = 1.0;
    vec3 rest = a_pos, rest_normal = a_normal;
    fly(rest, rest_normal);
    vec3 skinned = vec3(0.0);
    vec3 normal = vec3(0.0);
    float total = 0.0;
    for (int k = 0; k < 16; ++k) {
        float weight = influence(k).y;
        if (k >= 4 && weight <= 0.0) break;
        int slot = int(influence(k).x + a_shifts.x + 0.5);
        if (weight <= 0.0 || slot < 0 || slot >= u_bone_count) {
            continue;
        }
        skinned += (bone(slot) * vec4(rest, 1.0)).xyz * weight;
        normal += mat3(bone(slot)) * rest_normal * weight;
        v_opacity = 1.0 - bone(slot)[0].w;  // see set_bones
        total += weight;
    }
    v_uv = a_uv;
    if (total <= 0.0) normal = rest_normal;
    float normal_length = length(normal);
    if (normal_length > 0.0) normal /= normal_length;
    vec3 posed = total > 0.0 ? skinned / total : rest;
    to_place(a_shifts.w, posed, normal);
    vec3 position = on_ground(plant_wind(posed, normal));
    v_world = caster_position(position, turned_apart(normal));
    gl_Position = u_light_vp * vec4(v_world, 1.0);
    if (u_flatten > 0.5) gl_Position.z = clamp(gl_Position.z, -1.0, 1.0);
}
"""

_SHADOW_FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec4 u_factor;
uniform int u_mode;
uniform float u_alpha_cutoff;
in float v_opacity;
uniform vec2 u_dither;
in vec3 v_world;
flat in float v_ghost;
""" + shards.GLSL + gl_slice.HOLE_GLSL + """
void main() {
    if (beside_hole(v_world) < 0.0 || not_yet(v_world) || other_chunk()) discard;
    // The shadow of a piece that fades in the exploded view gets thinner with it (the viewer's).
    if (v_ghost > 0.0 && v_ghost * 1.25 > fract(52.9829189 * fract(dot(
            gl_FragCoord.xy, vec2(0.06711056, 0.00583715))))) discard;
    // model_footer.fxh psShadow: DitheredClip for a see-through object.
    if (v_opacity < 1.0 && v_opacity < fract(dot(gl_FragCoord.xy, u_dither))) discard;
    if (u_mode == 1) {
        float a = texture(u_tex, v_uv).a * u_factor.a;
        if (a < u_alpha_cutoff) discard;
    }
}
"""

_VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 4) in vec3 a_normal;
uniform float u_uv_scroll;  // cTexScrollSpeed * sequence seconds
uniform mat4 u_proj;
uniform mat4 u_view;
uniform mat4 u_light_vp;
""" + plant_wind_1800.GLSL + vertex_animation_117.GLSL + live_ground.GLSL + model_places.GLSL + """
""" + back_faces.GLSL + """
out vec2 v_uv;
out vec3 v_pos;
out vec3 v_world;
out vec3 v_normal;
out vec3 v_view_dir;
out float v_wind_boost;
out float v_opacity;
void main() {
    vec3 rest = a_pos, rest_normal = a_normal;
    fly(rest, rest_normal);
    to_place(0.0, rest, rest_normal);       // only people with a skeleton have places
    vec3 position = on_ground(plant_wind(rest, rest_normal));
    v_wind_boost = g_wind_boost;
    v_opacity = 1.0;
    vec4 view_pos = u_view * vec4(position, 1.0);
    v_pos = view_pos.xyz;
    // Toward the eye: constant for an orthographic camera (u_proj[3][3] == 1),
    // from the point to the eye for a perspective one.
    v_view_dir = u_proj[3][3] > 0.5 ? vec3(0.0, 0.0, 1.0) : -view_pos.xyz;
    v_world = position;
    v_normal = turned_apart(rest_normal);
    v_uv = a_uv + vec2(u_uv_scroll, 0.0);
    gl_Position = set_back(u_proj * view_pos, mat3(u_view) * v_normal, v_view_dir);
}
"""

# Display transforms shared by the scene shader and the HDR composite
# (gl_hdr): AgX for the studio worlds, the games' own for game light.
# Needs u_exposure, u_tm_max and u_tm_white declared before it.
_TONEMAP_GLSL = """
// Blender AgX view transform approximation (linear Rec.709 -> display sRGB)
vec3 agx_default_contrast(vec3 x) {
    vec3 x2 = x * x;
    vec3 x4 = x2 * x2;
    return + 15.5     * x4 * x2
           - 40.14    * x4 * x
           + 31.96    * x4
           - 6.868    * x2 * x
           + 0.4298   * x2
           + 0.1191   * x
           - 0.00232;
}

vec3 agx_tonemap_srgb(vec3 val) {
    const mat3 agx_mat = mat3(
        0.842479062253094, 0.0423282422610123, 0.0423756549057051,
        0.0784335999999992, 0.878468636469772, 0.0784336,
        0.0792237451477643, 0.0791661274605434, 0.879142973793104);
    const mat3 agx_mat_inv = mat3(
        1.19687900512017, -0.0528968517574562, -0.0529716355144438,
        -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
        -0.0990297440797205, -0.0989611768448433, 1.15107367264116);
    val = agx_mat * max(val, vec3(1e-6));
    val = clamp((log2(val) + 12.47393) / 16.5, 0.0, 1.0);
    val = agx_default_contrast(val);
    val = clamp(agx_mat_inv * val, 0.0, 1.0);
    return val;
}

// tonemap.fxh FixLows (both SDR paths): channels under cTonemapLowEdge are
// lifted, v^p x edge^(1-p) (globals.xml TonemapLowEdge 0.1, TonemapLowPower 0.7).
vec3 anno117_fix_lows(vec3 v) {
    const float edge = 0.1;
    const float power = 0.7;
    vec3 lifted = pow(max(v, vec3(0.0)), vec3(power)) * pow(edge, 1.0 - power);
    return mix(v, lifted, vec3(lessThan(v, vec3(edge))));
}

// functions.fxh ExactLinearToGamma (sRGB transfer): composite.fx psComposite
// encodes the Tonemap() output with it, not with 1/2.2.
vec3 exact_linear_to_gamma(vec3 x) {
    vec3 low = x * 12.92;
    vec3 high = 1.055 * pow(max(x, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055;
    return mix(low, high, step(vec3(0.0031308), x));
}

// Anno 117 tonemap.fxh Tonemap(): colour x cExposure -> max(0) -> FixLows ->
// ApproxACES (x0.6, Narkowicz curve), then composite.fx ExactLinearToGamma.
vec3 anno117_tonemap(vec3 c) {
    vec3 v = anno117_fix_lows(max(c * u_exposure, vec3(0.0))) * 0.6;
    vec3 t = clamp((v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14), 0.0, 1.0);
    return exact_linear_to_gamma(t);
}

// Anno 1800 posteffect_aa_bloom.fx: LinearToGamma -> x cExposure -> ToneMappingLite,
// per channel (TONE_MAPPING_LITE_PER_CHANNEL is defined there, line 34).
vec3 anno1800_tonemap(vec3 c) {
    vec3 color = pow(max(c, vec3(0.0)), vec3(1.0 / 2.2)) * u_exposure;
    float o = u_tm_max;
    float w = max(u_tm_white, o + 0.001);
    float p = -(w * (o - 1.0) - (o * o) + o) / (w - 1.0);
    vec3 over = max(color - o, vec3(0.0));
    vec3 curved = p * over / (over + p) + o;
    color = mix(color, curved, vec3(greaterThan(color, vec3(o))));
    return clamp(color, 0.0, 1.0);
}
"""

_FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec3 v_pos;
in vec3 v_world;
in vec3 v_apart;       // what the exploded view added: patterns laid out in the world leave it out
in vec3 v_normal;
in vec3 v_view_dir;
in float v_wind_boost;      // FARM_FIELD_WIND colorBoost (plant_wind_1800)
in vec4 v_wind_tint;        // plant tint: .a > 0 applies cDiffuseColor * .rgb (plant_wind_1800)
in float v_color_leaf;      // C4b R: 117 trunk/leaf mask (model_base.fxh:135-143)
in float v_color_alpha;     // C4b A: 117 plant per-vertex AO / blend / ripple weight
in float v_wind_mirror;     // viewer -> game X sign (Anno1800MirrorX packages)
uniform sampler2D u_tex;
uniform sampler2D u_normal_map;
uniform sampler2D u_mr_map;
uniform sampler2D u_ao_map;
uniform sampler2D u_dye_map;
uniform sampler2D u_glow_map;
uniform int u_has_night_glow;
uniform sampler2D u_night_glow_map;
uniform int u_night_glow_channel;   // cNightGlowMap channel (one of R, G, B)
uniform float u_night_glow_brightness; // cNightGlowBrightness
uniform float u_day_ratio;          // cDayNight.x: 1 day, 0 night
uniform int u_dye_channels;     // MULTI_DYE_CHANNEL_COUNT (1 or 2)
#ifdef GROUND
uniform int u_has_splat;
uniform sampler2D u_splat_map;
uniform sampler2D u_splat_r;
uniform sampler2D u_splat_g;
uniform sampler2D u_splat_b;
uniform sampler2D u_splat_a;
uniform sampler2D u_splat_n_r;  // SPLAT layer normal maps: XY + gloss alpha
uniform sampler2D u_splat_n_g;
uniform sampler2D u_splat_n_b;
uniform sampler2D u_splat_n_a;
uniform vec4 u_splat_normal_enabled; // 1 for each channel with a normal map
uniform int u_splat_mix_normal;      // cSplatMixNormal
uniform vec4 u_splat_enabled;   // 1 for each mask channel with a layer
uniform vec4 u_splat_tiling;    // cSplatTiling per channel
uniform int u_splat_world;      // cSplatWorldTiling: tile in world XZ, not UV
uniform int u_splat_mix;        // cSplatMixAlbedo: diffuse is a grey tint
#else
const int u_has_splat = 0;
#endif
uniform int u_debug_albedo;     // ANNO_VIEWER_DEBUG: 1 splat-albedo, 2 fade-alpha (measurement)
uniform int u_has_alpha_fade;   // ALPHA_TEXTURE_ENABLED: 1 smoothstep, 2 height-based
uniform sampler2D u_alpha_fade; // cAlphaTex (green channel)
uniform sampler2D u_height_fade; // cHeightMap (red channel)
uniform vec2 u_fade_range;      // cHeightmapLowestPoint, cHeightmapHighestPoint
uniform int u_has_parallax;     // HEIGHT_MAP_ENABLED + PARALLAX_MAPPING_ENABLED
uniform float u_parallax_scale; // cParallaxScale
uniform vec4 u_parallax_samples; // fewest, most view samples; the same for the sun
uniform vec2 u_parallax_fade;   // maxParallaxDistance, fade distance (parallax_rules)
uniform int u_normal_flip;      // 0 toward the camera, 1 as authored, 2 back faces turned
uniform int u_parallax_wrap;    // 117 samples heights wrapped, 1800 clamped
uniform vec4 u_uv_normal;       // row-major 2x2, ApplyUVTransformToNormalTS
uniform int u_uv_direction_on;  // decal_pbr.fx
uniform float u_decal_aspect;   // decal_pbr.fx input.Aspect, width / depth
uniform vec4 u_uv_direction;    // row-major 2x2, ApplyUVTransformToDirectionTS
uniform int u_parallax_self_shadow; // SELF_SHADOWING_ENABLED
uniform int u_material_blend;        // 117 MATERIAL_BLEND_ENABLED
uniform int u_material_blend_normal; // 117 MATERIAL_BLEND_NORMAL_MAP_ENABLED
uniform float u_material_blend_modifier; // cMaterialBlendModifier
uniform int u_material_blend_height; // HEIGHT_MAP_ENABLED height blend
uniform sampler2D u_second_diffuse;  // c2ndModelDiffTex
uniform sampler2D u_second_normal;   // c2ndModelNormalTex
uniform int u_ripple_on;             // 1 WIND_RIPPLES_ENABLED, 2 cloth RIPPLES_ENABLED
uniform sampler2D u_wind_ripple;     // cWindRippleTex
uniform float u_ripple_tiling;       // cWindRippleTiling
uniform float u_ripple_speed;        // cWindRippleSpeed
uniform float u_ripple_normal_intensity; // cWindRippleNormalIntensity
uniform vec2 u_ripple_scroll;        // cloth: the two factors of cRippleSpeed
in vec2 v_wind_centre;               // cloth: its place, x and z in game space
uniform int u_ripple_vertex_color;   // 117 VERTEX_COLOR_WIND_RIPPLES_ENABLED
uniform float u_wind_time;           // cTimer.x
uniform vec3 u_wind;                 // cCurrWindDirection.xy, cCurrWindStrength
uniform vec2 u_wind_way;             // cAccumulatedWind
uniform int u_has_glow;
uniform vec4 u_factor;
uniform int u_mode;          // 0 opaque, 1 alpha mask, 2 blend
@TERRAIN_CUTOUT@
uniform float u_alpha_cutoff;
uniform int u_pick;
uniform vec3 u_pick_color;
uniform vec3 u_light;
uniform vec3 u_sun_dir;
uniform vec3 u_sun_col;
uniform int u_game_light;     // 0 studio world, 1 Anno 117 ambient, 2 Anno 1800 ambient
uniform vec3 u_spec_col;      // game sun radiance for highlights
uniform vec3 u_scatter_sun;   // 1800 cScatteringSunColor (water sun highlight)
uniform vec3 u_water_sun;     // 1800 GetWaterSunDirectionWS
uniform float u_sun_ao;       // <SunAO>: how much material AO shades the sun
uniform float u_spec_occ;     // <SpecOcclusionIntensity>
uniform float u_ao_intensity; // <AOIntensity>
uniform sampler2D u_ssao;     // ambient_ssao.fx result, one texel a pixel
uniform int u_has_ssao;       // 0: no such picture, or an effect that skips it
uniform sampler2D u_sss;      // 117 screen_space_shadows.fx result (cSSSTex)
uniform float u_sss_factor;   // cSSSFactor; 0: no such picture, or an effect that skips it
@PROBE@
// functions_lighting_base.fxh SampleAmbientOcclusion / CombineOcclusionFactors, both games.
float game_occlusion(float material_ao, float large) {
    float ssao = u_has_ssao == 1
        ? clamp(texelFetch(u_ssao, ivec2(gl_FragCoord.xy), 0).r, 0.0, 1.0) : 1.0;
    float both = combined_occlusion(material_ao, ssao);
    return mix(1.0, combined_occlusion(both, large), u_ao_intensity);
}
uniform vec3 u_env[3];        // sky radiance along R: c0 + c1 y + c2 (3y^2 - 1)
uniform samplerCube u_env_diffuse;
uniform samplerCube u_env_specular;
uniform sampler2D u_brdf_map;
uniform int u_env_has_cubes;
uniform int u_has_brdf_lut;
uniform float u_env_max_lod;
uniform vec3 u_lgt_ambient;   // 1800 cLgtAmbient (scales F0 of reflections)
uniform float u_exposure;     // ambient <Exposure>
uniform float u_tm_max;       // <ToneMappingMaxLinear> (1800 Tone Mapping Lite)
uniform float u_tm_white;     // <ToneMappingWhite>
uniform vec3 u_sh[9];
@LAMPS@uniform int u_anno_mode;       // 0 = Anno 1800/2070 range falloff, 1 = Anno 117 inverse square
uniform float u_flat;        // >= 0 draws a flat colour (wireframe / selection / overlays)
uniform vec3 u_flat_color;
uniform vec4 u_slice;           // gl_slice
uniform float u_slice_edge;     // only this many pixels beside the cut are drawn
uniform mat4 u_view;
uniform int u_has_normal;
uniform int u_normal_alpha_gloss;
uniform int u_has_mr;
uniform int u_mr_packed;
uniform int u_has_ao;
uniform float u_metallic;
uniform float u_gloss;
uniform float u_gloss_factor;
uniform float u_geo_gloss_power;     // GetMaxGeometryGloss's exponent
uniform int u_env_reflection;     // 0: the effect defines BRDF_DISABLE_ENVMAP_REFLECTION
uniform float u_zero_gloss_fade;   // BRDF_DISABLE_SPEC_ON_ZERO_GLOSS LinearStep width, 0 = off
// Highlight scale of the material being drawn (BRDF_DISABLE_SPEC_ON_ZERO_GLOSS).
float g_spec_scale = 1.0;
uniform float u_ao_strength;
uniform int u_cam_dep_alpha;       // 117 ENABLE_CAM_DEPEND_ALPHA (hide thin triangles)
uniform vec2 u_edge_alpha;         // 1800 prop_plant.fx: smallest alpha * edge, its power
uniform vec2 u_soft_alpha;         // 1800 props with edge smoothing: cAlphaRef, gain; 0: none
uniform int u_plant_vertex_ao;     // 117 PLANT_VERTEX_AO_ENABLED (C4b alpha AO)
uniform float u_plant_ao_intensity;  // cPlantAOIntensity
uniform float u_plant_ao_on_albedo;  // cPlantAoOnAlbedo
uniform mat4 u_proj;
uniform vec3 u_emissive;
uniform float u_glow_brightness; // cGlowBrightness (game ambient file; 1.0 in studio)
uniform float u_glass_reflectivity; // model_glass.fx cGlassReflectivity (F0)
uniform vec3 u_dye;          // player colour a DYE_MASK material blends its albedo toward
uniform vec3 u_dye2;         // MULTI_DYE: palette colour of the second channel (row 1)
uniform int u_has_dye;       // 1 owner dye (mask R), 2 multi-dye palette (mask R, G, B)
""" + gl_sun_shadow.UNIFORM_GLSL + """
uniform int u_kind;          // engine shader family: 0 model, 1 water, 2 glass, 3 decal
uniform float u_time;        // seconds, for water ripples
uniform float u_color_detail;  // gradient factor of the colour texture (texture_detail_117)
uniform int u_face_orient;   // 1: Blender face-orientation view (blue front, red back)
uniform int u_linear_out;    // 1: write scene-linear light for the HDR composite (gl_hdr)
// model_water.fx (u_kind 1): the material's own settings and textures.
#ifdef WATER
@WATER_RINGS@
uniform int u_water_flow;            // FLOW_MAP_ENABLED with cWaterFlowTex loaded
uniform sampler2D u_water_flow_map;  // cWaterFlowTex: RG flow, B normal intensity
uniform int u_water_foam_map;        // the engine foam map (foam01.psd) loaded
uniform sampler2D u_water_foam_tex;
uniform int u_water_has_depth;       // u_water_depth holds the opaque scene's depth
uniform sampler2D u_water_depth;
uniform mat4 u_inv_view_proj;
uniform float u_water_tex_scale;     // cWaterTexScale
uniform float u_water_flow_speed;    // cFlowSpeed
uniform float u_water_normal_intensity;  // cFlowNormalIntensity
uniform float u_water_depth_amount;  // cWaterDepth (1800)
uniform int u_water_117;             // the material is Anno 117's
uniform float u_water_absorption;    // cAbsorption (117)
uniform float u_water_scattering;    // cScattering (117)
uniform float u_water_wave_height;   // the up part of a small wave's normal
uniform float u_water_depth_fade;    // cWaterDepthFade
uniform float u_water_reflectivity;  // cBaseReflectivity
uniform float u_water_foam;          // cWaterFoam
uniform float u_water_gloss_factor;  // cGlossinessFactor
uniform int u_water_noise_map;       // cNoiseTex2 (noise01) loaded
uniform sampler2D u_water_noise_tex;
uniform int u_water_small_waves;     // USE_SMALL_WAVE_TEXTURE with the wave volume loaded
uniform sampler2DArray u_water_waves; // slopes in x and z: 1800 cSmallWaveGradientMap,
                                      // 117 cWaveGradients' highest slice
uniform vec3 u_water_caustic;        // 117: tiles a world unit (0: no caustics), sample step, IOR ratio
uniform vec4 u_water_caustic_curve;  // 117 model_water.fx:184: base, share, top, power
uniform float u_water_small_scale;   // cSmallWaveTexScale
uniform float u_water_distortion;    // cWaterDistortion
uniform int u_water_has_scene;       // the scene behind the water is copied
// cColorBufferCopy. It shares the second diffuse map's place:
// MATERIAL_BLEND_ENABLED is not a water setting.
#define u_water_scene u_second_diffuse
uniform int u_water_mask;            // 1: store what the reflection passes need
uniform int u_water_has_mirror;      // u_water_mirror holds what the water mirrors
uniform vec4 u_water_mirror_use;     // 1800 (water_reflections_1800.Reflections.use)
uniform sampler2D u_water_mirror;
uniform int u_water_diffuse;         // DIFFUSE_ENABLED with cModelDiffTex loaded
uniform int u_water_alpha_is_water;  // 117 cAlphaBlendsOpaque = 0
uniform float u_water_opaque_alpha;  // 117 cOpaqueAlpha
uniform vec4 u_water_flipbook;       // columns (0: none), rows, frames, seconds a frame
uniform vec2 u_water_flipbook_tiling;
uniform vec4 u_water_box;            // 1800 cEnvironmentBoundingBox: middle, half size (0: none)
uniform int u_water_detail;          // 1800 DETAIL_MAP_ENABLED with both maps loaded
// Water has no dye mask and no second normal map (117 blends no water).
#define u_water_detail_map u_second_normal
#define u_water_detail_normal u_dye_map
#endif
layout(location = 0) out vec4 frag;
layout(location = 1) out vec4 water_mark;  // alpha 1 on water (gl_hdr, Anno 117)

#ifdef WATER
const float BASE_WATER_SPEED = 0.1;  // model_water.fx
// functions_flipbook.fxh CalculateFlipbookUV: where *frame*'s picture lies.
vec2 flipbook_uv(vec2 at, float frame) {
    float row = floor(frame / u_water_flipbook.x);
    return (fract(at) + vec2(frame - row * u_water_flipbook.x, row)) / u_water_flipbook.xy;
}
// GetWaterRefraction (both games): the scene behind the water, looked up where
// the bent view ray meets it. Alpha is how far the scene covers that place.
vec4 water_behind(vec3 normal, vec3 to_camera, float mask, float depth_fade, out vec2 there) {
    vec2 size = vec2(textureSize(u_water_depth, 0));
    vec2 here = gl_FragCoord.xy / size;
    float flatten_by = (1.0 - u_water_distortion) * (1.0 - u_water_distortion);
    vec3 bent = refract(-to_camera, normalize(vec3(normal.x, normal.y * flatten_by, normal.z)), 0.9);
    vec4 clip = u_proj * u_view * vec4(v_world + bent * mask * 0.25 * depth_fade, 1.0);
    there = clip.xy / clip.w * 0.5 + 0.5;
    float covered = 0.0;
    for (int x = -1; x <= 1; ++x)
        for (int y = -1; y <= 1; ++y)
            if ((x != 0 || y != 0)
                && texture(u_water_depth, there + vec2(x, y) * 5.5 / size).r > gl_FragCoord.z)
                covered += 1.0;
    there = mix(here, there, covered / 8.0);
    return texture(u_water_scene, 1.0 - abs(1.0 - mod(there, 2.0)));   // cLinearMirrorSampler
}

// What the water mirrors of the scene, and how surely (gl_water_reflections).
vec4 water_mirror(vec3 normal, vec3 surface) {
    if (u_water_has_mirror == 0) return vec4(0.0);
    vec2 size = vec2(textureSize(u_water_depth, 0));
    if (u_water_117 == 1) return texture(u_water_mirror, gl_FragCoord.xy / size);
    // functions_ssr.fxh GetScreenSpaceReflection: four texels of the smaller
    // picture, shifted by the ripples. In game space X is mirrored and the
    // screen runs down; the shares are the game's own, made for half size.
    ivec2 last = textureSize(u_water_mirror, 0) - 1;
    vec2 pixel = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y)
               + vec2(-normal.x, normal.z) * u_water_mirror_use.x;
    ivec2 before = ivec2(floor(pixel)) - 1;
    ivec2 first = ivec2(vec2(before) * u_water_mirror_use.w);
    vec2 share = vec2(before & 1) * 0.5 + 0.5;
    vec4 sum = vec4(0.0);
    float weights = 0.0;
    for (int i = 0; i < 4; ++i) {
        ivec2 step_to = ivec2(i & 1, i >> 1);
        ivec2 at = first + step_to;
        if (at != clamp(at, ivec2(0), last)) continue;
        vec4 kept = texelFetch(u_water_mirror, ivec2(at.x, last.y - at.y), 0);
        if (kept.a < 0.0) continue;                 // no water there
        vec2 near_by = mix(1.0 - share, share, vec2(step_to));
        float weight = near_by.x * near_by.y + u_water_mirror_use.z;
        sum += kept * weight;
        weights += weight;
    }
    if (weights <= 0.0) return vec4(0.0);
    sum /= weights;
    sum.a *= pow(clamp(dot(surface, normal), 0.0, 1.0), u_water_mirror_use.y);
    return sum;
}

#endif
float linear_step(float lo, float hi, float x) {
    return clamp((x - lo) / max(hi - lo, 1e-5), 0.0, 1.0);
}

#ifdef WATER
// 1800 functions.fxh IntersectCubeMap: where *ray* leaves a box around the
// eye point, seen from the box's *middle* (both relative to that point).
vec3 ray_in_box(vec3 ray, vec3 middle, float half_size) {
    vec3 far = max((middle - half_size) / ray, (middle + half_size) / ray);
    return ray * min(min(far.x, far.y), far.z) - middle;
}

// 117 model_water.fx:143-185 CalculateModelWaterCausticIntensity, in the game's
// world. Bright where the bent light of nine neighbours falls close together.
vec3 water_bent_light(vec2 at, float tiles, vec3 sun) {
    vec2 slope = textureLod(u_water_waves, vec3(at * tiles, 0.0), 0.0).rg;          // :153, :172
    vec3 normal = normalize(vec3(slope.x, 1.0, slope.y));                           // :155, :175
    return normalize(refract(-sun, normal, u_water_caustic.z));                     // :156, :176
}
float water_caustic(vec3 water, vec3 ground, vec3 sun) {
    float depth = abs(water.y - ground.y);                                          // :145
    vec3 lit = water + (water.y - ground.y) / sun.y * sun;                          // :148
    float tiles = u_water_caustic.x * u_water_small_scale;                          // :152
    float apart = u_water_caustic.y / u_water_small_scale;                          // :159
    vec3 bent = water_bent_light(lit.xz, tiles, sun);
    vec3 centre = lit + depth / bent.y * bent;                                      // :157
    float sum = 0.0;
    for (int i = -1; i <= 1; ++i) {
        for (int j = -1; j <= 1; ++j) {
            vec3 beside = lit + apart * vec3(float(i), 0.0, float(j));              // :170
            bent = water_bent_light(beside.xz, tiles, sun);
            sum += distance(centre, beside + depth / bent.y * bent) / length(vec3(apart)); // :177-179
        }
    }
    return u_water_caustic_curve.x + u_water_caustic_curve.y                        // :184
         * pow(u_water_caustic_curve.z - min(sum / 9.0, 1.0), u_water_caustic_curve.w);
}

#endif
const float M_PI = 3.14159265359;

// 2nd-order Spherical Harmonics irradiance from active Blender 5.3 Studio World (Y-up)
vec3 world_irradiance(vec3 n) {
    return u_sh[0]
         + u_sh[1] * n.y
         + u_sh[2] * n.z
         + u_sh[3] * n.x
         + u_sh[4] * (n.x * n.z)
         + u_sh[5] * (n.y * n.z)
         + u_sh[6] * (3.0 * n.y * n.y - 1.0)
         + u_sh[7] * (n.x * n.y)
         + u_sh[8] * (n.x * n.x - n.z * n.z);
}

// The game's sky radiance along a direction (its sky cube / atmosphere,
// game_lighting env_from_hemisphere).
vec3 game_env(vec3 r) {
    return max(u_env[0] + u_env[1] * r.y + u_env[2] * (3.0 * r.y * r.y - 1.0), vec3(0.0));
}

// functions_pbr_lighting.fxh D_GGX / Vis_Schlick / Fresnel_Schlick_Spherical
// (identical in Anno 1800 and Anno 117).
float engine_d_ggx(float ndh, float roughness) {
    roughness = max(0.01, roughness);
    float alpha = roughness * roughness;
    float tmp = alpha / max(0.00000001, ndh * ndh * (alpha * alpha - 1.0) + 1.0);
    return tmp * tmp * (1.0 / M_PI);
}

float engine_g1(float ndw, float k) {
    return 1.0 / (ndw * (1.0 - k) + k);
}

float engine_vis_schlick(float ndl, float ndv, float roughness) {
    float k = roughness + 1.0;
    k = k * k;
    k /= 8.0;
    return engine_g1(ndl, k) * engine_g1(ndv, k);
}

vec3 engine_fresnel_schlick_spherical(float cos_t, vec3 f0) {
    float sphg = pow(2.0, (-5.55473 * cos_t - 6.98316) * cos_t);
    return f0 + (vec3(1.0) - f0) * sphg;
}

// functions_light.fxh: 1800 GetLightRangeIntensity, 117 GetPointLightAttenuation.
float engine_light_attenuation(float range, float falloff, float dist) {
    if (u_anno_mode == 1) {
        float radius = max(0.1, 0.001 * range);
        float r2 = radius * radius;
        float d2 = dist * dist;
        float intensity = 2.0 / (r2 + d2 + dist * sqrt(d2 + r2));
        float to_zero = clamp(1.0 - (dist / range) * (dist / range), 0.0, 1.0);
        return intensity * to_zero;
    }
    float intensity = (range - dist) / max(range, 1e-6);
    return pow(abs(intensity), falloff);
}

// functions_pbr_lighting.fxh GetAnalyticalLighting:
// 1800 (line 292): diffuse = PI x diffuseColor x radiance x max(0.0001, N.L)
//   x ambientOcclusion; specular = (F x radiance) x (PI/4) D Vis N.L.
// 117 (functions_lighting_base.fxh GetAnalyticalDiffuse /
//   GetAnalyticalSpecularGGX): diffuse = radiance x diffuseColor x
//   clamp(N.L, 0, 1) x ambientOcclusion; same GGX specular term.
vec3 engine_analytical_lighting(vec3 n, vec3 l, vec3 v, vec3 radiance,
                                vec3 diffuse_color, vec3 specular_color,
                                float ao, float roughness, bool is_117) {
    vec3 h = normalize(v + l);
    float vdot_h = max(0.0001, dot(v, h));
    float ndot_v = max(0.0001, dot(n, v));
    float ndot_l_spec = max(0.0001, dot(n, l));
    float ndot_h = max(0.0001, dot(n, h));
    float d = engine_d_ggx(ndot_h, roughness);
    float vis = engine_vis_schlick(ndot_l_spec, ndot_v, roughness);
    vec3 f = engine_fresnel_schlick_spherical(vdot_h, specular_color);
    vec3 specular = (f * radiance) * ((M_PI / 4.0) * d * vis * ndot_l_spec) * g_spec_scale;
    vec3 diffuse;
    if (is_117) {
        diffuse = radiance * diffuse_color * clamp(dot(n, l), 0.0, 1.0) * ao;
    } else {
        diffuse = M_PI * diffuse_color * radiance * ndot_l_spec * ao;
    }
    return diffuse + specular;
}

vec3 fresnel_schlick_roughness(float cos_t, vec3 f0, float roughness) {
    return f0 + (max(vec3(1.0 - roughness), f0) - f0)
              * pow(clamp(1.0 - cos_t, 0.0, 1.0), 5.0);
}

vec3 engine_specular_ggx(vec3 n, vec3 l, vec3 v, vec3 radiance,
                         vec3 specular_color, float roughness) {
    vec3 h = normalize(v + l);
    float vdot_h = max(0.0001, dot(v, h));
    float ndot_v = max(0.0001, dot(n, v));
    float ndot_l = max(0.0001, dot(n, l));
    float ndot_h = max(0.0001, dot(n, h));
    float d = engine_d_ggx(ndot_h, roughness);
    float vis = engine_vis_schlick(ndot_l, ndot_v, roughness);
    vec3 f = engine_fresnel_schlick_spherical(vdot_h, specular_color);
    return (f * radiance) * ((M_PI / 4.0) * d * vis * ndot_l);
}

// functions_lighting_base.fxh GetPointLighting / GetSpotLighting.
vec3 eval_anno_point_lights(vec3 p, vec3 n, vec3 v_world, vec3 diffuse_color,
                            vec3 specular_color, float roughness) {
    vec3 acc = vec3(0.0);
    ivec2 cell = lamp_cell(p);
    for (int i = 0; i < u_lamp_loose + cell.y; ++i) {
        int at = 4 * (i < u_lamp_loose ? i : listed_lamp(cell.x + i - u_lamp_loose));
        vec4 place = u_lamp[at];
        vec3 to_l = place.xyz - p;
        float dist = length(to_l);
        float range = place.w;
        if (range <= 0.0 || dist > range) continue;
        vec4 glow = u_lamp[at + 1];
        float intensity = engine_light_attenuation(range, glow.w, dist);
        vec3 ld = to_l / max(dist, 1e-6);
        float cone = u_lamp[at + 3].x;   // Delta = 1/(Theta - Phi)
        if (cone > 0.0) {
            vec4 aim = u_lamp[at + 2];
            float spot_factor = clamp((dot(ld, aim.xyz) - aim.w) * cone, 0.0, 1.0);
            if (spot_factor <= 0.0) continue;
            intensity *= spot_factor * spot_factor;
        }
        if (intensity <= 0.0) continue;
        vec3 light_color = intensity * glow.rgb;
        acc += engine_analytical_lighting(n, ld, v_world, light_color,
                                          diffuse_color, specular_color, 1.0,
                                          roughness, u_anno_mode == 1);
    }
    return acc;
}

@CLOUDS@
@SUN_SHADOW@
@PROBE_BOUNCE@
// Split-sum environment BRDF, Karis' analytic fit (UE4 mobile): the share
// of the environment a surface reflects for its f0, roughness and view angle.
vec3 env_brdf(vec3 f0, float roughness, float ndv) {
    const vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022);
    const vec4 c1 = vec4(1.0, 0.0425, 1.04, -0.04);
    vec4 r = roughness * c0 + c1;
    float a004 = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
    vec2 ab = vec2(-1.04, 1.04) * a004 + r.zw;
    return f0 * ab.x + ab.y;
}

vec3 ggx_specular(vec3 n, vec3 l, vec3 v, float roughness, vec3 f0) {
    roughness = max(roughness, 0.01);  // D_GGX clamp, functions_pbr_lighting.fxh
    vec3 h = normalize(l + v);
    float ndoth = max(dot(n, h), 0.0);
    float ndotv = max(dot(n, v), 0.001);
    float ndotl = max(dot(n, l), 0.0);
    float vdoth = max(dot(v, h), 0.0);
    float a = roughness * roughness;
    float a2 = a * a;
    float denom = ndoth * ndoth * (a2 - 1.0) + 1.0;
    float d = a2 / max(M_PI * denom * denom, 1e-5);
    float k = (roughness + 1.0) * (roughness + 1.0) * 0.125;
    float gv = ndotv / (ndotv * (1.0 - k) + k);
    float gl = ndotl / (ndotl * (1.0 - k) + k);
    vec3 f = f0 + (vec3(1.0) - f0) * pow(1.0 - vdoth, 5.0);
    return (d * gv * gl) / max(4.0 * ndotv * ndotl, 1e-4) * ndotl * f;
}

vec2 height_uv(vec2 st) {
    return u_parallax_wrap == 1 ? st : clamp(st, vec2(0.0), vec2(1.0));
}

// model_common.fxh TangentMatrix (Morten S. Mikkelsen surface-gradient
// tangent frame), ported from Anno 117/1800 model_common.fxh:424-460.
mat3 tangent_frame(vec3 n, vec3 pos, vec2 uv) {
    vec2 dSTdx = dFdx(uv);
    vec2 dSTdy = dFdy(uv);
    float det = dot(dSTdx, vec2(dSTdy.y, -dSTdy.x));
    float signDet = det < 0.0 ? -1.0 : 1.0;
    vec3 nrmBaseNormal = normalize(n);
    vec3 dPdx = dFdx(pos);
    vec3 dPdy = dFdy(pos);
    vec3 sigmaX = dPdx - dot(dPdx, nrmBaseNormal) * nrmBaseNormal;
    vec3 sigmaY = dPdy - dot(dPdy, nrmBaseNormal) * nrmBaseNormal;
    vec2 invC0 = signDet * vec2(dSTdy.y, -dSTdx.y);
    vec3 vT = sigmaX * invC0.x + sigmaY * invC0.y;
    if (dot(vT, vT) > 1e-20) {
        vT = normalize(vT);
    } else {
        vec3 up = abs(nrmBaseNormal.y) < 0.99 ? vec3(0.0, 1.0, 0.0)
                                              : vec3(1.0, 0.0, 0.0);
        vT = normalize(cross(up, nrmBaseNormal));
    }
    vec3 vB = signDet * cross(nrmBaseNormal, vT);
    return mat3(vT, vB, nrmBaseNormal);
}

// World direction -> the tangent space parallax steps in. decal_pbr.fx takes
// it in the decal's own frame (untransformed UVs), then applies
// ApplyUVTransformToDirectionTS; the other shaders use the frame as it is.
// Aspect scales ViewTS.y before that transform, LightTS.y after it.
vec3 parallax_direction(vec3 dir_ws, mat3 tbn, bool is_light) {
    if (u_uv_direction_on == 0) return dir_ws * tbn;
    mat2 uv_matrix = transpose(mat2(u_uv_direction.xy, u_uv_direction.zw));
    vec3 dir_ts = dir_ws * tangent_frame(tbn[2], v_world, inverse(uv_matrix) * v_uv);
    if (!is_light) dir_ts.y *= u_decal_aspect;
    dir_ts.xy = uv_matrix * dir_ts.xy;
    if (is_light) dir_ts.y *= u_decal_aspect;
    return dir_ts;
}

@TONEMAP@
#ifdef GROUND
#else
@WINDOW_UNIFORMS@
#endif
#ifdef STONE
@STONE_UNIFORMS@
#endif
in float v_opacity;
uniform vec2 u_dither;       // DitheredClip's pattern (functions.fxh)
@GHOST@
flat in vec4 v_place_dye;               // model_places
flat in vec3 v_place_dye2;
@HOLE@
void main() {
    // A faded piece of the exploded view; clicks go through it.
    if (u_pick == 1 ? v_ghost > 0.5 || other_chunk() : ghosted()) discard;
    if (beside_hole(v_world) < 0.0) discard;
    // The hologram build-up; lines like the markers are no part of the model.
    if ((u_flat < 0.0 || u_slice_edge > 0.0) && not_yet(v_world)) discard;
    if (u_mode == 2 && u_flat < 0.0 && still_scan(v_world)) discard;
    // A half shown mesh is dithered; a decal blends by its alpha instead.
    if (u_kind != 3 && v_opacity < 1.0 && v_opacity < fract(dot(gl_FragCoord.xy, u_dither))) discard;
    water_mark = vec4(0.0, 0.0, 0.0, u_kind == 1 ? 1.0 : 0.0);
    vec3 v_home = v_world - v_apart;
    if (in_terrain_cutout(v_home)) discard;
    // model_common.fxh:820-834: normal-map-free geometric normal and the
    // tangent frame (screen-space derivatives), built before any texture
    // sampling so the parallax UV offset applies to the whole material.
    vec3 geometric = normalize(cross(dFdx(v_world), dFdy(v_world)));
    if (dot(v_normal, v_normal) > 0.25) {
        vec3 smooth_n = normalize(v_normal);
        if (u_normal_flip == 0)
            geometric = dot(smooth_n, geometric) < 0.0 ? -smooth_n : smooth_n;
        else
            geometric = u_normal_flip == 2 && !gl_FrontFacing ? -smooth_n : smooth_n;
    }
    mat3 tbn = tangent_frame(geometric, v_world, v_uv);
    vec2 uv = v_uv;
    float self_shadow = 1.0;    // the parallax mapping's, then a window's
    if (u_has_parallax == 1) {
        // model_pbr.fx:76-105 + functions_parallax.fxh ParallaxOcclusionMapping.
        // Camera distance fade, then cParallaxScale. 1800 fades over 16
        // units up to 60; 117 writes 60 - dist / 16. Both games fade decals
        // by instance data the viewer does not have (UNKNOWN): 1800's rule.
        vec3 to_cam_ws = normalize(transpose(mat3(u_view)) * normalize(v_view_dir));
        vec3 to_cam_ts = normalize(parallax_direction(to_cam_ws, tbn, false));
        float fade = u_parallax_wrap == 1 && u_uv_direction_on == 0
            ? u_parallax_fade.x - length(v_pos) / u_parallax_fade.y
            : (u_parallax_fade.x - length(v_pos)) / u_parallax_fade.y;
        float pscale = clamp(fade, 0.0, 1.0) * u_parallax_scale;
        if (pscale > 0.0 && abs(to_cam_ts.z) > 1e-4) {
            // Engine ViewTS = point - camera, expressed in tangent space.
            vec3 viewTS = -to_cam_ts;
            float samples = u_parallax_samples.y * pscale;
            if (u_parallax_wrap == 1) samples = max(u_parallax_samples.y, samples);
            float viewFactor = max(-viewTS.z, 0.0);
            viewFactor *= viewFactor;
            int numSamples = int(mix(samples, u_parallax_samples.x, viewFactor));
            float stepSize = 1.0 / float(max(1, numSamples));
            vec2 maxOffset = (-viewTS.xy / viewTS.z) * (pscale * 0.01);
            float curHeight = 1.0;
            float curHeightSample = 1.0;
            float lastHeightSample = 1.0;
            vec2 curOffset = -maxOffset * 0.5;
            vec2 lastOffset = curOffset;
            vec2 uv_dx = dFdx(v_uv);
            vec2 uv_dy = dFdy(v_uv);
            int curSample = 0;
            while (curSample < numSamples) {
                curHeightSample = textureGrad(
                    u_height_fade, height_uv(v_uv + curOffset),
                    uv_dx, uv_dy).r;
                if (curHeightSample > curHeight) {
                    float delta1 = curHeightSample - curHeight;
                    float delta2 = (curHeight + stepSize) - lastHeightSample;
                    float ratio = delta1 / max(delta1 + delta2, 1e-6);
                    curOffset = mix(curOffset, lastOffset, ratio);
                    break;
                }
                lastOffset = curOffset;
                lastHeightSample = curHeightSample;
                curHeight -= stepSize;
                curOffset += stepSize * maxOffset;
                ++curSample;
            }
            uv = v_uv + curOffset;
            if (u_parallax_self_shadow == 1) {
                // model_pbr.fx:89-100 + functions_parallax.fxh
                // ParallaxSelfShadowing (lightWS = -cLgtDirection = sun_dir).
                vec3 light_src = normalize(u_sun_dir);
                vec3 light_ts = parallax_direction(light_src, tbn, true);
                light_ts.z = max(light_ts.z * 0.5, 0.3);
                light_ts = normalize(light_ts);
                if (light_ts.z > 0.0) {
                    float ssSamples = u_parallax_samples.w * pscale;
                    if (u_parallax_wrap == 1) ssSamples = min(u_parallax_samples.w, ssSamples);
                    float ssFactor = light_ts.z * light_ts.z;
                    int ssN = max(1, int(mix(ssSamples, u_parallax_samples.z, ssFactor)));
                    float ssHeight = textureGrad(
                        u_height_fade, height_uv(uv),
                        uv_dx, uv_dy).r;
                    float ssRange = 1.0 - ssHeight;
                    float ssStep = ssRange / float(ssN);
                    vec2 ssTexStep = (light_ts.xy / light_ts.z)
                                   * (pscale * 0.01) / float(ssN);
                    vec2 ssCoord = uv + ssTexStep;
                    float ssCur = ssHeight + ssStep;
                    float ss = 0.0;
                    for (int i = 0; i < ssN; ++i) {
                        float sampleH = textureGrad(
                            u_height_fade, height_uv(ssCoord),
                            uv_dx, uv_dy).r;
                        if (sampleH > ssCur) {
                            float newSS = (sampleH - ssCur)
                                        * (1.0 - float(i + 1) / float(ssN));
                            ss = max(ss, newSS);
                        }
                        ssCur += ssStep;
                        ssCoord += ssTexStep;
                    }
                    ss = 1.0 - ss * 6.0;
                    ss *= ss * ss;
                    self_shadow = clamp(ss, 0.0, 1.0);
                }
            }
        }
    }
    // 117 model_common.fxh GetDiffuseColor: smaller gradients, sharper mip level.
    vec4 tex = u_color_detail == 1.0 ? texture(u_tex, uv)
        : textureGrad(u_tex, uv, dFdx(v_uv) * u_color_detail, dFdy(v_uv) * u_color_detail);
    vec4 c = tex * u_factor;
    if (g_rim > 0.0)            // where it broke its inside shows: raw, pale and uneven
        c.rgb = mix(c.rgb, vec3(0.42, 0.37, 0.31) * (0.75 + 0.35 * sin(dot(v_in_cells,
            vec3(83.0, 71.0, 97.0)))), 0.8 * g_rim);
    if (u_cam_dep_alpha == 1 && v_color_leaf > 0.0) {
        // functions_vegetation.fxh:28 ComputeCameraAngleDependentAlpha:
        // hide foliage triangles seen almost edge-on; the subtrahend scales
        // with the C4b R leaf mask (trunk 0 is never affected).
        vec3 cam_vec = u_proj[3][3] > 0.5 ? normalize(v_view_dir) : normalize(-v_pos);
        vec3 fn_vec = cross(dFdx(v_pos), dFdy(v_pos));
        float fn_len = length(fn_vec);
        float ndotv = fn_len > 1e-12 ? abs(dot(fn_vec / fn_len, cam_vec)) : 1.0;
        // LinearStep(0.30, 0.10, ndotv): 1 at <= 0.10, 0 at >= 0.30.
        float cam_dep = clamp((ndotv - 0.30) / (0.10 - 0.30), 0.0, 1.0)
                      * v_color_leaf;
        c.a = max(0.0, c.a - cam_dep);
    }
    if (u_edge_alpha.x > 0.0 && u_mode == 1 && v_color_leaf > 0.0) {
        // prop_plant.fx:573: AlphaTest(alpha * ComputeCameraAngleDependentAlpha, ref * 0.25).
        vec3 to_eye = u_proj[3][3] > 0.5 ? normalize(v_view_dir) : normalize(-v_pos);
        vec3 face = cross(dFdx(v_pos), dFdy(v_pos));
        float edge = abs(dot(face, to_eye)) / max(length(face), 1e-20);
        if (c.a * pow(edge, u_edge_alpha.y * v_color_leaf) < u_edge_alpha.x) discard;
    }
    if (u_pick == 1) {
        if (u_mode == 1 && c.a < u_alpha_cutoff) discard;
        if (u_mode == 2 && u_kind != 1 && c.a < 0.02) discard;
        frag = vec4(u_pick_color.rg, float(v_piece & 255) / 255.0, float(v_piece >> 8) / 255.0);
        return;
    }
    if (u_flat >= 0.0) {
        if (u_slice_edge > 0.0 && u_scan.z > 0.0) {
            if (u_mode == 1 && c.a < u_alpha_cutoff) discard;
            frag = hologram(v_world, c.rgb, normalize(v_normal),
                            normalize(transpose(mat3(u_view)) * normalize(v_view_dir)));
            water_mark = vec4(0.0);
            if (max(frag.r, max(frag.g, frag.b)) < 0.002) discard;
            if (u_linear_out == 1) frag = scene_light(frag);
            if (u_mode == 2 && u_kind != 1) {       // the soft edges of the ground stay
                float fade = u_has_alpha_fade == 0 ? 1.0 : texture(u_alpha_fade, uv).g;
                frag *= clamp(c.a * fade, 0.0, 1.0) * (u_kind == 3 ? v_opacity : 1.0);
            }
            return;
        }
        if (u_slice_edge > 0.0) {
            float inside = min(dot(u_slice, vec4(v_world, 1.0)), beside_hole(v_world));
            float pixel = fwidth(inside);
            if (u_mode == 1 && c.a < u_alpha_cutoff) discard;
            if (u_burn.z > 0.0) {
                frag = burning(v_world, c.rgb, inside, pixel);
                if (frag == vec4(0.0)) discard;         // most of the picture
                if (u_linear_out == 1) frag = scene_light(frag);
                return;
            }
            if (inside > u_slice_edge * pixel) discard;
        }
        frag = vec4(u_flat_color, 1.0);
        return;
    }
    if (u_mode == 1 && c.a < u_alpha_cutoff) discard;
    if (u_mode == 1 && u_soft_alpha.y > 0.0) {
        // functions.fxh:824 SoftwareAlphaToCoverage of lerp(cAlphaRef, alpha, 2) within 0 to 1.
        float shown = clamp(mix(u_soft_alpha.x, c.a, u_soft_alpha.y), 0.0, 1.0);
        if (shown <= 0.0) discard;
#if defined(GL_ARB_sample_shading)
        int covered = 0;
        for (int i = 0; i < gl_NumSamples; ++i) {
            if (shown > float(i) / float(gl_NumSamples)) covered |= 1 << i;
        }
        gl_SampleMask[0] &= covered;    // ghosted() has set it
#endif
    }
    if (u_face_orient == 1) {
        // Blender's Face Orientation overlay: the side the triangle winding
        // faces is blue, its back is red.  Shade lightly so shape still reads.
        vec3 n = normalize(v_normal);
        float shade = 0.55 + 0.45 * abs(dot(n, normalize(v_view_dir)));
        vec3 base = u_kind == 3 ? vec3(0.42)        // a flat floor or decal: seen from both sides
            : gl_FrontFacing ? vec3(0.19, 0.33, 0.83) : vec3(0.85, 0.16, 0.16);
        frag = vec4(base * shade, 1.0);
        return;
    }

    // 117 MATERIAL_BLEND_ENABLED (model_common.fxh:670-681,
    // functions_pbr.fxh GetMaterialBlendFactor): VertexColor.a plus
    // cMaterialBlendModifier, optionally sharpened by 1 - cHeightMap.r.
    float material_blend_factor = 0.0;
    if (u_material_blend == 1) {
        material_blend_factor = clamp(v_color_alpha + u_material_blend_modifier,
                                      0.0, 1.0);
        if (u_material_blend_height == 1) {
            float height_sample = 1.0 - clamp(texture(u_height_fade, uv).r, 0.0, 1.0);
            material_blend_factor = clamp(
                4.0 * (height_sample - 1.0) + 5.0 * material_blend_factor,
                0.0, 1.0);
        }
    }

    // Decode sRGB albedo to linear light space (matching Blender EEVEE), then
    // tint: model_common.fxh:325/385 and prop_plant.fx multiply cDiffuseColor
    // (u_factor) after GammaToLinear, as glTF's baseColorFactor is linear too.
    vec3 tint = v_wind_tint.a > 0.0 ? u_factor.rgb * v_wind_tint.rgb : vec3(1.0);
    vec3 raw_diffuse = pow(max(tex.rgb, vec3(0.0)), vec3(2.2));
    if (u_material_blend == 1) {
        vec3 second_diffuse = pow(max(texture(u_second_diffuse, uv).rgb,
                                      vec3(0.0)), vec3(2.2));
        raw_diffuse = mix(raw_diffuse, second_diffuse, material_blend_factor);
    }
    vec3 albedo = raw_diffuse * tint * v_wind_boost;
#ifdef STONE
@STONE_COLOUR@
#endif
    // model_common.fxh:466: Glow.rgb is the raw linear diffuse (before
    // cDiffuseColor; dye still tints it at :552), multiplied by cEmissiveColor.
    vec3 glow_color = raw_diffuse;

    // SPLAT_MAP_ENABLED grounds (model_common.fxh GetSplatMapShading): up to
    // four tiled textures blended by the splat map's RGBA, the weights sharpened
    // by each texture's alpha; cSplatMixAlbedo uses the model's diffuse as a
    // grey tint instead of replacing it.  The engine linearises every colour
    // texture in the shader (defines.fxh MANUAL_SRGB_TEXTURE_CONVERSION_IN_SHADER,
    // pow 2.2 on RGB, alpha raw), so the tint is 2 x the *linear* diffuse red.
#ifdef GROUND
    bool has_splat_map = false;
    vec3 splat_normal_ts = vec3(0.0, 0.0, 1.0);
    float splat_gloss = 0.0;
    if (u_has_splat == 1) {
        vec4 weights = clamp(texture(u_splat_map, uv), 0.0, 1.0) * u_splat_enabled;
        vec2 tile_uv = u_splat_world == 1 ? v_home.xz * vec2(1.0, -1.0) : uv;
        vec4 layer_r = texture(u_splat_r, tile_uv * u_splat_tiling.x);
        vec4 layer_g = texture(u_splat_g, tile_uv * u_splat_tiling.y);
        vec4 layer_b = texture(u_splat_b, tile_uv * u_splat_tiling.z);
        vec4 layer_a = texture(u_splat_a, tile_uv * u_splat_tiling.w);
        vec4 sharpness = max(vec4(layer_r.a, layer_g.a, layer_b.a, layer_a.a), vec4(0.1));
        weights = pow(weights, 8.0 * sharpness);
        float total = weights.r + weights.g + weights.b + weights.a;
        vec3 splat_albedo = vec3(0.3);
        if (total > 0.0001) {
            splat_albedo = (pow(layer_r.rgb, vec3(2.2)) * weights.r
                          + pow(layer_g.rgb, vec3(2.2)) * weights.g
                          + pow(layer_b.rgb, vec3(2.2)) * weights.b
                          + pow(layer_a.rgb, vec3(2.2)) * weights.a) / total;
        }
        albedo = u_splat_mix == 1
            ? clamp(splat_albedo * (2.0 * albedo.r), 0.0, 1.0)
            : splat_albedo;
        // GetSplatMapShading normals: each layer's normal map (XY in RG,
        // Z rebuilt, gloss in alpha) weighted by the sharpened weights;
        // world-tiled splats are sampled with V flipped and flip normal.y
        // back (:1343-1348).
        vec3 n_acc = vec3(0.0);
        float g_acc = 0.0;
        if (u_splat_normal_enabled.x > 0.5) {
            vec4 nr = texture(u_splat_n_r, tile_uv * u_splat_tiling.x);
            vec3 n = vec3(nr.rg * 2.0 - 1.0, 0.0);
            n.z = sqrt(max(0.0, 1.0 - dot(n.xy, n.xy)));
            n_acc += n * weights.r; g_acc += nr.a * weights.r;
        } else { n_acc += vec3(0.0, 0.0, 1.0) * weights.r; }
        if (u_splat_normal_enabled.y > 0.5) {
            vec4 ng = texture(u_splat_n_g, tile_uv * u_splat_tiling.y);
            vec3 n = vec3(ng.rg * 2.0 - 1.0, 0.0);
            n.z = sqrt(max(0.0, 1.0 - dot(n.xy, n.xy)));
            n_acc += n * weights.g; g_acc += ng.a * weights.g;
        } else { n_acc += vec3(0.0, 0.0, 1.0) * weights.g; }
        if (u_splat_normal_enabled.z > 0.5) {
            vec4 nb = texture(u_splat_n_b, tile_uv * u_splat_tiling.z);
            vec3 n = vec3(nb.rg * 2.0 - 1.0, 0.0);
            n.z = sqrt(max(0.0, 1.0 - dot(n.xy, n.xy)));
            n_acc += n * weights.b; g_acc += nb.a * weights.b;
        } else { n_acc += vec3(0.0, 0.0, 1.0) * weights.b; }
        if (u_splat_normal_enabled.w > 0.5) {
            vec4 na = texture(u_splat_n_a, tile_uv * u_splat_tiling.w);
            vec3 n = vec3(na.rg * 2.0 - 1.0, 0.0);
            n.z = sqrt(max(0.0, 1.0 - dot(n.xy, n.xy)));
            n_acc += n * weights.a; g_acc += na.a * weights.a;
        } else { n_acc += vec3(0.0, 0.0, 1.0) * weights.a; }
        if (total > 0.0001) {
            splat_normal_ts = n_acc / total;
            splat_gloss = g_acc / total;
            if (u_splat_world == 1) {
                splat_normal_ts.y = -splat_normal_ts.y;
            }
            has_splat_map = true;
        }
    }
#endif
    if (u_debug_albedo == 1) {
        // ANNO_VIEWER_DEBUG=splat-albedo: unlit splat albedo (sRGB), every
        // other material dropped, to measure against a reference from game data.
        if (u_has_splat == 0) discard;
        frag = vec4(pow(clamp(albedo, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
        return;
    }

    // MULTI_DYE_ENABLED (117 skin, hair, cloth; model_common.fxh): the object
    // colour lerps toward one raw palette colour by the mask and multiplies the
    // linear albedo.  One channel uses mask R and palette row 0; two channels
    // take the larger of R and G, and its row (ties go to row 1).
    if (u_has_dye == 2) {
        vec2 dye_rg = clamp(texture(u_dye_map, uv).rg, 0.0, 1.0);
        bool second = u_dye_channels >= 2 && !(dye_rg.r > dye_rg.g);
        vec3 palette = second ? u_dye2 : u_dye;
        if (v_place_dye.w > 0.5) palette = second ? v_place_dye2 : v_place_dye.rgb;
        float coverage = u_dye_channels >= 2 ? max(dye_rg.r, dye_rg.g) : dye_rg.r;
        vec3 dye_tint = mix(vec3(1.0), palette, coverage);
        albedo *= dye_tint;
        glow_color *= dye_tint;
    }

    // DYE_MASK_ENABLED: the mask's red channel blends the albedo toward the
    // owner's dye colour (red=0 keeps the texture, red=1 takes the colour).
    if (u_has_dye == 1) {
        float dye_mask = clamp(texture(u_dye_map, uv).r, 0.0, 1.0);
        vec3 dye_tint = mix(vec3(1.0), u_dye, dye_mask);
        albedo *= dye_tint;
        glow_color *= dye_tint;
    }

    // Anno material channels (see io_annocfg): normal XY in RG with Z rebuilt,
    // glossiness in the normal alpha, metallic luma and AO alpha in the metal map.
    // Material blending lerps both normal maps before glow / gloss / normal
    // decode (model_common.fxh:799-806).
    vec3 normal_ts = vec3(0.0, 0.0, 1.0);
    float gloss = u_gloss;
    vec4 normal_sample = vec4(0.5, 1.0, 0.5, 1.0);
    if (u_has_normal == 1) {
        vec4 ntex = texture(u_normal_map, uv);
        if (u_material_blend == 1 && u_material_blend_normal == 1) {
            ntex = mix(ntex, texture(u_second_normal, uv), material_blend_factor);
        }
        normal_sample = ntex;
        vec2 xy = ntex.rg * 2.0 - 1.0;
        float z = sqrt(max(0.0, 1.0 - dot(xy, xy)));
        normal_ts = vec3(xy, z);
        if (u_normal_alpha_gloss == 1) {
            gloss = ntex.a;
        }
    }
    // model_common.fxh:436-472 + functions_lighting_base.fxh:178: the day glow
    // mask (normal-map blue, BC7-fixed) lowers the lit base colour and is
    // added back as emission below.
    float glow_amount = 0.0;
    if (u_has_glow == 1) {
        if (u_has_normal == 1 && u_material_blend == 1 && u_material_blend_normal == 1) {
            // FixBC7GlowArtifacts on the blended normal's blue channel.
            float raw_glow = clamp(normal_sample.b, 0.0, 1.0);
            if (raw_glow < 0.35) {
                raw_glow = (raw_glow / 0.35) * (raw_glow / 0.35) * 0.35;
            }
            glow_amount = raw_glow;
        } else {
            glow_amount = clamp(texture(u_glow_map, uv).r, 0.0, 1.0);
        }
    }
    // 117's deferred G-buffer stores Albedo (texture x cDiffuseColor x
    // object/dye colour) and adds it as self-illumination; 1800 multiplies
    // the raw linear diffuse (dye-tinted) by the linear cEmissiveColor.
    float window_night = 1.0;
#ifdef GROUND
#else
@WINDOW_ROOM@
#endif
    vec3 glow_base = albedo;
    albedo *= (1.0 - glow_amount);
#ifdef GROUND
    if (has_splat_map) {
        // FixSplatMapNormal (:1353-1372) + normal combination (:844-854).
        if (u_splat_world == 1) {
            vec3 sn_ws = vec3(splat_normal_ts.x, splat_normal_ts.z,
                              splat_normal_ts.y);
            sn_ws = normalize(vec3(sn_ws.x + geometric.x,
                                   sn_ws.y * geometric.y,
                                   sn_ws.z + geometric.z));
            splat_normal_ts = vec3(dot(sn_ws, tbn[0]),
                                   dot(sn_ws, tbn[1]),
                                   dot(sn_ws, tbn[2]));
        }
        if (u_splat_mix_normal == 1) {
            normal_ts = normalize(vec3(splat_normal_ts.xy + normal_ts.xy,
                                       splat_normal_ts.z * normal_ts.z));
        } else {
            normal_ts = normalize(splat_normal_ts);
        }
        // psBase.Gloss = splatMapGloss (:853).
        gloss = splat_gloss;
    }
#endif
    // model_common.fxh:859 ApplyUVTransformToNormalTS.
    normal_ts.xy = vec2(dot(u_uv_normal.xy, normal_ts.xy), dot(u_uv_normal.zw, normal_ts.xy));
    vec3 wn = normalize(tbn * normal_ts);
    if (u_ripple_on == 2) {
        // Both games' cloth.fx (cloth_ripples): mapped on the xz-plane from the
        // cloth's own place, moved by cTimer.x; not weakened by the wind.
        vec2 ripple_at = (vec2(v_home.x * v_wind_mirror, v_home.z) - v_wind_centre)
                       * u_ripple_tiling;
        vec2 ripple_way = vec2(u_wind_time, 0.0) * u_ripple_speed;
        vec3 ripple_normal =
            (2.0 * texture(u_wind_ripple, ripple_at + ripple_way * u_ripple_scroll.x).rgb - 1.0)
          * (2.0 * texture(u_wind_ripple, ripple_at + ripple_way * u_ripple_scroll.y).rgb - 1.0);
        wn = normalize(wn + vec3(ripple_normal.x * v_wind_mirror, ripple_normal.y, 0.0)
                          * u_ripple_normal_intensity);
    } else if (u_ripple_on == 1) {
        // functions_environment.fxh ApplyWindRipplesPS (117 windStrength =
        // cCurrWindStrength * VertexColor.a when enabled).  Position is game
        // space: the package root mirrors X.
        float ripple_strength = u_wind.z
            * (u_ripple_vertex_color == 1 ? v_color_alpha : 1.0);
        vec2 ripple_acc = u_wind_way;
        vec3 ripple_pos = vec3(v_home.x * v_wind_mirror, v_home.y, v_home.z);
        vec2 ripple_coord0 = ripple_pos.xz * u_ripple_tiling
                           + u_ripple_speed * -ripple_acc * 0.05;
        vec2 ripple_coord1 = ripple_pos.xz * u_ripple_tiling
                           + u_ripple_speed * -ripple_acc * -0.015;
        vec4 ripple_sample0 = texture(u_wind_ripple, ripple_coord0);
        vec4 ripple_sample1 = texture(u_wind_ripple, ripple_coord1);
        vec3 ripple_normal = (2.0 * ripple_sample0.rgb - 1.0)
                           * (2.0 * ripple_sample1.rgb - 1.0);
        wn.xy += vec2(ripple_normal.x * v_wind_mirror, ripple_normal.y)
                 * u_ripple_normal_intensity
                 * clamp(ripple_strength, 0.0, 1.0);
        wn = normalize(wn);
    }
    gloss = clamp(gloss * u_gloss_factor, 0.0, 1.0);
    // model_common.fxh:536-538 GetMaxGeometryGloss: limit gloss by the
    // curvature of the (normal-map-free) geometric normal so low-poly curved
    // meshes do not get sharper highlights than the geometry can carry.
    vec3 geo_dx = dFdx(geometric);
    vec3 geo_dy = dFdy(geometric);
    // Each game has its own exponent (shader_rules.gloss_exponent); 0: NOT FOUND.
    if (u_geo_gloss_power > 0.0) {
        float bend = clamp(max(dot(geo_dx, geo_dx), dot(geo_dy, geo_dy)), 0.0, 1.0);
        gloss = min(gloss, 1.0 - pow(bend, u_geo_gloss_power));
    }
#ifdef STONE
@STONE_SHAPE@
#endif
    // model_water.fx psDefault, ported for the viewer (u_kind 1). The water
    // shows the scene behind it from a copy (water_behind). Where the copy is
    // empty, or there is none, the frame behind shows through the blend.
    float water_gloss = 0.0;
    float water_foam = 0.0;
    float water_turbidity = 0.0;
    float glass_opacity_value = 0.0;
    float glass_gloss_material = 1.0;
    vec3 water_scatter = u_factor.rgb;   // cDiffuseColor, linear (day)
    vec3 water_inscatter = vec3(0.0);    // 117: per unit of incoming light
    vec3 water_passed = vec3(1.0);       // what the water lets through, per channel
    float water_solid = 0.0;             // how far the solid part covers the water
    float water_alpha = 1.0;
    float water_mask = 1.0;              // the flow map's alpha: how far it bends
    float water_depth_fade = 0.0;
    vec4 water_ground = vec4(0.0);       // what lies behind the water; w 0: nothing
#ifdef WATER
    if (u_kind == 1) {
        // Flow map: two half-phase scrolls cross-faded (GetFlowParameters).
        vec2 flow_vec = vec2(0.0);
        float normal_intensity = u_water_normal_intensity;
        if (u_water_flow == 1) {
            vec4 flow = texture(u_water_flow_map, v_uv);
            flow_vec = -((flow.rg * 2.0 - 1.0) - vec2(1.0 / 255.0));
            normal_intensity *= flow.b;
            water_mask = flow.a;
        }
        vec2 frame_a = v_uv * u_water_tex_scale;
        vec2 frame_b = frame_a;
        float frame_mix = 0.0;
        vec4 sheet = u_water_diffuse == 1 ? vec4(raw_diffuse, tex.a) : vec4(0.0);
        if (u_water_flipbook.x > 0.0) {
            float shown = u_time / max(0.0001, u_water_flipbook.w);
            float frame = mod(floor(shown), u_water_flipbook.z);
            float next = frame + 1.0 >= u_water_flipbook.z ? 0.0 : frame + 1.0;
            vec2 at = v_uv * u_water_flipbook_tiling;
            frame_mix = fract(shown);
            frame_a = flipbook_uv(at, frame);
            frame_b = flipbook_uv(at, next);
            if (u_water_diffuse == 1) {
                vec2 dx = dFdx(at / u_water_flipbook.xy);
                vec2 dy = dFdy(at / u_water_flipbook.xy);
                vec4 a = textureGrad(u_tex, frame_a, dx, dy);
                vec4 b = textureGrad(u_tex, frame_b, dx, dy);
                sheet = mix(vec4(pow(a.rgb, vec3(2.2)), a.a),
                            vec4(pow(b.rgb, vec3(2.2)), b.a), frame_mix);
            }
        }
        water_solid = u_water_alpha_is_water == 1 ? u_water_opaque_alpha : sheet.a;
        water_alpha = u_water_alpha_is_water == 1 ? sheet.a : 1.0;
        float phase = u_time * u_water_flow_speed * BASE_WATER_SPEED * 10.0;
        float ta = fract(phase);
        float tb = fract(phase + 0.5);
        vec2 off_a = ta / 10.0 * flow_vec * u_water_tex_scale;
        vec2 off_b = tb / 10.0 * flow_vec * u_water_tex_scale;
        float weight_a = 1.0 - 2.0 * abs(ta - 0.5);
        float weight_b = 1.0 - 2.0 * abs(tb - 0.5);
        // USE_SMALL_WAVE_TEXTURE: the ocean's small-wave gradients instead of
        // the material normal map, normal = normalize(g.x, 64, g.y) (xzy).
        vec4 n_sample = vec4(0.5, 1.0, 0.5, 1.0);
        if (u_water_small_waves == 1) {
            // 117 model_water.fx:490 lays the waves out in the world (game
            // space: the package root mirrors X), 1800 :469 on the texture.
            vec2 at = u_water_117 == 1 ? vec2(-v_home.x, v_home.z) : v_uv;
            vec2 g = texture(u_water_waves, vec3(at * u_water_small_scale, 0.0)).rg;
            n_sample = vec4(normalize(vec3(g.x, g.y, u_water_wave_height)) * 0.5 + 0.5, 1.0);
            n_sample.xy = clamp(mix(vec2(0.5), n_sample.xy, normal_intensity), 0.0, 1.0);
            vec3 n_ts;
            n_ts.xy = 2.0 * n_sample.rg - 1.0;
            n_ts.z = sqrt(1.0 - clamp(dot(n_ts.xy, n_ts.xy), 0.0, 1.0));
            wn = normalize(tangent_frame(geometric, v_world, v_uv) * n_ts);
        } else if (u_has_normal == 1) {
            n_sample = u_water_flow == 1
                ? texture(u_normal_map, frame_a + off_a) * weight_a
                  + texture(u_normal_map, frame_a + off_b) * weight_b
                : mix(texture(u_normal_map, frame_a), texture(u_normal_map, frame_b), frame_mix);
            n_sample.xy = clamp(mix(vec2(0.5), n_sample.xy, normal_intensity), 0.0, 1.0);
            vec3 n_ts;
            n_ts.xy = 2.0 * n_sample.rg - 1.0;
            n_ts.z = sqrt(1.0 - clamp(dot(n_ts.xy, n_ts.xy), 0.0, 1.0));
            wn = normalize(tangent_frame(geometric, v_world, v_uv) * n_ts);
        } else {
            wn = geometric;
        }
        // 1800 :496-507: the detail map floats on the water, its normal map
        // (gloss in alpha) in place of the water's where it is opaque.
        vec4 detail = vec4(0.0);
        if (u_water_detail == 1) {
            vec4 detail_normal;
            if (u_water_flow == 1) {
                detail = texture(u_water_detail_map, frame_a + off_a) * weight_a
                       + texture(u_water_detail_map, frame_a + off_b) * weight_b;
                detail_normal = texture(u_water_detail_normal, frame_a + off_a) * weight_a
                              + texture(u_water_detail_normal, frame_a + off_b) * weight_b;
            } else {
                detail = texture(u_water_detail_map, frame_a);
                detail_normal = texture(u_water_detail_normal, frame_a);
            }
            detail.rgb = pow(max(detail.rgb, vec3(0.0)), vec3(2.2));
            n_sample = mix(n_sample, detail_normal, detail.a);
            if (u_water_small_waves == 1 || u_has_normal == 1) {
                vec3 n_ts;
                n_ts.xy = 2.0 * n_sample.rg - 1.0;
                n_ts.z = sqrt(1.0 - clamp(dot(n_ts.xy, n_ts.xy), 0.0, 1.0));
                wn = normalize(tangent_frame(geometric, v_world, v_uv) * n_ts);
            }
        }
        if (u_wave_count > 0) {     // a blast of a Show effect: not the game's
            vec2 leans = water_rings(vec2(u_wave_side * v_home.x, v_home.z));
            wn = normalize(wn + vec3(u_wave_side * leans.x, 0.0, leans.y));
        }
        water_gloss = clamp(n_sample.a * u_water_gloss_factor, 0.0, 1.0);
        // Height of the water above what is behind it (ComputeFoam /
        // GetWaterRefraction); no depth means open, deep water.
        float delta_y = 10.0;
        float under_water = 20.0;    // 117: the way light goes, 20 at most
        if (u_water_has_depth == 1) {
            vec2 st = gl_FragCoord.xy / vec2(textureSize(u_water_depth, 0));
            float depth = texture(u_water_depth, st).r;
            if (depth < 1.0) {
                vec4 behind = u_inv_view_proj * vec4(vec3(st, depth) * 2.0 - 1.0, 1.0);
                delta_y = clamp(abs(v_world.y - behind.y / behind.w), 0.0, 10.0);
                under_water = min(distance(behind.xyz / behind.w, v_world), 20.0);
                water_ground = vec4(behind.xyz / behind.w, 1.0);
            }
        }
        float depth_fade = linear_step(0.0, u_water_depth_fade, delta_y);
        water_depth_fade = depth_fade;
        water_turbidity = u_water_depth_amount * depth_fade;
        water_passed = vec3(1.0 - water_turbidity);
        if (u_water_117 == 1) {
            // 117 model_water.fx GetWaterRefraction: absorption and scattering
            // along the way.
            vec3 body = pow(u_factor.rgb, vec3(1.0 / 2.2));
            vec3 absorbed = max(u_water_absorption * (1.0 - body), 0.000001);
            vec3 passed = exp(-under_water * absorbed);
            water_passed = passed;
            water_turbidity = 1.0 - (passed.r + passed.g + passed.b) / 3.0;
            water_inscatter = 0.5 * (0.5 / M_PI) * u_water_scattering * body
                            * (1.0 - passed) / absorbed;
        }
        if (u_water_foam_map == 1) {
            float density = 1.0 - linear_step(0.0, u_water_foam, delta_y);
            // ComputeFoam: 117 uses the texture coordinates, 1800 the world.
            vec2 fuv = u_water_117 == 1 ? v_uv * u_water_tex_scale
                : -v_home.xz * u_water_tex_scale * 0.5;
            vec4 f = u_water_flow == 1
                ? texture(u_water_foam_tex, fuv + off_a, -1.0) * weight_a
                  + texture(u_water_foam_tex, fuv + off_b, -1.0) * weight_b
                : texture(u_water_foam_tex, fuv);
            // cNoiseTex2 (noise01): its green channel picks the foam layer.
            // Laid out in the game's world, which the package root mirrors in X.
            float noise = u_water_noise_map == 1
                ? clamp(texture(u_water_noise_tex,
                                vec2(-v_home.x, v_home.z) * u_water_tex_scale * 0.1
                                + u_time * 0.01).g * 2.0, 0.0, 1.0)
                : 0.5;
            water_foam = clamp(mix(f.g * f.g, f.r * f.r, noise * noise)
                               * density * density * depth_fade * 3.0, 0.0, 1.0);
        }
        // The solid part, the diffuse map and the foam over it, is lit by the
        // PBR path below with gloss capped at 0.85.
        albedo = mix(sheet.rgb, vec3(1.0), water_foam);
        water_solid = clamp(water_solid + water_foam, 0.0, 1.0);
        albedo = mix(albedo, detail.rgb, detail.a);
        water_solid = clamp(water_solid + detail.a, 0.0, 1.0);
        gloss = min(water_gloss, 0.85);
        if (u_water_mask == 1) {
            // model_water.fx psModelWaterSSR (117), psScreenSpaceReflect (1800).
            if (water_alpha < 0.01) discard;
            vec3 step_size = fwidth(v_pos);
            frag = u_water_117 == 1 ? vec4(wn * 0.5 + 0.5, 1.0 - water_gloss)
                                    : vec4(v_pos, step_size.x + step_size.y + step_size.z);
            return;
        }
    } else
#endif
    if (u_kind == 2) {
        // model_glass.fx psGlass: opacity = diffuseSample.a (0 without a
        // diffuse map); albedo = clamp(cDiffuseColor * diffuse, 0, 1);
        // brdfInput.Albedo = lerp(0, albedo, opacity);
        // brdfInput.Gloss = lerp(gloss, 0, opacity).
        // Gloss before opacity: 1800 = clamp(normal.a * cGlossinessFactor, 0, 1)
        // (or factor without a normal map); 117 = clamp((1 + normal.a)
        // * factor, 0, 1) with SHADER_AA_SAMPLES 1 (or factor without one).
        glass_opacity_value = u_factor.a > 0.0 ? clamp(tex.a, 0.0, 1.0) : 0.0;
        albedo = clamp(albedo, 0.0, 1.0) * glass_opacity_value;
        float normal_alpha = u_has_normal == 1
            ? texture(u_normal_map, uv).a : 1.0;
        if (u_anno_mode == 1) {
            glass_gloss_material = u_has_normal == 1
                ? clamp((1.0 + normal_alpha) * u_gloss_factor, 0.0, 1.0)
                : clamp(u_gloss_factor, 0.0, 1.0);
        } else {
            glass_gloss_material = clamp(normal_alpha * u_gloss_factor, 0.0, 1.0);
        }
        gloss = glass_gloss_material * (1.0 - glass_opacity_value);
    }
    // functions_pbr_lighting.fxh D_GGX clamps roughness at 0.01.
    float roughness = clamp(1.0 - gloss, 0.01, 1.0);
    // functions_pbr_lighting.fxh: LinearStep(0, fade, 1 - roughness) on the
    // highlights and the sky reflection; no sky reflection at all when the
    // effect disables it (plants).
    g_spec_scale = u_zero_gloss_fade > 0.0
        ? clamp((1.0 - roughness) / u_zero_gloss_fade, 0.0, 1.0) : 1.0;
    float env_scale = float(u_env_reflection) * g_spec_scale;
    float metallic = u_kind == 1 || u_kind == 2 ? 0.0 : clamp(u_metallic, 0.0, 1.0);
    float texture_ao = 1.0;
    if (u_has_mr == 1) {
        vec4 mr = texture(u_mr_map, uv);
        if (u_mr_packed == 1) {
            metallic = clamp(u_metallic * mr.b, 0.0, 1.0);
            roughness = clamp((1.0 - gloss) * mr.g, 0.01, 1.0);
        } else {
            // functions_pbr.fxh InitPbr: metallic = metallicSample.r, AO =
            // metallicSample.a (both games; no luma average in the shader).
            metallic = clamp(u_metallic * mr.r, 0.0, 1.0);
            texture_ao = mix(1.0, mr.a, u_ao_strength);
        }
    }
    if (u_has_ao == 1) {
        // A real occlusion map (SEPARATE_AO_TEXTURE): InitPbr multiplies the
        // metallic map's AO by separateAOSample.r at full strength.
        texture_ao *= texture(u_ao_map, v_uv).r;
    }
    if (u_kind == 2) {
        // model_glass.fx defines no BRDF_AO and sets BRDF_FLAG_DISABLE_AO.
        texture_ao = 1.0;
    }
    if (u_plant_vertex_ao == 1) {
        // functions_pbr.fxh:215-226 PLANT_VERTEX_AO_ENABLED:
        // vertexAO = clamp(1 - (1 - C4b.a) * cPlantAOIntensity, 0, 1);
        // aoFactor *= vertexAO; albedo *= lerp(1, vertexAO, cPlantAoOnAlbedo).
        float vertex_ao = clamp(1.0 - (1.0 - v_color_alpha) * u_plant_ao_intensity,
                                0.0, 1.0);
        texture_ao *= vertex_ao;
        albedo *= mix(1.0, vertex_ao, u_plant_ao_on_albedo);
    }
    vec3 base_diffuse = albedo * (1.0 - metallic);
    // functions_lighting_base.fxh, both games: the dielectric colour is fixed and
    // no shader reads cSpecularColor; metals use their albedo.
    vec3 f0 = mix(vec3(0.04), albedo, metallic);
    if (u_kind == 2) {
        // model_glass.fx: PbrLighting metallic 0 -> specularColor 0.04.
        f0 = vec3(0.04);
    }

    // World-space normal (+Y up) for world/scene lights, view normal for specular
    vec3 vn = normalize(mat3(u_view) * wn);
    // The real eye direction: a fixed (0,0,1) only holds for the ortho
    // camera and skewed highlights, fresnel and reflections in perspective.
    vec3 v = normalize(v_view_dir);
    vec3 view_world = normalize(transpose(mat3(u_view)) * v);
    // Image-based specular: what the surface mirrors of the studio world,
    // blurred toward the normal as it gets rough. Without it a metal (no
    // diffuse by definition) showed only its key highlight and rendered
    // black: copper bowls, bronze pots, gold trim.
    vec3 refl_pure = normalize(transpose(mat3(u_view)) * reflect(-v, vn));
#ifdef WATER
    if (u_kind == 1 && u_game_light == 2 && u_water_box.w > 0.0) {
        // 1800 functions_pbr_lighting.fxh:104 GetCubemapDirection.
        refl_pure = normalize(ray_in_box(refl_pure, u_water_box.xyz - v_world, u_water_box.w));
    }
#endif
    vec3 refl_world = normalize(mix(refl_pure, wn, roughness * roughness));
    vec3 ibl_spec = world_irradiance(refl_world)
                  * env_brdf(f0, roughness, clamp(abs(dot(vn, v)), 0.0, 1.0))
                  * texture_ao * env_scale;

    vec3 linear_lit;
    if (u_game_light > 0) {
        // The game's own lighting (game_lighting.py), as the shipped model_pbr
        // shaders add it up:
        // 1800 functions_pbr_lighting.fxh GetAmbientLighting / EnvIrradiance +
        //      ComputePbrBRDF + GetAnalyticalLighting (PI diffuse);
        // 117  functions_lighting_base.fxh ComputeAmbientLighting +
        //      functions_pbr_lighting.fxh GetAnalyticalLighting (1x diffuse).
        bool is_117 = u_game_light == 1;
        float large = probe_darkening(v_world - v_apart, (u_probe_use & 8) != 0 ? geometric : wn);
        float ao = game_occlusion(texture_ao, large);
        vec3 irradiance;
        if (is_117) {
            // sky_117.json ambient SH already holds AmbientLightFactor x
            // NoRTAmbientFactor x EvalSH9Cosine / PI.
            irradiance = world_irradiance(wn) * ao;
        } else if (u_env_has_cubes == 1) {
            // EnvIrradiance: prefiltered diffuse cube at LOD 100 x cLgtAmbient x AO.
            irradiance = textureLod(u_env_diffuse, wn, 100.0).rgb
                       * u_lgt_ambient * ao;
        } else {
            // EnvIrradiance without USE_COMPLEX_LIGHTING: (0.30, 0.37, 0.40).
            irradiance = vec3(0.30, 0.37, 0.40) * u_lgt_ambient * ao;
        }
        vec3 sun = normalize(u_sun_dir);
        float ndl_raw = dot(wn, sun);
        float shadow = (ndl_raw > 0.001)
            ? shadow_pcf(v_world, u_shadow_radius) : 0.0;
        // GetShadow: the smaller of shadow map and clouds; bright patches come below.
        vec2 clouds = cloud_shadow(v_world - v_apart);
        shadow = min(shadow, clouds.x);
        // functions_lighting_base.fxh (1800 :994, 117 :1562).
        shadow = min(shadow, self_shadow);
        // :261-263: shadow = min(lerp(1, SampleScreenSpaceShadows, cSSSFactor), shadow).
        if (u_sss_factor > 0.0) {
            shadow = min(shadow, mix(1.0, clamp(
                texelFetch(u_sss, ivec2(gl_FragCoord.xy), 0).r, 0.0, 1.0), u_sss_factor));
        }
        float sun_ao = mix(1.0, ao, u_sun_ao);
        // ComputeDirectionalLighting -> GetAnalyticalLighting with
        // radiance = shadow x cLgtDiffuse (same value for diffuse and specular)
        // and ambientOcclusion = lerp(1, ao, SunAO).
        vec3 sun_lit = engine_analytical_lighting(
            wn, sun, view_world, u_sun_col * shadow * clouds.y,
            base_diffuse, f0, sun_ao, roughness, is_117);
        float ndv = clamp(dot(wn, view_world), 0.0, 1.0);
        // SO = lerp(1, Combine(Combine(1, LSSO), 0.5 + 0.5 ao), SpecOcclusionIntensity).
        float spec_occ = mix(1.0, combined_occlusion(
            probe_reflections(v_world - v_apart, wn, view_world), 0.5 + 0.5 * ao), u_spec_occ);
        vec3 reflections;
        // model_glass.fx defines USER_DEFINED_ENV_BRDF_FUNCTION: the glass
        // reflection is the specular cube times lerp(ambient, 0, roughness)
        // (117: GetAmbientLightDiffuse(N); 1800: cLgtAmbient), without the
        // prefiltered BRDF LUT, and specular occlusion is 1 (BRDF_AO off).
        vec3 glass_ambient = is_117 ? world_irradiance(wn) : u_lgt_ambient;
        vec3 glass_env_factor = mix(glass_ambient, vec3(0.0), roughness);
        if (u_env_has_cubes == 1) {
            // GetSpecularEnvironmentRadiance / SampleSpecular: prefiltered
            // specular cube at mip maxLod*roughness along R, x the
            // cPrefilteredBRDF LUT (nDotV, 1 - roughness).rg.
            vec2 brdf_lut = texture(u_brdf_map,
                                    vec2(ndv, 1.0 - roughness)).rg;
            vec3 spec_cube = textureLod(u_env_specular, refl_pure,
                                        u_env_max_lod * roughness).rgb;
            if (u_kind == 2) {
                reflections = spec_cube * glass_env_factor;
            } else if (is_117) {
                // 117: specOcclusion = lerp(SO, ao, roughness);
                // Fresnel_Schlick_Roughness(nDotV, specColor, roughness).
                float so = mix(spec_occ, ao, roughness);
                vec3 fres = f0 + (max(vec3(1.0 - roughness), f0) - f0)
                          * pow(clamp(1.0 - ndv, 0.0, 1.0), 5.0);
                reflections = spec_cube * so * (fres * brdf_lut.x + brdf_lut.y);
            } else {
                // 1800: cube x (F0 x cLgtAmbient x SO x A + B).
                reflections = spec_cube
                            * (f0 * u_lgt_ambient * spec_occ * brdf_lut.x + brdf_lut.y);
            }
        } else {
            vec3 env_a;
            vec3 env_b;
            if (u_has_brdf_lut == 1) {
                vec2 brdf_lut = texture(u_brdf_map, vec2(ndv, 1.0 - roughness)).rg;
                env_a = vec3(brdf_lut.x);
                env_b = vec3(brdf_lut.y);
            } else {
                env_b = env_brdf(vec3(0.0), roughness, ndv);
                env_a = env_brdf(vec3(1.0), roughness, ndv) - env_b;
            }
            vec3 sky_r = game_env(refl_world);
            if (u_kind == 2) {
                reflections = sky_r * glass_env_factor;
            } else if (is_117) {
                float so = mix(spec_occ, ao, roughness);
                vec3 fres = f0 + (max(vec3(1.0 - roughness), f0) - f0)
                          * pow(clamp(1.0 - ndv, 0.0, 1.0), 5.0);
                reflections = sky_r * so * (fres * env_a + env_b);
            } else {
                reflections = sky_r * (f0 * u_lgt_ambient * spec_occ * env_a + env_b);
            }
        }
        if (u_kind != 2) {
            reflections *= env_scale;
        }
        // model_glass.fx and 1800's model_water.fx:20 set
        // DISABLE_CLUSTERED_SHADING: no local lights.
        bool unlit = u_kind == 2 || (u_kind == 1 && !is_117);
        vec3 anno_lit = unlit ? vec3(0.0) : eval_anno_point_lights(
            v_world, wn, view_world, base_diffuse, f0, roughness);
        linear_lit = base_diffuse * irradiance
                   + probe_bounced(v_world - v_apart, wn, sun, u_sun_col, base_diffuse)
                   + sun_lit
                   + reflections
                   + anno_lit;
    } else {
        // A Blender studio world, split as EEVEE does: the sky, and one sun
        // with a shadow (studio_worlds.py). The second-order fit dips below
        // zero in the darkest directions.
        vec3 sky = max(world_irradiance(wn), vec3(0.0)) * texture_ao;
        vec3 sun = normalize(u_sun_dir);
        float ndl = max(dot(wn, sun), 0.0);
        float shadow = (ndl > 0.001) ? shadow_pcf(v_world, u_shadow_radius) : 0.0;
        // u_sun_col is irradiance / PI; the highlight takes irradiance.
        vec3 spec = ggx_specular(vn, normalize(u_light), v, roughness, f0)
                  * (M_PI * shadow * g_spec_scale);
        vec3 anno_lit = eval_anno_point_lights(
            v_world, wn, view_world, base_diffuse, f0, roughness);
        linear_lit = base_diffuse * (sky + u_sun_col * (ndl * shadow))
                   + spec * u_sun_col
                   + max(ibl_spec, vec3(0.0))
                   + anno_lit;
    }

#ifdef STONE
@STONE_SCATTERING@
#endif
    // functions_lighting_base.fxh:283 / 308: glow = Glow.rgb * Glow.a *
    // cGlowBrightness; the lit base colour was already dimmed by (1 - glow.a).
    if (u_has_glow == 1 || u_has_night_glow == 1) {
        // 117 deferred_shading.fx: brdfInput.Glow = float4(Albedo, Glow)
        // (cEmissiveColor only scales the night-glow mask); 1800 forward:
        // Glow.rgb = raw linear diffuse x cEmissiveColor.
        vec3 glow_rgb = u_anno_mode == 1 ? glow_base : glow_color;
        float glow_factor = glow_amount;
        if (u_has_night_glow == 1) {
            // ApplyNightGlow (117 gbuffer.fxh:301-336, 1800
            // model_common.fxh:474-512): BC7 fix, then 117's G-buffer
            // UserData (mask x grey(emissive)/4, 31 steps), threshold
            // (mask - day^2) x 4, orange tint below day ratio 0.9.
            vec3 night_sample = texture(u_night_glow_map, uv).rgb;
            float night_glow = u_night_glow_channel == 1 ? night_sample.g
                             : (u_night_glow_channel == 2 ? night_sample.b : night_sample.r);
            float threshold = 0.35;
            if (night_glow < threshold) {
                night_glow = (night_glow / threshold) * (night_glow / threshold) * threshold;
            }
            if (u_anno_mode == 1) {
                float grey = 0.2125 * u_emissive.r + 0.7154 * u_emissive.g
                           + 0.0721 * u_emissive.b;
                night_glow *= grey / 4.0 * window_night;
                night_glow = floor(clamp(night_glow, 0.0, 1.0) * 31.0) / 31.0;
            }
            float progress = u_day_ratio * u_day_ratio;
            night_glow = clamp((night_glow - progress) * 4.0, 0.0, 1.0);
            if (night_glow > 0.0) {
                glow_factor += night_glow * u_night_glow_brightness;
                float grey = 0.2125 * glow_rgb.r + 0.7154 * glow_rgb.g
                           + 0.0721 * glow_rgb.b;
                vec3 night_color = grey * vec3(0.9, 0.3, 0.0);
                float keep = clamp((u_day_ratio - 0.9) / 0.1, 0.0, 1.0);
                glow_rgb = mix(night_color, glow_rgb, keep);
            }
        }
        if (u_anno_mode != 1) {
            glow_rgb *= u_emissive;
        }
        linear_lit += glow_rgb * glow_factor * u_glow_brightness;
    }
    float alpha = u_mode == 2 ? c.a : 1.0;
    float facing = clamp(abs(dot(vn, v)), 0.0, 1.0);
#ifdef WATER
    if (u_kind == 1) {
        // model_water.fx psDefault / 117 psModelWater: the water reflection
        // and sun highlight, then the water/non-water composite. Viewer
        // refraction resolves against the framebuffer through alpha.
        vec3 sun = normalize(u_sun_dir);
        float sun_shadow = shadow_pcf(v_world, u_shadow_radius);
        // 1800 model_water.fx: shadowFinal, bright patches light no more than all of it.
        vec2 water_clouds = cloud_shadow(v_world - v_apart);
        sun_shadow = min(min(sun_shadow, water_clouds.x) * water_clouds.y, 1.0);
        float ndv_water = clamp(dot(wn, view_world), 0.0, 1.0);
        vec2 seen = vec2(0.0);
        vec4 behind_water = u_water_has_scene == 1
            ? water_behind(wn, view_world, water_mask, water_depth_fade, seen) : vec4(0.0);
        if (u_water_has_scene == 1 && u_water_small_waves == 1 && u_water_caustic.x > 0.0
                && u_water_small_scale > 0.0 && water_ground.w > 0.0) {
            // 117 :291-314 and :323: caustics where the sun reaches the seen ground.
            float ground_lit = 1.0;
            float ground_depth = texture(u_water_depth, seen).r;
            if (ground_depth < 1.0) {
                vec4 ground = u_inv_view_proj * vec4(vec3(seen, ground_depth) * 2.0 - 1.0, 1.0);
                ground_lit = shadow_pcf(ground.xyz / ground.w, u_shadow_radius);
            }
            vec3 game = vec3(-1.0, 1.0, 1.0);   // the package root mirrors X
            behind_water.rgb *= mix(1.0, water_caustic(v_world * game, water_ground.xyz * game,
                                                       sun * game), ground_lit);
        }
        vec4 mirror_scene = water_mirror(wn, geometric);
        vec3 water_lit_all;      // the water without its solid part
        vec3 water_through;      // its share of the light from behind
        if (u_game_light == 1) {
            // 117 model_water.fx:168: roughness = max(1 - gloss,
            // RemapClamp(viewDist, 3, 20, 0.05, 0.15)); specColor =
            // Fresnel_Schlick_Roughness(nDotV, 0.04, roughness); direct sun
            // = GetAnalyticalSpecularGGX with cLgtDiffuse; reflection =
            // SampleReflection(R, roughness) x (specColor * BRDF.x + BRDF.y).
            float view_dist = length(v_pos);
            float min_rough = mix(0.05, 0.15,
                clamp((view_dist - 3.0) / 17.0, 0.0, 1.0));
            float water_r117 = max(1.0 - water_gloss, min_rough);
            vec3 spec_color = fresnel_schlick_roughness(ndv_water, vec3(0.04),
                                                        water_r117);
            vec3 sun_l = engine_specular_ggx(
                wn, sun, view_world, u_sun_col * sun_shadow,
                spec_color, water_r117);
            vec3 env_117;
            if (u_env_has_cubes == 1) {
                env_117 = textureLod(u_env_specular, refl_pure,
                                     u_env_max_lod * water_r117).rgb;
            } else {
                env_117 = game_env(refl_pure);
            }
            env_117 = mix(env_117, mirror_scene.rgb, mirror_scene.a);   // SampleReflection
            vec2 lut;
            if (u_has_brdf_lut == 1) {
                lut = texture(u_brdf_map, vec2(ndv_water, 1.0 - water_r117)).rg;
            } else {
                vec3 env_b = env_brdf(vec3(0.0), water_r117, ndv_water);
                vec3 env_a = env_brdf(vec3(1.0), water_r117, ndv_water) - env_b;
                lut = vec2(env_a.x, env_b.x);
            }
            vec3 factored = spec_color * lut.x + lut.y;
            vec3 water_lit = sun_l + env_117 * factored;
            vec3 incoming = 0.5 * u_sun_col * sun_shadow + 0.3 * world_irradiance(wn);
            water_through = water_passed * (1.0 - spec_color);
            water_lit_all = water_inscatter * incoming * (1.0 - spec_color) + water_lit;
        } else {
            // 1800 model_water.fx: fresnel = ComputeFresnel(R0,
            // cBaseReflectivity, power 2); reflected = GetAmbientLighting
            // (specColor = fresnel, SO = 1) x max(cDayNight.x, 0.4); two-lobe
            // sun spec on the flattened normal (y x 4) x (0.85,0.95,1) x
            // scattering sun colour.
            float water_fresnel = mix(u_water_reflectivity, 1.0,
                                      pow(1.0 - ndv_water, 2.0));
            float water_r = 1.0 - water_gloss;
            vec3 reflected;
            if (u_game_light == 2) {
                if (u_env_has_cubes == 1) {
                    vec2 lut = texture(u_brdf_map,
                                       vec2(ndv_water, 1.0 - water_r)).rg;
                    vec3 spec_cube = textureLod(u_env_specular, refl_pure,
                                                u_env_max_lod * water_r).rgb;
                    reflected = spec_cube
                              * (vec3(water_fresnel) * u_lgt_ambient * lut.x + lut.y);
                } else {
                    vec2 lut;
                    if (u_has_brdf_lut == 1) {
                        lut = texture(u_brdf_map,
                                      vec2(ndv_water, 1.0 - water_r)).rg;
                    } else {
                        vec3 env_b = env_brdf(vec3(0.0), water_r, ndv_water);
                        vec3 env_a = env_brdf(vec3(1.0), water_r, ndv_water) - env_b;
                        lut = vec2(env_a.x, env_b.x);
                    }
                    reflected = game_env(refl_pure)
                              * (vec3(water_fresnel) * u_lgt_ambient * lut.x + lut.y);
                }
                // functions_pbr_lighting.fxh: the mirrored scene replaces the sky.
                reflected = mix(reflected, mirror_scene.rgb, mirror_scene.a);
                reflected *= max(u_day_ratio, 0.4);
            } else {
                vec3 mirror = normalize(reflect(-view_world, wn));
                reflected = world_irradiance(
                    normalize(mix(mirror, wn, pow(1.0 - water_gloss, 2.0))))
                    * water_fresnel;
                reflected = mix(reflected, mirror_scene.rgb, mirror_scene.a);
            }
            vec3 half_vec = normalize((u_game_light == 2 ? u_water_sun : sun) + view_world);
            float ndh = clamp(dot(normalize(vec3(wn.x, wn.y * 4.0, wn.z)), half_vec), 0.0, 1.0);
            float exp_mix = pow(water_gloss, 8.0);
            float int_mix = pow(water_gloss, 4.0);
            float sun_spec = 10.0 * int_mix * clamp(pow(ndh, mix(1.0, 65536.0, exp_mix)), 0.0, 1.0)
                           + 0.3 * int_mix * clamp(pow(ndh, mix(1.0, 1024.0, exp_mix)), 0.0, 1.0);
            vec3 sun_rgb = vec3(0.85, 0.95, 1.0)
                         * (u_game_light == 2 ? u_scatter_sun
                            : (u_game_light == 1 ? u_spec_col : u_sun_col));
            vec3 water_lit = reflected + sun_spec * sun_rgb * sun_shadow;
            // lerp(lerp(scene, scatter, turbidity), water_lit, fresnel); the
            // scatter colour is darkened at night (:392).
            water_through = water_passed * (1.0 - water_fresnel);
            water_lit_all = water_scatter * max(u_day_ratio, 0.1) * water_turbidity
                          * (1.0 - water_fresnel) + water_lit * water_fresnel;
        }
        vec3 water_all = water_lit_all + water_through * behind_water.rgb;
        float left_open = dot(water_through, vec3(1.0 / 3.0)) * (1.0 - water_solid)
                        * (1.0 - behind_water.a);
        alpha = water_alpha * clamp(1.0 - left_open, 0.0, 1.0);
        linear_lit = mix(water_all, linear_lit, water_solid)
                   * water_alpha / max(alpha, 1e-4);
    } else
#endif
    if (u_kind == 2) {
        // model_glass.fx GlassFresnel: L = -reflect(V, N), H = normalize(V+L)
        // = N, so vDotH = dot(N, V); Fresnel_Schlick(vDotH,
        // cGlassReflectivity) lerped to 0 by roughness (1 - material gloss);
        // alpha = lerp(mean(fresnel), 1, opacity).
        float ndv_glass = clamp(dot(wn, view_world), 0.0, 1.0);
        float fresnel_s = u_glass_reflectivity
            + (1.0 - u_glass_reflectivity) * pow(1.0 - ndv_glass, 5.0);
        float fresnel_alpha = fresnel_s * glass_gloss_material;
        alpha = clamp(mix(fresnel_alpha, 1.0, glass_opacity_value), 0.0, 1.0);
        if (u_game_light == 0) {
            // Studio worlds have no engine PbrLighting for glass: keep the
            // LookDev studio environment reflection contribution.
            linear_lit += ibl_spec * 2.0;
        }
    } else if (u_kind == 3) {
        // functions_pbr.fxh (1800 model_common.fxh psBaseOutput):
        // psBase.Diffuse.a * psBase.ObjectColor.a, the instance's alpha.
        alpha = c.a * v_opacity;
    }
    if (u_has_alpha_fade != 0) {
        // functions_pbr.fxh ALPHA_TEXTURE_ENABLED: textures read raw.
        float fade = texture(u_alpha_fade, uv).g;
        if (u_has_alpha_fade == 2) {
            float span = max(u_fade_range.y - u_fade_range.x, 0.0001);
            float height = (texture(u_height_fade, uv).r - u_fade_range.x) / span
                         - (1.0 - fade);
            alpha *= fade >= 1.0 ? 1.0 : clamp(height / 0.06, 0.0, 1.0);
        } else {
            alpha *= fade * fade * (3.0 - 2.0 * fade);
        }
    }
    if (u_debug_albedo == 2) {
        // ANNO_VIEWER_DEBUG=fade-alpha: final decal alpha as grey, only for
        // ALPHA_TEXTURE_ENABLED materials (measurement only).
        if (u_has_alpha_fade == 0) discard;
        frag = vec4(vec3(clamp(alpha, 0.0, 1.0)), 1.0);
        return;
    }
    if (u_linear_out == 1) {
        frag = vec4(linear_lit, alpha);
        return;
    }
    vec3 display = u_game_light == 1 ? anno117_tonemap(linear_lit)
                 : u_game_light == 2 ? anno1800_tonemap(linear_lit)
                 : agx_tonemap_srgb(linear_lit);
    frag = vec4(display, alpha);
}
"""
_TERRAIN_CUTOUT_GLSL = """
uniform int u_cutout_on;     // terrain decal over a CUT_OUT_TERRAIN footprint
uniform sampler2D u_cutout_mask;
uniform vec4 u_cutout_rect;  // min x, min z, 1/width, 1/depth
bool in_terrain_cutout(vec3 world) {
    vec2 st = (world.xz - u_cutout_rect.xy) * u_cutout_rect.zw;
    return u_cutout_on == 1 && all(greaterThanEqual(st, vec2(0.0)))
        && all(lessThanEqual(st, vec2(1.0))) && texture(u_cutout_mask, st).r > 0.5;
}
"""
_FRAGMENT_SHADER = _FRAGMENT_SHADER.replace("@PROBE@", gl_probe_volume.GLSL).replace(
    "@PROBE_BOUNCE@", gl_probe_volume.BOUNCE_GLSL).replace(
    "@CLOUDS@", gl_cloud_shadow_1800.GLSL).replace(
    "@SUN_SHADOW@", gl_sun_shadow.GLSL).replace("@TONEMAP@", _TONEMAP_GLSL).replace(
    "@WINDOW_UNIFORMS@\n", window_interior_117.UNIFORMS_GLSL).replace(
    "@WINDOW_ROOM@\n", window_interior_117.SURFACE_GLSL).replace(
    "@STONE_UNIFORMS@\n", terrain_stone_1800.UNIFORMS_GLSL).replace(
    "@STONE_COLOUR@\n", terrain_stone_1800.COLOUR_GLSL).replace(
    "@STONE_SHAPE@\n", terrain_stone_1800.SHAPE_GLSL).replace(
    "@STONE_SCATTERING@\n", terrain_stone_1800.SCATTERING_GLSL).replace(
    "@LAMPS@", lamp_grid.GLSL).replace(
    "@TERRAIN_CUTOUT@", _TERRAIN_CUTOUT_GLSL).replace("@GHOST@", live_ground.GHOST_GLSL).replace(
    "@WATER_RINGS@", moved_air.RINGS_GLSL).replace(
    "@HOLE@", gl_slice.HOLE_GLSL + burn_edge.LOOK_GLSL + hologram.LOOK_GLSL).replace(
    "#version 330 core\n", "#version 330 core\n" + live_ground.GHOST_EXTENSION, 1)

# Uniform names of the scene program. Tests assert this list matches every
# `uniform` declared in _FRAGMENT_SHADER / _VERTEX_SHADER (one location each).
# Skinned variant of _VERTEX_SHADER: `rdm4 -s` exports JOINTS_0/WEIGHTS_0 and a
# glTF skin, so a clip can pose the mesh on the GPU. Weights are normalised by
# their sum exactly as the engine's CPU skinning does (RDM weights sum to
# 254-256, not 255).
_SKINNED_VERTEX_SHADER = """
#version 330 core
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec4 a_joints;
layout(location = 3) in vec4 a_weights;
layout(location = 4) in vec3 a_normal;
uniform float u_uv_scroll;  // cTexScrollSpeed * sequence seconds
uniform mat4 u_proj;
uniform mat4 u_view;
uniform mat4 u_light_vp;
uniform sampler2D u_bone_tex;   // bone palette: 4 RGBA32F texels per mat4 column, 256 bones a row
uniform int u_bone_count;
""" + gl_influences.GLSL + plant_wind_1800.GLSL + vertex_animation_117.GLSL + live_ground.GLSL + model_places.GLSL + """
mat4 bone(int slot) {
    ivec2 at = ivec2((slot % 256) * 4, slot / 256);
    return mat4(texelFetch(u_bone_tex, at, 0),
                texelFetch(u_bone_tex, at + ivec2(1, 0), 0),
                texelFetch(u_bone_tex, at + ivec2(2, 0), 0),
                texelFetch(u_bone_tex, at + ivec2(3, 0), 0));
}
""" + back_faces.GLSL + """
out vec2 v_uv;
out vec3 v_pos;
out vec3 v_world;
out vec3 v_normal;
out vec3 v_view_dir;
out float v_wind_boost;
out float v_opacity;
void main() {
    vec3 rest = a_pos, rest_normal = a_normal;
    fly(rest, rest_normal);
    vec3 skinned = vec3(0.0);
    vec3 skinned_normal = vec3(0.0);
    float total = 0.0;
    v_opacity = 1.0;
    for (int k = 0; k < 16; ++k) {
        float weight = influence(k).y;
        if (weight <= 0.0) {
            if (k >= 4) break;
            continue;
        }
        int slot = int(influence(k).x + a_shifts.x + 0.5);
        if (slot < 0 || slot >= u_bone_count) {
            continue;
        }
        skinned += (bone(slot) * vec4(rest, 1.0)).xyz * weight;
        skinned_normal += mat3(bone(slot)) * rest_normal * weight;
        v_opacity = 1.0 - bone(slot)[0].w;  // see set_bones
        total += weight;
    }
    // model_common.fxh:181 normalizes after the world matrix. Units are placed
    // at half size: unnormalized, their normals read as missing and drew flat.
    v_normal = total > 0.0 ? skinned_normal : rest_normal;
    float normal_length = length(v_normal);
    if (normal_length > 0.0) v_normal /= normal_length;
    vec3 posed = total > 0.0 ? skinned / total : rest;
    to_place(a_shifts.w, posed, v_normal);
    vec3 position = on_ground(plant_wind(posed, v_normal));
    v_normal = turned_apart(v_normal);
    v_wind_boost = g_wind_boost;
    vec4 view_pos = u_view * vec4(position, 1.0);
    v_pos = view_pos.xyz;
    // Toward the eye: constant for an orthographic camera (u_proj[3][3] == 1),
    // from the point to the eye for a perspective one.
    v_view_dir = u_proj[3][3] > 0.5 ? vec3(0.0, 0.0, 1.0) : -view_pos.xyz;
    v_world = position;
    v_uv = a_uv + vec2(u_uv_scroll, 0.0);
    gl_Position = set_back(u_proj * view_pos, mat3(u_view) * v_normal, v_view_dir);
}
"""

_MAIN_UNIFORMS = (
    "u_proj", "u_view", "u_tex",
    "u_normal_map", "u_mr_map", *live_ground.UNIFORMS, model_places.UNIFORM,
    "u_color_detail", "u_uv_scroll", "u_normal_flip", "u_parallax_samples",
    "u_parallax_fade",
    "u_factor", "u_mode", "u_alpha_cutoff", "u_pick", "u_face_orient",
    "u_pick_color", "u_light", "u_sun_dir", "u_sun_col",
    "u_sh", "u_anno_mode", *lamp_grid.UNIFORMS,
    "u_flat", "u_flat_color", gl_slice.EDGE_UNIFORM, gl_slice.GLOW_UNIFORM,
    "u_has_normal", "u_normal_alpha_gloss", "u_has_mr", "u_mr_packed",
    "u_has_ao", "u_ao_map",
    "u_metallic", "u_gloss", "u_gloss_factor", "u_env_reflection", "u_zero_gloss_fade", "u_ao_strength",
    "u_cam_dep_alpha", "u_edge_alpha", "u_soft_alpha", "u_plant_vertex_ao", "u_plant_ao_intensity",
    "u_plant_ao_on_albedo",
    *gl_sun_shadow.UNIFORMS,
    "u_emissive",
    "u_glow_brightness",
    "u_glass_reflectivity", "u_dye", "u_dye2", "u_dye_channels", "u_has_dye", "u_dye_map", "u_has_glow", "u_glow_map",
    "u_has_night_glow", "u_night_glow_map", "u_night_glow_channel",
    "u_night_glow_brightness", "u_day_ratio",
    "u_has_splat", "u_splat_map", "u_splat_r", "u_splat_g", "u_splat_b", "u_splat_a",
    "u_splat_n_r", "u_splat_n_g", "u_splat_n_b", "u_splat_n_a",
    "u_splat_normal_enabled", "u_splat_mix_normal",
    "u_splat_enabled", "u_splat_tiling", "u_splat_world", "u_splat_mix",
    "u_debug_albedo", "u_has_alpha_fade", "u_alpha_fade", "u_height_fade", "u_fade_range",
    "u_has_parallax", "u_parallax_scale", "u_parallax_self_shadow",
    *window_interior_117.UNIFORMS, *vertex_animation_117.UNIFORMS,
    *terrain_stone_1800.UNIFORMS,
    "u_parallax_wrap", "u_uv_normal", "u_uv_direction_on", "u_uv_direction",
    "u_decal_aspect",
    "u_material_blend", "u_material_blend_normal", "u_material_blend_modifier",
    "u_material_blend_height", "u_second_diffuse", "u_second_normal",
    "u_kind", "u_time", "u_game_light", "u_spec_col", "u_scatter_sun", "u_water_sun", "u_sun_ao", "u_spec_occ",
    "u_ao_intensity", "u_ssao", "u_has_ssao", "u_sss", "u_sss_factor", "u_env",
    "u_lgt_ambient", "u_env_diffuse", "u_env_specular", "u_brdf_map",
    "u_env_has_cubes", "u_has_brdf_lut", "u_env_max_lod",
    "u_exposure", "u_tm_max", "u_tm_white",
    "u_cutout_on", "u_cutout_mask", "u_cutout_rect", "u_linear_out", "u_dither",
    "u_water_flow", "u_water_flow_map", "u_water_foam_map", "u_water_foam_tex",
    "u_water_has_depth", "u_water_depth", "u_inv_view_proj", "u_water_tex_scale",
    "u_water_flow_speed", "u_water_normal_intensity", "u_water_depth_amount",
    "u_water_depth_fade", "u_water_reflectivity", "u_water_foam", "u_water_gloss_factor",
    "u_water_noise_map", "u_water_noise_tex", "u_water_small_waves", "u_water_waves", "u_wave_side",
    "u_water_small_scale", "u_water_distortion", "u_water_has_scene", "u_water_diffuse",
    "u_water_alpha_is_water", "u_water_opaque_alpha", "u_water_flipbook",
    "u_water_flipbook_tiling", "u_water_box", "u_water_detail", "u_water_117",
    "u_water_absorption",
    "u_water_scattering", "u_water_wave_height", "u_geo_gloss_power",
    "u_water_caustic", "u_water_caustic_curve",
    "u_water_mask", "u_water_has_mirror", "u_water_mirror_use", "u_water_mirror",
) + plant_wind_1800.UNIFORMS + gl_probe_volume.UNIFORMS + gl_cloud_shadow_1800.UNIFORMS

# The skinned program declares the same uniforms as the scene program plus the
# joint matrices; tests check both lists against the shader sources.
# The shadow pass, still or moving: _bind_plant_wind sets the same in both.
_SHADOW_UNIFORMS = (
    "u_light_vp", "u_tex", "u_factor", "u_mode", "u_alpha_cutoff", "u_light_travel",
    "u_caster_offset", "u_slope_power", "u_flatten", model_places.UNIFORM,
    *live_ground.UNIFORMS, *vertex_animation_117.UNIFORMS) + plant_wind_1800.SHADOW_UNIFORMS
_SKIN_UNIFORMS = _MAIN_UNIFORMS + ("u_bone_tex", "u_bone_count")

_POST_VERTEX_SHADER = """
#version 330 core
out vec2 v_uv;
void main() {
    // Fullscreen triangle from gl_VertexID: no vertex buffer needed.
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = corner;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""

_POST_FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
uniform sampler2D u_scene;
uniform sampler2D u_depth;
uniform mat4 u_inv_proj;
uniform mat4 u_proj;
uniform vec2 u_resolution;
uniform float u_focus;
uniform float u_focus_range;
uniform float u_dof_px;
uniform float u_ao_radius;
uniform float u_ao_strength;
uniform float u_ao_bias;
out vec4 frag;

const int AO_TAPS = 12;
const int DOF_TAPS = 12;
const float GOLDEN_ANGLE = 2.39996323;
const vec3 AO_KERNEL[12] = vec3[](
    vec3( 0.2024,  0.0813,  0.9759), vec3( 0.7121,  0.1960,  0.6741),
    vec3(-0.4039,  0.6482,  0.6453), vec3(-0.6428, -0.2210,  0.7335),
    vec3( 0.1582, -0.7099,  0.6866), vec3( 0.8628,  0.4641,  0.2014),
    vec3(-0.0141,  0.8563,  0.5163), vec3(-0.8951,  0.3275,  0.3029),
    vec3( 0.9396, -0.2349,  0.2477), vec3(-0.3304, -0.8892,  0.3186),
    vec3( 0.4613,  0.7189,  0.5206), vec3(-0.7043,  0.6615,  0.2577)
);

vec3 view_position(vec2 uv) {
    float depth = texture(u_depth, uv).r;
    vec4 ndc = vec4(uv * 2.0 - 1.0, depth * 2.0 - 1.0, 1.0);
    vec4 view = u_inv_proj * ndc;
    return view.xyz / max(view.w, 1e-6);
}

float circle_of_confusion(vec3 view_pos) {
    if (u_dof_px <= 0.0) {
        return 0.0;
    }
    float distance = max(-view_pos.z, 0.0);
    float coc = clamp(abs(distance - u_focus) / max(u_focus_range, 1e-4), 0.0, 1.0);
    // Quadratic ramp: the focus band stays crisp, only the extremes soften.
    return coc * coc;
}

float ambient_occlusion(vec3 center, vec3 normal) {
    if (u_ao_radius <= 0.0 || u_ao_strength <= 0.0) {
        return 1.0;
    }
    vec3 up = abs(normal.z) < 0.999 ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0);
    vec3 tangent = normalize(cross(up, normal));
    vec3 bitangent = cross(normal, tangent);
    float occlusion = 0.0;
    for (int i = 0; i < AO_TAPS; ++i) {
        vec3 dir = AO_KERNEL[i];
        vec3 sample_dir = tangent * dir.x + bitangent * dir.y + normal * dir.z;
        vec3 sample_pos = center + sample_dir * u_ao_radius;
        vec4 clip = u_proj * vec4(sample_pos, 1.0);
        if (clip.w <= 0.0) {
            continue;
        }
        vec2 sample_uv = clip.xy / clip.w * 0.5 + 0.5;
        if (sample_uv.x < 0.0 || sample_uv.x > 1.0
                || sample_uv.y < 0.0 || sample_uv.y > 1.0) {
            continue;
        }
        float sample_z = view_position(sample_uv).z;
        float range = smoothstep(0.0, 1.0,
                                 u_ao_radius / max(abs(center.z - sample_z), 1e-4));
        occlusion += (sample_z >= sample_pos.z + u_ao_bias) ? range : 0.0;
    }
    float ao = 1.0 - (occlusion / float(AO_TAPS)) * u_ao_strength;
    return clamp(ao, 0.0, 1.0);
}

void main() {
    vec3 color = texture(u_scene, v_uv).rgb;
    float depth = texture(u_depth, v_uv).r;
    vec3 view_pos = view_position(v_uv);
    float coc = circle_of_confusion(view_pos);
    if (u_dof_px > 0.0 && coc > 0.002) {
        vec2 pixel = 1.0 / u_resolution;
        float radius = coc * u_dof_px;
        vec3 acc = color;
        float weight_sum = 1.0;
        for (int i = 0; i < DOF_TAPS; ++i) {
            float fi = float(i);
            float r = sqrt((fi + 0.5) / float(DOF_TAPS)) * radius;
            float a = fi * GOLDEN_ANGLE;
            vec2 offset = vec2(cos(a), sin(a)) * r * pixel;
            vec2 tap_uv = v_uv + offset;
            float tap_coc = circle_of_confusion(view_position(tap_uv));
            // Keep sharp foreground from bleeding into a blurred background.
            float weight = clamp(1.0 + (tap_coc - coc) * 2.0, 0.0, 1.0);
            acc += texture(u_scene, tap_uv).rgb * weight;
            weight_sum += weight;
        }
        color = acc / weight_sum;
    }
    // The cleared background has no surface: it must not receive AO.
    if (depth < 0.9999) {
        vec3 normal = normalize(cross(dFdx(view_pos), dFdy(view_pos)));
        color *= ambient_occlusion(view_pos, normal);
    }
    frag = vec4(color, 1.0);
}
"""

_POST_UNIFORMS = (
    "u_scene", "u_depth", "u_inv_proj", "u_proj", "u_resolution",
    "u_focus", "u_focus_range", "u_dof_px",
    "u_ao_radius", "u_ao_strength", "u_ao_bias",
)


class GLUnavailable(Exception):
    pass


def decode_environment_brdf(data):
    """``(width, height, [(size, [r, g, ...])])`` of the engine's RG16F BRDF LUT.

    data/graphics/effects/brdf/prefiltered_environment_brdf.dds is DXGI format
    34 (R16G16_FLOAT) with nine mip levels; functions_pbr_lighting.fxh samples
    ``cPrefilteredBRDF`` at (nDotV, 1 - roughness).rg.
    """
    if not data or len(data) < 148 or data[:4] != b"DDS ":
        return None
    height, width = struct.unpack_from("<II", data, 12)
    mip_count = max(struct.unpack_from("<I", data, 28)[0], 1)
    if data[84:88] != b"DX10":
        return None
    dxgi = struct.unpack_from("<I", data, 128)[0]
    if dxgi != 34 or width <= 0 or height <= 0:
        return None
    offset = 148
    levels = []
    pos = offset
    for level in range(mip_count):
        size_w = max(width >> level, 1)
        size_h = max(height >> level, 1)
        count = size_w * size_h * 2
        if pos + count * 2 > len(data):
            break
        levels.append(((size_w, size_h),
                       struct.unpack_from("<%de" % count, data, pos)))
        pos += count * 2
    if not levels:
        return None
    return width, height, levels


def decode_cube_dds(data):
    """``(width, [(size, [6 faces of RGBA floats])])`` of an A16B16G16R16F cube.

    1800's ambient files name DiffuseCubePath0/SpecularCubePath0 DDS cubes
    (128-byte DDS header, fourcc 113, six faces each holding its mip chain).
    """
    if not data or len(data) < 128 or data[:4] != b"DDS ":
        return None
    height, width = struct.unpack_from("<II", data, 12)
    mip_count = max(struct.unpack_from("<I", data, 28)[0], 1)
    if width != height or width <= 0:
        return None
    offset = 128
    if data[84:88] == b"DX10":
        return None
    if struct.unpack_from("<I", data, 84)[0] != 113:  # D3DFMT_A16B16G16R16F
        return None
    sizes = [max(width >> level, 1) for level in range(mip_count)]
    face_length = sum(size * size * 8 for size in sizes)
    if offset + 6 * face_length > len(data):
        return None
    levels = []
    for level, size in enumerate(sizes):
        faces = []
        count = size * size * 4
        delta = sum(s * s * 8 for s in sizes[:level])
        for face in range(6):
            start = offset + face * face_length + delta
            faces.append(struct.unpack_from("<%de" % count, data, start))
        levels.append((size, faces))
    return width, levels


def engine_max_anisotropy(viewer):
    """Engine sampler max anisotropy for *viewer*'s game (None = NOT FOUND)."""
    engine = getattr(viewer, "engine_files", None)
    game = str(engine[0]) if engine else ""
    read_entry = engine[1] if engine and len(engine) > 1 else None
    defines = shader_defines.load_defines(game, read_entry)
    value = defines.number("MAX_ANISOTROPY")
    if value is None:
        value = engine_sampler.max_anisotropy(game)
    return value


def should_cull_back_faces(info, flat=-1.0, mode=0):
    """Cull back faces like the engine does for single-sided materials.

    The engine's raster cull state depends on the material's sidedness, not on
    its pixel-shader alpha test: a single-sided model_pbr wall with USE_ALPHA_REF
    (alphaMode MASK) is still back-face culled. Only foliage/cloth cards,
    decals and cutout volumes are two-sided even when DOUBLE_SIDED is missing.
    (Excluding every MASK material here disabled culling for all shader 8
    building models after alpha-ref testing was added to them.)
    """
    try:
        shader = int(info.get("shader_id"))
    except (TypeError, ValueError):
        shader = -1
    shader_name = str(info.get("shader_name") or "").lower()
    if flat >= 0.0 or info.get("double_sided") is not False:
        return False
    # The engine default is CullMode CCW (back-face cull; default render-state
    # table DAT_145f248a0). model_common.fxh / model_pbr / model_plant /
    # model_grass / model_tree / model_hair / model_skin use MODEL_CULL_MODE
    # (CCW unless the material's DOUBLE_SIDED define sets NONE), and
    # glb_materials carries DOUBLE_SIDED into info["double_sided"].
    # Only these shipped state blocks set CullMode = NONE unconditionally:
    # cloth.fx, model_volume_cutout.fx / model_cutout.fx, model_street.fx,
    # plus our clipped CUT_OUT volumes and the unknown empty mockup effect.
    if (shader in (0, 4, 5, 19)
            or shader_name in ("cloth", "mine_cutout", "cutout", "mockup")
            or info.get("cutout") or info.get("cloth")):
        return False
    return True


# Engine shader families the viewer draws its own way (per-game names come
# from effect_lookup through the material's shader_name).
SHADER_KINDS = {"liquid": 1, "glass": 2, "decal": 3}


def shader_kind(info):
    """0 model, 1 water, 2 glass, 3 decal for a material's info."""
    return SHADER_KINDS.get(str((info or {}).get("shader_name") or "").lower(), 0)


def _hex_rgb(text, default=(0.06, 0.08, 0.10)):
    text = (text or "").lstrip("#")
    if len(text) != 6:
        return default
    try:
        return tuple(int(text[i:i + 2], 16) / 255.0 for i in (0, 2, 4))
    except ValueError:
        return default


def _unprojected(view_proj, x, y, z):
    """The world point at (x, y, z) of the picture, each -1..1."""
    back = _mat_inv(view_proj)
    at = [back[row] * x + back[4 + row] * y + back[8 + row] * z + back[12 + row]
          for row in range(4)]
    return tuple(value / at[3] for value in at[:3])


def _mat_inv(m):
    """Inverse of a column-major 4x4 matrix, or None when it is singular."""
    inv = [0.0] * 16
    inv[0] = (m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
              + m[9] * m[7] * m[14] + m[13] * m[6] * m[11] - m[13] * m[7] * m[10])
    inv[4] = (-m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
              - m[8] * m[7] * m[14] - m[12] * m[6] * m[11] + m[12] * m[7] * m[10])
    inv[8] = (m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
              + m[8] * m[7] * m[13] + m[12] * m[5] * m[11] - m[12] * m[7] * m[9])
    inv[12] = (-m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
               - m[8] * m[6] * m[13] - m[12] * m[5] * m[10] + m[12] * m[6] * m[9])
    inv[1] = (-m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
              - m[9] * m[3] * m[14] - m[13] * m[2] * m[11] + m[13] * m[3] * m[10])
    inv[5] = (m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
              + m[8] * m[3] * m[14] + m[12] * m[2] * m[11] - m[12] * m[3] * m[10])
    inv[9] = (-m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
              - m[8] * m[3] * m[13] - m[12] * m[1] * m[11] + m[12] * m[3] * m[9])
    inv[13] = (m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
               + m[8] * m[2] * m[13] + m[12] * m[1] * m[10] - m[12] * m[2] * m[9])
    inv[2] = (m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
              + m[5] * m[3] * m[14] + m[13] * m[2] * m[7] - m[13] * m[3] * m[6])
    inv[6] = (-m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
              - m[4] * m[3] * m[14] - m[12] * m[2] * m[7] + m[12] * m[3] * m[6])
    inv[10] = (m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
               + m[4] * m[3] * m[13] + m[12] * m[1] * m[7] - m[12] * m[3] * m[5])
    inv[14] = (-m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
               - m[4] * m[2] * m[13] - m[12] * m[1] * m[6] + m[12] * m[2] * m[5])
    inv[3] = (-m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
              - m[5] * m[3] * m[10] - m[9] * m[2] * m[7] + m[9] * m[3] * m[6])
    inv[7] = (m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
              + m[4] * m[3] * m[10] + m[8] * m[2] * m[7] - m[8] * m[3] * m[6])
    inv[11] = (-m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
               - m[4] * m[3] * m[9] - m[8] * m[1] * m[7] + m[8] * m[3] * m[5])
    inv[15] = (m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
               + m[4] * m[2] * m[9] + m[8] * m[1] * m[6] - m[8] * m[2] * m[5])
    det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12]
    if abs(det) < 1e-12:
        return None
    scale = 1.0 / det
    return [value * scale for value in inv]


def ground_point(proj, view, ndc_x, ndc_y, height=0.0):
    """``(x, z)`` where the view ray through NDC (*ndc_x*, *ndc_y*) meets
    the plane y = *height*, or None when it runs parallel or away from it."""
    inv = _mat_inv(_mat_mul(proj, view))
    if inv is None:
        return None

    def unproject(depth):
        v = (ndc_x, ndc_y, depth, 1.0)
        out = [sum(inv[c * 4 + r] * v[c] for c in range(4)) for r in range(4)]
        w = out[3] if abs(out[3]) > 1e-12 else 1e-12
        return out[0] / w, out[1] / w, out[2] / w

    near, far = unproject(-1.0), unproject(1.0)
    rise = far[1] - near[1]
    if abs(rise) < 1e-9:
        return None
    t = (height - near[1]) / rise
    if t < 0.0:
        return None
    return near[0] + (far[0] - near[0]) * t, near[2] + (far[2] - near[2]) * t


def _translate(x, y, z):
    return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]


def _rot_x(a):
    c, s = math.cos(a), math.sin(a)
    return [1, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0, 0, 0, 1]


def _rot_y(a):
    c, s = math.cos(a), math.sin(a)
    return [c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0, 0, 0, 0, 1]


# Metres past the meshes the clip planes keep: particles leave the model's
# bounds (1800 firework_platform_04 rockets climb far above the platform)
# and were cut off by a far plane at the meshes' reach.
PARTICLE_REACH = 500.0


def perspective_camera(viewer, width, height):
    """``(projection, view, world size of a pixel)`` of the viewer's
    perspective orbit camera for a *width* x *height* picture."""
    fovy = math.radians(45.0)
    aspect = width / max(1.0, height)
    zoom = max(0.01, float(viewer.zoom))  # mesh_viewer.MIN_ZOOM
    # Same as mesh_viewer.camera_distance: down to 2% of the radius.
    distance = float(viewer.radius) * max(0.02, 3.1 / zoom)
    near = max(0.01, distance * 0.02)
    far = distance * 4.0 + _scene_reach(viewer) * 4.0 + PARTICLE_REACH
    proj = _perspective(fovy, aspect, near, far)
    scale = 2.0 * distance * math.tan(fovy * 0.5) / max(1.0, height)
    view = _mat_mul(
        _translate(viewer.pan[0] * scale, -viewer.pan[1] * scale, -distance),
        _mat_mul(_rot_x(viewer.pitch),
                 _mat_mul(_rot_y(viewer.yaw),
                          _translate(-viewer.center[0],
                                     -viewer.center[1],
                                     -viewer.center[2]))))
    return proj, view, scale


def _scene_reach(viewer) -> float:
    """Distance from the framed centre that still holds the whole scene.

    Frame-selected narrows ``center``/``radius`` to one material; the clip
    planes must still contain every other part, so they use this reach.
    """
    radius = float(viewer.radius)
    scene_center = getattr(viewer, "scene_center", None)
    scene_radius = getattr(viewer, "scene_radius", None)
    if scene_center is None or scene_radius is None:
        return radius
    offset = math.dist(viewer.center, scene_center)
    return max(radius, float(scene_radius) + offset)


def _perspective(fovy, aspect, near, far):
    f = 1.0 / max(1e-6, math.tan(fovy * 0.5))
    return [f / max(1e-6, aspect), 0, 0, 0,
            0, f, 0, 0,
            0, 0, (far + near) / (near - far), -1,
            0, 0, (2 * far * near) / (near - far), 0]


def _ortho(l, r, b, t, n, f):
    return [2 / (r - l), 0, 0, 0,
            0, 2 / (t - b), 0, 0,
            0, 0, -2 / (f - n), 0,
            -(r + l) / (r - l), -(t + b) / (t - b), -(f + n) / (f - n), 1]


def _look_at(eye, target, up=(0.0, 1.0, 0.0)):
    fx, fy, fz = target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]
    fl = math.sqrt(fx * fx + fy * fy + fz * fz) + 1e-12
    fx, fy, fz = fx / fl, fy / fl, fz / fl
    # right = normalize(cross(forward, up))
    rx = fy * up[2] - fz * up[1]
    ry = fz * up[0] - fx * up[2]
    rz = fx * up[1] - fy * up[0]
    rl = math.sqrt(rx * rx + ry * ry + rz * rz) + 1e-12
    rx, ry, rz = rx / rl, ry / rl, rz / rl
    # true_up = cross(right, forward)
    ux = ry * fz - rz * fy
    uy = rz * fx - rx * fz
    uz = rx * fy - ry * fx
    return [
        rx, ux, -fx, 0.0,
        ry, uy, -fy, 0.0,
        rz, uz, -fz, 0.0,
        -(rx * eye[0] + ry * eye[1] + rz * eye[2]),
        -(ux * eye[0] + uy * eye[1] + uz * eye[2]),
        (fx * eye[0] + fy * eye[1] + fz * eye[2]),
        1.0,
    ]


class _GL:
    """Thin ctypes binding of the OpenGL calls the viewer needs."""

    def __init__(self):
        if not os.name == "nt":
            raise GLUnavailable("OpenGL host only implemented for Windows")
        self._gl = ctypes.WinDLL("opengl32")
        self._gdi = ctypes.WinDLL("gdi32")
        self._user = ctypes.WinDLL("user32")
        self._bind_core()
        self.ready = False

    # -- core (OpenGL 1.1, exported by opengl32.dll) --------------------
    def _core(self, name, restype, *argtypes):
        address = ctypes.cast(getattr(self._gl, name), ctypes.c_void_p).value
        setattr(self, name, gl_calls.bound(name, address, restype, argtypes))

    def _bind_core(self):
        c = ctypes
        self._core("glClearColor", None, c.c_float, c.c_float, c.c_float, c.c_float)
        self._core("glClear", None, c.c_uint)
        self._core("glClearDepth", None, c.c_double)
        self._core("glScissor", None, c.c_int, c.c_int, c.c_int, c.c_int)
        self._core("glGetString", c.c_char_p, c.c_uint)
        self._core("glEnable", None, c.c_uint)
        self._core("glDisable", None, c.c_uint)
        self._core("glDepthFunc", None, c.c_uint)
        self._core("glDepthMask", None, c.c_ubyte)
        self._core("glFrontFace", None, c.c_uint)
        self._core("glBlendFunc", None, c.c_uint, c.c_uint)
        self._core("glViewport", None, c.c_int, c.c_int, c.c_int, c.c_int)
        self._core("glDrawArrays", None, c.c_uint, c.c_int, c.c_int)
        self._core("glDrawElements", None, c.c_uint, c.c_int, c.c_uint, c.c_void_p)
        self._core("glGenTextures", None, c.c_int, c.POINTER(c.c_uint))
        self._core("glBindTexture", None, c.c_uint, c.c_uint)
        self._core("glDeleteTextures", None, c.c_int, c.POINTER(c.c_uint))
        self._core("glTexImage2D", None, c.c_uint, c.c_int, c.c_int, c.c_int, c.c_int,
                   c.c_int, c.c_uint, c.c_uint, c.c_void_p)
        self._core("glTexSubImage2D", None, c.c_uint, c.c_int, c.c_int, c.c_int, c.c_int,
                   c.c_int, c.c_uint, c.c_uint, c.c_void_p)
        self._core("glTexParameteri", None, c.c_uint, c.c_uint, c.c_int)
        self._core("glTexParameterf", None, c.c_uint, c.c_uint, c.c_float)
        self._core("glGetFloatv", None, c.c_uint, c.POINTER(c.c_float))
        self._core("glGetIntegerv", None, c.c_uint, c.POINTER(c.c_int))
        self._core("glReadPixels", None, c.c_int, c.c_int, c.c_int, c.c_int, c.c_uint,
                   c.c_uint, c.c_void_p)
        self._core("glReadBuffer", None, c.c_uint)
        self._core("glPolygonMode", None, c.c_uint, c.c_uint)
        self._core("glPolygonOffset", None, c.c_float, c.c_float)
        self._core("glPixelStorei", None, c.c_uint, c.c_int)
        self._core("glGetError", c.c_uint)
        self._core("glFlush", None)
        self._gdi.ChoosePixelFormat.restype = c.c_int
        self._gdi.ChoosePixelFormat.argtypes = [c.c_void_p, c.c_void_p]
        self._gdi.SetPixelFormat.restype = c.c_int
        self._gdi.SetPixelFormat.argtypes = [c.c_void_p, c.c_int, c.c_void_p]
        self._gdi.SwapBuffers.restype = c.c_int
        self._gdi.SwapBuffers.argtypes = [c.c_void_p]
        self._user.GetDC.restype = c.c_void_p
        self._user.GetDC.argtypes = [c.c_void_p]
        self._user.ReleaseDC.argtypes = [c.c_void_p, c.c_void_p]
        self._user.GetClientRect.argtypes = [c.c_void_p, c.c_void_p]

    # -- extension entry points (wglGetProcAddress) ----------------------
    def _ext(self, name, restype, *argtypes):
        addr = getattr(self, "_wglGetProcAddress")(name.encode("ascii"))
        if not addr or addr in (1, 2, 3, 0xFFFFFFFF):
            raise GLUnavailable(f"OpenGL entry point {name} not available")
        setattr(self, name, gl_calls.bound(name, addr, restype, argtypes))

    def _ext_optional(self, name, restype, *argtypes):
        """Bind an entry point when the driver exposes it; otherwise skip it."""
        try:
            self._ext(name, restype, *argtypes)
        except GLUnavailable:
            pass

    def create_context(self, hwnd):
        c = ctypes
        self.hwnd = c.c_void_p(hwnd)
        self.hdc = self._user.GetDC(self.hwnd)
        if not self.hdc:
            raise GLUnavailable("could not get window DC")
        self.hglrc = None
        try:
            pfd = _PIXELFORMATDESCRIPTOR()
            pfd.nSize = c.sizeof(_PIXELFORMATDESCRIPTOR)
            pfd.nVersion = 1
            pfd.dwFlags = 0x4 | 0x20 | 0x1  # DRAW_TO_WINDOW | SUPPORT_OPENGL | DOUBLEBUFFER
            pfd.iPixelType = 0
            pfd.cColorBits = 32
            pfd.cDepthBits = 24
            pfd.cStencilBits = 8
            pfd.iLayerType = 0
            index = self._gdi.ChoosePixelFormat(self.hdc, c.byref(pfd))
            if index <= 0 or not self._gdi.SetPixelFormat(self.hdc, index, c.byref(pfd)):
                raise GLUnavailable("no usable pixel format")
            self._gl.wglCreateContext.restype = c.c_void_p
            self._gl.wglCreateContext.argtypes = [c.c_void_p]
            self._gl.wglMakeCurrent.restype = c.c_int
            self._gl.wglMakeCurrent.argtypes = [c.c_void_p, c.c_void_p]
            self._gl.wglGetCurrentContext.restype = c.c_void_p
            self._gl.wglGetCurrentDC.restype = c.c_void_p
            self._gl.wglDeleteContext.restype = c.c_int
            self._gl.wglDeleteContext.argtypes = [c.c_void_p]
            self._gl.wglGetProcAddress.restype = c.c_void_p
            self._gl.wglGetProcAddress.argtypes = [c.c_char_p]
            self._wglGetProcAddress = self._gl.wglGetProcAddress
            self.hglrc = self._gl.wglCreateContext(self.hdc)
            if not self.hglrc or not self._gl.wglMakeCurrent(self.hdc, self.hglrc):
                raise GLUnavailable("could not create OpenGL context")
            too_old = gl_limits.version_problem(
                self, gl_limits.shader_version(_FRAGMENT_SHADER))
            if too_old:
                raise GLUnavailable(too_old)
            self._bind_extensions()
            self._ext_optional("wglSwapIntervalEXT", c.c_int, c.c_int)
            self._interval = None
            self.pace = screen_pace.Pace(functools.partial(screen_refresh.of, self.hwnd),
                                         screen_beat.Beat(self.hwnd).goes,
                                         card_clock.CardClock(self))
            self.ready = True
        except Exception:
            if self.hglrc:
                self._gl.wglMakeCurrent(None, None)
                self._gl.wglDeleteContext(self.hglrc)
                self.hglrc = None
            if self.hdc:
                self._user.ReleaseDC(self.hwnd, self.hdc)
                self.hdc = None
            raise

    def _bind_extensions(self):
        c = ctypes
        u, i, f = c.c_uint, c.c_int, c.c_float
        self._ext("glCreateShader", u, u)
        self._ext("glCompressedTexImage3D", None, u, i, u, i, i, i, i, i, c.c_void_p)
        self._ext("glTexImage3D", None, u, i, i, i, i, i, i, u, u, c.c_void_p)
        # Optional: only the shipped-DDS fast path uses these two.
        self._ext_optional("glCompressedTexImage2D", None, u, i, u, i, i, i, i, c.c_void_p)
        self._ext_optional("glGetStringi", c.c_char_p, u, u)
        self._ext("glShaderSource", None, u, i, c.POINTER(c.c_char_p), c.POINTER(i))
        self._ext("glCompileShader", None, u)
        self._ext("glGetShaderiv", None, u, u, c.POINTER(i))
        self._ext("glGetShaderInfoLog", None, u, i, c.POINTER(i), c.POINTER(c.c_char))
        self._ext("glCreateProgram", u)
        self._ext("glAttachShader", None, u, u)
        self._ext("glLinkProgram", None, u)
        self._ext("glGetProgramiv", None, u, u, c.POINTER(i))
        self._ext("glGetProgramInfoLog", None, u, i, c.POINTER(i), c.POINTER(c.c_char))
        self._ext("glUseProgram", None, u)
        self._ext("glDeleteShader", None, u)
        self._ext("glDeleteProgram", None, u)
        self._ext("glGetUniformLocation", i, u, c.c_char_p)
        self._ext("glUniform1i", None, i, i)
        self._ext("glUniform1f", None, i, f)
        self._ext("glUniform2f", None, i, f, f)
        self._ext("glUniform2i", None, i, i, i)
        self._ext("glUniform4fv", None, i, i, c.POINTER(f))
        self._ext("glUniform2fv", None, i, i, c.POINTER(f))
        self._ext("glUniform1fv", None, i, i, c.POINTER(f))
        self._ext("glUniform3f", None, i, f, f, f)
        self._ext("glUniform3fv", None, i, i, c.POINTER(f))
        self._ext("glUniform4f", None, i, f, f, f, f)
        self._ext("glGetUniformBlockIndex", u, u, c.c_char_p)
        self._ext("glUniformBlockBinding", None, u, u, u)
        self._ext("glBindBufferBase", None, u, u, u)
        self._ext("glBindBufferRange", None, u, u, u, c.c_ssize_t, c.c_ssize_t)
        self._ext("glUniformMatrix4fv", None, i, i, c.c_ubyte, c.POINTER(f))
        self._ext("glUniformMatrix3fv", None, i, i, c.c_ubyte, c.POINTER(f))
        self._ext("glGenBuffers", None, i, c.POINTER(u))
        self._ext("glBindBuffer", None, u, u)
        self._ext("glBufferData", None, u, c.c_ssize_t, c.c_void_p, u)
        self._ext("glBufferSubData", None, u, c.c_ssize_t, c.c_ssize_t, c.c_void_p)
        self._ext("glDeleteBuffers", None, i, c.POINTER(u))
        self._ext("glGetBufferSubData", None, u, c.c_ssize_t, c.c_ssize_t, c.c_void_p)
        self._ext("glFenceSync", c.c_void_p, u, u)
        self._ext("glClientWaitSync", u, c.c_void_p, u, c.c_uint64)
        self._ext("glDeleteSync", None, c.c_void_p)
        # The card's own clock (card_clock, frame_passes): without it Python's has to do.
        self._ext_optional("glGenQueries", None, i, c.POINTER(u))
        self._ext_optional("glDeleteQueries", None, i, c.POINTER(u))
        self._ext_optional("glQueryCounter", None, u, u)
        self._ext_optional("glGetQueryObjectui64v", None, u, u, c.POINTER(c.c_uint64))
        self._ext_optional("glGetInteger64v", None, u, c.POINTER(c.c_int64))
        self._ext("glGenVertexArrays", None, i, c.POINTER(u))
        self._ext("glBindVertexArray", None, u)
        self._ext("glDeleteVertexArrays", None, i, c.POINTER(u))
        self._ext("glEnableVertexAttribArray", None, u)
        self._ext("glDisableVertexAttribArray", None, u)
        self._ext("glVertexAttribPointer", None, u, i, u, c.c_ubyte, i, c.c_void_p)
        self._ext("glVertexAttrib4f", None, u, f, f, f, f)
        self._ext("glGenerateMipmap", None, u)
        self._ext("glActiveTexture", None, u)
        self._ext("glGenFramebuffers", None, i, c.POINTER(u))
        self._ext("glBindFramebuffer", None, u, u)
        self._ext("glFramebufferTexture2D", None, u, u, u, u, i)
        self._ext("glGenRenderbuffers", None, i, c.POINTER(u))
        self._ext("glBindRenderbuffer", None, u, u)
        self._ext("glRenderbufferStorage", None, u, u, i, i)
        self._ext("glFramebufferRenderbuffer", None, u, u, u, u)
        self._ext("glCheckFramebufferStatus", u, u)
        self._ext("glDeleteFramebuffers", None, i, c.POINTER(u))
        self._ext("glDeleteRenderbuffers", None, i, c.POINTER(u))
        self._ext("glDrawBuffers", None, i, c.POINTER(u))
        self._ext("glColorMaski", None, u, c.c_ubyte, c.c_ubyte, c.c_ubyte, c.c_ubyte)
        self._ext("glUniform2iv", None, i, i, c.POINTER(i))
        self._ext("glUniform3i", None, i, i, i, i)
        self._ext("glUniform4uiv", None, i, i, c.POINTER(u))
        # Edge smoothing (gl_antialias): off when the driver lacks them.
        self._ext_optional("glTexImage2DMultisample", None, u, i, u, i, i, c.c_ubyte)
        self._ext_optional("glBlitFramebuffer", None, i, i, i, i, i, i, i, i, u, u)
        self._ext("glBlendFuncSeparate", None, u, u, u, u)
        self._ext("glVertexAttribDivisor", None, u, u)
        self._ext("glDrawArraysInstanced", None, u, i, i, i)
        self._ext("glGenSamplers", None, i, c.POINTER(u))
        self._ext("glSamplerParameteri", None, u, u, i)
        self._ext("glBindSampler", None, u, u)
        # The meshes name their corners by number (gl_corners).
        self._ext("glDrawElementsInstanced", None, u, i, u, c.c_void_p, i)
        self._ext("glMultiDrawElements", None, u, c.POINTER(i), u, c.POINTER(c.c_void_p), i)
        self._ext_optional("glDrawElementsInstancedBaseInstance", None,
                           u, i, u, c.c_void_p, i, u)
        self._ext_optional("glMultiDrawElementsIndirect", None, u, u, c.c_void_p, i, i)
        self._gl.glDrawBuffer.argtypes = [u]
        self._gl.glDrawBuffer.restype = None
        self.glDrawBuffer = self._gl.glDrawBuffer

    def v_sync(self, on):
        """Show each picture of a movement for equally long, or all as soon as they are ready."""
        self.pace.on = on

    def swap(self):
        in_step = self.pace.hold()
        interval = int(self.pace.on and not in_step)    # refreshes the driver waits by itself
        if interval != self._interval and hasattr(self, "wglSwapIntervalEXT"):
            self._interval = interval
            self.wglSwapIntervalEXT(interval)
        self._gdi.SwapBuffers(self.hdc)

    def make_current(self):
        # Also for the one that is current already the driver first ends all it was told to do.
        if (self.ready and self._gl.wglGetCurrentContext() == self.hglrc
                and self._gl.wglGetCurrentDC() == self.hdc):
            return
        if not self.ready or not self._gl.wglMakeCurrent(self.hdc, self.hglrc):
            raise GLUnavailable("could not make the OpenGL context current")

    def client_size(self):
        rect = (ctypes.c_long * 4)()
        self._user.GetClientRect(self.hwnd, rect)
        return max(1, rect[2]), max(1, rect[3])

    def destroy(self):
        if getattr(self, "ready", False):
            self._gl.wglMakeCurrent(None, None)
            self._gl.wglDeleteContext(self.hglrc)
        if getattr(self, "hdc", None):
            self._user.ReleaseDC(self.hwnd, self.hdc)
            self.hdc = None
        self.ready = False


class _PIXELFORMATDESCRIPTOR(ctypes.Structure):
    _fields_ = [
        ("nSize", ctypes.c_ushort), ("nVersion", ctypes.c_ushort), ("dwFlags", ctypes.c_uint),
        ("iPixelType", ctypes.c_ubyte), ("cColorBits", ctypes.c_ubyte), ("cRedBits", ctypes.c_ubyte),
        ("cRedShift", ctypes.c_ubyte), ("cGreenBits", ctypes.c_ubyte), ("cGreenShift", ctypes.c_ubyte),
        ("cBlueBits", ctypes.c_ubyte), ("cBlueShift", ctypes.c_ubyte), ("cAlphaBits", ctypes.c_ubyte),
        ("cAlphaShift", ctypes.c_ubyte), ("cAccumBits", ctypes.c_ubyte), ("cAccumRedBits", ctypes.c_ubyte),
        ("cAccumGreenBits", ctypes.c_ubyte), ("cAccumBlueBits", ctypes.c_ubyte),
        ("cAccumAlphaBits", ctypes.c_ubyte), ("cDepthBits", ctypes.c_ubyte), ("cStencilBits", ctypes.c_ubyte),
        ("cAuxBuffers", ctypes.c_ubyte), ("iLayerType", ctypes.c_ubyte), ("bReserved", ctypes.c_ubyte),
        ("dwLayerMask", ctypes.c_uint), ("dwVisibleMask", ctypes.c_uint), ("dwDamageMask", ctypes.c_uint),
    ]


_NO_UV = (model_triangles.NO_UV,) * 3
_NO_NORMAL = (model_triangles.NO_NORMAL,) * 3
_SKIN_ROW = model_triangles.SKIN_ROW
_STILL_SKIN = ((0.0, 0.0, 0.0, 0.0), (1.0, 0.0, 0.0, 0.0))


@dataclass(frozen=True)
class UploadData:
    """The numbers of a model that GLMeshRenderer.upload gives to the card.
    *corners*: the floats of ``interleave_vertices``, one material after the other;
    *blocks*: where each is in there; *first*: gl_corners.first_like of them; the others:
    the further buffers, None without."""
    shifts: dict
    corners: memoryview
    blocks: list
    grounds: array | None
    influences: array | None
    wind: memoryview | None
    first: array


def _stride(skinned):
    """The floats of one corner in ``interleave_vertices``."""
    return 16 if skinned else 8


def upload_data(model):
    """The UploadData of *model*; needs no window."""
    skinned = getattr(model, "skin", None) is not None
    shifts = shared_geometry.material_shifts(model) if skinned else {}
    per_material = interleave_vertices(model, shifts)
    stride = _stride(skinned)
    order = sorted(per_material)
    blocks, start = [], 0
    for material in order:
        count = sum(map(len, per_material[material])) // (4 * stride)
        blocks.append({
            "material": material, "start": start, "count": count, "copies": 1,
            "centroid": (_middle(per_material[material], stride)
                         if _shows_behind(model, material) else None)})
        start += count
    # One copy of all of them: a wonder has 200 MB of corners.
    corners = memoryview(bytearray().join(chain.from_iterable(
        map(per_material.__getitem__, order)))).cast("f")
    further = (
        live_ground.corner_buffer(model, order, shared_geometry.drawn_ranges(model, shifts)),
        gl_influences.interleave(model, order, shifts),
        plant_wind_1800.vertex_data(model, blocks))
    return UploadData(shifts, corners, blocks, *further,
                      gl_corners.first_like(start, (corners, *further)))


def _shows_behind(model, material):
    """Whether what lies behind *material* shows through it: those are drawn after
    the others, by their distance (_frame_blocks)."""
    info = (getattr(model, "material_info", None) or {}).get(material)
    alpha = (getattr(model, "material_alpha", None) or {}).get(material)
    return alpha == "BLEND" or bool(shader_kind(info))


def _middle(pieces, stride):
    """The middle of the corners in *pieces* (interleave_vertices)."""
    corners = array("f")
    corners.frombytes(b"".join(pieces))
    return [sum(corners[axis::stride]) / (len(corners) // stride) for axis in range(3)]


def interleave_vertices(model, instanced=()):
    """Material -> its corners as the main VAO reads them, in pieces of bytes: floats
    x y z, u v, nx ny nz, and for a skinned model joints (as floats) and
    weights. Whole primitives come from their vertices (model_triangles).
    A material in *instanced* gets the corners of its first copy alone."""
    skinned = getattr(model, "skin", None) is not None
    surface = getattr(model, "surface", None)
    per_material = {}
    for start, stop in shared_geometry.drawn_ranges(model, instanced):
        for block, first, last in (((None, start, stop),) if surface is None
                                   else surface.between(start, stop)):
            pieces = block and last - first == block.count and block.stream(skinned)
            if pieces:
                per_material.setdefault(block.material, []).extend(pieces)
            else:
                _interleave_lists(model, first, last, skinned, per_material)
    return per_material


def _interleave_lists(model, start, stop, skinned, per_material):
    """``interleave_vertices`` for triangles *start* .. *stop* that are known one by one."""
    skin_vertices = getattr(model, "vertex_skin", None) or ()
    corner_normals = getattr(model, "triangle_normals", None) or ()
    for first in range(start, stop, _INTERLEAVE_STEP):
        last = min(stop, first + _INTERLEAVE_STEP)
        normals = list(corner_normals[first:last])
        normals += [None] * (last - first - len(normals))
        skins = None
        if skinned:
            skins = shared_geometry.corner_skins(skin_vertices, first * 3, last * 3)
            skins = list(skins) + [_STILL_SKIN] * ((last - first) * 3 - len(skins))
        for material, *corners in _by_material(model.triangles[first:last], normals, skins):
            per_material.setdefault(material, []).append(_corner_rows(*corners).tobytes())


# Triangles turned into numbers at a time: the Python floats of a whole scene
# would take several times the memory of the finished buffer.
_INTERLEAVE_STEP = 20000


def _by_material(triangles, normals, skins):
    """(material, its *triangles*, their *normals*, their corners' *skins* or
    None) for each material, in the order they have in the lists."""
    found, first = {}, 0
    for material, group in groupby(map(itemgetter(2), triangles)):
        last = first + sum(1 for _triangle in group)
        parts = found.setdefault(material, ([], [], [] if skins is not None else None))
        parts[0].extend(triangles[first:last])
        parts[1].extend(normals[first:last])
        if skins is not None:
            parts[2].extend(skins[first * 3:last * 3])
        first = last
    return [(material, *parts) for material, parts in found.items()]


def _corner_rows(triangles, normals, skins):
    """The corners of *triangles* as the VAO reads them; with the four heaviest
    of each corner's *skins*. Filled column by column: corner by corner took 6 s
    for the 1.8 million triangles of the hippodrome (117)."""
    flat = chain.from_iterable
    columns = [
        (3, flat(flat(map(itemgetter(0), triangles)))),
        (2, flat(flat([triangle[1] or _NO_UV for triangle in triangles]))),
        (3, flat(flat([normal or _NO_NORMAL for normal in normals])))]
    stride = _stride(skins is not None)
    rows = array("f", bytes(4 * stride * 3 * len(triangles)))
    if skins is not None:
        # Thousands of corners share a record: each is turned into bytes once.
        # They are the second half of a corner, copied two floats at a time.
        identities = list(map(id, skins))
        packed = {identity: _SKIN_ROW.pack(*joints[:4], *weights[:4]) for identity, (
            joints, weights) in dict(zip(identities, skins)).items()}
        values = array("d", b"".join(map(packed.__getitem__, identities)))
        with memoryview(rows) as floats, floats.cast("B") as raw, raw.cast("d") as pairs:
            for part in range(4):
                pairs[4 + part::8] = memoryview(values)[part::4]
    at = 0
    for width, values in columns:
        values = array("f", list(values))       # a list is read faster than an iterator
        for part in range(width):
            rows[at::stride] = values[part::width]
            at += 1
    return rows


@functools.lru_cache(maxsize=None)
def _named_in_shaders():
    """Every word of the shaders whose uniforms are reported (_report_uniforms)."""
    return frozenset(re.findall(r"\w+", "\n".join((
        _SHADOW_VERTEX_SHADER, _SKINNED_SHADOW_VERTEX_SHADER, _SHADOW_FRAGMENT_SHADER,
        _VERTEX_SHADER, _SKINNED_VERTEX_SHADER, _FRAGMENT_SHADER,
        _POST_VERTEX_SHADER, _POST_FRAGMENT_SHADER))))


class _TabledRun:
    """What _draw_tabled keeps of a run of parts."""

    def __init__(self, table, layout, asked, rows):
        self.table, self.layout, self.asked = table, layout, asked
        self.rows = rows            # (item, (row in the table, cull) or None: drawn alone)
        self.stands, self.singles = None, []


class GLMeshRenderer:
    """Uploads a GlbModel once and draws it with the GPU each frame."""

    def __init__(self, canvas):
        self.canvas = canvas
        self.gl = _GL()
        self.program = 0
        self.shadow_program = 0
        self.post_program = 0
        self.skin_program = 0
        self.skin_shadow_program = 0
        self.skin_loc = {}
        self._version = gl_shader_versions.SURFACE      # of self.program
        self._other_versions = {}   # (skinned, version, purpose) -> (program, locations)
        self._begun_versions = {}   # the same -> what the driver is at (gl_programs)
        self._lamps_shadowed = False    # draw with Anno 117's lamp shadows
        self.vao = ctypes.c_uint()
        self.vbo = ctypes.c_uint()
        self._overlay_vao = ctypes.c_uint()
        self._overlay_vbo = ctypes.c_uint()
        self._post_vao = ctypes.c_uint()
        self._overlay_batches = []
        self._overlay_key = None
        self._tex_ids = {}
        self._map_tex_ids = {"normal": {}, "metallic_roughness": {}, "occlusion": {}}
        self._material_maps = {}
        self._material_surfaces = {}
        self._white = 0
        self._cutout_tex, self._cutout_rect = 0, None
        self._fbo = None
        self._shadow_fbo = None
        self._sun_map, self._sun_frame = 0, None    # the frame's; parts of the game's own light
        self._shadow_key = None
        self._scene_fbo = None
        self._scene_fbo_size = (0, 0)
        self._post_failed = False
        self._shadow_vp = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                           0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        self._sun_dir = (0.5628, 0.8152, -0.1388)
        self.stone_sampler = None       # terrain_stone_1800.begin_frame
        self._scene_light_pos = (4.0762, 5.9039, -1.0055)
        self.gl.create_context(canvas.winfo_id())
        try:
            self._initialize()
        except Exception:
            self.gl.destroy()
            raise

    def _initialize(self):
        self.driver_info = {}
        for label, enum in (("vendor", GL_VENDOR), ("renderer", GL_RENDERER),
                            ("version", GL_VERSION)):
            value = self.gl.glGetString(enum)
            self.driver_info[label] = value.decode("utf-8", "replace") if value else ""
        limits = gl_limits.TextureLimits(
            self.gl, _VERTEX_SHADER,
            [gl_shader_versions.source(_FRAGMENT_SHADER, version)
             for version in gl_shader_versions.VERSIONS], LAST_TEXTURE_UNIT)
        self.driver_info["limits"] = limits.report()
        _dbg_viewer("GL driver", **self.driver_info)
        if limits.problem():
            raise GLUnavailable(limits.problem())
        self.program, self.loc = self._build_version(False, gl_shader_versions.SURFACE)
        self.shadow_program, self.shadow_loc, self._shadow_table = gl_depth_table.build(
            self, _SHADOW_VERTEX_SHADER, _SHADOW_FRAGMENT_SHADER, "shadow", _SHADOW_UNIFORMS)
        self.post_program = self._build_program(
            _POST_VERTEX_SHADER, _POST_FRAGMENT_SHADER, "post")
        # upload() swaps self.program/self.loc to the skinned variant; keep the
        # static program so a later non-skinned model (and destroy) can use it.
        self._base_program = self.program
        self._base_loc = self.loc
        self.post_loc = {
            name: self.gl.glGetUniformLocation(self.post_program, name.encode())
            for name in _POST_UNIFORMS
        }
        self._report_uniforms("shadow", self.shadow_loc)
        self._report_uniforms("post", self.post_loc)
        self.vao = ctypes.c_uint()
        self.gl.glGenVertexArrays(1, ctypes.byref(self.vao))
        self.gl.glBindVertexArray(self.vao)
        self.vbo = ctypes.c_uint()
        self.gl.glGenBuffers(1, ctypes.byref(self.vbo))
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        stride = 5 * 4
        self.gl.glEnableVertexAttribArray(0)
        self.gl.glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(0))
        self.gl.glEnableVertexAttribArray(1)
        self.gl.glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(12))
        self.gl.glGenVertexArrays(1, ctypes.byref(self._overlay_vao))
        self.gl.glBindVertexArray(self._overlay_vao)
        self.gl.glGenBuffers(1, ctypes.byref(self._overlay_vbo))
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self._overlay_vbo)
        self.gl.glEnableVertexAttribArray(0)
        self.gl.glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(0))
        self.gl.glEnableVertexAttribArray(1)
        self.gl.glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(12))
        # The post pass draws a fullscreen triangle from gl_VertexID; core
        # profile still requires one bound VAO.
        self.gl.glGenVertexArrays(1, ctypes.byref(self._post_vao))
        self.gl.glBindVertexArray(self.vao)
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        self._tex_ids = {}
        self._tex_by_image = {}
        self.textures = {}
        self._white = self._upload_texture(self._white_image())
        self._black = self._upload_texture(self._solid_image(0, 0, 0, 255))
        self.blocks = []
        self._fbo = None
        self._fbo_size = (0, 0)
        self.gl.glEnable(GL_DEPTH_TEST)
        self.gl.glDepthFunc(GL_LESS)
        self.gl.glPixelStorei(GL_UNPACK_ALIGNMENT, 1)
        self.gl.glPixelStorei(GL_PACK_ALIGNMENT, 1)
        self.background = (0.06, 0.08, 0.10)

    # -- setup ---------------------------------------------------------
    @staticmethod
    def _white_image():
        from PIL import Image
        return Image.new("RGBA", (1, 1), (255, 255, 255, 255))

    @staticmethod
    def _solid_image(r, g, b, a):
        from PIL import Image
        return Image.new("RGBA", (1, 1), (r, g, b, a))

    def _compile(self, kind, source, label=""):
        gl = self.gl
        stage = "vertex" if kind == GL_VERTEX_SHADER else "fragment"
        shader = gl.glCreateShader(kind)
        src = source.encode("utf-8")
        pointer = ctypes.c_char_p(src)
        length = ctypes.c_int(len(src))
        gl.glShaderSource(shader, 1, ctypes.byref(pointer), ctypes.byref(length))
        gl.glCompileShader(shader)
        status = ctypes.c_int()
        gl.glGetShaderiv(shader, GL_COMPILE_STATUS, ctypes.byref(status))
        if not status.value:
            log = ctypes.create_string_buffer(4096)
            written = ctypes.c_int()
            gl.glGetShaderInfoLog(shader, 4096, ctypes.byref(written), log)
            gl.glDeleteShader(shader)
            text = log.value.decode("utf-8", "replace")
            _dbg_viewer("shader compile FAILED", program=label, stage=stage,
                        log=text.strip()[:2000], driver=getattr(self, "driver_info", {}))
            raise GLUnavailable(text)
        log = ctypes.create_string_buffer(4096)
        written = ctypes.c_int()
        gl.glGetShaderInfoLog(shader, 4096, ctypes.byref(written), log)
        text = log.value.decode("utf-8", "replace").strip()
        if text:
            # Compiled, but the driver had something to say (warnings).
            _dbg_viewer("shader compile warnings", program=label, stage=stage,
                        log=text[:2000])
        return shader

    def _build_program(self, vs_src=_VERTEX_SHADER, fs_src=_FRAGMENT_SHADER, label="main",
                       begun=None):
        """*begun*: of gl_programs.begin, with the same sources."""
        gl = self.gl
        if begun is not None:
            program, vs, fs = begun
        else:
            vs = self._compile(GL_VERTEX_SHADER, vs_src, label)
            fs = self._compile(GL_FRAGMENT_SHADER, fs_src, label)
            program = gl.glCreateProgram()
            gl.glAttachShader(program, vs)
            gl.glAttachShader(program, fs)
            gl.glLinkProgram(program)
        status = ctypes.c_int()
        gl.glGetProgramiv(program, GL_LINK_STATUS, ctypes.byref(status))
        if not status.value:
            log = ctypes.create_string_buffer(4096)
            written = ctypes.c_int()
            gl.glGetProgramInfoLog(program, 4096, ctypes.byref(written), log)
            gl.glDeleteProgram(program)
            gl.glDeleteShader(vs)
            gl.glDeleteShader(fs)
            text = log.value.decode("utf-8", "replace")
            if label.startswith("skinned["):
                # Probing the GPU's bone palette size: a rejection is normal.
                _dbg_viewer("skinned palette size rejected by the driver (probing)",
                            program=label, log=text.strip()[:300], level="INFO")
            else:
                _dbg_viewer("shader link FAILED", program=label, log=text.strip()[:2000])
            raise GLUnavailable(text)
        gl.glDeleteShader(vs)
        gl.glDeleteShader(fs)
        _dbg_viewer("shader program ready", program=label, id=program)
        return program

    def _report_uniforms(self, label, locations):
        """Log uniforms the driver did not find (location -1). One that no scene shader
        names is a mistake here: what is sent to it goes nowhere. Of the others this
        program has no use, and the driver left them out."""
        missing = sorted(name for name, loc in locations.items() if loc is None or loc < 0)
        unknown = [name for name in missing if name not in _named_in_shaders()]
        if unknown:
            _dbg_viewer("shader uniforms not found", program=label, missing=unknown,
                        total=len(locations), level="WARN")
        if len(missing) > len(unknown):
            _dbg_viewer("uniforms this program has no use for", level="INFO", program=label,
                        unused=len(missing) - len(unknown), total=len(locations))

    def _check_gl(self, stage):
        """Drain glGetError and log each (stage, code) once."""
        seen = self.__dict__.setdefault("_gl_errors_seen", set())
        for _ in range(16):
            try:
                code = int(self.gl.glGetError())
            except Exception:  # noqa: BLE001
                return
            if not code:
                return
            if (stage, code) not in seen:
                seen.add((stage, code))
                _dbg_viewer("GL error", stage=stage, code=hex(code))

    def _upload_terrain_cutouts(self, model):
        """Mask texture of the model's CUT_OUT_TERRAIN footprints (or none)."""
        gl = self.gl
        old = getattr(self, "_cutout_tex", 0)
        if old:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(old)))
        self._cutout_tex, self._cutout_rect = 0, None
        mask = terrain_cutout_mask(getattr(model, "terrain_cutouts", None) or ())
        if mask is None:
            return
        image, self._cutout_rect = mask
        self._cutout_tex = self._upload_texture(image)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)
        decals = sum(1 for info in (getattr(model, "material_info", None) or {}).values()
                     if info.get("terrain_decal"))
        _dbg_viewer("terrain cutout mask", triangles=len(model.terrain_cutouts),
                    terrain_decals=decals,
                    rect=[round(value, 4) for value in self._cutout_rect])

    def _bind_terrain_cutout(self, material, locations):
        gl = self.gl
        info = (getattr(self.model, "material_info", None) or {}).get(material) or {}
        texture, rect = self._cutout_tex, self._cutout_rect
        on = int(bool(texture) and bool(info.get("terrain_decal")))
        gl.glUniform1i(locations["u_cutout_on"], on)
        gl.glActiveTexture(GL_TEXTURE0 + TERRAIN_CUTOUT_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, texture if on else self._white)
        gl.glUniform1i(locations["u_cutout_mask"], TERRAIN_CUTOUT_UNIT)
        if on:
            gl.glUniform4f(locations["u_cutout_rect"], *rect)

    def upload(self, model):
        self.gl.make_current()
        self.model = model
        self._particle_pass().set_effects(getattr(model, "particle_effects", None))
        self._upload_terrain_cutouts(model)
        skinned = getattr(model, "skin", None) is not None
        # Used once: it is as large as what goes to the card (first_picture).
        ready = getattr(model, "upload_data", None) or upload_data(model)
        model.upload_data = None
        shifts, data, self.blocks = ready.shifts, ready.corners, ready.blocks
        stride = _stride(skinned)
        if skinned and not self.skin_program:
            self._build_skin_program()
        self.gl.glBindVertexArray(self.vao)
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        stride_bytes = stride * 4
        self.gl.glEnableVertexAttribArray(0)
        self.gl.glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, stride_bytes,
                                      ctypes.c_void_p(0))
        self.gl.glEnableVertexAttribArray(1)
        self.gl.glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, stride_bytes,
                                      ctypes.c_void_p(12))
        self.gl.glEnableVertexAttribArray(4)
        self.gl.glVertexAttribPointer(4, 3, GL_FLOAT, GL_FALSE, stride_bytes,
                                      ctypes.c_void_p(20))
        if skinned:
            self.gl.glEnableVertexAttribArray(2)
            self.gl.glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, stride_bytes,
                                          ctypes.c_void_p(32))
            self.gl.glEnableVertexAttribArray(3)
            self.gl.glVertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, stride_bytes,
                                          ctypes.c_void_p(48))
        else:
            # A previous skinned upload left joint/weight arrays enabled with a
            # 16-float stride; they would now read past this 8-float buffer.
            self.gl.glDisableVertexAttribArray(2)
            self.gl.glDisableVertexAttribArray(3)
        self.gl.glBufferData(GL_ARRAY_BUFFER, data.nbytes, ctypes.c_void_p(
            ctypes.addressof(ctypes.c_char.from_buffer(data)) if data.nbytes else None),
            GL_STATIC_DRAW)
        self._shared_corners().upload(self.gl, ready.first)
        self._copies().forget()
        self._ground_shares().upload(
            self.gl, ready.grounds, GL_ARRAY_BUFFER, GL_STATIC_DRAW, GL_FLOAT)
        self._place_levels().upload(model)      # it has to know them before their copies
        self._upload_joint_shifts(shifts)
        self.gl.glBindVertexArray(self.vao)
        self._piece_moves().forget()
        self.__dict__.setdefault("_influences", gl_influences.InfluenceBuffer()).upload(
            self.gl, ready.influences, GL_ARRAY_BUFFER, GL_STATIC_DRAW, GL_FLOAT)
        self._plant_wind().upload(self.gl, model, ready.wind, GL_FLOAT,
                                  GL_ARRAY_BUFFER, GL_STATIC_DRAW)
        self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        self._shadow_key = None
        for sun_parts in filter(None, self.__dict__.get("_sun_part_passes", {}).values()):
            sun_parts.ends.forget()
        self._overlay_key = None
        self._check_gl("upload")
        self._kinds = {}
        self._color_details = {}
        self._forget_materials()
        self._trace_materials(model, skinned)
        if skinned:
            self._draws_skinned = True
            self._version = gl_shader_versions.SURFACE
            self.program = self.skin_program
            self.loc = self.skin_loc
            self._upload_identity_bones()
        else:
            self._draws_skinned = False
            self._version = gl_shader_versions.SURFACE
            self.program = getattr(self, "_base_program", self.program)
            self.loc = getattr(self, "_base_loc", self.loc)

    def _upload_joint_shifts(self, shifts, pieces=None):
        """Give the blocks of the materials in *shifts* their copies: joint
        shift and ground share per instance (shared_geometry.material_shifts),
        the copy's piece with *pieces* (gl_exploded.Numbers.copies), and with
        places (model_places) the number of the copy's own."""
        gl = self.gl
        values = array("f")
        places = (shared_geometry.places_by_material(self.model, shifts)
                  if shared_geometry.placed_runs(self.model) else {})
        self._copy_floats = floats = 4 if places else 2 if pieces is None else 3
        placed = []             # what the place texture holds, one after the other
        next_place = model_places.FIRST
        for block in self.blocks:
            own = shifts.get(block["material"])
            if own:
                block["copies"], block["first_shift"] = len(own) // 2, len(values)
                if places:
                    numbers = []
                    block["placed"] = [(found, shared_geometry.times(found))
                                       for found in places[block["material"]]]
                    for found in places[block["material"]]:
                        if found:
                            placed.append((found, self._palette(block["material"])))
                            numbers += range(next_place, next_place + len(found))
                            next_place += len(found)
                        else:
                            numbers.append(0)
                    of_piece = pieces[block["material"]] if pieces else [0] * len(numbers)
                    for shift, share, piece, place in zip(
                            own[::2], own[1::2], of_piece, numbers, strict=True):
                        values.extend((shift, share, piece, place))
                    continue
                if pieces is None:
                    values.extend(own)
                    continue
                for shift, share, piece in zip(own[::2], own[1::2], pieces[block["material"]]):
                    values.extend((shift, share, piece))
        self._place_texture().upload(placed)
        self._place_levels().take_copies(self.blocks, values, floats)
        if not values:
            return
        if not self.__dict__.get("_shift_vbo"):
            handle = ctypes.c_uint()
            gl.glGenBuffers(1, ctypes.byref(handle))
            self._shift_vbo = handle.value
        gl.glBindBuffer(GL_ARRAY_BUFFER, self._shift_vbo)
        gl.glBufferData(GL_ARRAY_BUFFER, len(values) * values.itemsize,
                        ctypes.c_void_p(values.buffer_info()[0]), GL_STATIC_DRAW)
        _dbg_viewer("shared geometry", materials=len(shifts), copies=len(values) // floats,
                    corners=sum(block["count"] for block in self.blocks),
                    corners_drawn=sum(block["count"] * block["copies"] for block in self.blocks))

    def _palette(self, material):
        """The clothing colours that people with this material choose from, or None."""
        surface = (getattr(self.model, "material_surfaces", None) or {}).get(material) or {}
        return surface.get("dye_columns")

    def _place_texture(self):
        if self.__dict__.get("_place_map") is None:
            self._place_map = model_places.PlaceTexture(self.gl)
        return self._place_map

    def _draw_geometry(self, block, times=1):
        """Draw *block* of the bound mesh VAO, every copy of it at once, each
        *times* times in a row."""
        cut = self._slice_shape()
        if not cut.cuts:
            self._draw_stories(block, times)
            return
        with cut.cutting():
            self._draw_stories(block, times)

    def _draw_stories(self, block, times):
        stories = self._piece_moves().stories(block)
        if stories > 1:             # a wall that the exploded view cuts
            for _story in self._piece_moves().each_story(stories):
                self._draw_whole_geometry(block, times)
            return
        self._draw_whole_geometry(block, times)

    def _draw_whole_geometry(self, block, times):
        gl = self.gl
        if "first_shift" not in block:
            self._leave_copies()
            if times > 1:
                gl.glDrawElementsInstanced(
                    GL_TRIANGLES, block["count"], gl_corners.GL_UNSIGNED_INT,
                    gl_corners.place(block["start"]), times)
                return
            gl.glDrawElements(GL_TRIANGLES, block["count"], gl_corners.GL_UNSIGNED_INT,
                              gl_corners.place(block["start"]))
            return
        levels, copies = self._place_levels(), self._copies()
        runs = levels.runs(block)
        if runs is None:
            copies.draw(MAIN_ARRAY, (self._shift_vbo, self._copy_floats), block["first_shift"],
                        block["copies"], times, (block["start"], block["count"]))
            return
        source = levels.buffer, self._copy_floats
        for level, first, count in runs:        # level 0, of this vertex array, is first
            if not count:
                continue
            if level:
                copies.draw(LEVELS_ARRAY, source, first, count, times,
                            levels.corners(block, level))
            else:
                copies.draw(MAIN_ARRAY, source, first, count, times,
                            (block["start"], block["count"]))
        if runs[-1][0]:
            gl.glBindVertexArray(self.vao)

    def _leave_copies(self):
        """The next draw of the mesh VAO is of no shared mesh."""
        if self._copies().leave(MAIN_ARRAY):
            self._ground_shares().bind(self.gl, GL_ARRAY_BUFFER, GL_FLOAT)
            self.gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)

    def _draw_runs(self, corners, times):
        """Draw *corners* (depth_groups.Group.corners), each run *times* times in a row."""
        gl, (counts, places, many) = self.gl, corners
        self._leave_copies()
        if times == 1:
            gl.glMultiDrawElements(
                GL_TRIANGLES, counts, gl_corners.GL_UNSIGNED_INT, places, many)
            return
        for count, begins in zip(counts, places):
            gl.glDrawElementsInstanced(
                GL_TRIANGLES, count, gl_corners.GL_UNSIGNED_INT, begins, times)

    def _copies(self):
        if self.__dict__.get("_copy_draws") is None:
            self._copy_draws = gl_copies.Copies(self.gl)
        return self._copy_draws

    def _place_levels(self):
        if self.__dict__.get("_crowd_meshes") is None:
            self._crowd_meshes = gl_place_levels.PlaceLevels(self.gl)
        return self._crowd_meshes

    def _choose_place_levels(self, viewer):
        """The audience's meshes for this frame; without perspective the camera
        counts as far away as the one with it would be."""
        from mesh_viewer import camera_distance
        flat = not (getattr(viewer, "perspective", None) is None or viewer.perspective.get())
        proj, view, _scale = self._camera(viewer)
        far = camera_distance(viewer.radius, viewer.zoom) if flat else None
        plays = getattr(viewer, "play", None)
        if self._place_levels().look(
                proj, view, far, getattr(getattr(viewer, "_bone_matrices", None), "stand", None),
                everybody=not (plays is not None and plays.get())):
            self._casters_moved()

    def _shared_corners(self):
        return self.__dict__.setdefault("_corner_list", gl_corners.Corners())

    def _ground_shares(self):
        return self.__dict__.setdefault("_ground_buffer", live_ground.ShareBuffer())

    def _move_ground(self, viewer):
        """Take over how far the viewer's ground is from the package's."""
        offset = getattr(viewer, "ground_offset", 0.0)
        if offset != self.__dict__.get("_ground_offset", 0.0):
            self._casters_moved()
        self._ground_offset = offset

    def _piece_moves(self):
        if self.__dict__.get("_pieces_apart") is None:
            self._pieces_apart = gl_exploded.PieceMoves(self.gl)
        return self._pieces_apart

    def pieces_numbered(self):
        """Whether the buffers know the pieces of the model they hold."""
        return self._piece_moves().numbers is not None

    def number_pieces(self, numbers):
        """Tell the corners which piece of the exploded view they belong to
        (gl_exploded.numbers); kept until the next model."""
        gl = self.gl
        gl.make_current()
        gl.glBindVertexArray(self.vao)
        self._copies().forget()
        self._ground_shares().upload(gl, numbers.corners, GL_ARRAY_BUFFER, GL_STATIC_DRAW,
                                     GL_FLOAT, live_ground.CORNER_FLOATS)
        self._shared_corners().divide(gl, numbers.corners)
        if numbers.copies:
            self._upload_joint_shifts(numbers.shifts, numbers.copies)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        self._piece_moves().numbers = numbers
        self._check_gl("number pieces")

    def _move_pieces(self, viewer):
        """Take over where the viewer's exploded view has the pieces, and where
        what it is cut with."""
        explosion = getattr(viewer, "explosion", None)
        moved = self._piece_moves().follow(explosion)
        self._slice_shape().floor = getattr(explosion, "floor", None)
        built = self._slice_shape().build_up(self.__dict__.get("scan"))
        if self._slice_shape().follow(self.__dict__.get("slice")) or moved or built:
            self._casters_moved()

    def _slice_shape(self):
        if self.__dict__.get("_slice") is None:
            self._slice = gl_slice.Slice(self.gl)
        return self._slice

    def _draw_slice_edges(self, opaque, blends=()):
        """The line where the slicing plane or the hole meets the walls, or the
        char and embers there, or the hologram and its line of light. Only that has
        the *blends* too: much of the ground is made of them."""
        gl, burns = self.gl, self._slice_shape().burns
        parts = [*opaque, *blends] if self._slice_shape().scans else opaque
        laid_over = burns or self._slice_shape().scans
        if laid_over:
            gl.glEnable(GL_BLEND)
            gl.glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ZERO, GL_ONE)
            gl.glDepthMask(GL_FALSE)
        with self._shared_settings().recording(gl):
            gl.glUniform1f(self.loc[gl_slice.EDGE_UNIFORM], gl_slice.EDGE_PIXELS)
            if burns:
                gl.glUniform4f(self.loc[gl_slice.GLOW_UNIFORM], *self._slice_shape().glow)
        gl.glEnable(GL_POLYGON_OFFSET_FILL)
        gl.glPolygonOffset(-1.0, -1.0)
        self._begin_blocks("slice edges")
        for _depth, block, factor, mode, texture, alpha_cutoff in parts:
            self._draw_block(block, factor, mode, texture, flat=1.0, flat_color=CUT_COLOR,
                             alpha_cutoff=alpha_cutoff)
        self._use_version()
        gl.glDisable(GL_POLYGON_OFFSET_FILL)
        with self._shared_settings().recording(gl):
            gl.glUniform1f(self.loc[gl_slice.EDGE_UNIFORM], 0.0)
        if laid_over:
            gl.glDepthMask(GL_TRUE)
            gl.glDisable(GL_BLEND)

    def _look_ahead(self, parts):
        """Record some materials of *parts* for the hologram, which draws them in the
        run "slice edges" (gl_ahead)."""
        def apply(number):
            _depth, block, factor, mode, texture, alpha_cutoff = parts[number]
            self._apply_material(block["material"], factor, mode, texture, 1.0, CUT_COLOR,
                                 alpha_cutoff)

        self._begin_blocks("slice edges")
        self.__dict__.setdefault("_ahead", gl_ahead.Ahead()).go_on(
            self._block_states, len(parts), apply)
        self._use_version()

    def update_cloth(self, ranges, casters=True):
        """Rewrite simulated cloth corners in the vertex buffer (viewer_cloth).

        *ranges*: (first vertex, interleaved floats in upload()'s layout);
        *casters*: whether they throw a shadow, which is then drawn again.
        """
        if not ranges:
            return
        gl = self.gl
        gl.make_current()
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        stride_bytes = (16 if getattr(self.model, "skin", None) is not None else 8) * 4
        for first_vertex, floats in ranges:
            pointer, count = floats.buffer_info()
            self._shared_corners().loosen(gl, first_vertex, 4 * count // stride_bytes)
            gl.glBufferSubData(GL_ARRAY_BUFFER, first_vertex * stride_bytes, count * 4,
                               ctypes.c_void_p(pointer))
        if casters:
            self._casters_moved()

    # -- Anno 1800 plant wind (plant_wind_1800) --------------------------
    def _plant_wind(self):
        return self.__dict__.setdefault("_wind", plant_wind_1800.WindState())

    def _advance_plant_wind(self, viewer):
        """Plants sway on the viewer's playback clock (paused with it)."""
        light = getattr(self, "game_lighting", None) or {}
        if light:
            strength = light.get("wind_strength")
            game = str(light.get("game") or "")
            if game in ("117", "1800"):
                plant_wind_117.set_ambient_wind(game, strength)
                plant_wind_1800.set_ambient_wind(game, strength)
        wind = self._plant_wind()
        if not wind.enabled:
            return
        seconds_of = getattr(viewer, "effect_seconds", None)
        seconds = float(seconds_of()) if callable(seconds_of) else 0.0
        game = plant_wind_1800.wind_game(self.model, str(light.get("game") or ""))
        blows = plant_wind_1800.model_wind(self.model, game)[1]
        wind.wind = session_winds.WINDS[game].wind(seconds, blows)
        wind.way = session_winds.WINDS[game].way(seconds, blows)
        wind.gale = session_winds.WINDS[game].gale
        air = session_winds.air()
        wind.air = air.mirrored() if getattr(self.model, "mirror_x", False) else air
        if seconds != wind.seconds:
            wind.seconds = seconds
            self._casters_moved()
        wind.noise_texture = self._plant_wind_map("water_noise", "noiseTexture")
        wind.gust_texture = self._plant_wind_map("plant_wind_gust", "gustTexture")

    def _plant_wind_map(self, role, slot):
        """The *role* GL texture of the first plant-wind material with a *slot*
        map (cNoiseTex2 / 117 cWindTex), or 0."""
        infos = getattr(self.model, "material_info", {}) or {}
        for material, info in infos.items():
            if (info.get("plant_wind") or {}).get(slot) is not None:
                texture = self._map_texture_for(role, material)
                return 0 if texture == self._white else texture
        return 0

    def _bind_plant_wind(self, locations):
        self._plant_wind().bind(self.gl, locations, GL_TEXTURE_2D, GL_TEXTURE0, self._white)
        self.gl.glUniform1f(locations[live_ground.OFFSET_UNIFORM],
                            self.__dict__.get("_ground_offset", 0.0))
        self._piece_moves().bind(locations)
        self._place_texture().bind(locations)
        self._slice_shape().bind(locations)

    def _shader_defines(self, viewer):
        """Shipped defines.fxh of the loaded game, read from the archives once."""
        engine = getattr(viewer, "engine_files", None)
        game = str(engine[0]) if engine else ""
        read_entry = engine[1] if engine and len(engine) > 1 else None
        cache = self.__dict__.setdefault("_shader_defines_cache", {})
        key = (game, id(read_entry))
        if key not in cache:
            cache[key] = shader_defines.load_defines(game, read_entry)
        return cache[key]

    def _build_skin_program(self):
        # The palette lives in a float texture (texelFetch), so the rig size
        # is not capped by the driver's uniform budget (a 250-joint ship hull
        # overflowed the old mat4[240] array and lost its animation).
        self.skin_program, self.skin_loc = self._build_version(
            True, gl_shader_versions.SURFACE)
        self._max_bones = BONE_TEXTURE_LIMIT
        self._build_skin_shadow()

    def _build_skin_shadow(self):
        try:
            (self.skin_shadow_program, self.skin_shadow_loc,
             self._skin_shadow_table) = gl_depth_table.build(
                self, _SKINNED_SHADOW_VERTEX_SHADER, _SHADOW_FRAGMENT_SHADER, "skinned shadow",
                _SHADOW_UNIFORMS + ("u_bone_tex", "u_bone_count", "u_dither"))
        except GLUnavailable as exc:
            _dbg_viewer("skinned shadow program FAILED; animated shadows use the bind pose",
                        error=str(exc).strip()[:300])
            self.skin_shadow_program = 0
        if self.skin_shadow_program:
            self._report_uniforms("skinned shadow", self.skin_shadow_loc)

    def _version_sources(self, skinned, version, purpose=""):
        """``(label, (vertex text, fragment text))`` of one version of the scene shader.
        *purpose*: LAMP_SHADOWS, with Anno 117's lamp shadows; SURFACE_NORMALS,
        drawing the surface normal for that game's occlusion."""
        layout = None
        if isinstance(version, tuple):
            version, layout = version
        label = f"{'skinned' if skinned else 'main'} {version}{purpose and ' ' + purpose}"
        fragment = gl_shader_versions.source(_FRAGMENT_SHADER, version)
        if version == gl_shader_versions.STONE:
            fragment = terrain_stone_1800.scene(fragment) or gl_shader_versions.source(
                _FRAGMENT_SHADER, gl_shader_versions.SURFACE)
        if purpose == SURFACE_NORMALS:
            fragment = gl_ambient_occlusion_117.normals_source(fragment)
        elif purpose == LAMP_SHADOWS:
            fragment = lamp_shadow_glsl_117.scene(fragment, *lamp_shadow_rules_117.read())
        sources = (_SKINNED_VERTEX_SHADER if skinned else _VERTEX_SHADER, fragment)
        if layout is not None:
            sources = gl_material_table.tabled(*sources, layout)
        return label, sources

    def _build_version(self, skinned, version, purpose=""):
        """``(program, locations)`` of one version of the scene shader.
        *purpose*: as for _version_sources."""
        gl = self.gl
        label, sources = self._version_sources(skinned, version, purpose)
        begun = self._begun_versions.pop((skinned, version, purpose), None)
        program = self._build_program(*sources, label, begun=begun)
        loc = gl_shader_versions.locations(
            gl, program, _SKIN_UNIFORMS if skinned else _MAIN_UNIFORMS)
        used = gl_shader_versions.used_names(sources)
        self._report_uniforms(label, {
            name: place for name, place in loc.items() if name in used})
        gl.glUseProgram(program)
        # The shadow map is of another kind than the colour texture: they
        # may not share a slot, also before the first shadow is drawn.
        for name, unit in (("u_tex", 0), ("u_shadow_map", 1), ("u_normal_map", 2),
                           ("u_mr_map", 3), ("u_ao_map", 4), ("u_dye_map", DYE_UNIT),
                           ("u_second_diffuse", SECOND_DIFFUSE_UNIT),
                           ("u_second_normal", SECOND_NORMAL_UNIT),
                           ("u_wind_ripple", WIND_RIPPLE_UNIT)):
            gl.glUniform1i(loc[name], unit)
        if purpose == LAMP_SHADOWS:
            gl.glUniform1i(gl.glGetUniformLocation(program, b"u_lamp_atlas"), LAMP_ATLAS_UNIT)
        return program, loc

    def _version_key(self, version):
        """*version* with what is drawn now: ``(skinned, version, purpose)``."""
        return (bool(getattr(self, "_draws_skinned", False)), version,
                SURFACE_NORMALS if self.__dict__.get("_draws_normals")
                else LAMP_SHADOWS if self.__dict__.get("_lamps_shadowed") else "")

    def _version_made(self, version):
        """Whether _use_version can take *version* without a stop. If not, the driver makes
        it beside the drawing from now on."""
        key = self._version_key(version)
        if key in self._other_versions or not gl_programs.can(self.gl):
            return True
        begun = self._begun_versions.get(key)
        if begun is None:
            _label, sources = self._version_sources(*key)
            self._begun_versions[key] = gl_programs.begin(self.gl, *sources)
            return False
        return gl_programs.is_made(self.gl, begun)

    def _use_version(self, version=gl_shader_versions.SURFACE):
        """Draw with *version* of the scene shader from now on. Whoever draws
        with another one goes back to SURFACE, which all other code expects."""
        skinned, _version, purpose = self._version_key(version)
        if version == gl_shader_versions.SURFACE and not purpose:
            self.program, self.loc = ((self.skin_program, self.skin_loc) if skinned
                                      else (self._base_program, self._base_loc))
        else:
            made = self._other_versions.get((skinned, version, purpose))
            if made is None:
                made = self._other_versions[skinned, version, purpose] = self._build_version(
                    skinned, version, purpose)
            self.program, self.loc = made
        self._version = version
        self.gl.glUseProgram(self.program)
        grid = self.__dict__.get("_lamp_grid")
        if grid is not None:
            grid.attach(self.program)
        self._shared_settings().give(self.program, self.loc)

    def _shared_settings(self):
        """What all versions of the scene shader have in common."""
        return self.__dict__.setdefault("_shared", gl_shader_versions.SharedSettings())

    def set_bones(self, matrices, fades=None):
        """Upload joint skinning matrices (column-major, one per joint).

        *fades* maps joints to the opacity of the actor or decal they belong
        to (CompositeRig.opacities). What it lacks to 1 travels in the
        matrix's bottom row, which no vertex position needs.

        Joints past the list keep the identity, which is the bind pose for a
        joint the clip does not touch only if its rest transform is folded into
        the matrix — callers pass one matrix per joint they animate and let the
        rest fall back to identity, so a partial list is only safe for clips
        that cover the whole rig (Anno clips do: track count == joint count).
        """
        if not self.skin_program:
            return
        self.gl.make_current()
        gl = self.gl
        limit = getattr(self, "_max_bones", BONE_TEXTURE_LIMIT)
        if len(matrices) > limit and not getattr(self, "_bone_overflow_logged", False):
            self._bone_overflow_logged = True
            _dbg_viewer("model needs more bones than the GPU shader holds",
                        joints=len(matrices), gpu_limit=limit)
        count = max(1, min(len(matrices), limit))
        width, rows = self.palette_size(count)
        # 256 matrices fill one 1,024-texel row, so they follow one another.
        flat = array("f", chain.from_iterable(matrices[:count] or (IDENTITY_MAT4,)))
        flat.frombytes(bytes((width * rows * 4 - len(flat)) * flat.itemsize))
        for slot, opacity in (fades or {}).items():
            if slot < count:
                flat[slot * 16 + 3] = 1.0 - opacity
        values = (ctypes.c_float * len(flat)).from_buffer(flat)
        self.palette_texture(width, rows, ctypes.cast(values, ctypes.c_void_p))
        self._use_palette(count, fades)

    def pose_bones(self, tables, frame):
        """Pose a package on the graphics card (gl_pose) in place of
        set_bones; raises RuntimeError or GLUnavailable when it cannot."""
        if not self.skin_program:
            return
        bones = len(tables.skin)
        if bones > getattr(self, "_max_bones", BONE_TEXTURE_LIMIT):
            raise RuntimeError(f"{bones} joints exceed the bone texture")
        self.gl.make_current()
        if self.__dict__.get("_pose_pass") is None:
            import gl_pose
            self._pose_pass = gl_pose.PosePass(self)
        self._pose_pass.draw(tables, frame)
        self._use_palette(bones, tables.skin.opacities())

    @staticmethod
    def palette_size(bones):
        """Texels and rows of the bone texture: 4 a bone, 256 bones a row."""
        rows = (bones + 255) // 256
        return (1024 if rows > 1 else bones * 4), rows

    def palette_texture(self, width, rows, pixels=None):
        """The bone texture in this size, filled with *pixels* when given."""
        gl = self.gl
        if not getattr(self, "_bone_tex", 0):
            tex = ctypes.c_uint()
            gl.glGenTextures(1, ctypes.byref(tex))
            self._bone_tex = tex.value
            self._bone_tex_size = None
        gl.glActiveTexture(GL_TEXTURE0 + BONE_TEXTURE_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D, self._bone_tex)
        if getattr(self, "_bone_tex_size", None) == (width, rows):
            # Every animation frame lands here: refill the storage in place
            # instead of reallocating it (glTexImage2D) and resetting filters.
            if pixels is not None:
                gl.glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, width, rows, GL_RGBA, GL_FLOAT,
                                   pixels)
        else:
            gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, width, rows, 0, GL_RGBA, GL_FLOAT,
                            pixels)
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
            _dbg_viewer("bone texture allocated", width=width, rows=rows,
                        previous=getattr(self, "_bone_tex_size", None))
            self._bone_tex_size = (width, rows)
        gl.glActiveTexture(GL_TEXTURE0)
        return self._bone_tex

    def _use_palette(self, count, fades):
        """Point the skinned programs at the *count* bones of the texture,
        with the dither pattern for the half shown ones of *fades*."""
        gl = self.gl
        # NOT FOUND: (0, 0) clips nothing, so a fading mesh is drawn whole.
        pattern = fades and (shader_sources.dither_pattern(shader_sources.current_game())
                             or (0.0, 0.0))
        gl.glUseProgram(self.skin_program)
        with self._shared_settings().recording(gl):
            gl.glUniform1i(self.skin_loc["u_bone_tex"], BONE_TEXTURE_UNIT)
            gl.glUniform1i(self.skin_loc["u_bone_count"], count)
            if pattern:
                gl.glUniform2f(self.skin_loc["u_dither"], *pattern)
        self._bone_count = count
        if getattr(self, "skin_shadow_program", 0):
            gl.glUseProgram(self.skin_shadow_program)
            gl.glUniform1i(self.skin_shadow_loc["u_bone_tex"], BONE_TEXTURE_UNIT)
            gl.glUniform1i(self.skin_shadow_loc["u_bone_count"], count)
            if pattern:
                gl.glUniform2f(self.skin_shadow_loc["u_dither"], *pattern)
            self._casters_moved()
        gl.glUseProgram(self.program)

    def _upload_identity_bones(self):
        self.set_bones([])

    # -- textures ------------------------------------------------------
    def _gl_extensions(self):
        """Upper-case extension names exposed by the current context."""
        cached = self.__dict__.get("_extension_names")
        if cached is not None:
            return cached
        gl = self.gl
        names = set()
        try:
            if hasattr(gl, "glGetStringi") and hasattr(gl, "glGetIntegerv"):
                count = ctypes.c_int(0)
                gl.glGetIntegerv(GL_NUM_EXTENSIONS, ctypes.byref(count))
                for index in range(max(0, count.value)):
                    raw = gl.glGetStringi(GL_EXTENSIONS, index)
                    if raw:
                        names.add(raw.decode("ascii", "ignore").upper()
                                  if isinstance(raw, bytes) else str(raw).upper())
            elif hasattr(gl, "glGetString"):
                raw = gl.glGetString(GL_EXTENSIONS)
                if raw:
                    text = (raw.decode("ascii", "ignore")
                            if isinstance(raw, bytes) else str(raw))
                    names.update(part.upper() for part in text.split())
        except Exception:  # noqa: BLE001 - a missing query only disables the fast path
            names = set()
        self._extension_names = names
        return names

    def _supports_compressed_dds(self, parsed):
        if not hasattr(self.gl, "glCompressedTexImage2D"):
            return False
        required = dds_mips.supported_extensions(parsed["format"])
        if not required:
            return False
        names = self._gl_extensions()
        return any(name.upper() in names for name in required)

    def _upload_compressed_dds(self, parsed):
        """Upload the shipped block stream and every shipped mip level.

        Like the engine: Anno1800.exe ZFE::vfunc16 (0x141d67d10) creates the
        texture with the file's own mip count (desc +0x24 & 0x3ff) through
        rd3d::CCommandContext12::CreateTexture and copies the shipped levels
        in; it builds a chain only when the file has none. A short shipped
        chain (some BC7 maps stop at 7-8 of 13 levels) is therefore sampled
        with its mips: GL_TEXTURE_MAX_LEVEL ends the chain at the last
        shipped level instead of dropping all of them.
        """
        gl = self.gl
        levels = parsed["levels"]
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_2D, tex)
        for level, (width, height, payload) in enumerate(levels):
            buffer = ctypes.create_string_buffer(payload, len(payload))
            gl.glCompressedTexImage2D(
                GL_TEXTURE_2D, level, parsed["gl_format"], width, height, 0,
                len(payload), ctypes.cast(buffer, ctypes.c_void_p))
        mipmapped = len(levels) > 1
        if mipmapped and not parsed["complete"]:
            gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_LEVEL, len(levels) - 1)
        self._configure_texture(tex.value, mipmapped)
        return tex.value

    def _upload_movement(self, width, height, pixels):
        """A movement picture as shipped: read texel by texel, never blended
        (functions_vat2.fxh samples it with a point clamp sampler)."""
        gl = self.gl
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_2D, tex)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA16F, width, height, 0, GL_RGBA, GL_HALF_FLOAT,
                        ctypes.cast(ctypes.c_char_p(pixels), ctypes.c_void_p))
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_NEAREST),
                            (GL_TEXTURE_MAG_FILTER, GL_NEAREST),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        return tex.value

    def _configure_texture(self, tex, mipmapped):
        gl = self.gl
        gl.glBindTexture(GL_TEXTURE_2D, tex)
        gl.glTexParameteri(
            GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER,
            GL_LINEAR_MIPMAP_LINEAR if mipmapped else GL_LINEAR)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT)
        anisotropy = self.__dict__.get("_max_anisotropy")
        if anisotropy is None:
            # A stale error from an earlier draw must not skip the query and
            # leave every later texture at 1x (soft ground at grazing angles).
            while gl.glGetError() != GL_NO_ERROR:
                pass
            value = ctypes.c_float(1.0)
            gl.glGetFloatv(GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT, ctypes.byref(value))
            engine_limit = getattr(self, "max_anisotropy", None)
            anisotropy = (min(float(engine_limit), value.value)
                          if (engine_limit is not None
                              and gl.glGetError() == GL_NO_ERROR
                              and value.value > 1.0) else 0.0)
            self._max_anisotropy = anisotropy
        if anisotropy > 1.0:
            gl.glTexParameterf(GL_TEXTURE_2D, GL_TEXTURE_MAX_ANISOTROPY_EXT, anisotropy)

    def _upload_texture(self, image):
        gl = self.gl
        if self.__dict__.get("_block_states"):
            self._block_states.forget_current()     # it binds a texture
        dds = getattr(image, "anno_dds", None)
        if dds:
            movement = vertex_animation_117.picture(dds)
            if movement:
                return self._upload_movement(*movement)
            parsed = dds_mips.parse_compressed_dds(dds)
            if parsed is not None and self._supports_compressed_dds(parsed):
                return self._upload_compressed_dds(parsed)
        if image.mode != "RGBA":
            image = image.convert("RGBA")
        width, height = image.size
        data = image.tobytes()
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_2D, tex)
        pixels = ctypes.cast(ctypes.c_char_p(data), ctypes.c_void_p)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0, GL_RGBA,
                        GL_UNSIGNED_BYTE, pixels)
        gl.glGenerateMipmap(GL_TEXTURE_2D)
        self._configure_texture(tex.value, True)
        return tex.value

    def set_textures(self, textures):
        self.gl.make_current()
        self.textures = textures or {}
        self._forget_materials()
        for tex in set(self._tex_ids.values()):
            value = ctypes.c_uint(tex)
            self.gl.glDeleteTextures(1, ctypes.byref(value))
        self._tex_ids = {}
        self._tex_by_image = {}
        self._alpha_floors().forget()
        self._shadow_key = None

    def _texture_for(self, material):
        if material in self._tex_ids:
            return self._tex_ids[material]
        image = (self.textures or {}).get(material)
        if image is None:
            return self._white
        tex = self._upload_shared(self.__dict__.setdefault("_tex_by_image", {}), image)
        self._tex_ids[material] = tex
        return tex

    def _upload_shared(self, by_image, image):
        """One GL texture per image object: package materials share images
        (merge_glb_instances keeps one copy of identical part textures), and
        a texture per material re-uploaded the same pixels (the dam package:
        203 uploads, 2.1 GB, of 101 images)."""
        found = by_image.get(id(image))
        if found is not None and found[0] is image:
            return found[1]
        tex = self._upload_texture(image)
        by_image[id(image)] = (image, tex)
        return tex

    # Engine shaders this viewer has no own path for: they draw as the
    # default PBR model shader, and the trace says so.
    _APPROXIMATED_SHADERS = {
        "mine_cutout", "cutout", "destruct", "liquid",
        "flipbook", "mockup", "icon", "vertex_anim", "planet", "planet_water",
        "skin", "hair",
    }

    def _kind_of(self, material):
        cache = self.__dict__.setdefault("_kinds", {})
        if material not in cache:
            info = (getattr(self.model, "material_info", {}) or {}).get(material) or {}
            cache[material] = shader_kind(info)
        return cache[material]

    scroll_seconds = 0.0  # the viewer clock of the frame being drawn

    def _parallax_rules(self):
        """The loaded game's parallax numbers (None: NOT FOUND, drawn flat)."""
        if "_parallax_numbers" not in self.__dict__:
            self._parallax_numbers = parallax_rules.rules(shader_sources.current_game())
        return self._parallax_numbers

    def _color_detail_of(self, material):
        """Gradient factor of a material's colour texture (texture_detail_117)."""
        if shader_sources.current_game() != texture_detail_117.GAME:
            return texture_detail_117.PLAIN
        cache = self.__dict__.setdefault("_color_details", {})
        if material not in cache:
            info = (getattr(self.model, "material_info", {}) or {}).get(material) or {}
            cache[material] = texture_detail_117.colour_gradient_scale(
                info.get("shader_effect", ""))
        return cache[material]

    def _trace_materials(self, model, skinned):
        """One log line per material: what the engine shader is and how the
        viewer actually draws it (blend mode, culling, base texture)."""
        try:
            infos = getattr(model, "material_info", {}) or {}
            alphas = getattr(model, "material_alpha", {}) or {}
            counts = {block["material"]: block["count"] * block["copies"] // 3
                      for block in self.blocks}
            for material, triangles in sorted(counts.items()):
                info = infos.get(material) or {}
                shader = info.get("shader_name") or ""
                mapped = bool(shader) or info.get("shader_id") in (None, -1)
                _dbg_viewer(
                    "material draw",
                    material=material, name=info.get("material_name", ""),
                    shader_id=info.get("shader_id"), shader=shader or "UNMAPPED",
                    viewer_path=({1: "water", 2: "glass", 3: "decal"}.get(shader_kind(info))
                                 or ("default PBR (approximation)"
                                     if not mapped or (shader in self._APPROXIMATED_SHADERS
                                                       and not info.get("pieces"))
                                     else "model PBR")),
                    alpha=alphas.get(material, "OPAQUE"),
                    cull_back=should_cull_back_faces(info),
                    has_texture=bool(material in (getattr(model, "embedded_textures", None) or {})
                                     or (self.textures or {}).get(material) is not None),
                    triangles=triangles, skinned=bool(skinned))
        except Exception as exc:  # noqa: BLE001 - tracing must never break upload
            _dbg_viewer("material trace failed", error=str(exc))

    # -- material maps (normal / metallic / AO) ------------------------
    def set_material_maps(self, maps, surfaces=None):
        """Upload the Anno normal and metallic maps the GLB carries.

        ``maps`` is ``{"normal": {material: Image}, "metallic_roughness": {...}}``;
        ``surfaces`` holds the per-material channel interpretation built by
        ``GlbModel._material_surfaces``.  Without them the old base-colour-only
        path still runs (all flags default to zero).
        """
        gl = self.gl
        gl.make_current()
        self._forget_materials()
        for role in MATERIAL_MAP_ROLES:
            for tex in set(self._map_tex_ids.get(role, {}).values()):
                value = ctypes.c_uint(tex)
                gl.glDeleteTextures(1, ctypes.byref(value))
        self._map_tex_ids = {role: {} for role in MATERIAL_MAP_ROLES}
        self._map_tex_by_image = {}
        self._material_maps = maps or {}
        self._material_surfaces = surfaces or {}
        self._shadow_key = None
        roles_by_material = {}
        for role, images in self._material_maps.items():
            for material in (images or {}):
                roles_by_material.setdefault(material, []).append(role)
        for block in getattr(self, "blocks", ()) or ():
            material = block["material"]
            _dbg_viewer("material maps", material=material,
                        maps=sorted(roles_by_material.get(material, [])) or ["none"],
                        surface={k: v for k, v in self._surface_for(material).items()
                                 if not isinstance(v, (list, tuple, dict))})
        self._lamps_shadowed = False    # until the new model has a map
        self._prepare_versions()

    def _prepare_versions(self):
        """Build now what the model's materials are drawn with, hidden ones
        too: a shader the driver rejects must fail while the viewer can still
        fall back, not when a part is shown later."""
        needed = {gl_shader_versions.version_for(
            self._kind_of(block["material"]),
            self._surface_for(block["material"]).get("has_splat"), False,
            self._surface_for(block["material"]).get("stone"))
            for block in getattr(self, "blocks", ()) or ()}
        needed.discard(gl_shader_versions.SURFACE)
        for version in sorted(needed):
            self._use_version(version)
        if needed:
            self._use_version()

    def _bind_splat(self, surface, material):
        """Splat-ground uniforms and its five textures (units 8-12)."""
        gl = self.gl
        has_splat = int(surface.get("has_splat", 0))
        gl.glUniform1i(self.loc["u_has_splat"], has_splat)
        gl.glUniform4f(self.loc["u_splat_enabled"],
                       *surface.get("splat_enabled", (0.0, 0.0, 0.0, 0.0)))
        gl.glUniform4f(self.loc["u_splat_tiling"],
                       *surface.get("splat_tiling", (1.0, 1.0, 1.0, 1.0)))
        gl.glUniform1i(self.loc["u_splat_world"], int(surface.get("splat_world", 0)))
        gl.glUniform1i(self.loc["u_splat_mix"], int(surface.get("splat_mix", 0)))
        names = ("u_splat_map", "u_splat_r", "u_splat_g", "u_splat_b", "u_splat_a")
        for offset, (name, role) in enumerate(zip(names, ("splat_map",) + SPLAT_LAYER_ROLES)):
            unit = SPLAT_MAP_UNIT + offset
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D,
                             self._map_texture_for(role, material) if has_splat else self._white)
            gl.glUniform1i(self.loc[name], unit)
        normal_flags = surface.get("splat_normal_enabled", (0.0, 0.0, 0.0, 0.0))
        gl.glUniform4f(self.loc["u_splat_normal_enabled"], *normal_flags)
        gl.glUniform1i(self.loc["u_splat_mix_normal"],
                       int(surface.get("splat_mix_normal", 0)))
        for offset, (name, role) in enumerate(zip(
                ("u_splat_n_r", "u_splat_n_g", "u_splat_n_b", "u_splat_n_a"),
                SPLAT_NORMAL_ROLES)):
            unit = SPLAT_NORMAL_UNIT + offset
            bound = has_splat and int(normal_flags[offset]) if has_splat else 0
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D,
                             self._map_texture_for(role, material) if bound else self._white)
            gl.glUniform1i(self.loc[name], unit)

    def _bind_alpha_fade(self, surface, material):
        """Decal edge-fade uniforms and its two textures (units 13-14)."""
        gl = self.gl
        mode = int(surface.get("has_alpha_fade", 0))
        parallax = int(surface.get("has_parallax", 0))
        blend_height = int(surface.get("material_blend_height", 0))
        gl.glUniform1i(self.loc["u_has_alpha_fade"], mode)
        gl.glUniform2f(self.loc["u_fade_range"], *surface.get("fade_range", (0.4, 1.0)))
        for offset, (name, role) in enumerate(zip(("u_alpha_fade", "u_height_fade"),
                                                  ALPHA_FADE_ROLES)):
            unit = ALPHA_FADE_UNIT + offset
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            bound = mode or (role == "height_fade" and (parallax or blend_height))
            gl.glBindTexture(GL_TEXTURE_2D,
                             self._map_texture_for(role, material) if bound else self._white)
            gl.glUniform1i(self.loc[name], unit)

    def _bind_wind_ripple(self, surface, material, locations):
        """Uniforms of the ripples (WIND_RIPPLES_ENABLED, cloth) for a program."""
        gl = self.gl
        on = int(surface.get("has_wind_ripple", 0))
        loc = locations.get
        gl.glUniform1i(loc("u_ripple_on", -1), on)
        gl.glUniform1f(loc("u_ripple_tiling", -1),
                       float(surface.get("ripple_tiling", 0.2))
                       if on else 0.2)
        gl.glUniform1f(loc("u_ripple_speed", -1),
                       float(surface.get("ripple_speed", 1.0)) if on else 1.0)
        gl.glUniform1f(loc("u_ripple_mesh_intensity", -1),
                       float(surface.get("ripple_mesh_intensity", 0.2))
                       if on else 0.2)
        gl.glUniform1f(loc("u_ripple_normal_intensity", -1),
                       float(surface.get("ripple_normal_intensity", 0.2))
                       if on else 0.2)
        gl.glUniform2f(loc("u_ripple_scroll", -1), *surface.get("ripple_scroll", (0.0, 0.0)))
        gl.glUniform1i(loc("u_ripple_vertex_color", -1),
                       int(surface.get("ripple_vertex_color", 0)) if on else 0)
        gl.glActiveTexture(GL_TEXTURE0 + WIND_RIPPLE_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("wind_ripple", material)
                         if on else self._white)
        gl.glUniform1i(loc("u_wind_ripple", -1), WIND_RIPPLE_UNIT)

    def _bind_window_room(self, surface, material):
        """The room behind a material's windows (window_interior_117)."""
        room = surface.get("window_room")
        rules = window_interior_117.numbers() if room else None
        window_interior_117.bind(self.gl, self.loc, room, rules, [
            (unit, name, self._map_texture_for(role, material) if room else self._white)
            for unit, name, role in (
                (WINDOW_WALL_UNIT, "u_window_wall", "window_wall"),
                (WINDOW_MASK_UNIT, "u_window_mask", "window_mask"))])

    def _bind_stone(self, stone, material):
        """The landscape's stone on a rock (terrain_stone_1800)."""
        terrain_stone_1800.bind(
            self.gl, self.loc, stone, -1.0 if getattr(self.model, "mirror_x", False) else 1.0,
            [(STONE_UNIT + place, name, self._map_texture_for(role, material))
             for place, (role, (_slot, name)) in enumerate(terrain_stone_1800.TEXTURES.items())])

    def _bind_pieces(self, surface, material, locations):
        """Where a material's broken pieces fly (vertex_animation_117)."""
        piece = surface.get("pieces")
        vertex_animation_117.bind(self.gl, locations, piece, [
            (unit, name, self._map_texture_for(role, material))
            for unit, name, role in (
                (PIECE_POSITION_UNIT, "u_piece_position", "piece_position"),
                (PIECE_ROTATION_UNIT, "u_piece_rotation", "piece_rotation"))] if piece else (),
            getattr(self.model, "piece_repeat", 0.0))

    def _bind_water(self, surface, material):
        """model_water.fx uniforms and textures (units 16-20) of a water
        block (mesh_viewer._water_surface)."""
        gl = self.gl
        loc = self.loc
        water = surface.get("water") or {}
        flow = int(water.get("flow", 0))
        foam = int(water.get("foam_map", 0))
        gl.glUniform1i(loc["u_water_117"], 1 if water.get("game") == "117" else 0)
        gl.glUniform1i(loc["u_water_flow"], flow)
        gl.glUniform1f(loc["u_wave_side"],
                       -1.0 if getattr(self.model, "mirror_x", False) else 1.0)
        gl.glUniform1i(loc["u_water_foam_map"], foam)
        noise = int(water.get("noise_map", 0))
        gl.glUniform1i(loc["u_water_noise_map"], noise)
        ripples = self.__dict__.get("_ripples")
        shows_ripples = ripples is not None and water.get("game") == water_ripples_117.GAME
        gradients = self.__dict__.get("_wave_gradients")
        waves = ripples.texture if shows_ripples else getattr(gradients, "texture", 0)
        caustics = ripples.settings.caustics() if shows_ripples else (0.0,) * 7
        gl.glUniform3f(loc["u_water_caustic"], *caustics[:3])
        gl.glUniform4f(loc["u_water_caustic_curve"], *caustics[3:])
        gl.glUniform1i(loc["u_water_small_waves"],
                       1 if waves and water.get("small_waves") and water.get("wave_height") else 0)
        gl.glActiveTexture(GL_TEXTURE0 + WATER_WAVES_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, waves)
        gl.glUniform1i(loc["u_water_waves"], WATER_WAVES_UNIT)
        depth_tex = self.__dict__.get("_water_depth")
        gl.glUniform1i(loc["u_water_has_depth"], 1 if depth_tex else 0)
        for unit, name, texture in (
                (WATER_FLOW_UNIT, "u_water_flow_map",
                 self._map_texture_for("water_flow", material) if flow else self._white),
                (WATER_FOAM_UNIT, "u_water_foam_tex",
                 self._map_texture_for("water_foam", material) if foam else self._white),
                (WATER_DEPTH_UNIT, "u_water_depth",
                 depth_tex[1] if depth_tex else self._white),
                (WATER_NOISE_UNIT, "u_water_noise_tex",
                 self._map_texture_for("water_noise", material) if noise else self._white)):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(loc[name], unit)
        scene = self.__dict__.get("_water_scene") or 0
        gl.glUniform1i(loc["u_water_has_scene"], 1 if scene and depth_tex else 0)
        if scene:
            gl.glActiveTexture(GL_TEXTURE0 + SECOND_DIFFUSE_UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, scene)
        mirror = self.__dict__.get("_water_mirror") if scene and depth_tex else None
        gl.glUniform1i(loc["u_water_mask"],
                       1 if self.__dict__.get("_masks_water") else 0)
        gl.glUniform1i(loc["u_water_has_mirror"], 1 if mirror else 0)
        if mirror:
            texture, use = mirror
            gl.glUniform4f(loc["u_water_mirror_use"], *use)
            gl.glActiveTexture(GL_TEXTURE0 + WATER_MIRROR_UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(loc["u_water_mirror"], WATER_MIRROR_UNIT)
        gl.glUniform1i(loc["u_water_diffuse"], int(water.get("diffuse", 0)))
        gl.glUniform4f(loc["u_water_box"], *(water.get("box") or (0.0,) * 4))
        detail = int(bool(water.get("detail") and water.get("detail_normal")))
        gl.glUniform1i(loc["u_water_detail"], detail)
        if detail:
            for unit, role in ((SECOND_NORMAL_UNIT, "water_detail"),
                               (DYE_UNIT, "water_detail_normal")):
                gl.glActiveTexture(GL_TEXTURE0 + unit)
                gl.glBindTexture(GL_TEXTURE_2D, self._map_texture_for(role, material))
        gl.glUniform1i(loc["u_water_alpha_is_water"], int(water.get("alpha_is_water", 0)))
        flipbook = water.get("flipbook") or (0.0,) * 6
        gl.glUniform4f(loc["u_water_flipbook"], *flipbook[:4])
        gl.glUniform2f(loc["u_water_flipbook_tiling"], *flipbook[4:])
        for name, key in (
                ("u_water_opaque_alpha", "opaque_alpha"),
                ("u_water_distortion", "distortion"),
                ("u_water_tex_scale", "tex_scale"),
                ("u_water_flow_speed", "flow_speed"),
                ("u_water_normal_intensity", "normal_intensity"),
                ("u_water_depth_amount", "depth"),
                ("u_water_depth_fade", "depth_fade"),
                ("u_water_reflectivity", "reflectivity"),
                ("u_water_foam", "foam"),
                ("u_water_gloss_factor", "gloss_factor"),
                ("u_water_absorption", "absorption"),
                ("u_water_scattering", "scattering"),
                ("u_water_wave_height", "wave_height"),
                ("u_water_small_scale", "small_scale")):
            # mesh_viewer._water_surface reported what is NOT FOUND. Zero is
            # the program's own default; without it the value of the water
            # drawn before would stay, also the other game's.
            gl.glUniform1f(loc[name], float(water.get(key) or 0.0))

    def _update_water_depth(self, viewer, width, height):
        """Depth of the opaque scene from the camera, for the water shader's
        shoreline foam and soft edge (model_water.fx reads cDepthBufferCopy).
        Drawn only when a water block is shown; None otherwise."""
        self._water_depth = None
        if width < 8 or height < 8 or not any(
                self._kind_of(block["material"]) == 1 for block in self._shown_blocks()):
            return
        if "_wave_gradients" not in self.__dict__:
            engine_files = getattr(viewer, "engine_files", None)
            self._ripples = water_ripples_117.open_ripples(
                self, engine_files, getattr(viewer, "game_lighting", None))
            self._wave_gradients = self._open_wave_gradients(engine_files)
        for waves in (self.__dict__.get("_ripples"), self._wave_gradients):
            if waves is not None:
                waves.update(viewer.effect_seconds(),
                             self.__dict__.get("_max_anisotropy") or 0.0)
        proj, view, _scale = self._camera(viewer)
        view_proj = _mat_mul(proj, view)
        self._water_inv_view_proj = _mat_inv(view_proj)
        # The sun shadow measures the same picture; often it was drawn just now.
        sun = self.__dict__.get("_sun_frame")
        shared = sun[0].depths.get("solid") if sun else None
        if shared is not None and shared[2:] == (width, height):
            if self.__dict__.get("_sun_solid") != (proj, view):
                self._draw_water_depth(shared, view_proj)
            self._water_depth = shared
            return
        target = self.__dict__.get("_water_depth_target")
        if target is None or target[2:] != (width, height):
            if target is not None:
                self._release_depth_target(target)
            target = self._depth_target(width, height)
            self._water_depth_target = target
            _dbg_viewer("water depth target", width=width, height=height,
                        ok=target is not None)
        if target is not None:
            self._draw_water_depth(target, view_proj)
            self._water_depth = target

    def _draw_water_depth(self, target, view_proj):
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target[0])
        gl.glViewport(0, 0, *target[2:])
        gl.glDisable(GL_POLYGON_OFFSET_FILL)
        gl.glClear(GL_DEPTH_BUFFER_BIT)
        self._draw_opaque_depth(view_proj)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)

    def _model_lights(self, viewer):
        """The model's CFG lights with joint-hung ones at their current pose."""
        getter = getattr(viewer, "posed_lights", None)
        if callable(getter):
            try:
                return list(getter())
            except Exception:  # noqa: BLE001 - fall back to the static records
                pass
        return list(getattr(self.model, "anno_lights", ()) or ())

    def _frame_lamps(self, viewer, shown, world, game_light):
        """``(lamps, ids of the shining ones, game, seconds, night)`` of the
        frame; *shown*: the asset's own lamps are switched on."""
        lamps = self._faded_lights(viewer, self._model_lights(viewer), studio_lighting.night_in(
            world, game_light)) if shown else []
        seconds = viewer.effect_seconds() if hasattr(viewer, "effect_seconds") else 0.0
        night = studio_lighting.night_in(world, game_light)
        lit = {id(item) for item in lamps if not item.get("off")}
        engine_files = getattr(viewer, "engine_files", None)
        game = str((engine_files[0] if engine_files else "")
                   or (game_light or {}).get("game") or "")
        return lamps, lit, game, seconds, night

    def _update_lamp_shadows(self, viewer, lamps, lit, game, seconds):
        """Draw the shadow maps of Anno 117's shining lamps and choose the
        scene shader that reads them; until the model's first map it is the plain one.
        Afterwards it stays: a show that turns the lamps off would have to build all
        its programs in the middle of it, and those of the show's end once more."""
        maps = {}
        shadows = self._lamp_shadow_pass() if game == lamp_shadow_rules_117.GAME and any(
            lamp.get("castShadows") and id(lamp) in lit for lamp in lamps) else None
        try:
            if shadows is not None:
                from gl_light_volumes import Camera
                proj, view, _scale = self._camera(viewer)
                maps = shadows.update(lamps, lit, seconds, Camera(proj, view).eye, (
                    self.__dict__.get("_caster_changes", 0), len(self.blocks), len(self._tex_ids),
                    self.__dict__.get("_hidden")))
            if maps and not self.__dict__.get("_lamps_shadowed"):
                self._lamps_shadowed = True
                self._use_version()
                self._prepare_versions()
        except GLUnavailable:
            # The driver rejects a shader (it is logged): the lamps shine
            # without shadows, and the viewer stays.
            shadows.failed, maps, self._lamps_shadowed = True, {}, False
            self._use_version()
        self._lamp_maps = maps
        self.lamp_shadows_behind = shadows is not None and shadows.behind
        if maps:
            self.gl.glActiveTexture(GL_TEXTURE0 + LAMP_ATLAS_UNIT)
            self.gl.glBindTexture(GL_TEXTURE_2D, shadows.atlas.value)
            self.gl.glActiveTexture(GL_TEXTURE0)

    def _lamp_shadow_pass(self):
        """The LampShadowPass, made on first use; None when a rule is NOT FOUND."""
        if "_lamp_shadows" not in self.__dict__:
            found = lamp_shadow_rules_117.read()
            if found is None:
                return None
            import gl_lamp_shadows_117
            self._lamp_shadows = gl_lamp_shadows_117.LampShadowPass(self, *found, {
                False: (_SHADOW_VERTEX_SHADER, "position", "rest_normal", _SHADOW_FRAGMENT_SHADER),
                True: (_SKINNED_SHADOW_VERTEX_SHADER, "v_world", "normal",
                       _SHADOW_FRAGMENT_SHADER)}, _dbg_viewer)
        return self._lamp_shadows

    def draw_lamp_casters(self, shadows, faces):
        """Draw what casts into *faces* faces of the lamps' maps."""
        gl = self.gl
        skinned = bool(getattr(self, "_draws_skinned", False))
        program, loc = shadows.caster_program(skinned)
        gl.glUseProgram(program)
        gl.glBindVertexArray(self.vao)
        gl.glUniform1i(loc["u_face_count"], faces)
        if skinned:
            gl.glUniform1i(loc["u_bone_tex"], BONE_TEXTURE_UNIT)
            gl.glUniform1i(loc["u_bone_count"], self.__dict__.get("_bone_count", 0))
        pattern = shader_sources.dither_pattern(shader_sources.current_game())
        if pattern:
            gl.glUniform2f(loc["u_dither"], *pattern)
        self._draw_opaque_depth(None, caster=(program, loc), times=faces)

    def _casters_moved(self):
        """Something that casts moved: every shadow must follow."""
        self._shadow_key = None
        self._caster_changes = self.__dict__.get("_caster_changes", 0) + 1

    def _draw_lamps(self, viewer, lamps, lit, game, seconds):
        """Let the current program shade with the *lit* ones of *lamps*."""
        grid = self.__dict__.get("_lamp_grid")
        if grid is None:
            grid = self._lamp_grid = lamp_grid.LampGrid(self.gl)
        grid.attach(self.program)
        if lit:
            grid.update(self.model, lamps, lit, game, seconds,
                        (getattr(viewer, "ground_offset", 0.0),
                         getattr(getattr(viewer, "explosion", None), "version", 0)),
                        self.__dict__.get("_lamp_maps") or {})
            if grid.dropped and not self.__dict__.get("_lamps_dropped_logged"):
                self._lamps_dropped_logged = True
                _dbg_viewer("lamps left out", dropped=grid.dropped,
                            limit=lamp_grid.MAX_LAMPS, level="WARN")
        grid.set_uniforms(self.loc, bool(lit))

    def _faded_lights(self, viewer, lights, night=False):
        """*lights* in their order as they shine now: one that the sequence or
        the time of day switches (``gates``, scene_markers) has their share as
        its ``opacity`` at the viewer's playback clock (cfg_text.GateRun, kept
        per light), and a dark one is marked ``off``.

        PROVEN: a light takes the alpha of its transforms (1800 0x141ca1e40,
        times the colour; 117 0x14232ecc6, times the linear colour)."""
        seconds = viewer.effect_seconds() if hasattr(viewer, "effect_seconds") else 0.0
        if self.__dict__.get("_light_gate_model") is not self.model:
            self._light_gate_model, self._light_gate_runs = self.model, {}
        runs = self._light_gate_runs
        found = []
        for light in lights:
            gates = light.get("gates")
            if light.get("off"):            # its actor is out of sight (actor_lamps)
                share = 0.0
            elif gates:
                key = light.get("_gate_key", id(light))
                if key not in runs:
                    runs[key] = [GateRun(gate) for gate in gates]
                at = light.get("_seconds", seconds)     # an actor's own sequence
                share = math.prod(run.alpha(at, night) for run in runs[key])
            else:
                share = scene_markers.day_night_lit(light, night)
            if share <= 0.0:
                light = {**light, "off": True}
            elif share < 1.0:
                light = {**light, "opacity": light.get("opacity", 1.0) * share,
                         "_gate_key": light.get("_gate_key", id(light))}
            found.append(light)
        return found

    def _open_wave_gradients(self, engine_files):
        """Anno 1800's small-wave gradients (water_gradients_1800) from the
        height volume, a compressed BC6H 2D array (water_waves.read_wave_volume).
        None for another game, or when the volume or the clock is NOT FOUND;
        the water then keeps its normal map."""
        if not engine_files:
            return None
        game, read_entry = engine_files
        clock = wave_clock(game)
        if clock is None:
            return None
        path = engine_water_file(game, "waves")
        try:
            data = read_entry(path) if path else None
            volume = read_wave_volume(data) if data else None
        except (OSError, ValueError) as exc:
            _dbg_viewer("small-wave volume unreadable", game=game, path=path,
                        error=f"{type(exc).__name__}: {exc}", level="WARN")
            return None
        if volume is None:
            _dbg_viewer("small-wave volume missing", game=game, path=path, level="WARN")
            return None
        gl = self.gl
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, tex.value)
        fmt = (GL_COMPRESSED_RGB_BPTC_SIGNED_FLOAT if volume.signed
               else GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT)
        gl.glCompressedTexImage3D(GL_TEXTURE_2D_ARRAY, 0, fmt, volume.width, volume.height,
                                  volume.depth, 0, len(volume.data), volume.data)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR), (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_REPEAT), (GL_TEXTURE_WRAP_T, GL_REPEAT)):
            gl.glTexParameteri(GL_TEXTURE_2D_ARRAY, name, value)
        gl.glBindTexture(GL_TEXTURE_2D_ARRAY, 0)
        self._check_gl("small-wave volume upload")
        _dbg_viewer("small-wave volume uploaded", game=game, path=path, width=volume.width,
                    height=volume.height, slices=volume.depth, bytes=len(volume.data))
        return GradientPass(self, tex.value, (volume.width, volume.height), clock)

    def _upload_cube_dds(self, data, second=None, share=0.0):
        """GL cubemap from an A16B16G16R16F DDS, blended by *share* with a
        *second* one of the same size; returns ``(texture, max_lod)``."""
        decoded = decode_cube_dds(data)
        if decoded is None:
            return 0, 0.0
        width, levels = decoded
        other = decode_cube_dds(second) if second and share else None
        if other is not None and other[0] == width and len(other[1]) == len(levels):
            levels = [(size, [[a + (b - a) * share for a, b in zip(*pair)]
                              for pair in zip(faces, more)])
                      for (size, faces), (_size, more) in zip(levels, other[1])]
        gl = self.gl
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_CUBE_MAP, tex.value)
        for level, (size, faces) in enumerate(levels):
            for face, values in enumerate(faces):
                buf = (ctypes.c_float * len(values))(*values)
                gl.glTexImage2D(
                    GL_TEXTURE_CUBE_MAP_POSITIVE_X + face, level, GL_RGBA16F,
                    size, size, 0, GL_RGBA, GL_FLOAT,
                    ctypes.cast(buf, ctypes.c_void_p))
        min_filter = GL_LINEAR_MIPMAP_LINEAR if len(levels) > 1 else GL_LINEAR
        for name, value in ((GL_TEXTURE_MIN_FILTER, min_filter),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_R, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_CUBE_MAP, name, value)
        gl.glBindTexture(GL_TEXTURE_CUBE_MAP, 0)
        return tex.value, math.log2(max(width, 1))

    def _upload_baked_cube(self, cube):
        """GL cubemap from sky_117.json's prefiltered atmosphere cube.

        ``cube`` is ``{"size": 32, "levels": [6 faces of rows of [r, g, b]]}``;
        mip *l* is prefiltered at roughness ``l / (levels - 1)``."""
        gl = self.gl
        size = int(cube.get("size") or 0)
        levels = cube.get("levels") or ()
        if size <= 0 or not levels:
            return 0, 0.0
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_CUBE_MAP, tex.value)
        for level, faces in enumerate(levels):
            if len(faces) != 6:
                gl.glDeleteTextures(1, ctypes.byref(tex))
                return 0, 0.0
            rows = len(faces[0])
            side = len(faces[0][0]) if rows else 0
            if side <= 0:
                gl.glDeleteTextures(1, ctypes.byref(tex))
                return 0, 0.0
            for face, grid in enumerate(faces):
                values = []
                for row in grid:
                    for rgb in row:
                        values.extend((float(rgb[0]), float(rgb[1]),
                                       float(rgb[2])))
                buf = (ctypes.c_float * len(values))(*values)
                gl.glTexImage2D(
                    GL_TEXTURE_CUBE_MAP_POSITIVE_X + face, level, GL_RGB16F,
                    side, side, 0, GL_RGB, GL_FLOAT,
                    ctypes.cast(buf, ctypes.c_void_p))
        min_filter = (GL_LINEAR_MIPMAP_LINEAR if len(levels) > 1
                      else GL_LINEAR)
        for name, value in ((GL_TEXTURE_MIN_FILTER, min_filter),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_R, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_CUBE_MAP, name, value)
        gl.glBindTexture(GL_TEXTURE_CUBE_MAP, 0)
        return tex.value, math.log2(max(size, 1))

    def _upload_brdf_dds(self, data):
        """2D RG16F texture of the engine's prefiltered environment BRDF LUT."""
        decoded = decode_environment_brdf(data)
        if decoded is None:
            return 0
        _width, _height, levels = decoded
        gl = self.gl
        tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(tex))
        gl.glBindTexture(GL_TEXTURE_2D, tex.value)
        for level, ((size_w, size_h), values) in enumerate(levels):
            buf = (ctypes.c_float * len(values))(*values)
            gl.glTexImage2D(GL_TEXTURE_2D, level, GL_RG16F, size_w, size_h, 0,
                            GL_RG, GL_FLOAT, ctypes.cast(buf, ctypes.c_void_p))
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        gl.glBindTexture(GL_TEXTURE_2D, 0)
        return tex.value

    def _game_environment_textures(self, viewer, game_light):
        """Engine sky cubes + prefiltered BRDF LUT, or None.

        Anno 1800: the hour's one or two sky cubes (game_lighting) and
        data/graphics/effects/brdf/prefiltered_environment_brdf.dds.
        Anno 117: data/base/graphics/engine/brdf/prefiltered_environment_brdf.dds
        (its sky cubes are rendered at runtime from the physical atmosphere).
        Cached per (game, diffuse path, specular path); reads through
        viewer.engine_files so archive viewing stays read-only.
        Returns ``(diffuse_tex, specular_tex, brdf_tex, max_lod)`` with 0 for a
        texture that is absent or failed to decode.
        """
        key = None
        if game_light:
            key = (game_light.get("game"), game_light.get("diffuse_cube") or "",
                   game_light.get("specular_cube") or "",
                   game_light.get("path") or game_light.get("sky_source") or "",
                   getattr(game_light.get("moment"), "name", ""))
        cache = self.__dict__.get("_game_env_cache")
        if cache is not None and cache[0] == key:
            return cache[1]
        old = cache[1] if cache else None
        if old:
            ids = [tex for tex in old[:3] if tex]
            if ids:
                self.gl.glDeleteTextures(
                    len(ids), (ctypes.c_uint * len(ids))(*ids))
        result = None
        if key and key[0] in ENVIRONMENT_BRDF_PATHS:
            engine = getattr(viewer, "engine_files", None)
            if engine:
                game = key[0]
                diffuse_tex = specular_tex = brdf_tex = 0
                max_lod = 8.0
                try:
                    _game, read_entry = engine
                    if game == "1800" and key[1] and key[2]:
                        share = game_light.get("cube_share", 0.0)
                        diffuse_tex, _dm = self._upload_cube_dds(
                            read_entry(key[1]),
                            share and read_entry(game_light["diffuse_cube_2"]), share)
                        specular_tex, max_lod = self._upload_cube_dds(
                            read_entry(key[2]),
                            share and read_entry(game_light["specular_cube_2"]), share)
                    elif game == "117" and game_light.get("spec_cube"):
                        specular_tex, max_lod = self._upload_baked_cube(
                            game_light["spec_cube"])
                    brdf_tex = self._upload_brdf_dds(
                        read_entry(ENVIRONMENT_BRDF_PATHS[game]))
                    if brdf_tex or (diffuse_tex and specular_tex):
                        result = (diffuse_tex, specular_tex, brdf_tex, max_lod)
                        _dbg_viewer("game environment uploaded", game=game,
                                    diffuse=key[1], specular=key[2],
                                    cube_lod=max_lod, brdf=bool(brdf_tex))
                    else:
                        _dbg_viewer("game environment unavailable; fallback env used",
                                    level="WARN", game=game, diffuse=bool(diffuse_tex),
                                    specular=bool(specular_tex), brdf=bool(brdf_tex))
                except Exception as exc:  # noqa: BLE001 - fallback to SH env
                    _dbg_viewer("game environment upload failed",
                                error=f"{type(exc).__name__}: {exc}", level="WARN")
                    ids = [tex for tex in (diffuse_tex, specular_tex, brdf_tex) if tex]
                    if ids:
                        self.gl.glDeleteTextures(
                            len(ids), (ctypes.c_uint * len(ids))(*ids))
                    result = None
        self._game_env_cache = (key, result)
        return result

    def _depth_target(self, width, height):
        """``(fbo, depth texture, width, height)`` or None when incomplete."""
        gl = self.gl
        depth_tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(depth_tex))
        gl.glBindTexture(GL_TEXTURE_2D, depth_tex.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24, width, height, 0,
                        GL_DEPTH_COMPONENT, GL_FLOAT, None)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_NEAREST), (GL_TEXTURE_MAG_FILTER, GL_NEAREST),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        fbo = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, fbo.value)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT,
                                  GL_TEXTURE_2D, depth_tex.value, 0)
        gl.glDrawBuffer(GL_NONE)
        gl.glReadBuffer(GL_NONE)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        target = (fbo.value, depth_tex.value, width, height)
        if status != GL_FRAMEBUFFER_COMPLETE:
            self._release_depth_target(target)
            return None
        return target

    def _release_depth_target(self, target):
        gl = self.gl
        gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(target[0])))
        gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(target[1])))

    def _map_texture_for(self, role, material):
        cache = self._map_tex_ids.setdefault(role, {})
        if material in cache:
            return cache[material]
        image = (self._material_maps.get(role) or {}).get(material)
        if image is None:
            return self._white
        tex = self._upload_shared(self.__dict__.setdefault("_map_tex_by_image", {}), image)
        cache[material] = tex
        return tex

    def _surface_for(self, material):
        return (self._material_surfaces or {}).get(material) or {}

    # -- camera --------------------------------------------------------
    def _camera(self, viewer):
        width, height = self.gl.client_size()
        perspective_var = getattr(viewer, "perspective", None)
        use_perspective = (
            bool(perspective_var.get()) if perspective_var is not None else True)
        if use_perspective:
            return perspective_camera(viewer, width, height)
        scale = min(width, height) / (viewer.radius * 2.6 + 1e-9) * viewer.zoom
        proj = _ortho(-width / (2 * scale), width / (2 * scale),
                      -height / (2 * scale), height / (2 * scale),
                      -(_scene_reach(viewer) * 3 + PARTICLE_REACH),
                      _scene_reach(viewer) * 3 + PARTICLE_REACH)
        view = _mat_mul(_translate(viewer.pan[0] / scale, -viewer.pan[1] / scale, 0),
                        _mat_mul(_rot_x(viewer.pitch),
                                 _mat_mul(_rot_y(viewer.yaw),
                                          _translate(-viewer.center[0], -viewer.center[1],
                                                     -viewer.center[2]))))
        return proj, view, scale

    def _set_matrix(self, name, matrix):
        values = (ctypes.c_float * 16)(*matrix)
        self.gl.glUniformMatrix4fv(self.loc[name], 1, GL_FALSE, values)

    # -- drawing -------------------------------------------------------
    def _frame_blocks(self, view):
        """The shown blocks as _draw_parts takes them: ``(solid, blended)``,
        each with its depth in *view*, look and texture. The same for a whole frame:
        the lists are not to be changed."""
        found = self.__dict__.get("_blocks_of_frame")
        if found is not None and found[0] == tuple(view):
            return found[1]
        opaque, see_through = self._looks_of_blocks()
        blends = []
        for look in see_through:
            centre = self._piece_moves().centre(look[0])
            blends.append((sum(view[r] * centre[c] for c, r in ((0, 2), (1, 6), (2, 10)))
                           + view[14], *look))
        blends.sort(key=lambda item: item[0])
        self._blocks_of_frame = tuple(view), (opaque, blends)
        return opaque, blends

    def _looks_of_blocks(self):
        """The part of _frame_blocks that stays from picture to picture: the solid blocks as
        it gives them, and the blended ones without a depth."""
        hidden = self.__dict__.get("_hidden")
        smooth = bool(self.__dict__.get("_smooth_samples"))
        # set_textures and set_model put new things in the place of these.
        of = self.model, self.blocks, self._tex_ids, self._white
        found = self.__dict__.get("_block_looks")
        if (found is not None and depth_groups.same(found[0], of)
                and found[1] == (hidden, smooth)):
            return found[2]
        factors = getattr(self.model, "material_factors", {}) or {}
        alphas = getattr(self.model, "material_alpha", {}) or {}
        opaque, see_through = [], []
        for block in self._shown_blocks():
            material = block["material"]
            factor = tuple(factors.get(material, (1.0, 1.0, 1.0, 1.0)))
            mode = 2 if alphas.get(material) == "BLEND" else (1 if alphas.get(material) == "MASK" else 0)
            alpha_cutoff = self._alpha_tests(material).limit
            texture = self._texture_for(material)
            if self._kind_of(material):
                mode = 2   # water, glass and decals composite over what is behind
            look = block, factor, mode, texture, alpha_cutoff
            if mode == 2:
                see_through.append(look)
            else:
                opaque.append((0.0, *look))
        self._block_looks = of, (hidden, smooth), (opaque, see_through)
        return opaque, see_through

    def _draw_parts(self, name, blends):
        """Draw *blends* of _frame_blocks as the run *name*."""
        self._begin_blocks(name)
        for _depth, block, factor, mode, texture, alpha_cutoff in self._draw_tabled(blends):
            self._draw_block(block, factor, mode, texture, alpha_cutoff=alpha_cutoff)
        self._use_version()

    def _draw_tabled(self, items):
        """Draw those of *items* together that can take their materials from a table
        (gl_material_table); the others."""
        if self.__dict__.get("_table_refused") or not any(item[3] != 2 for item in items):
            return items
        states = self._block_states
        try:
            made = states.table
            asked = [item[1:] for item in items]
            moves = self._piece_moves()
            stands = *(moves.cut or ()), *self.table_stands()
            if made is None or made.asked != asked:
                if made is not None:
                    made.table.destroy()
                made = states.table = None
                made = states.table = self._make_table(items, asked)
            if made.stands is None or not depth_groups.same(made.stands, stands):
                made.stands = stands
                made.singles = [item for item, found in made.rows if found is None]
                made.table.set_draws(*self.draws_by_story(
                    (item[1], cull, row) for item, found in made.rows
                    if found is not None for row, cull in (found,)))
            if ((made.table.calls or made.table.stories)
                    and not self._version_made((gl_shader_versions.TABLE, made.layout))):
                return items        # one by one until its program is there: the same picture
            made.table.follow(self._place_levels())
            if made.table.calls or made.table.stories:
                self._use_version((gl_shader_versions.TABLE, made.layout))
                with self._slice_shape().cutting():
                    made.table.draw(self._table_first(), self.read_copies, moves.each_story)
                self.gl.glBindVertexArray(self.vao)
                self._use_version()
                states.forget_current()
            return made.singles
        except (gl_material_table.NoTable, GLUnavailable) as exc:
            self._table_refused = True
            _dbg_viewer("no material table: the parts are drawn one by one", level="WARN",
                        reason=str(exc)[:600])
            self._use_version()
            states.forget_current()
            return items

    def _make_table(self, items, asked):
        """A _TabledRun for *items*, its draws not chosen yet."""
        gl, noted, rows, places = self.gl, [], [], {}
        for item in items:
            _depth, block, factor, mode, texture, alpha_cutoff = item
            surface = self._surface_for(block["material"])
            if (mode == 2 or surface.get("uv_scroll") or gl_shader_versions.version_for(
                    self._kind_of(block["material"]), surface.get("has_splat"), False,
                    surface.get("stone")) != gl_shader_versions.SURFACE):
                rows.append((item, None))
                continue
            look = block["material"], factor, mode, texture, alpha_cutoff
            if look not in places:
                own = self.gl = gl_material_table.Noted(gl)
                try:
                    _kind, cull = self._set_material(
                        *look[:4], -1.0, (0, 0, 0), alpha_cutoff)
                finally:
                    self.gl = gl
                places[look] = len(noted), cull
                noted.append(own)
            rows.append((item, places[look]))
        gl.glActiveTexture(GL_TEXTURE0)
        kinds = self._table_kinds()
        layout = gl_material_table.Layout({
            name: kinds[name] for name in chain(
                gl_material_table.RARE, *(own.values for own in noted)) if name in kinds})
        held = self.__dict__.setdefault("_table_layouts", {})
        layout = held.setdefault(layout.key, layout)
        table = gl_material_table.Table(gl)
        table.set_materials([layout.packed(own, self._handle_of) for own in noted]
                            or [bytes(16)])
        _dbg_viewer("material table made", materials=len(noted), settings=len(layout.kinds),
                    vec4s=layout.rows, alone=sum(row is None for _item, row in rows))
        return _TabledRun(table, layout, asked, rows)

    def texture_handles(self):
        if self.__dict__.get("_table_handles") is None:
            self._table_handles = gl_material_table.Handles(self.gl)
        return self._table_handles

    def _handle_of(self, texture):
        return self.texture_handles().of(texture or self._white)

    def table_stands(self):
        """What the draws of shared meshes in a table depend on."""
        return (self._place_levels().stands, self.__dict__.get("_shift_vbo"),
                self.__dict__.get("_copy_floats"))

    def _table_kinds(self):
        """``{name: type}`` of the settings of the scene shader that a table can hold."""
        if self.__dict__.get("_table_names") is None:
            self._table_names = gl_material_table.declared((
                _SKINNED_VERTEX_SHADER, gl_shader_versions.source(
                    _FRAGMENT_SHADER, gl_shader_versions.SURFACE)))
        return self._table_names

    def _table_first(self):
        places = self.__dict__.setdefault("_table_places", {})
        if self.program not in places:
            places[self.program] = self.gl.glGetUniformLocation(
                self.program, gl_material_table.FIRST.encode())
        return places[self.program]

    def draws_by_story(self, blocks):
        """``(draws, [draws of each story])`` for Table.set_draws of *blocks*, each
        ``(block, cull, its row)``; the stories are of those that the exploded view cuts."""
        stories, whole, cut = self._piece_moves().stories, [], []
        for block, cull, row in blocks:
            own, many = [(cull, row, draw) for draw in self.table_draws(block)], stories(block)
            if many <= 1:
                whole += own
                continue
            cut += [[] for _story in range(many - len(cut))]
            for story in range(many):
                cut[story] += own
        return whole, cut

    def table_draws(self, block):
        if "first_shift" in block:
            return self._draws_of(block)
        return [self.wall_draw((block["start"], block["count"]))]

    @staticmethod
    def wall_draw(corners):
        """The gl_bundles.Draw of *corners* (first, count) that are no shared mesh."""
        return gl_bundles.Draw(MAIN_ARRAY, None, 0, 1, corners)

    def read_copies(self, name, source):
        """Bind vertex array *name*; it reads its copies from *source*, None: it has none."""
        self._bind_array(name)
        if source is None:
            self._leave_copies()
        else:
            self._copies().read(name, source, 1)

    def _update_water_mirror(self, hdr, scene, proj, view, blends):
        """What the water parts among *blends* mirror of *scene*, each game by
        its own passes (gl_water_reflections); None leaves them the sky."""
        self._water_mirror = None
        parts = [item for item in blends if self._kind_of(item[1]["material"]) == 1]
        depth = self.__dict__.get("_water_depth")
        water = self._surface_for(parts[0][1]["material"]).get("water") or {}
        passes = self._water_reflections(water.get("game"))
        if depth is None or passes is None:
            return
        gl = self.gl

        def draw_water():
            gl.glUseProgram(self.program)
            gl.glBindVertexArray(self.vao)
            self._masks_water = True
            try:
                self._draw_parts("water mask", parts)
            finally:
                self._masks_water = False

        size = depth[2:]
        texture = passes.update(gl_water_reflections.Frame(
            size, tuple(proj), tuple(view), depth[1], scene, self.vao), draw_water)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
        hdr.resume_scene()
        gl.glViewport(0, 0, *size)
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(self.vao)
        gl.glEnable(GL_BLEND)
        gl.glDepthMask(GL_FALSE)
        if texture:
            self._water_mirror = (texture, passes.use)

    def _water_reflections(self, game):
        """*game*'s reflection passes, made on first use; None when a number
        of them is NOT FOUND."""
        made = self.__dict__.setdefault("_reflection_passes", {})
        if game not in made:
            made[game] = gl_water_reflections.open_pass(self, game)
        return made[game]

    def _begin_blocks(self, name, *also):
        """Start a run of blocks whose settings are recorded under *name*
        (gl_material_states); *also*: what they depend on beyond the usual."""
        states = self.__dict__.setdefault("_material_states", {}).setdefault(
            name, gl_material_states.MaterialStates(GL_TEXTURE0))
        states.begin((self.program, shader_sources.current_game(),
                      os.environ.get("ANNO_VIEWER_DEBUG", ""),
                      self.__dict__.get("_occlusion_tex"), self.__dict__.get("_contact_tex"),
                      self.__dict__.get("_water_depth"),
                      self.__dict__.get("_probes_lit") and self._probes,
                      getattr(self.__dict__.get("_wave_gradients"), "texture", 0),
                      self.__dict__.get("_water_scene"), self.__dict__.get("_water_mirror"),
                      bool(self.__dict__.get("_masks_water")),
                      getattr(self.__dict__.get("_ripples"), "texture", 0),
                      self._cutout_tex, self._cutout_rect,
                      getattr(self, "show_back_faces", False),
                      getattr(self, "face_orientation", False), *also))
        self._block_states = states

    def _forget_materials(self):
        """The model, its textures or its maps are others now."""
        for states in self.__dict__.get("_material_states", {}).values():
            states.clear()
        if self.__dict__.get("_table_handles") is not None:
            self._table_handles.forget()

    def _draw_block(self, block, factor, mode, texture, flat=-1.0,
                    flat_color=(0, 0, 0), alpha_cutoff=0.5):
        """Draw *block* with its material (after _begin_blocks)."""
        gl = self.gl
        material = block["material"]
        kind, cull = self._apply_material(material, factor, mode, texture, flat,
                                          flat_color, alpha_cutoff)
        scrolls = self._surface_for(material).get("uv_scroll")
        if scrolls:
            self._set_uv_scroll(material)
        if cull:
            gl.glEnable(GL_CULL_FACE)
        if kind == 3:
            # A decal lies on the ground or wall it decorates: pull it a hair
            # toward the camera so it does not flicker against that surface.
            gl.glEnable(GL_POLYGON_OFFSET_FILL)
            gl.glPolygonOffset(-1.0, -2.0)
        self._draw_geometry(block)
        if scrolls:
            gl.glUniform1f(self.loc["u_uv_scroll"], 0.0)    # as _set_material leaves it
        if kind == 3:
            gl.glDisable(GL_POLYGON_OFFSET_FILL)
        if cull:
            gl.glDisable(GL_CULL_FACE)

    def _apply_material(self, material, factor, mode, texture, flat, flat_color, alpha_cutoff):
        """Make the settings of *material* in the version of the shader that draws it;
        returns what _set_material returns."""
        version = gl_shader_versions.version_for(
            self._kind_of(material), self._surface_for(material).get("has_splat"), flat >= 0.0,
            self._surface_for(material).get("stone"))
        if version != self._version:
            self._use_version(version)
            self._block_states.forget_current()     # these are another program's
        return self._block_states.apply(
            self, (material, factor, mode, texture, flat, flat_color, alpha_cutoff),
            lambda: self._set_material(material, factor, mode, texture, flat,
                                       flat_color, alpha_cutoff))

    def _alpha_tests(self, material):
        """prop_alpha_1800.Tests of a material: Anno 1800's props have rules of
        their own, everything else its one limit."""
        smooth = bool(self.__dict__.get("_smooth_samples"))
        held = self.__dict__.get("_alpha_tests_held")
        if held is None or held[0] is not self.model or held[1] != smooth:
            held = self._alpha_tests_held = (self.model, smooth, {})
        found = held[2].get(material)
        if found is None:
            limit = float((getattr(self.model, "material_alpha_cutoffs", None) or {}).get(
                material, 0.5))
            found = held[2][material] = prop_alpha_1800.tests(
                (getattr(self.model, "material_info", None) or {}).get(material), limit, smooth)
        return found

    def _set_uv_scroll(self, material):
        """How far the texture has moved; whole pages drop out, so a long run
        keeps its precision."""
        self.gl.glUniform1f(self.loc["u_uv_scroll"], math.fmod(
            float(self._surface_for(material).get("uv_scroll", 0.0)) * self.scroll_seconds, 1.0))

    def _set_material(self, material, factor, mode, texture, flat, flat_color, alpha_cutoff):
        """All settings of a material that do not change with time; returns
        its kind and whether its back faces are hidden."""
        gl = self.gl
        kind = self._kind_of(material) if flat < 0.0 else 0
        if kind == 2:
            # model_glass.fx: opacity = diffuse alpha, 0 without a diffuse
            # map (clear glass); cOpacity is ignored (DISABLE_MODEL_OPACITY).
            # factor.a tells the shader whether a diffuse map is present.
            has_diffuse = (self.textures or {}).get(material) is not None
            factor = (factor[0], factor[1], factor[2], 1.0 if has_diffuse else 0.0)
        gl.glUniform4f(self.loc["u_factor"], *factor)
        gl.glUniform1i(self.loc["u_mode"], mode)
        gl.glUniform1f(self.loc["u_alpha_cutoff"], alpha_cutoff)
        gl.glUniform1f(self.loc["u_uv_scroll"], 0.0)    # a moving one: _draw_block
        gl.glUniform1f(self.loc["u_flat"], flat)
        gl.glUniform3f(self.loc["u_flat_color"], *flat_color)
        gl.glUniform1i(self.loc["u_kind"], kind)
        gl.glUniform1f(self.loc["u_color_detail"], self._color_detail_of(material))
        gl.glUniform1i(self.loc["u_debug_albedo"], _DEBUG_OUTPUTS.get(
            os.environ.get("ANNO_VIEWER_DEBUG", ""), 0))
        surface = self._surface_for(material)
        gl.glUniform1i(self.loc["u_has_normal"], int(surface.get("has_normal", 0)))
        gl.glUniform1i(self.loc["u_normal_alpha_gloss"],
                       int(surface.get("normal_alpha_gloss", 0)))
        gl.glUniform1i(self.loc["u_has_mr"], int(surface.get("has_mr", 0)))
        gl.glUniform1i(self.loc["u_mr_packed"], int(surface.get("mr_packed", 0)))
        gl.glUniform1i(self.loc["u_has_ao"], int(surface.get("has_ao", 0)))
        rules = self._parallax_rules() if surface.get("has_parallax") else None
        gl.glUniform1i(self.loc["u_has_parallax"], int(rules is not None))
        if rules is not None:
            gl.glUniform4f(self.loc["u_parallax_samples"], *rules.view, *rules.shadow)
            gl.glUniform2f(self.loc["u_parallax_fade"], *rules.fade)
        gl.glUniform1i(self.loc["u_normal_flip"], int(surface.get("normal_flip", 0)))
        gl.glUniform1f(self.loc["u_parallax_scale"],
                       float(surface.get("parallax_scale", 1.0)))
        gl.glUniform1i(self.loc["u_parallax_self_shadow"],
                       int(surface.get("parallax_self_shadow", 0)))
        gl.glUniform1i(self.loc["u_parallax_wrap"], int(surface.get("parallax_wrap", 0)))
        gl.glUniform4f(self.loc["u_uv_normal"],
                       *surface.get("uv_normal", (1.0, 0.0, 0.0, 1.0)))
        uv_direction = surface.get("uv_direction")
        gl.glUniform1i(self.loc["u_uv_direction_on"], int(uv_direction is not None))
        gl.glUniform4f(self.loc["u_uv_direction"], *(uv_direction or (1.0, 0.0, 0.0, 1.0)))
        gl.glUniform1f(self.loc["u_decal_aspect"], float(surface.get("decal_aspect", 1.0)))
        gl.glUniform1f(self.loc["u_metallic"], float(surface.get("metallic", 0.0)))
        gl.glUniform1f(self.loc["u_gloss"], float(surface.get("gloss", 0.0)))
        gl.glUniform1f(self.loc["u_gloss_factor"],
                       float(surface.get("gloss_factor", 1.0)))
        gl.glUniform1i(self.loc["u_env_reflection"], int(surface.get("env_reflection", 1)))
        gl.glUniform1f(self.loc["u_zero_gloss_fade"],
                       float(surface.get("zero_gloss_fade", 0.0)))
        gl.glUniform1f(self.loc["u_ao_strength"],
                       float(surface.get("ao_strength", 0.0)))
        gl.glUniform1i(self.loc["u_has_ssao"], int(
            bool(self.__dict__.get("_occlusion_tex"))
            and self._occlusion.part(material)[1]))
        gl.glUniform1f(self.loc["u_sss_factor"], self._contact_share(material))
        gl.glUniform1i(self.loc["u_probe_use"], self._probe_use(material, mode == 2))
        gl.glUniform1i(self.loc["u_cam_dep_alpha"],
                       int(surface.get("cam_dep_alpha", 0)))
        gl.glUniform2f(self.loc["u_edge_alpha"], *self._alpha_tests(material).edge)
        gl.glUniform2f(self.loc["u_soft_alpha"], *self._alpha_tests(material).soft)
        gl.glUniform1i(self.loc["u_plant_vertex_ao"],
                       int(surface.get("plant_vertex_ao", 0)))
        gl.glUniform1f(self.loc["u_plant_ao_intensity"],
                       float(surface.get("plant_ao_intensity", 1.0)))
        gl.glUniform1f(self.loc["u_plant_ao_on_albedo"],
                       float(surface.get("plant_ao_on_albedo", 0.0)))
        gl.glUniform3f(self.loc["u_emissive"], *surface.get("emissive", (0.0, 0.0, 0.0)))
        gl.glUniform1f(self.loc["u_glass_reflectivity"],
                       float(surface.get("glass_reflectivity", 0.1)))
        gl.glUniform1i(self.loc["u_has_dye"], int(surface.get("has_dye", 0)))
        gl.glUniform3f(self.loc["u_dye"], *surface.get("dye", (0.0, 0.0, 0.0)))
        gl.glUniform3f(self.loc["u_dye2"], *surface.get("dye2", (1.0, 1.0, 1.0)))
        gl.glUniform1i(self.loc["u_dye_channels"], int(surface.get("dye_channels", 1)))
        gl.glActiveTexture(GL_TEXTURE2)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("normal", material))
        gl.glUniform1i(self.loc["u_normal_map"], 2)
        gl.glActiveTexture(GL_TEXTURE3)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("metallic_roughness", material))
        gl.glUniform1i(self.loc["u_mr_map"], 3)
        gl.glActiveTexture(GL_TEXTURE4)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("occlusion", material))
        gl.glUniform1i(self.loc["u_ao_map"], 4)
        gl.glActiveTexture(GL_TEXTURE5)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("dye", material))
        gl.glUniform1i(self.loc["u_dye_map"], 5)
        gl.glUniform1i(self.loc["u_has_glow"], int(surface.get("has_glow", 0)))
        gl.glActiveTexture(GL_TEXTURE0 + 6)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("glow", material))
        gl.glUniform1i(self.loc["u_glow_map"], 6)
        night_glow = int(surface.get("has_night_glow", 0))
        gl.glUniform1i(self.loc["u_has_night_glow"], night_glow)
        gl.glUniform1i(self.loc["u_night_glow_channel"],
                       int(surface.get("night_glow_channel", 0)))
        gl.glActiveTexture(GL_TEXTURE0 + NIGHT_GLOW_UNIT)
        gl.glBindTexture(GL_TEXTURE_2D,
                         self._map_texture_for("night_glow", material)
                         if night_glow else self._white)
        gl.glUniform1i(self.loc["u_night_glow_map"], NIGHT_GLOW_UNIT)
        if self._version == gl_shader_versions.GROUND:
            self._bind_splat(surface, material)
        self._bind_alpha_fade(surface, material)
        self._bind_wind_ripple(surface, material, self.loc)
        self._bind_window_room(surface, material)
        self._bind_pieces(surface, material, self.loc)
        blend = int(surface.get("material_blend", 0))
        blend_normal = int(surface.get("material_blend_normal", 0)) if blend else 0
        gl.glUniform1i(self.loc["u_material_blend"], blend)
        gl.glUniform1f(self.loc["u_material_blend_modifier"],
                       float(surface.get("material_blend_modifier", 0.0)))
        gl.glUniform1i(self.loc["u_material_blend_normal"], blend_normal)
        gl.glUniform1i(self.loc["u_material_blend_height"],
                       int(surface.get("material_blend_height", 0)) if blend else 0)
        for unit, name, role, bound in (
                (SECOND_DIFFUSE_UNIT, "u_second_diffuse", "second_diffuse", blend),
                (SECOND_NORMAL_UNIT, "u_second_normal", "second_normal", blend_normal)):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D,
                             self._map_texture_for(role, material)
                             if bound else self._white)
            gl.glUniform1i(self.loc[name], unit)
        gl.glUniform1f(self.loc["u_geo_gloss_power"],
                       shader_rules.gloss_exponent(shader_sources.current_game()) or 0.0)
        if self._version == gl_shader_versions.WATER:
            self._bind_water(surface, material)
        if self._version == gl_shader_versions.STONE:
            self._bind_stone(surface["stone"], material)
        self._bind_terrain_cutout(material, self.loc)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glUniform1i(self.loc["u_tex"], 0)
        # The engine culls back faces of single-sided materials; drawing them
        # showed the unlit underside of awnings and cloth as black panels.
        info = (getattr(self.model, "material_info", {}) or {}).get(material) or {}
        cull = self._hides_back_faces(info, flat, mode)
        logged = self.__dict__.setdefault("_cull_logged", set())
        if material not in logged:
            logged.add(material)
            try:
                from debug_tools import log as _cull_dbg
            except Exception:  # noqa: BLE001
                _cull_dbg = None
            if _cull_dbg is not None:
                _cull_dbg("render", "face culling", material=info.get("material_name", ""),
                          shader=info.get("shader_id"), cull=cull,
                          double_sided=info.get("double_sided"),
                          cloth=bool(info.get("cloth")), cutout=bool(info.get("cutout")))
        return kind, cull

    def _hides_back_faces(self, info, flat=-1.0, mode=0):
        return (should_cull_back_faces(info, flat, mode)
                and not getattr(self, "show_back_faces", False)
                and not getattr(self, "face_orientation", False))

    def _ensure_shadow_fbo(self, size=2048):
        if self._shadow_fbo is None:
            self._shadow_fbo = self._sun_map_target(size)

    def _sun_map_target(self, size):
        """``(fbo, depth texture that compares, size)`` or None when incomplete."""
        gl = self.gl
        depth_tex = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(depth_tex))
        gl.glBindTexture(GL_TEXTURE_2D, depth_tex.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24, size, size, 0,
                        GL_DEPTH_COMPONENT, GL_FLOAT, None)
        # cLinearClampCmpSampler: the hardware compares, then filters.
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_COMPARE_MODE, GL_COMPARE_REF_TO_TEXTURE),
                            (GL_TEXTURE_COMPARE_FUNC, GL_LEQUAL)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        fbo = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, fbo.value)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT,
                                  GL_TEXTURE_2D, depth_tex.value, 0)
        gl.glDrawBuffer(GL_NONE)
        gl.glReadBuffer(GL_NONE)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        if status != GL_FRAMEBUFFER_COMPLETE:
            gl.glDeleteFramebuffers(1, ctypes.byref(fbo))
            gl.glDeleteTextures(1, ctypes.byref(depth_tex))
            return None
        return fbo.value, depth_tex.value, size

    def _compute_scene_light(self, viewer):
        center = tuple(getattr(viewer, "scene_center", None) or viewer.center)
        radius = float(getattr(viewer, "scene_radius", None) or viewer.radius)
        sx, sy, sz = self._sun_dir
        sl = math.sqrt(sx * sx + sy * sy + sz * sz) + 1e-12
        sx, sy, sz = sx / sl, sy / sl, sz / sl
        dist = max(1.0, radius * 2.15)
        eye = (center[0] + sx * dist, center[1] + sy * dist, center[2] + sz * dist)
        self._scene_light_pos = eye
        return center, radius, dist, eye

    def _shadow_rules(self):
        """The loaded game's shadow numbers (None: NOT FOUND, no shadows)."""
        game = shader_sources.current_game()
        cache = self.__dict__.setdefault("_shadow_numbers", {})
        if game not in cache:
            cache[game] = shadow_rules.rules(game)
        return cache[game]

    def _shadow_box(self, viewer, light_view, margin):
        """Light-space bounds of the part of the scene in view."""
        center, radius, _dist, _eye = self._compute_scene_light(viewer)
        proj, view, _scale = self._camera(viewer)
        inverse = _mat_inv(_mat_mul(proj, view))
        low, high = [c - radius for c in center], [c + radius for c in center]
        offset = self.__dict__.get("_ground_offset", 0.0)
        low[1], high[1] = low[1] + min(offset, 0.0), high[1] + max(offset, 0.0)
        return shadow_rules.fit_box(
            light_view, low, high,
            shadow_rules.camera_corners(inverse) if inverse else [], margin)

    def _sun_parts(self, viewer, game_light):
        """The game's divided shadow map (gl_shadow_partitions) when the light
        is a game's own; None: the single box of every other light."""
        engine = getattr(viewer, "engine_files", None)
        game = str((game_light or {}).get("game"))
        if not engine or game not in _SUN_PARTS:
            return None
        made = self.__dict__.setdefault("_sun_part_passes", {})
        if game not in made:
            made[game] = None
            rules, noise = _SUN_PARTS[game].rules(), _SUN_PARTS[game].noise(engine[1])
            try:
                if gl_shadow_partitions.fits(rules, noise):
                    made[game] = gl_shadow_partitions.SunShadowParts(
                        self, rules, noise, _POST_VERTEX_SHADER, _dbg_viewer,
                        glide=_SUN_PARTS[game].glide())
                else:
                    _dbg_viewer("sun shadow parts NOT FOUND; one box is used", level="WARN",
                                code="NF-SUN-PARTS", game=game, rules=rules is not None,
                                noise=noise is not None)
            except GLUnavailable as exc:
                _dbg_viewer("sun shadow parts cannot be made; one box is used", level="WARN",
                            game=game, reason=str(exc)[:600])
        return made[game]

    def _update_sun_parts(self, viewer, parts, rules):
        """Fit and draw the parts of *parts* for this view; False: it cannot."""
        proj, view, _scale = self._camera(viewer)
        if proj[15] != 0.0:     # the game has no parallel camera
            return False
        to_view, to_world = _mat_inv(proj), _mat_inv(view)
        shows = (self._sun_dir, len(self.blocks), len(self._tex_ids),
                 self.__dict__.get("_hidden"), self.__dict__.get("_ground_offset", 0.0),
                 self._prop_shadows)
        seen = (parts, tuple(proj), tuple(view), self.gl.client_size(), shows)
        light_view = _look_at((0.0, 0.0, 0.0), self._light_travel,
                              shadow_partitions.light_up(self._light_travel))
        if (self._shadow_key is None or self.__dict__.get("_sun_seen") != seen
                or parts.ends.moving):
            alphas = getattr(self.model, "material_alpha", {}) or {}
            see_through = any(alphas.get(block["material"]) == "BLEND"
                              or self._kind_of(block["material"])
                              for block in self._shown_blocks())
            top = _unprojected(_mat_mul(proj, view), 0.0, 1.0, 1.0)
            edge = [top[axis] - to_world[12 + axis] for axis in range(3)]
            count = parts.rules.count(-view[6], edge[1] / (math.hypot(*edge) or 1.0))
            now = time.perf_counter()
            # The view stands and nothing in it goes far: what it shows of the building
            # does not get larger from one frame to the next, and asking for that waits
            # for the graphics card.
            stands = seen, getattr(getattr(viewer, "explosion", None), "stands", None)
            asked, stood, old = self.__dict__.get("_sun_measured", (0.0, None, False))
            if (stood == stands and not old and self._shadow_key is None
                    and parts.frame is not None and not parts.ends.moving
                    and now - asked < SUN_MEASURED_AGAIN):
                frame = parts.frame
            else:
                here = to_world[12:15], (view[2], view[6], view[10]), count, shows, id(parts)
                # A view that has come to rest waits once: what is known of it is too old.
                later = stood == stands and not old
                old = (stood != stands and self._goes_on(viewer)
                       and self._moved_little(here, parts.frame))
                self._sun_from = here
                frame = parts.measure((proj, view, to_view, to_world), light_view, count,
                                      see_through, gl_shadow_partitions.MOVES if old else later)
                if frame is None:
                    return False
                self._sun_solid = proj, view
                self._sun_measured = now, stands, old
            parts.frame, self._sun_seen = frame, None if old else seen
            key = (parts, frame.boxes, frame.pieces, shows)
            if self._shadow_key != key:
                if not parts.draw_map(frame, light_view, rules):
                    return False
                self._shadow_key = key
        self._sun_frame = (parts, view, light_view, rules)
        self.sun_shadow_glides = parts.ends.moving
        self._sun_map = parts.map[1]
        return True

    @staticmethod
    def _goes_on(viewer):
        """Whether another picture follows this one anyway."""
        moving = getattr(viewer, "is_moving", None)
        return bool(moving and moving())

    def _moved_little(self, here, frame):
        """Whether the camera is nearly where it was in the picture before, and all else that
        the parts of the sun shadow hang on as it was."""
        (eye, ahead, *same), last = here, self.__dict__.get("_sun_from")
        if last is None or frame is None or list(last[2:]) != same:
            return False
        reach = frame.splits[frame.count - 1]
        return (math.dist(eye, last[0]) <= SUN_STEP * reach
                and sum(a * b for a, b in zip(ahead, last[1])) >= 1.0 - SUN_TURN)

    def _update_shadow_map(self, viewer, game_light=None):
        self._sun_frame, self._sun_map = None, 0
        self._sun_solid = None      # (projection, view) of the depth measured in this frame
        self.sun_shadow_glides = False      # one more frame is due
        # Anno 1800's own light: which props cast, and with which alpha limit.
        self._prop_shadows = bool(game_light) and str(
            game_light.get("game")) == prop_alpha_1800.GAME
        self._compute_scene_light(viewer)  # the studio's scene light needs it too
        self._shadow_bias = 0.0
        rules = self._shadow_rules()
        if rules is None:
            return
        sun_length = math.hypot(*self._sun_dir) or 1.0
        self._light_travel = tuple(-value / sun_length for value in self._sun_dir)
        parts = self._sun_parts(viewer, game_light)
        if parts is not None and self._update_sun_parts(viewer, parts, rules):
            return
        self._ensure_shadow_fbo(2048)
        if self._shadow_fbo is None:
            return
        self._sun_map = self._shadow_fbo[1]
        light_view = _look_at((0.0, 0.0, 0.0), self._light_travel, (0.0, 1.0, 0.0))
        box = self._shadow_box(viewer, light_view, rules.depth_margin)
        self._shadow_bias = rules.depth_bias(box)
        key = (box, self._sun_dir, len(self.blocks), len(self._tex_ids),
               self.__dict__.get("_hidden"), self._prop_shadows)
        if self._shadow_key == key:
            return
        fbo_id, _depth_tex, size = self._shadow_fbo
        light_proj = _ortho(box.left, box.right, box.bottom, box.top, box.near, box.far)
        self._shadow_vp = _mat_mul(light_proj, light_view)

        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, fbo_id)
        gl.glViewport(0, 0, size, size)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glClear(GL_DEPTH_BUFFER_BIT)
        self._draw_opaque_depth(self._shadow_vp, rules)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        self._shadow_key = key

    def _occlusion_pass(self, game):
        """*game*'s ambient occlusion (gl_ambient_occlusion), made on first use."""
        held = self.__dict__.get("_occlusion")
        if held is not None and held.GAME != game:
            held.destroy()
            held = None
        if held is None and game == "1800":
            held = gl_ambient_occlusion_1800.AmbientOcclusionPass1800(
                self, {False: _SHADOW_VERTEX_SHADER, True: _SKINNED_SHADOW_VERTEX_SHADER},
                _POST_VERTEX_SHADER, _TERRAIN_CUTOUT_GLSL, _dbg_viewer)
        elif held is None:
            held = gl_ambient_occlusion_117.AmbientOcclusionPass117(
                self, _POST_VERTEX_SHADER, _dbg_viewer)
        self._occlusion = held
        return held

    def _update_probes(self, viewer, game_light, view):
        """The game's soft darkening around this package, under its own light."""
        gl = self.gl
        probes = getattr(self.model, "probes", None)
        held = self.__dict__.get("_probes")
        if held is not None and held.volume is not (probes and probes[0]):
            held.destroy()
            held = None
        if held is None and probes:
            held = gl_probe_volume.ProbeTexture(gl, *probes)
        self._probes = held
        self._probes_lit = bool(held and game_light
                                and str(game_light.get("game")) == held.rules.game)
        gl.glUniform1i(self.loc["u_probe"], PROBE_UNIT)
        if self._probes_lit:
            held.bind(self.loc, PROBE_UNIT, getattr(viewer, "ground_height", 0.0),
                      gl_probe_volume.looked_at(view, viewer.center))

    def _bind_clouds(self, viewer, game_light, seconds):
        """The clouds of Anno 1800's own light (cloud_shadow_1800); no other
        light has any."""
        held = self.__dict__.get("_clouds")
        if held is None:
            held = self._clouds = gl_cloud_shadow_1800.CloudShadow(
                self.gl, self._upload_cloud_picture, _dbg_viewer)
        light = game_light or {}
        engine = getattr(viewer, "engine_files", None)
        clouds, strength = light.get("clouds"), light.get("wind_strength")
        way = (weather_1800.SESSION.way(seconds, strength)
               if clouds and strength is not None else None)
        self._cloud_look = (clouds, engine[1] if engine else None, way)
        held.bind(self.loc, CLOUD_UNIT, *self._cloud_look)

    def bind_particle_shadow(self, loc, unit, found):
        """What a particle program (in use) reads of the sun's shadow map and of
        Anno 1800's clouds. *found*: particle_shadow.Rules; *unit*: the map's slot."""
        look = self._sun_look
        look.bind(self.gl, loc, unit, found.radius, found.samples, look.table)
        self._clouds.bind(loc, CLOUD_UNIT, *self._cloud_look)

    def _upload_cloud_picture(self, data):
        parsed = dds_mips.parse_compressed_dds(data)
        if parsed is None or not self._supports_compressed_dds(parsed):
            return 0
        return self._upload_compressed_dds(parsed)

    def _probe_use(self, material, blended):
        if not self.__dict__.get("_probes_lit"):
            return 0
        info = (getattr(self.model, "material_info", None) or {}).get(material)
        return self._probes.use(material, info, self._kind_of(material), blended)

    def _update_occlusion(self, viewer, game_light, width, height, game):
        """The frame's darkening texture when its light is *game*'s own, else 0.
        Anno 1800's is made before the frame; Anno 117's draws with the scene
        shader, so once that has the frame's settings."""
        self._occlusion_tex = 0
        if game_light and str(game_light.get("game")) == game:
            proj, view, _scale = self._camera(viewer)
            distance = (perspective_camera(viewer, width, height)[0][5] / proj[5]
                        if proj[15] != 0.0 else 0.0)
            self._occlusion_tex = self._occlusion_pass(game).draw(
                proj, view, width, height, distance)

    def _update_contact_shadows(self, viewer, width, height):
        """Anno 117's contact shadows, from the depth the occlusion pass has just drawn."""
        self._contact_tex = 0
        if not self._occlusion_tex:
            return
        if self.__dict__.get("_contact_pass") is None:
            self._contact_pass = gl_screen_shadow_117.ContactShadowPass(
                self, _POST_VERTEX_SHADER, _dbg_viewer)
        proj, view, _scale = self._camera(viewer)
        self._contact_tex = self._contact_pass.draw(
            self._occlusion.scene.depth, self._occlusion.rules.settings["camera_near"],
            proj, view, self._sun_dir, width, height)

    def _contact_share(self, material):
        """cSSSFactor for a material that takes the contact shadows, else 0."""
        if not self.__dict__.get("_contact_tex"):
            return 0.0
        info = (getattr(self.model, "material_info", None) or {}).get(material)
        alpha = (getattr(self.model, "material_alpha", None) or {}).get(material)
        return self._contact_pass.rules.share if self._contact_pass.receives(info, alpha) else 0.0

    def prepare_surface_normals(self):
        """Build the versions that draw_surface_normals needs for this model."""
        self._draws_normals = True
        try:
            self._prepare_versions()
            self._use_version()
        finally:
            self._draws_normals = False
            self._use_version()

    def draw_surface_normals(self, occlusion, view):
        """Normals, as the light uses them, and depth of the parts that Anno 117
        draws before its occlusion: the solid ones, then the decals over them."""
        gl = self.gl
        opaque, blends = self._frame_blocks(view)
        over = [item for item in blends
                if occlusion.part(item[1]["material"])[0] == gbuffer_effects_117.BLENDS]
        infos = getattr(self.model, "material_info", None) or {}
        ground = [item for item in over
                  if (infos.get(item[1]["material"]) or {}).get("terrain_decal")]
        self._draws_normals = True
        try:
            self._use_version()
            self._draw_parts("normals", [item for item in opaque
                                           if occlusion.part(item[1]["material"])[0]])
            gl.glDepthMask(GL_FALSE)
            gl.glEnable(GL_BLEND)
            gl.glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA)
            self._draw_parts("normals over", over)
            gl.glDepthMask(GL_TRUE)
            # The ground decals lie where the game has its terrain and stand in
            # for its depth, once all of them have left their normals.
            gl.glBlendFunc(GL_ZERO, GL_ONE)
            self._draw_parts("normals over", ground)
            gl.glDisable(GL_BLEND)
        finally:
            self._draws_normals = False
            self._use_version()

    def draw_occluders(self, occlusion, proj, view):
        """Depth and face normals of the blocks that take part in *occlusion*."""
        skinned = bool(getattr(self, "_draws_skinned", False))
        program, loc = occlusion.caster_program(skinned)
        self.gl.glUseProgram(program)
        if skinned:
            self.gl.glUniform1i(loc["u_bone_tex"], BONE_TEXTURE_UNIT)
            self.gl.glUniform1i(loc["u_bone_count"], self.__dict__.get("_bone_count", 0))
        to_world = _mat_inv(view)
        if proj[15] != 0.0:     # a parallel view: the same way everywhere
            self.gl.glUniform4f(loc["u_to_eye"], *to_world[8:11], 0.0)
        else:
            self.gl.glUniform4f(loc["u_to_eye"], *to_world[12:15], 1.0)
        self._draw_opaque_depth(_mat_mul(proj, view), occlusion=occlusion)

    def _draw_opaque_depth(self, view_proj, shadow=None, occlusion=None, caster=None, times=1,
                           flatten=False, see_through=False):
        """Depth of every shown opaque and alpha-masked block through
        *view_proj* (the shadow program: skinned when the model is).
        *shadow*: the ShadowRules when the blocks cast into the sun's map.
        *occlusion*: the AmbientOcclusionPass that picks its blocks itself.
        *caster*: ``(program, locations)`` of a pass that projects the blocks
        itself, *times* times each.
        *flatten*: what lies before or behind the map is drawn at its end.
        *see_through*: the blended blocks as well; "alone": only those."""
        gl = self.gl
        skinned = bool(getattr(self, "_draws_skinned", False))
        shadow_program, shadow_loc = self.shadow_program, self.shadow_loc
        if getattr(self, "skin_shadow_program", 0) and skinned:
            shadow_program, shadow_loc = self.skin_shadow_program, self.skin_shadow_loc
        if occlusion is not None:
            shadow_program, shadow_loc = occlusion.caster_program(skinned)
        if caster is not None:
            shadow_program, shadow_loc = caster
        gl.glUseProgram(shadow_program)
        if view_proj is not None:
            values = (ctypes.c_float * 16)(*view_proj)
            gl.glUniformMatrix4fv(shadow_loc["u_light_vp"], 1, GL_FALSE, values)
        self._bind_plant_wind(shadow_loc)
        gl.glUniform1f(shadow_loc["u_caster_offset"], 0.0)
        if "u_flatten" in shadow_loc:
            gl.glUniform1f(shadow_loc["u_flatten"], 1.0 if flatten else 0.0)
        if shadow is not None:
            gl.glUniform3f(shadow_loc["u_light_travel"], *self._light_travel)
            gl.glUniform1f(shadow_loc["u_slope_power"], shadow.slope_power)
        infos = getattr(self.model, "material_info", {}) or {}

        factors = getattr(self.model, "material_factors", {}) or {}
        alphas = getattr(self.model, "material_alpha", {}) or {}

        def solid(mode):
            return mode == 0 and occlusion is None

        def set_material(material, factor, mode, cutoff):
            gl = self.gl
            texture = self._texture_for(material)
            if solid(mode):         # its shape alone counts: the same for all of these
                factor, cutoff, texture = (1.0, 1.0, 1.0, 1.0), 0.5, self._white
            gl.glUniform4f(shadow_loc["u_factor"], *factor)
            gl.glUniform1i(shadow_loc["u_mode"], mode)
            gl.glUniform1f(shadow_loc["u_alpha_cutoff"], cutoff)
            if shadow is not None:
                gl.glUniform1f(shadow_loc["u_caster_offset"],
                               shadow.caster_offset(infos.get(material)))
            gl.glActiveTexture(GL_TEXTURE0)
            gl.glBindTexture(GL_TEXTURE_2D, texture)
            gl.glUniform1i(shadow_loc["u_tex"], 0)
            self._bind_wind_ripple(self._surface_for(material), material, shadow_loc)
            self._bind_pieces(self._surface_for(material), material, shadow_loc)
            if occlusion is None:
                return False
            gl.glUniform2f(shadow_loc["u_edge_alpha"], *self._alpha_tests(material).edge)
            self._bind_terrain_cutout(material, shadow_loc)
            # Only what the picture shows may darken it.
            return self._hides_back_faces(infos.get(material) or {}, mode=mode)

        def looks_of(block):
            """(what its settings depend on, how they are made), None: it is left out."""
            material = block["material"]
            alpha_mode = alphas.get(material)
            mode = 1 if alpha_mode == "MASK" else 0
            cutoff = self._alpha_tests(material).single
            if occlusion is not None:
                casts, _receives, limit = occlusion.part(material)
                if not casts:
                    return None
                cutoff = cutoff if limit is None else limit
            elif see_through is not True and bool(see_through) != (
                    alpha_mode == "BLEND" or bool(self._kind_of(material))):
                return None
            elif shadow is not None and self.__dict__.get("_prop_shadows"):
                tests = self._alpha_tests(material)
                if not tests.casts:
                    return None
                cutoff = tests.shadow
            factor = tuple(factors.get(material, (1.0, 1.0, 1.0, 1.0)))
            if mode and occlusion is None and not self._alpha_floors().cuts(
                    self._texture_for(material), factor[3], cutoff):
                mode = 0            # the test never fails: as solid as a wall
            made = factor, mode, cutoff
            surface = self._surface_for(material)
            settings[material] = made
            if occlusion is not None or surface.get("has_wind_ripple") or surface.get("pieces"):
                return material
            return (None if shadow is None else shadow.caster_offset(infos.get(material)),
                    () if solid(mode) else (self._texture_for(material), *made))

        states = self._block_states = self.__dict__.setdefault("_material_states", {}).setdefault(
            ("depth", shadow_program, shadow is not None, occlusion is not None, see_through),
            gl_material_states.MaterialStates(GL_TEXTURE0))
        states.begin((shadow, self._cutout_tex, self._cutout_rect,
                      getattr(self, "show_back_faces", False),
                      getattr(self, "face_orientation", False),
                      bool(self.__dict__.get("_smooth_samples")),
                      bool(self.__dict__.get("_prop_shadows"))))
        moves = self._piece_moves()
        made_for = (self.blocks, getattr(self, "_hidden", None) or None, *(moves.cut or ()))
        if states.groups is None or not depth_groups.same(states.groups[0], made_for):
            settings = {}
            if occlusion is None and self._alpha_floors().measure({
                    self._texture_for(block["material"]) for block in self._shown_blocks()
                    if alphas.get(block["material"]) == "MASK"}):
                gl.glUseProgram(shadow_program)
            groups = depth_groups.grouped(self._shown_blocks(), looks_of, moves.stories)
            states.groups = made_for, [(group, group.corners(), settings[group.material])
                                       for group in groups]
        cut = self._slice_shape()
        with cut.cutting() if cut.cuts else contextlib.nullcontext():
            table = {self.shadow_program: self._shadow_table,
                     getattr(self, "skin_shadow_program", 0): self.__dict__.get(
                         "_skin_shadow_table")}.get(shadow_program)
            if table is None:
                self._draw_groups(states, times, set_material)
                return
            if states.table is None:
                states.table = gl_depth_table.Run(gl, table)
            try:
                states.table.draw(self, states, set_material, self._handle_of)
            except gl_material_table.NoTable as exc:
                self._leave_tables(exc)

    def _leave_tables(self, exc):
        """This driver took the table and cannot fill it: from the next frame on the parts
        are drawn one by one."""
        self._table_refused = True
        _dbg_viewer("no material table: the parts are drawn one by one", level="WARN",
                    reason=str(exc)[:600])
        self.gl.glDeleteProgram(self.shadow_program)
        self.shadow_program, self.shadow_loc, self._shadow_table = gl_depth_table.build(
            self, _SHADOW_VERTEX_SHADER, _SHADOW_FRAGMENT_SHADER, "shadow", _SHADOW_UNIFORMS)
        if getattr(self, "skin_shadow_program", 0):
            self.gl.glDeleteProgram(self.skin_shadow_program)
            self._build_skin_shadow()
            self._use_palette(self._bone_count, True)
        self._forget_materials()
        self._casters_moved()

    def _alpha_floors(self):
        if self.__dict__.get("_least_alpha") is None:
            self._least_alpha = gl_least_alpha.LeastAlpha(self.gl, _dbg_viewer)
        return self._least_alpha

    def _draw_groups(self, states, times, set_material):
        """Draw the depth_groups of *states*, each after its *set_material*."""
        gl = self.gl
        bundles = self._bundles(states, times)
        for number, (group, corners, (factor, mode, cutoff)) in enumerate(states.groups[1]):
            material = group.material
            cull = states.apply(self, material, lambda: set_material(
                material, factor, mode, cutoff))
            if cull:
                gl.glEnable(GL_CULL_FACE)
            copies_first = bundles is not None and self._copies().reading(MAIN_ARRAY)
            if copies_first:
                bundles.draw(number, self._copies(), self._bind_array)
                gl.glBindVertexArray(self.vao)
            if group.runs:
                self._draw_runs(corners, times)
            if bundles is not None and not copies_first:
                bundles.draw(number, self._copies(), self._bind_array)
                gl.glBindVertexArray(self.vao)
            for block in group.draws if bundles is None else group.cut:
                self._draw_stories(block, times)
            if cull:
                gl.glDisable(GL_CULL_FACE)

    def _bind_array(self, name):
        """Bind the vertex array that gl_copies calls *name*."""
        if name == LEVELS_ARRAY:
            self._place_levels().bind()
        else:
            self.gl.glBindVertexArray(self.vao)

    def _bundles(self, states, times):
        """The gl_bundles.Bundles of the shared meshes in *states*' groups; None: this
        driver draws them one by one."""
        if (getattr(self.gl, "glMultiDrawElementsIndirect", None) is None
                or getattr(self.gl, "glDrawElementsInstancedBaseInstance", None) is None):
            return None
        levels = self._place_levels()
        made_for = (states.groups[1], levels.stands, self.__dict__.get("_shift_vbo"),
                    self.__dict__.get("_copy_floats"), times)
        before, bundles = states.bundles
        if before is None or before[-1] != times or not depth_groups.same(
                before[:-1], made_for[:-1]):
            if bundles is not None:
                bundles.destroy()
            stories = self._piece_moves().stories
            found = []
            for group, _corners, _settings in states.groups[1]:
                group.cut = [block for block in group.draws if stories(block) > 1]
                found.append([draw for block in group.draws if stories(block) == 1
                              for draw in self._draws_of(block)])
            bundles = gl_bundles.Bundles(self.gl, found, times)
            states.bundles = made_for, bundles
        bundles.follow(levels)
        return bundles

    def _draws_of(self, block):
        """What _draw_whole_geometry draws of a shared mesh, as gl_bundles.Draws."""
        levels = self._place_levels()
        runs, corners = levels.runs(block), (block["start"], block["count"])
        if runs is None:
            return [gl_bundles.Draw(MAIN_ARRAY, (self._shift_vbo, self._copy_floats),
                                    block["first_shift"], block["copies"], corners)]
        source = levels.buffer, self._copy_floats
        moving = len(runs) > 1
        return [gl_bundles.Draw(LEVELS_ARRAY if level else MAIN_ARRAY, source, first, count,
                                levels.range_of(block, level) if level else corners,
                                (block["first_shift"], level) if moving else None)
                for level, first, count in runs]

    def _build_overlays(self, viewer, anno_lights=None):
        """Build Blender-style wireframe gizmos for Anno Lights, Particles, Scene Light & Camera."""
        center, radius, _dist, _eye = self._compute_scene_light(viewer)
        anno_lights = (self._model_lights(viewer) if anno_lights is None
                       else list(anno_lights))
        anno_particles = live_ground.moved(
            getattr(self.model, "anno_particles", None) or (),
            self.__dict__.get("_ground_offset", 0.0))
        explosion = getattr(viewer, "explosion", None)
        if explosion is not None:
            anno_particles = explosion.carried(anno_particles)

        def _marker_signature(marker, size_key):
            pos = marker.get("pos") or (0.0, 0.0, 0.0)
            try:
                position = tuple(float(value) for value in pos)
            except (TypeError, ValueError):
                position = (0.0, 0.0, 0.0)
            try:
                size = float(marker.get(size_key, 1.0))
            except (TypeError, ValueError):
                size = 1.0
            return position, size

        key = (center, radius, self._scene_light_pos,
               tuple(_marker_signature(item, "range") for item in anno_lights),
               tuple(_marker_signature(item, "scale") for item in anno_particles))
        if self._overlay_key == key:
            return
        verts = array("f")
        batches = []

        def add_seg(a, b):
            verts.extend((a[0], a[1], a[2], 0.0, 0.0, b[0], b[1], b[2], 0.0, 0.0))

        def add_circle(c, r, plane="xz", steps=24):
            cx, cy, cz = c
            for i in range(steps):
                t0 = 2.0 * math.pi * i / steps
                t1 = 2.0 * math.pi * (i + 1) / steps
                c0, s0, c1, s1 = math.cos(t0) * r, math.sin(t0) * r, math.cos(t1) * r, math.sin(t1) * r
                if plane == "xz":
                    add_seg((cx + c0, cy, cz + s0), (cx + c1, cy, cz + s1))
                elif plane == "xy":
                    add_seg((cx + c0, cy + s0, cz), (cx + c1, cy + s1, cz))
                else:
                    add_seg((cx, cy + c0, cz + s0), (cx, cy + c1, cz + s1))

        def add_sphere(c, r):
            add_circle(c, r, "xz", 20)
            add_circle(c, r, "xy", 20)
            add_circle(c, r, "yz", 20)

        def add_arrow_up(c, h):
            cx, cy, cz = c
            top = (cx, cy + h, cz)
            add_seg(c, top)
            tip_y = cy + h * 0.72
            w = h * 0.16
            for dx, dz in ((w, 0), (-w, 0), (0, w), (0, -w)):
                add_seg(top, (cx + dx, tip_y, cz + dz))
            add_seg((cx + w, tip_y, cz), (cx, tip_y, cz + w))
            add_seg((cx, tip_y, cz + w), (cx - w, tip_y, cz))
            add_seg((cx - w, tip_y, cz), (cx, tip_y, cz - w))
            add_seg((cx, tip_y, cz - w), (cx + w, tip_y, cz))

        # 1. Anno CFG Lights (warm gold spheres + vertical drop stem)
        start = len(verts) // 5
        for light in anno_lights:
            pos = light.get("pos", [0.0, 0.0, 0.0])
            rng = min(max(float(light.get("range", 1.0)) * 0.35, radius * 0.06), radius * 0.45)
            add_sphere(pos, rng)
            add_sphere(pos, rng * 0.18)
            add_seg(pos, (pos[0], min(pos[1], center[1] - radius * 0.5), pos[2]))
        if len(verts) // 5 > start:
            batches.append((start, len(verts) // 5 - start, (0.95, 0.72, 0.28)))

        # 2. Anno CFG Particles (cyan-blue upward arrow pointers + emitter rings)
        start = len(verts) // 5
        arrow_h = max(0.25, radius * 0.28)
        for part in anno_particles:
            pos = part.get("pos", [0.0, 0.0, 0.0])
            sc = max(0.3, min(2.0, float(part.get("scale", 1.0))))
            add_arrow_up(pos, arrow_h * (0.6 + 0.4 * sc))
            add_circle(pos, arrow_h * 0.22 * sc, "xz", 14)
        if len(verts) // 5 > start:
            batches.append((start, len(verts) // 5 - start, (0.42, 0.78, 0.92)))

        # 3. Sun orb & drop stem
        start = len(verts) // 5
        lp = self._scene_light_pos
        add_sphere(lp, max(0.08, radius * 0.08))
        add_seg(lp, (lp[0], center[1] - radius * 0.4, lp[2]))
        batches.append((start, len(verts) // 5 - start, (0.90, 0.88, 0.70)))

        # 4. Blender Camera frustum pyramid
        start = len(verts) // 5
        cam_dist = max(1.0, radius * 2.0)
        cam_pos = (center[0] + cam_dist * 0.65, center[1] + cam_dist * 0.55, center[2] + cam_dist * 0.75)
        fx, fy, fz = center[0] - cam_pos[0], center[1] - cam_pos[1], center[2] - cam_pos[2]
        fl = math.sqrt(fx * fx + fy * fy + fz * fz) + 1e-12
        fx, fy, fz = fx / fl, fy / fl, fz / fl
        rx, ry, rz = -fz, 0.0, fx
        rl = math.sqrt(rx * rx + rz * rz) + 1e-12
        rx, rz = rx / rl, rz / rl
        ux, uy, uz = ry * fz - rz * fy, rz * fx - rx * fz, rx * fy - ry * fx
        s = max(0.12, radius * 0.18)
        bw, bh, bd = s * 0.8, s * 0.5, s * 1.1
        fc = (cam_pos[0] + fx * bd, cam_pos[1] + fy * bd, cam_pos[2] + fz * bd)
        corners = []
        for sx_c, sy_c in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            corners.append((
                fc[0] + rx * bw * sx_c + ux * bh * sy_c,
                fc[1] + ry * bw * sx_c + uy * bh * sy_c,
                fc[2] + rz * bw * sx_c + uz * bh * sy_c,
            ))
        for i in range(4):
            add_seg(cam_pos, corners[i])
            add_seg(corners[i], corners[(i + 1) % 4])
        # Classic Blender camera top up-triangle
        up_tip = (fc[0] + ux * bh * 1.9, fc[1] + uy * bh * 1.9, fc[2] + uz * bh * 1.9)
        add_seg(corners[2], up_tip)
        add_seg(corners[3], up_tip)
        batches.append((start, len(verts) // 5 - start, (0.72, 0.76, 0.84)))

        gl = self.gl
        gl.glBindVertexArray(self._overlay_vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self._overlay_vbo)
        if verts:
            ptr, _n = verts.buffer_info()
            gl.glBufferData(GL_ARRAY_BUFFER, len(verts) * 4, ctypes.c_void_p(ptr), GL_STATIC_DRAW)
        gl.glBindVertexArray(self.vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)
        self._overlay_batches = batches
        self._overlay_key = key

    def _hdr_target(self):
        """The scene-linear target effect packages draw into (gl_hdr)."""
        target = self.__dict__.get("_hdr")
        if target is None:
            from gl_hdr import HdrTarget
            target = self._hdr = HdrTarget(self)
        return target

    def _outline_selected(self, target_fbo, width, height, selected):
        """Draw a line around the part *selected* (gl_outline); False when the
        driver cannot, and the caller draws its triangles as lines instead."""
        gl = self.gl
        if self.__dict__.get("_outline") is None:
            from gl_outline import OutlinePass
            self._outline = OutlinePass(self)
        cutouts = getattr(self.model, "material_alpha", {}) or {}
        cutoffs = getattr(self.model, "material_alpha_cutoffs", {}) or {}
        # A small thing of the exploded view can be of several.
        wanted = getattr(self, "chosen_materials", None) or (selected,)

        def draw_part():
            gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
            self._begin_blocks("outline")
            for block in self._shown_blocks():
                material = block["material"]
                if material in wanted:
                    cut_out = cutouts.get(material) == "MASK"
                    self._draw_block(
                        block, (1, 1, 1, 1), int(cut_out),
                        self._texture_for(material) if cut_out else self._white, flat=1.0,
                        flat_color=(1.0, 1.0, 1.0),
                        alpha_cutoff=float(cutoffs.get(material, 0.5)))
            self._use_version()

        with self._piece_moves().only(getattr(self, "chosen_pieces", None)):
            drawn = self._outline.draw(target_fbo, width, height, draw_part, SELECTION_COLOR)
        gl.glUseProgram(self.program)
        gl.glBindVertexArray(self.vao)
        return drawn

    def _antialiasing(self):
        """The multisampled frame (gl_antialias), made on first use."""
        if self.__dict__.get("_scene_antialiasing") is None:
            from gl_antialias import SceneAntialiasing
            self._scene_antialiasing = SceneAntialiasing(self)
        return self._scene_antialiasing

    def _smoothed_target(self, width, height, frame_fbo):
        """``(framebuffer to draw into, its samples)``; *frame_fbo* itself
        with 0 samples when edge smoothing is switched off or unavailable."""
        if self.__dict__.get("edge_smoothing", True):
            smoothed = self._antialiasing()
            fbo = smoothed.ensure(width, height)
            if fbo is not None:
                return fbo, smoothed.samples
        return frame_fbo, 0

    def _shows_diagnostic(self):
        """Whether the frame shows diagnostic colours: they mean what they
        are, so nothing may tone map or grade them."""
        return bool(self.__dict__.get("face_orientation")
                    or os.environ.get("ANNO_VIEWER_DEBUG") in _DEBUG_OUTPUTS)

    def _finishes_as_117(self, game_light):
        """Whether the frame gets Anno 117's own sharpening and colour table:
        not for other games, studio light or diagnostic colours."""
        return bool(game_light and str(game_light.get("game")) == "117"
                    and not self._shows_diagnostic())

    def _brightened(self, viewer, game_light, hdr):
        """How far Anno 117 brightens this frame (eye_adaptation_117); 1 by
        day and for other games. It follows the picture while that plays and
        is there at once for a new model, light or a still. In a picture that plays,
        how bright it is comes some frames later, so that no frame waits for the card."""
        moment = (game_light or {}).get("moment")
        engine = getattr(viewer, "engine_files", None)
        if moment is None or not engine or not self._finishes_as_117(game_light):
            return 1.0
        import eye_adaptation_117 as eye
        if "_eye_rules" not in self.__dict__:
            text = (engine[1](eye.GLOBALS_PATH) or b"").decode("utf-8", "replace")
            self._eye_rules = (eye.constants(), eye.limit(text))
            if None in self._eye_rules:
                _dbg_viewer("eye adaptation NOT FOUND; the night stays dark", level="WARN")
        numbers, most = self._eye_rules
        if numbers is None or most is None:
            return 1.0
        now, shown = time.perf_counter(), (id(self.model), id(game_light))
        last = self.__dict__.get("_eye")        # (shown, when, how far, goal, last look)
        if (last is None or last[0] != shown or now - last[1] >= EYE_PAUSE
                or not hasattr(viewer, "is_moving") or not viewer.is_moving()):
            goal = eye.wanted(hdr.scene_colours(), numbers, most)
            self._eye = (shown, now, goal, goal, now)
            return goal
        _shown, before, bright, goal, looked = last
        colours = hdr.scene_colours_then()
        if colours is not None:
            goal = eye.wanted(colours, numbers, most)
        if now - looked >= EYE_LOOK:
            hdr.ask_scene_colours()
            looked = now
        bright = eye.step(bright, goal, now - before, numbers)
        self._eye = (shown, now, bright, goal, looked)
        return bright

    def _color_grade(self, viewer, game_light):
        """The ambient's colour table (gl_color_grade), read by the rules of
        its own game, or None."""
        engine = getattr(viewer, "engine_files", None)
        game = str((game_light or {}).get("game"))
        if not engine or game not in ("117", "1800") or self._shows_diagnostic():
            return None
        named = (game, game_light.get("color_table", ""))
        cached = self.__dict__.get("_color_table")
        if cached is None or cached[0] != named:
            if game == "117":
                from color_grade_117 import load_table
            else:
                from color_table_1800 import load_table
            from gl_color_grade import ColorGrade
            self._release_color_table()
            table = load_table(named[1], engine[1])
            cached = self._color_table = (named, ColorGrade(self.gl, table) if table else None)
        return cached[1]

    def _bloom(self, viewer, game_light, hdr):
        """The bloom of the game's own light, or None; Anno 117's gets its lens
        dirt texture (bloom_117) on first use."""
        bloom = (game_light or {}).get("bloom")
        if bloom is None or not hasattr(bloom, "threshold") or hdr.bloom.dirt:
            return bloom
        import bloom_117
        engine = getattr(viewer, "engine_files", None)
        parsed = dds_mips.parse_compressed_dds(
            engine[1](bloom_117.LENS_DIRT) or b"") if engine else None
        if parsed is None or not self._supports_compressed_dds(parsed):
            if not self.__dict__.get("_lens_dirt_missing"):
                self._lens_dirt_missing = True
                _dbg_viewer("lens dirt NOT FOUND; Anno 117's bloom is not drawn", level="WARN",
                            path=bloom_117.LENS_DIRT)
            return None
        hdr.bloom.dirt = self._upload_compressed_dds(parsed)
        return bloom

    def _light_volumes(self, viewer, scene_lights, game_light):
        """The pass for the light the model's lamps leave in the air
        (gl_light_volumes); None when they leave none or the running game's
        rules are NOT FOUND."""
        engine = getattr(viewer, "engine_files", None)
        if not scene_lights or not engine or not light_volumes.has_any(
                getattr(self.model, "anno_lights", None) or ()):
            return None
        game = str(engine[0] or (game_light or {}).get("game") or "")
        passes = self.__dict__.setdefault("_light_volume_passes", {})
        if game not in passes:
            from gl_light_volumes import LightVolumePass
            rules = light_volumes.rules_of(game)
            passes[game] = LightVolumePass(self, game, rules, engine[1],
                                           _dbg_viewer) if rules else None
        return passes[game]

    def _load_banding(self, viewer, game_light, hdr):
        """Give *hdr* Anno 1800's noise against banding on first use."""
        engine = getattr(viewer, "engine_files", None)
        if (hdr.banding_asked or not engine
                or str((game_light or {}).get("game")) != "1800"):
            return
        import banding_1800
        import gl_banding
        hdr.banding_asked = True
        hdr.banding = gl_banding.BandingNoise(self.gl, banding_1800.load(engine[1]))

    def _release_color_table(self):
        _named, grade = self.__dict__.pop("_color_table", None) or (None, None)
        if grade is not None:
            grade.destroy()

    def _sharpen_pass(self, game_light):
        """Anno 117's sharpening (gl_sharpen), or None when the frame does not
        get it or a setting was not found."""
        if not self._finishes_as_117(game_light):
            return None
        if "_sharpen" not in self.__dict__:
            from gl_sharpen import SharpenPass
            from sharpen_117 import load_settings
            settings = load_settings()
            self._sharpen = SharpenPass(self, settings) if settings else None
        return self._sharpen

    @staticmethod
    def _effect_light(game_light, studio=None, brightened=1.0):
        """Sun and ambient lit effects take: the game's own (cLgtAmbient,
        cLgtDiffuse, sun direction; 117 also NightGlowBrightness) under the
        game's light; the sky and sun of a *studio* light; else None (sprites
        take the unlit 1.7)."""
        if not game_light:
            return studio_effect_light(studio)
        if int(game_light.get("model", 0)) not in (1, 2):
            return None
        light = {"ambient": tuple(game_light["sky"]), "diffuse": tuple(game_light["sun_col"]),
                 "sun_dir": tuple(game_light["sun_dir"])}
        if "night_glow" in game_light:
            # Anno 117 additive brightness and the eye adaptation, all that
            # BypassExposure cancels (particle_117).
            light["night_glow"] = float(game_light["night_glow"])
            light["exposure"] = brightened
        light["night_sprites"] = game_light.get("night_sprites")
        return light

    def _around_effects(self, drawer, view, lamps, seconds):
        """What stands around the effects of *drawer*, a ParticlePass, in this
        frame (particle_scene.Scene); *lamps*: the shining ones."""
        wind, game = None, str(getattr(drawer.effects, "game", "1800"))
        if game in session_winds.WINDS:
            _way, blows = plant_wind_1800.model_wind(self.model, game)
            (x, z), strength = session_winds.WINDS[game].wind(seconds, blows)
            wind = (-x if getattr(self.model, "mirror_x", False) else x, z), strength
        return drawer.scene(wind, lamps, seconds, view)

    def _particle_pass(self):
        """The 1800 particle sprite pass (gl_particles), made on first use."""
        if getattr(self, "_particles", None) is None:
            import gl_particles
            self._particles = gl_particles.ParticlePass(self)
        return self._particles

    def _own_effects(self, viewer):
        """The gl_own_effects.OwnEffects that have something to draw in this frame: the
        flames of the burning hole (burn_fire), the dust of the floors (floor_dust)."""
        found, slicing = [], getattr(viewer, "slicing", None)
        dust = getattr(getattr(viewer, "exploded", None), "dust", None)
        for name, playing, every in (
                ("fire", getattr(slicing, "fire_now", None),
                 lambda: slicing.fire.all_emitters()),
                ("dust", dust and dust.now, dust and dust.all_emitters)):
            effects, seconds = playing() if playing else (None, 0.0)
            if effects is None:
                continue
            passes = self.__dict__.setdefault("_own_passes", {})
            if name not in passes:
                import gl_own_effects
                passes[name] = gl_own_effects.OwnEffects(self, thin=name == "dust")
            if passes[name].ready(effects, seconds, every, _dbg_viewer):
                found.append(passes[name])
        return found

    def _draw_burn_bits(self, viewer, proj, view, hdr, game_light):
        """What breaks off the burning hole and falls (burn_bits)."""
        falling = viewer.slicing.bits_now()
        if falling is None:
            return
        if self.__dict__.get("_burn_bits") is None:
            import gl_burn_bits
            self._burn_bits = gl_burn_bits.BitsPass(self)
        bits, seconds, radius = falling
        self._burn_bits.draw(proj, view, bits, seconds, radius, hdr,
                             self._slice_shape().exposure, (game_light or {}).get("sun_dir"))

    def _draw_debris(self, viewer, proj, view, hdr):
        """What flies off a floor that lands in the exploded view (debris)."""
        dust = getattr(getattr(viewer, "exploded", None), "dust", None)
        flying = dust.chips_now() if dust else []
        coming = dust.debris_to_come() if dust and not flying else ()
        if not (flying or coming) or self.__dict__.get("_stands_in") is None:
            return
        if self.__dict__.get("_debris") is None:
            import gl_figures
            self._debris = gl_figures.FiguresPass(self)
        if not flying:
            self._debris.prepare(coming)
            return
        self._debris.draw(proj, view, flying, hdr, self._stands_in)

    def _draw_ground_marks(self, viewer, proj, view, hdr):
        """What a building that comes down leaves on the ground (ground_marks)."""
        dust = getattr(getattr(viewer, "exploded", None), "dust", None)
        if not getattr(dust, "pictures", None) or self.__dict__.get("_stands_in") is None:
            return
        if self.__dict__.get("_ground_marks") is None:
            import gl_ground_marks
            self._ground_marks = gl_ground_marks.GroundMarksPass(self)
            self._ground_marks.prepare(dust.pictures)
        lies = dust.lies_now()
        if lies is not None:
            self._ground_marks.draw(proj, view, lies, dust.pictures, hdr, self._stands_in)

    def _draw_shots(self, viewer, proj, view, hdr):
        """The shots of an effect of the Show menu, and their rings in the air (shots)."""
        explosion = getattr(viewer, "explosion", None)
        shots = getattr(getattr(explosion, "flight", None), "shots", None)
        shots = shots(explosion.flown) if shots is not None else None
        shows = getattr(getattr(viewer, "exploded", None), "shows", None)
        guns, shells = shows.guns_now() if shows is not None else ((), None)
        if shots is None and not guns or self.__dict__.get("_stands_in") is None:
            return
        if self.__dict__.get("_shots") is None:
            import gl_shots
            self._shots = gl_shots.ShotsPass(self)
        self._shots.draw(proj, view, shots or (), hdr, self._stands_in, guns, shells,
                         shows.gun_ground_now() if guns else None)

    def _draw_archers(self, viewer, proj, view, hdr, shadows=False):
        """The archers who light the burning hole, and their arrows (volley);
        *shadows*: only what they throw on the ground, which is drawn before."""
        now = getattr(getattr(viewer, "slicing", None), "figures_now", None)
        drawn = now() if now else None
        if drawn is None:
            return
        if self.__dict__.get("_figures") is None:
            import gl_figures
            self._figures = gl_figures.FiguresPass(self)
        volley = viewer.slicing.archers.volley
        troop = volley.troop if volley is not None else None
        if not shadows:
            self._figures.draw(proj, view, drawn, hdr, self._stands_in, troop)
        elif troop is not None:
            self._figures.draw_shadows(proj, view, drawn, hdr, self._stands_in, troop.tall)

    def solid_materials(self):
        """The materials shown now that are neither see-through nor water or decals."""
        alphas = getattr(self.model, "material_alpha", {}) or {}
        return frozenset(block["material"] for block in self._shown_blocks()
                         if alphas.get(block["material"]) != "BLEND"
                         and not self._kind_of(block["material"]))

    def _lava_pass(self):
        """Anno 117's lava rivers (gl_lava_117), made on first use."""
        if getattr(self, "_lava", None) is None:
            import gl_lava_117
            self._lava = gl_lava_117.LavaPass(self, _dbg_viewer)
        return self._lava

    def _refraction_pass(self):
        """Refractive particles (gl_refraction), made on first use."""
        if getattr(self, "_refraction", None) is None:
            import gl_refraction
            self._refraction = gl_refraction.RefractionPass(self._particle_pass())
        return self._refraction

    def _studio_background(self, world, settings):
        """The pass that shows *world*'s picture behind the model, or None
        when nothing of it shows."""
        if world is None or settings.opacity <= 0.0:
            return None
        if self.__dict__.get("_background_pass") is None:
            import gl_studio_background
            self._background_pass = gl_studio_background.StudioBackground(self)
        return (self._background_pass
                if self._background_pass.ready(world, settings.strength) else None)

    def _ground_pass(self):
        """What draws the ground grid into a frame that has no light buffer."""
        if self.__dict__.get("_ground_drawer") is None:
            self._ground_drawer = gl_ground_grid.GroundPass(self)
        return self._ground_drawer

    @staticmethod
    def _effect_frame(viewer):
        """The moment both particle passes of a frame draw."""
        seconds = getattr(viewer, "effect_seconds", None)
        bones = getattr(viewer, "effect_bones", None)
        explosion = getattr(viewer, "explosion", None)
        carry = explosion.carry_effect if explosion is not None else None
        cut = getattr(getattr(viewer, "_gl", None), "slice", None)
        if cut is not None:
            carry = slice_plane.carrying(cut, carry)
        scan = getattr(getattr(viewer, "_gl", None), "scan", None)
        if scan is not None:        # no smoke before its chimney is real
            carry = slice_plane.carrying(scan, carry)
        return {"elapsed": seconds() if seconds else 0.0,
                "bones": bones() if bones else None,
                "eye": getattr(viewer, "unit_eye", None),
                "context": viewer.motion_context() if hasattr(viewer, "motion_context") else None,
                "ground": getattr(viewer, "ground_offset", 0.0),
                "carry": carry,
                "thins": explosion.thins if explosion is not None else None,
                "night": viewer.is_night() if hasattr(viewer, "is_night") else False}

    def _set_lines(self):
        """All that plain lines need, whichever block was drawn last: a
        ground decal would leave its terrain hole, which cuts lines too."""
        gl = self.gl
        gl.glUniform4f(self.loc["u_factor"], 1.0, 1.0, 1.0, 1.0)
        gl.glUniform1i(self.loc["u_mode"], 0)
        gl.glUniform1f(self.loc["u_flat"], 1.0)
        gl.glUniform1i(self.loc["u_kind"], 0)
        gl.glUniform1i(self.loc["u_cutout_on"], 0)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self._white)
        gl.glUniform1i(self.loc["u_tex"], 0)

    def _draw_overlay_batches(self, batches):
        """Draw ``(first vertex, count, colour)`` lines of the overlay buffer."""
        if not batches:
            return
        gl = self.gl
        gl.glBindVertexArray(self._overlay_vao)
        # The overlay VAO has no skin weights: a disabled a_weights reads
        # the generic (0,0,0,1), and on a skinned model the shader would
        # move the markers with joint 1 (a flag lifted them to roof height).
        gl.glVertexAttrib4f(3, 0.0, 0.0, 0.0, 0.0)
        gl_influences.InfluenceBuffer.clear(gl)
        self._set_lines()
        for start, count, color in batches:
            gl.glUniform3f(self.loc["u_flat_color"], *color)
            gl.glDrawArrays(GL_LINES, start, count)
        gl.glBindVertexArray(self.vao)

    def _draw_bone_lines(self, segments):
        """Armature overlay: joint-to-parent lines drawn in front of the mesh
        (Blender's bone "In Front"), roots marked by short crosses."""
        self._draw_lines(segments, (1.0, 0.62, 0.18))

    def _draw_lines(self, segments, color, in_front=True, kept=False):
        """Flat-coloured GL_LINES overlay (bones, IFO dummies and blockers).
        *kept*: the same list comes again, unchanged, until something moves."""
        gl = self.gl
        if not getattr(self, "_bone_vao", None):
            self._bone_vao = ctypes.c_uint()
            self._bone_vbo = ctypes.c_uint()
            gl.glGenVertexArrays(1, ctypes.byref(self._bone_vao))
            gl.glBindVertexArray(self._bone_vao)
            gl.glGenBuffers(1, ctypes.byref(self._bone_vbo))
            gl.glBindBuffer(GL_ARRAY_BUFFER, self._bone_vbo)
            # pos, uv, and explicit zero skin weights: a disabled a_weights
            # reads (0,0,0,1) and the skinned shader would pull joint 0/1.
            stride = 9 * 4
            gl.glEnableVertexAttribArray(0)
            gl.glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(0))
            gl.glEnableVertexAttribArray(1)
            gl.glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(12))
            gl.glEnableVertexAttribArray(3)
            gl.glVertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, stride, ctypes.c_void_p(20))
        last, verts = getattr(self, "_kept_lines", (None, None))
        if last is not segments:
            zero = (0.0,) * 6
            verts = array("f", [value for a, b in segments for value in (
                a[0], a[1], a[2], *zero, b[0], b[1], b[2], *zero)])
            if kept:
                self._kept_lines = segments, verts
        gl.glBindVertexArray(self._bone_vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self._bone_vbo)
        ptr, _n = verts.buffer_info()
        gl.glBufferData(GL_ARRAY_BUFFER, len(verts) * 4, ctypes.c_void_p(ptr), GL_STATIC_DRAW)
        self._set_lines()
        gl.glUniform3f(self.loc["u_flat_color"], *color)
        if in_front:
            gl.glDisable(GL_DEPTH_TEST)
        gl.glDrawArrays(GL_LINES, 0, len(segments) * 2)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glBindVertexArray(self.vao)
        gl.glBindBuffer(GL_ARRAY_BUFFER, self.vbo)

    def render(self, viewer, wireframe=False, rendered=False, world=DEFAULT_WORLD,
               overlays=False, post=None, scene_lights=None, settings=None):
        """Draw one frame. The world "game" is the game's own light (Blender's
        Scene World); any other is a studio world under *settings*
        (studio_lighting.StudioSettings). *scene_lights* turns the asset's own
        lamps on; None: as Blender's shading modes start, on when *rendered*."""
        settings = settings or studio_lighting.StudioSettings()
        scene_lights = rendered if scene_lights is None else scene_lights
        self._hidden = frozenset(getattr(viewer, "hidden_materials", ()) or ())
        gl = self.gl
        gl.make_current()
        self._check_gl("previous frame")
        self.__dict__.setdefault("_time_origin", time.perf_counter())
        self._use_version()     # also after a frame that broke off
        world_key = (world or "").strip().lower()
        game_light = (getattr(self, "game_lighting", None)
                      if world_key.title() in studio_lighting.GAME_WORLDS else None)
        if game_light:
            from game_lighting import sh_from_hemisphere
            w_cfg = {"sh": game_light.get("sh") or sh_from_hemisphere(game_light["sky"],
                                                                         game_light["ground"]),
                     "sun_dir": game_light["sun_dir"], "sun_col": game_light["sun_col"]}
        else:
            if world_key not in STUDIO_WORLDS:
                # The game world of a game whose light is not read: the default
                # studio world, which the Lighting panel's settings are not for.
                settings = studio_lighting.StudioSettings()
            w_cfg = studio_lighting.studio_light(
                world_key if world_key in STUDIO_WORLDS else DEFAULT_WORLD,
                settings, self._camera(viewer)[1])
        studio_world = world_key if world_key in STUDIO_WORLDS else None
        studio = w_cfg if studio_world else None
        self._sun_dir = tuple(float(value) for value in w_cfg["sun_dir"])
        self._advance_plant_wind(viewer)
        self._move_ground(viewer)
        self._move_pieces(viewer)
        self._blocks_of_frame = None
        self._choose_place_levels(viewer)
        if not wireframe:
            self._update_shadow_map(viewer, game_light)
        width, height = gl.client_size()
        self._smooth_samples = self._smoothed_target(width, height, 0)[1]
        if not wireframe:
            self._update_water_depth(viewer, width, height)
        else:
            self._water_depth = None
        shaded = None if wireframe else game_light
        self._update_occlusion(viewer, shaded, width, height, "1800")
        model_lights, lit, light_game, light_seconds, light_night = self._frame_lamps(
            viewer, scene_lights, world, game_light)
        self._update_lamp_shadows(viewer, () if wireframe else model_lights, lit, light_game,
                                  light_seconds)
        if (width < 8 or height < 8 or not self.blocks) and not self.__dict__.get("_empty_frame_logged"):
            self._empty_frame_logged = True
            _dbg_viewer("frame drawn with nothing visible", width=width, height=height,
                        blocks=len(self.blocks or ()), level="WARN")
        elif width >= 8 and height >= 8 and self.blocks:
            self._empty_frame_logged = False
        if post is None:
            post_var = getattr(viewer, "post_fx", None)
            try:
                post = bool(post_var.get()) if post_var is not None else False
            except Exception:  # noqa: BLE001 - a stub viewer without the toggle
                post = False
        use_post = bool(post) and not wireframe
        if use_post:
            use_post = self._ensure_scene_fbo(width, height)
        frame_fbo = self._scene_fbo[0] if use_post else 0
        target_fbo, smooth_samples = self._smoothed_target(width, height, frame_fbo)
        sharpen = None if wireframe else self._sharpen_pass(game_light)
        grade = None if wireframe else self._color_grade(viewer, game_light)
        # Particle effects blend in scene-linear light, as in the game: the
        # scene goes to the HDR target and is tone mapped once (gl_hdr). Anno
        # 117's sharpening and both games' colour tables need that frame as well.
        # Every studio frame does too, as in Blender: the picture behind the
        # model joins the scene there, and glass looks alike with and without it.
        plain = wireframe or self._shows_diagnostic()
        background = None if plain else self._studio_background(studio_world, settings)
        hdr = (self._hdr_target() if not plain
               and (sharpen is not None or grade is not None or not game_light
                    or game_light.get("bloom") is not None
                    or self.__dict__.get("_water_depth") or self._particle_pass().has_effects()
                    or getattr(self.model, "lava", None)
                    or self._light_volumes(viewer, scene_lights, game_light) is not None)
               else None)
        if hdr is not None and not hdr.ensure(width, height, smooth_samples):
            # A driver without per-sample shading keeps effects and
            # sharpening and goes without edge smoothing.
            target_fbo, smooth_samples = frame_fbo, 0
            if not hdr.ensure(width, height):
                hdr = None
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target_fbo)
        gl.glViewport(0, 0, width, height)
        gl.glClearColor(*self.background, 1.0)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        ground = self.__dict__.get("ground")        # ground_grid.Ground, set by the viewer
        if ground is not None:
            ground = ground.floor(self.background, *self._camera(viewer)[:2], (width, height))
        if hdr is not None:
            hdr.begin(mark_water=sharpen is not None)
            if background is not None:
                background.draw(studio, settings, *self._camera(viewer)[:2], ground)
        elif ground is not None:
            self._ground_pass().draw(self.background, ground)
        gl.glUseProgram(self.program)
        with self._shared_settings().recording(gl):
            gl.glUniform1i(self.loc["u_linear_out"], 1 if hdr is not None else 0)
            gl.glBindVertexArray(self.vao)
            env = cubes = self._game_environment_textures(viewer, game_light)
            game_117 = bool(game_light and str(game_light.get("game")) == "117")
            # 117's diffuse ambient comes from the baked SH, so only its
            # prefiltered specular cube and BRDF LUT exist (no diffuse cube).
            has_cubes = bool(env and env[1] and (game_117 or env[0]))
            has_brdf = bool(env and env[2])
            env_level = env[3] if env else 0.0
            gl.glUniform1i(self.loc["u_env_has_cubes"], 1 if has_cubes else 0)
            gl.glUniform1i(self.loc["u_has_brdf_lut"], 1 if has_brdf else 0)
            gl.glUniform1f(self.loc["u_env_max_lod"],
                           float(env[3]) if has_cubes else 8.0)
            gl.glUniform1i(self.loc["u_env_diffuse"], ENV_DIFFUSE_UNIT)
            gl.glUniform1i(self.loc["u_env_specular"], ENV_SPECULAR_UNIT)
            gl.glUniform1i(self.loc["u_brdf_map"], ENV_BRDF_UNIT)
            if has_cubes:
                gl.glActiveTexture(GL_TEXTURE0 + ENV_DIFFUSE_UNIT)
                gl.glBindTexture(GL_TEXTURE_CUBE_MAP, env[0] or env[1])
                gl.glActiveTexture(GL_TEXTURE0 + ENV_SPECULAR_UNIT)
                gl.glBindTexture(GL_TEXTURE_CUBE_MAP, env[1])
            if has_brdf:
                gl.glActiveTexture(GL_TEXTURE0 + ENV_BRDF_UNIT)
                gl.glBindTexture(GL_TEXTURE_2D, env[2])
            if has_cubes or has_brdf:
                gl.glActiveTexture(GL_TEXTURE0)
            proj, view, _scale = self._camera(viewer)
            self._set_matrix("u_proj", proj)
            self._set_matrix("u_view", view)
            if self.__dict__.get("_water_depth"):
                self._set_matrix("u_inv_view_proj", self._water_inv_view_proj)
            # The sky by normal (9 vec3s)
            sh_flat = (ctypes.c_float * 27)(*(v for rgb in w_cfg["sh"] for v in rgb))
            gl.glUniform3fv(self.loc["u_sh"], 9, sh_flat)
            # The asset's own lamps, all of them (lamp_grid), with the games' own
            # colour, reach and falloff (scene_markers; 117 inverse-square, 1800
            # range falloff).
            self.scroll_seconds = light_seconds
            anno_mode = 1 if light_game == "117" else 0
            self._draw_lamps(viewer, model_lights, lit, light_game, light_seconds)
            gl.glUniform1i(self.loc["u_anno_mode"], anno_mode)
            # Transform active sun direction into view space for GGX highlight
            sx, sy, sz = self._sun_dir
            lx = view[0] * sx + view[4] * sy + view[8] * sz
            ly = view[1] * sx + view[5] * sy + view[9] * sz
            lz = view[2] * sx + view[6] * sy + view[10] * sz
            gl.glUniform3f(self.loc["u_light"], lx, ly, lz)
            gl.glUniform3f(self.loc["u_sun_dir"], *self._sun_dir)
            gl.glUniform3f(self.loc["u_sun_col"], *w_cfg["sun_col"])
            gl.glUniform1i(self.loc["u_game_light"],
                           int(game_light["model"]) if game_light else 0)
            if game_light:
                gl.glUniform3f(self.loc["u_spec_col"], *game_light["spec_col"])
                gl.glUniform3f(self.loc["u_water_sun"],
                               *(game_light.get("water_sun_dir") or self._sun_dir))
                gl.glUniform3f(self.loc["u_scatter_sun"],
                               *game_light.get("scattering_sun", game_light["spec_col"]))
                gl.glUniform1f(self.loc["u_sun_ao"], float(game_light.get("sun_ao") or 0.0))
                gl.glUniform1f(self.loc["u_spec_occ"],
                               float(game_light.get("spec_occlusion") or 0.0))
                gl.glUniform1f(self.loc["u_ao_intensity"],
                               float(game_light.get("ao_intensity") or 0.0))
                env = game_light.get("env") or ((0.0, 0.0, 0.0),) * 3
                gl.glUniform3fv(self.loc["u_env"], 3,
                                (ctypes.c_float * 9)(*(float(c) for term in env for c in term)))
                gl.glUniform3f(self.loc["u_lgt_ambient"], *game_light["sky"])
                gl.glUniform1f(self.loc["u_exposure"], float(game_light["exposure"]))
                gl.glUniform1f(self.loc["u_tm_max"], float(game_light["tm_max_linear"]))
                gl.glUniform1f(self.loc["u_tm_white"], float(game_light["tm_white"]))
            # Game shading uses the engine's own shadow filter constants from the
            # shipped data/shaders/include/defines.fxh (BRDF_SHADOW_RADIUS /
            # BRDF_SHADOW_SAMPLES), read through the archive reader. A studio
            # world's sun has a narrow penumbra (viewer choice). A missing
            # shadow target disables all of them; missing defines are reported NOT FOUND and disable sampling rather
            # than substituting a number.
            rules = self._shadow_rules()
            rows = ()
            if not self._sun_map or rules is None:
                shadow_radius, shadow_samples = 0.0, 1
            elif game_light:
                defines = self._shader_defines(viewer)
                radius = defines.number("BRDF_SHADOW_RADIUS", report_missing=True)
                samples = defines.integer("BRDF_SHADOW_SAMPLES", report_missing=True)
                if radius is None or samples is None:
                    shadow_radius, shadow_samples = 0.0, 1
                else:
                    shadow_radius, shadow_samples = radius, samples
                    rows = rules.samples
            else:
                shadow_radius, shadow_samples = 2.2, 12
            self._sun_look = gl_sun_shadow.SunLook(
                self._sun_map, self._shadow_vp, getattr(self, "_shadow_bias", 0.0),
                self._sun_frame, height, rules.samples if rules else ())
            self._sun_look.bind(gl, self.loc, 1, shadow_radius, shadow_samples, rows)
            terrain_stone_1800.begin_frame(gl, self.loc, self, game_light, self._sun_map,
                                           STONE_SUN_UNIT)
            self._stands_in = scene_light.SceneLight(
                w_cfg["sh"], self._sun_dir, w_cfg["sun_col"], self._sun_look, shadow_radius,
                shadow_samples, rows, gl_figure_surface.shine(
                    game_light, cubes, shader_rules.gloss_exponent(shader_sources.current_game())))
            self._update_probes(viewer, game_light, view)
            gl.glUniform1i(self.loc["u_ssao"], OCCLUSION_UNIT)
            gl.glUniform1i(self.loc["u_sss"], CONTACT_UNIT)
            self._contact_tex = 0       # made below, once the scene's depth is drawn
            if self._occlusion_tex:
                gl.glActiveTexture(GL_TEXTURE0 + OCCLUSION_UNIT)
                gl.glBindTexture(GL_TEXTURE_2D, self._occlusion_tex)
            gl.glUniform1i(self.loc["u_pick"], 0)
            gl.glUniform1f(self.loc["u_glow_brightness"],
                           float((game_light or {}).get("glow", 1.0)))
            gl.glUniform1f(self.loc["u_night_glow_brightness"],
                           float((game_light or {}).get("night_glow", 1.0)))
            gl.glUniform1f(self.loc["u_day_ratio"],
                           float(getattr(light_night, "day_ratio", not light_night)))
            gl.glUniform1i(self.loc["u_face_orient"],
                           1 if getattr(self, "face_orientation", False) else 0)
            seconds = (viewer.effect_seconds() if hasattr(viewer, "effect_seconds")
                       else time.perf_counter() - self._time_origin)
            gl.glUniform1f(self.loc["u_time"], seconds)
            self._bind_plant_wind(self.loc)
            self._bind_clouds(viewer, game_light, seconds)
        if game_117 and shaded:
            self._update_occlusion(viewer, shaded, width, height, "117")
            self._update_contact_shadows(viewer, width, height)
            gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo if hdr is not None else target_fbo)
            gl.glViewport(0, 0, width, height)
            gl.glBindVertexArray(self.vao)
            gl.glActiveTexture(GL_TEXTURE0 + OCCLUSION_UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, self._occlusion_tex)
            gl.glActiveTexture(GL_TEXTURE0 + CONTACT_UNIT)
            gl.glBindTexture(GL_TEXTURE_2D, self._contact_tex)
            if self._sun_map:       # the pass used this slot
                gl.glActiveTexture(GL_TEXTURE1)
                gl.glBindTexture(GL_TEXTURE_2D, self._sun_map)
            gl.glActiveTexture(GL_TEXTURE0)
            gl.glUseProgram(self.program)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_LINE if wireframe else GL_FILL)

        selected = viewer.selected_material
        opaque, blends = ([], []) if wireframe else self._frame_blocks(view)
        self._draw_parts("picture", opaque)

        # The char belongs under the smoke and the flames in front of it.
        burnt = hdr is not None and bool(opaque) and (
            self._slice_shape().burns or self._slice_shape().scans)
        if hdr is not None:
            self._draw_debris(viewer, proj, view, hdr)
            self._draw_ground_marks(viewer, proj, view, hdr)
        if burnt:
            self._slice_shape().exposure = (
                float(game_light["exposure"]) * self.__dict__.get("_last_brightened", 1.0)
                if game_light else 1.0)
            if self._slice_shape().burns:
                self._slice_shape().glow = viewer.slicing.glow_now()
            self._slice_shape().bind(self.loc)
            self._draw_slice_edges(opaque, blends)
            self._draw_burn_bits(viewer, proj, view, hdr, game_light)
        elif hdr is not None and opaque and getattr(viewer, "explosion", None) is not None:
            self._look_ahead([*opaque, *blends])
        if hdr is not None:
            self._draw_archers(viewer, proj, view, hdr)
        own_effects = self._own_effects(viewer) if hdr is not None else []
        effect_frame = self._effect_frame(viewer) if hdr is not None else None
        shining = [lamp for lamp in model_lights if id(lamp) in lit]
        if effect_frame is not None and self._particle_pass().has_effects():
            effect_frame["scene"] = self._around_effects(
                self._particle_pass(), view, shining, light_seconds)
        for own in own_effects:
            own.stand_in(lambda drawer: self._around_effects(
                drawer, view, shining, light_seconds))
        lava = getattr(self.model, "lava", None)
        if lava and effect_frame is not None:
            sky = ((ENV_SPECULAR_UNIT, ENV_BRDF_UNIT, float(env_level))
                   if game_117 and has_cubes and has_brdf else None)
            apart = getattr(viewer, "explosion", None)
            pose = apart.ground_pose() if apart is not None else None
            self._lava_pass().draw(lava, proj, view if pose is None else _mat_mul(view, pose),
                                   effect_frame["elapsed"], w_cfg, sky, hdr)
        if effect_frame is not None:
            self._refraction_pass().draw(proj, view, hdr=hdr, log=_dbg_viewer, **effect_frame)
        for own in own_effects:     # the hot air over the burning hole
            own.draw_haze(proj, view, hdr, _dbg_viewer)
        if hdr is not None:
            self._draw_shots(viewer, proj, view, hdr)

        if blends:
            gl.glEnable(GL_BLEND)
            # Alpha keeps coverage (the HDR composite reads it).
            gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                                   GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
            gl.glDepthMask(GL_FALSE)
            # The games copy the scene for the water once its decals are drawn.
            # Decals here have no ground under them to hide the water behind,
            # so the far-to-near order stays and the copy comes at the first
            # water part.
            water = next((n for n, item in enumerate(blends)
                          if self._kind_of(item[1]["material"]) == 1), len(blends))
            self._draw_parts("picture", blends[:water])
            if blends[water:]:
                scene = hdr.copy_scene() if hdr is not None else 0
                if scene:
                    self._update_water_mirror(hdr, scene, proj, view, blends[water:])
                self._water_scene = scene
                self._draw_parts("over the copy", blends[water:])
                self._water_scene, self._water_mirror = 0, None
            gl.glDepthMask(GL_TRUE)
            gl.glDisable(GL_BLEND)

        if hdr is not None:
            self._draw_archers(viewer, proj, view, hdr, shadows=True)
            volumes, glows = self._light_volumes(viewer, scene_lights, game_light), 0
            if volumes is not None:
                glows = volumes.draw(shining, light_seconds, proj, view, hdr)
            # Particle sprites blend over the finished opaque and blended
            # scene, then the whole frame is tone mapped once.
            brightened = self._last_brightened = self._brightened(viewer, game_light, hdr)
            effect_light = self._effect_light(game_light, studio, brightened)
            self._particle_pass().draw(proj, view, hdr=hdr, log=_dbg_viewer,
                                       light=effect_light, **effect_frame)
            for own in own_effects:
                own.draw(proj, view, hdr, effect_light, _dbg_viewer)
            if glows:
                volumes.draw_flares(hdr)
            light_model = int(game_light["model"]) if game_light else 0
            tone = ((game_light["exposure"] * brightened, game_light["tm_max_linear"],
                     game_light["tm_white"]) if game_light else (1.0, 1.0, 1.0))
            self._load_banding(viewer, game_light, hdr)
            hdr.composite(target_fbo, self.background, light_model, tone,
                          sharpen=sharpen, grade=grade,
                          bloom=self._bloom(viewer, game_light, hdr), brightened=brightened,
                          ground=ground)
            gl.glUseProgram(self.program)
            gl.glBindVertexArray(self.vao)
            with self._shared_settings().recording(gl):
                gl.glUniform1i(self.loc["u_linear_out"], 0)

        cut = self._slice_shape()
        if (cut.shape is not None or cut.scans) and opaque and not burnt:
            self._draw_slice_edges(opaque, blends)
        if wireframe or selected is not None:
            gl.glPolygonMode(GL_FRONT_AND_BACK, GL_LINE)
            gl.glEnable(GL_POLYGON_OFFSET_LINE)
            gl.glPolygonOffset(-1.0, -1.0)
            self._begin_blocks("picture")
            # Selection is drawn after the wireframe, in a brighter blue of the same hue,
            # so it stays visible on warm textures and with Wireframe on.
            for block in self._shown_blocks():
                is_selected = block["material"] == selected
                if wireframe and not is_selected:
                    self._draw_block(block, (1, 1, 1, 1), 0, self._white, flat=1.0,
                                     flat_color=WIREFRAME_COLOR)
            if selected is not None and self._outline_selected(target_fbo, width, height, selected):
                gl.glPolygonMode(GL_FRONT_AND_BACK, GL_LINE)
            else:
                for block in self._shown_blocks():
                    if block["material"] == selected:
                        self._draw_block(block, (1, 1, 1, 1), 0, self._white, flat=1.0,
                                         flat_color=SELECTION_COLOR)
            self._use_version()
            gl.glDisable(GL_POLYGON_OFFSET_LINE)
            gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)

        if overlays:
            self._build_overlays(viewer)
            self._draw_overlay_batches(self._overlay_batches)
        bones = getattr(self, "bone_lines", None)
        if bones:
            self._draw_bone_lines(bones)
        guides = getattr(self, "guide_lines", None)
        if guides:
            self._draw_lines(guides, WAY_COLOR, in_front=False)
        frame = getattr(self, "frame_lines", None)
        if frame:
            self._draw_lines(frame, GUIDE_COLOR, in_front=False)
        cuts = getattr(self, "cut_lines", None)
        if cuts:
            self._draw_lines(cuts, CUT_COLOR, in_front=False, kept=True)
        around = getattr(self, "slice_lines", None)
        if around:
            self._draw_lines(around, GUIDE_COLOR, in_front=False)
        under = getattr(self, "hover_lines", None)
        if under:
            self._draw_lines(under, HOVER_COLOR, in_front=False)
        names = getattr(self, "name_lines", None)
        if names:
            self._draw_lines(names, NAME_COLOR)
        for color, segments in getattr(self, "marker_lines", None) or ():
            if segments:
                self._draw_lines(segments, color)
        if smooth_samples:
            self._antialiasing().resolve(frame_fbo, with_depth=use_post)
        if use_post:
            self._draw_post(proj, view, viewer, width, height)
        self._draw_name_tags(width, height)
        gl.swap()

    def _draw_name_tags(self, width, height):
        """Names go into the picture itself: they come with their lines."""
        tags, drawn = self.__dict__.get("name_tags"), self.__dict__.get("_name_tags")
        if drawn is None:
            drawn = self._name_tags = gl_name_tags.NameTags(self)
            drawn.begin()
        if tags:
            drawn.draw(tags, self._post_vao, width, height)
            self.gl.glBindVertexArray(self.vao)     # a click draws without a new frame
        else:
            drawn.keep()

    # -- post process (depth of field + screen-space AO) ---------------
    def _ensure_scene_fbo(self, width, height):
        """Colour + depth textures the post pass samples. False when unavailable."""
        if self._post_failed:
            return False
        gl = self.gl
        if self._scene_fbo is not None and self._scene_fbo_size == (width, height):
            return True
        if self._scene_fbo is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self._scene_fbo[0])))
            gl.glDeleteTextures(2, (ctypes.c_uint * 2)(
                self._scene_fbo[1], self._scene_fbo[2]))
            self._scene_fbo = None
        color = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(color))
        gl.glBindTexture(GL_TEXTURE_2D, color.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0, GL_RGBA,
                        GL_UNSIGNED_BYTE, None)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)
        depth = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(depth))
        gl.glBindTexture(GL_TEXTURE_2D, depth.value)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24, width, height, 0,
                        GL_DEPTH_COMPONENT, GL_FLOAT, None)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)
        fbo = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, fbo.value)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0,
                                  GL_TEXTURE_2D, color.value, 0)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT,
                                  GL_TEXTURE_2D, depth.value, 0)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        if status != GL_FRAMEBUFFER_COMPLETE:
            _dbg_viewer("post framebuffer incomplete", status=hex(status))
            gl.glDeleteFramebuffers(1, ctypes.byref(fbo))
            gl.glDeleteTextures(2, (ctypes.c_uint * 2)(color.value, depth.value))
            self._post_failed = True
            return False
        self._scene_fbo = (fbo.value, color.value, depth.value)
        self._scene_fbo_size = (width, height)
        return True

    def _draw_post(self, proj, view, viewer, width, height):
        """Composite the scene target: depth-of-field gather, then SSAO."""
        gl = self.gl
        inverse = _mat_inv(proj)
        if inverse is None:
            gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
            return
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        gl.glViewport(0, 0, width, height)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_BLEND)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        gl.glUseProgram(self.post_program)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self._scene_fbo[1])
        gl.glUniform1i(self.post_loc["u_scene"], 0)
        gl.glActiveTexture(GL_TEXTURE1)
        gl.glBindTexture(GL_TEXTURE_2D, self._scene_fbo[2])
        gl.glUniform1i(self.post_loc["u_depth"], 1)
        values = (ctypes.c_float * 16)(*inverse)
        gl.glUniformMatrix4fv(self.post_loc["u_inv_proj"], 1, GL_FALSE, values)
        values = (ctypes.c_float * 16)(*proj)
        gl.glUniformMatrix4fv(self.post_loc["u_proj"], 1, GL_FALSE, values)
        gl.glUniform2f(self.post_loc["u_resolution"], float(width), float(height))
        radius = max(1e-4, float(getattr(viewer, "radius", 1.0)))
        center_z = (view[2] * viewer.center[0] + view[6] * viewer.center[1]
                    + view[10] * viewer.center[2] + view[14])
        focus = max(0.01, -center_z)
        gl.glUniform1f(self.post_loc["u_focus"], focus)
        # Keep the body of the model sharp: only the far/near extremes soften.
        gl.glUniform1f(self.post_loc["u_focus_range"], max(0.05, radius * 1.6))
        gl.glUniform1f(
            self.post_loc["u_dof_px"],
            min(5.0, max(1.5, height / 900.0 * 3.2)))
        gl.glUniform1f(self.post_loc["u_ao_radius"], max(0.02, radius * 0.12))
        # The game's own darkening is already in the light.
        gl.glUniform1f(self.post_loc["u_ao_strength"],
                       0.0 if self.__dict__.get("_occlusion_tex") else 0.35)
        gl.glUniform1f(self.post_loc["u_ao_bias"], max(0.004, radius * 0.008))
        gl.glBindVertexArray(self._post_vao)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glBindVertexArray(self.vao)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glActiveTexture(GL_TEXTURE0)

    # -- picking -------------------------------------------------------
    def _ensure_fbo(self, width, height):
        gl = self.gl
        gl.make_current()
        if self._fbo is not None and self._fbo_size == (width, height):
            return
        if self._fbo is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self._fbo[0])))
            gl.glDeleteRenderbuffers(1, ctypes.byref(ctypes.c_uint(self._fbo[1])))
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self._fbo[2])))
            self._fbo = None
            self._fbo_size = (0, 0)
        color = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(color))
        gl.glBindTexture(GL_TEXTURE_2D, color)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0, GL_RGBA,
                        GL_UNSIGNED_BYTE, None)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
        depth = ctypes.c_uint()
        gl.glGenRenderbuffers(1, ctypes.byref(depth))
        gl.glBindRenderbuffer(GL_RENDERBUFFER, depth)
        gl.glRenderbufferStorage(GL_RENDERBUFFER, GL_DEPTH_COMPONENT24, width, height)
        fbo = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, fbo)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, color, 0)
        gl.glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, depth)
        status = gl.glCheckFramebufferStatus(GL_FRAMEBUFFER)
        if status != GL_FRAMEBUFFER_COMPLETE:
            gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
            gl.glDeleteFramebuffers(1, ctypes.byref(fbo))
            gl.glDeleteRenderbuffers(1, ctypes.byref(depth))
            gl.glDeleteTextures(1, ctypes.byref(color))
            raise GLUnavailable(f"pick framebuffer incomplete: {status:#x}")
        self._fbo = (fbo.value, depth.value, color.value)
        self._fbo_size = (width, height)

    def _shown_blocks(self):
        """Blocks not hidden in the outliner (all of them when nothing is)."""
        hidden = getattr(self, "_hidden", None)
        if not hidden:
            return self.blocks
        return [block for block in self.blocks if block["material"] not in hidden]

    def pick_uncut(self, viewer, x, y):
        """``pick`` as if nothing were cut away."""
        self.gl.make_current()
        self._use_version()
        with self._slice_shape().whole(self.loc):
            return self.pick(viewer, x, y)

    def pick(self, viewer, x, y):
        """The material at (*x*, *y*) of the canvas or None; ``picked_piece`` and
        ``picked_point`` tell more. Everything is drawn, but only into that pixel."""
        self._hidden = frozenset(getattr(viewer, "hidden_materials", ()) or ())
        gl = self.gl
        gl.make_current()
        width, height = gl.client_size()
        canvas_w = max(1, self.canvas.winfo_width())
        canvas_h = max(1, self.canvas.winfo_height())
        px = int(x * width / canvas_w)
        py = int(y * height / canvas_h)
        if not (0 <= px < width and 0 <= py < height):
            return None
        self._ensure_fbo(width, height)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self._fbo[0])
        gl.glViewport(0, 0, width, height)
        gl.glScissor(px, height - 1 - py, 1, 1)
        gl.glEnable(GL_SCISSOR_TEST)
        gl.glClearColor(0.0, 0.0, 0.0, 1.0)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        self._use_version()
        proj, view, _scale = self._camera(viewer)
        self._set_matrix("u_proj", proj)
        self._set_matrix("u_view", view)
        gl.glUniform1i(self.loc["u_pick"], 1)
        self._piece_moves().bind(self.loc, picking=True)
        gl.glUniform1f(self.loc["u_flat"], -1.0)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LESS)
        gl.glDepthMask(GL_TRUE)
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_DITHER)
        gl.glPolygonMode(GL_FRONT_AND_BACK, GL_FILL)
        factors = getattr(self.model, "material_factors", {}) or {}
        alphas = getattr(self.model, "material_alpha", {}) or {}
        for block in self._shown_blocks():
            material = block["material"]
            code = block["material"] + 1
            factor = tuple(factors.get(material, (1.0, 1.0, 1.0, 1.0)))
            mode = 2 if alphas.get(material) == "BLEND" else (
                1 if alphas.get(material) == "MASK" else 0)
            alpha_cutoff = self._alpha_tests(material).single
            gl.glUniform4f(self.loc["u_factor"], *factor)
            gl.glUniform1i(self.loc["u_mode"], mode)
            gl.glUniform1f(self.loc["u_alpha_cutoff"], alpha_cutoff)
            # What hides a texel in the picture hides it here (the shader's
            # u_pick), never as the block drawn last had it.
            gl.glUniform1i(self.loc["u_kind"], self._kind_of(material))
            gl.glUniform1i(self.loc["u_cam_dep_alpha"],
                           int(self._surface_for(material).get("cam_dep_alpha", 0)))
            gl.glUniform2f(self.loc["u_edge_alpha"], *self._alpha_tests(material).edge)
            gl.glUniform2f(self.loc["u_soft_alpha"], 0.0, 0.0)
            gl.glUniform1i(self.loc["u_has_parallax"], 0)
            self._set_uv_scroll(material)
            self._bind_terrain_cutout(material, self.loc)
            gl.glActiveTexture(GL_TEXTURE0)
            gl.glBindTexture(GL_TEXTURE_2D, self._texture_for(material))
            gl.glUniform1i(self.loc["u_tex"], 0)
            gl.glUniform3f(self.loc["u_pick_color"], (code & 0xFF) / 255.0,
                           ((code >> 8) & 0xFF) / 255.0, 0.0)
            self._draw_geometry(block)
        self._piece_moves().bind(self.loc)
        pixel = (ctypes.c_ubyte * 4)()
        gl.glReadPixels(px, height - 1 - py, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, pixel)
        depth = ctypes.c_float(1.0)
        gl.glReadPixels(px, height - 1 - py, 1, 1, GL_DEPTH_COMPONENT, GL_FLOAT,
                        ctypes.byref(depth))
        gl.glDisable(GL_SCISSOR_TEST)
        gl.glEnable(GL_DITHER)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        code = pixel[0] | (pixel[1] << 8)
        piece = pixel[2] | (pixel[3] << 8)      # 0: it has no number
        self.picked_piece = piece - 1 if code and piece else None
        self.picked_point = _unprojected(
            _mat_mul(proj, view), 2.0 * (px + 0.5) / width - 1.0,
            1.0 - 2.0 * (py + 0.5) / height, 2.0 * depth.value - 1.0) if code else None
        return code - 1 if code > 0 else None

    def capture(self):
        """Front-buffer snapshot after a render, for tests and diagnostics."""
        from PIL import Image
        gl = self.gl
        gl.make_current()
        width, height = gl.client_size()
        data = (ctypes.c_ubyte * (width * height * 4))()
        gl.glReadBuffer(0x0404)  # GL_FRONT
        gl.glReadPixels(0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, data)
        return Image.frombytes("RGBA", (width, height), bytes(data)).transpose(Image.FLIP_TOP_BOTTOM)

    def destroy(self):
        gl = self.gl
        if not gl.ready:
            return
        try:
            gl.make_current()
        except GLUnavailable:
            gl.destroy()
            return
        for tex in set(self._tex_ids.values()):
            value = ctypes.c_uint(tex)
            gl.glDeleteTextures(1, ctypes.byref(value))
        self._tex_ids = {}
        self._tex_by_image = {}
        for role in MATERIAL_MAP_ROLES:
            for tex in set(self._map_tex_ids.get(role, {}).values()):
                value = ctypes.c_uint(tex)
                gl.glDeleteTextures(1, ctypes.byref(value))
        self._map_tex_ids = {role: {} for role in MATERIAL_MAP_ROLES}
        self._map_tex_by_image = {}
        if self._white:
            value = ctypes.c_uint(self._white)
            gl.glDeleteTextures(1, ctypes.byref(value))
            self._white = 0
        if getattr(self, "_black", 0):
            value = ctypes.c_uint(self._black)
            gl.glDeleteTextures(1, ctypes.byref(value))
            self._black = 0
        if getattr(self, "_cutout_tex", 0):
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self._cutout_tex)))
            self._cutout_tex, self._cutout_rect = 0, None
        for name in ("_ripples", "_wave_gradients", "_lamp_grid", "_lava",
                     "_pieces_apart", "_place_map", "_crowd_meshes"):
            if self.__dict__.get(name) is not None:
                self.__dict__[name].destroy()
                self.__dict__[name] = None
        for made in ("_reflection_passes", "_light_volume_passes", "_sun_part_passes"):
            for passes in self.__dict__.pop(made, {}).values():
                if passes is not None:
                    passes.destroy()
        if self.__dict__.get("_water_depth_target"):
            self._release_depth_target(self._water_depth_target)
            self._water_depth_target = self._water_depth = None
        if self._shadow_fbo is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self._shadow_fbo[0])))
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self._shadow_fbo[1])))
            self._shadow_fbo = None
        self._release_color_table()
        for name in ("_scene_antialiasing", "_sharpen", "_hdr", "_occlusion", "_background_pass", "_outline",
                     "_pose_pass", "_lamp_shadows", "_contact_pass", "_clouds", "_ground_drawer"):
            owner = self.__dict__.pop(name, None)
            if owner is not None:
                owner.destroy()
        if self._scene_fbo is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self._scene_fbo[0])))
            gl.glDeleteTextures(2, (ctypes.c_uint * 2)(
                self._scene_fbo[1], self._scene_fbo[2]))
            self._scene_fbo = None
        env_cache = self.__dict__.get("_game_env_cache")
        if env_cache and env_cache[1]:
            ids = [tex for tex in env_cache[1][:3] if tex]
            if ids:
                gl.glDeleteTextures(
                    len(ids), (ctypes.c_uint * len(ids))(*ids))
            self._game_env_cache = (env_cache[0], None)
        if self._fbo is not None:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self._fbo[0])))
            gl.glDeleteRenderbuffers(1, ctypes.byref(ctypes.c_uint(self._fbo[1])))
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self._fbo[2])))
            self._fbo = None
        gl.glDeleteBuffers(1, ctypes.byref(self.vbo))
        self._shared_corners().destroy(gl)
        gl.glDeleteVertexArrays(1, ctypes.byref(self.vao))
        self._plant_wind().release(gl)
        gl.glDeleteBuffers(1, ctypes.byref(self._overlay_vbo))
        gl.glDeleteVertexArrays(1, ctypes.byref(self._overlay_vao))
        if self.__dict__.get("_name_tags") is not None:
            self._name_tags.destroy()
            self._name_tags = None
        if self.__dict__.get("_least_alpha") is not None:
            self._least_alpha.destroy()
            self._least_alpha = None
        if getattr(self, "_post_vao", None) is not None:
            gl.glDeleteVertexArrays(1, ctypes.byref(self._post_vao))
        if self.shadow_program:
            gl.glDeleteProgram(self.shadow_program)
            self.shadow_program = 0
        if self.post_program:
            gl.glDeleteProgram(self.post_program)
            self.post_program = 0
        base_program = getattr(self, "_base_program", 0) or self.program
        if self.skin_program and self.skin_program != base_program:
            gl.glDeleteProgram(self.skin_program)
        self.skin_program = 0
        if getattr(self, "skin_shadow_program", 0):
            gl.glDeleteProgram(self.skin_shadow_program)
            self.skin_shadow_program = 0
        if base_program:
            gl.glDeleteProgram(base_program)
        for program, _loc in self.__dict__.get("_other_versions", {}).values():
            gl.glDeleteProgram(program)
        self._other_versions = {}
        for begun in self.__dict__.get("_begun_versions", {}).values():
            gl_programs.forget(gl, begun)
        self._begun_versions = {}
        self.program = self._base_program = 0
        gl.destroy()
