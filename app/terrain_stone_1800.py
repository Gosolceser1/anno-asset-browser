"""The rocks of Anno 1800: props that wear the landscape's stone (<Type>Terrain).

Most of their models have a plain white colour texture. prop_terrain.fx lays the
landscape's stone over them from three sides (ENABLE_TERRAIN_MATERIAL), and gives
arctic ones ice and snow (ENABLE_ARCTIC_SHADING). psProp and the functions it calls
are taken from the shipped source as they are (hlsl_glsl), once for each setting of
those two switches; this module supplies what the engine's globals supply.

Left out, by name, because it needs the island a rock stands on: cUseTerrainGrit
(the grit map), USE_TERRAIN_TINT (the tint map) and cAdaptToTerrainNormal (height and
normal of the ground, also what fades the rock's own texture out near it).
"""
from __future__ import annotations

import ctypes
import re

import debug_tools
import hlsl_glsl
import material_params
import shader_sources

GAME = "1800"
PROP_TYPE = "terrain"
_FX, _INCLUDE = "data/shaders/fx/", "data/shaders/include/"
EFFECT = _FX + "prop_terrain.fx"
TERRAIN = _INCLUDE + "functions_terrain.fxh"
_SHADOW = _INCLUDE + "functions_shadow.fxh"
BASICS = _INCLUDE + "functions.fxh"

STONE, FROST = 1, 2                     # bits of a variant
VARIANTS = {STONE: ("ENABLE_TERRAIN_MATERIAL",), FROST: ("ENABLE_ARCTIC_SHADING",),
            STONE | FROST: ("ENABLE_TERRAIN_MATERIAL", "ENABLE_ARCTIC_SHADING")}
NUMBERS = (("cTerrainTexRepetition", STONE), ("cSubSurfaceTiling", FROST),
            ("cSubSurfaceDistortion", FROST), ("cSubSurfaceDepth", FROST))
# role -> (index in the material's extras, uniform). A rock reads one spec texture:
# the landscape's where it wears the stone, else its own.
TEXTURES = {"stone_diffuse": ("diffuseTexture", "u_stone_diffuse"),
            "stone_normal": ("normalTexture", "u_stone_normal"),
            "stone_spec": ("specTexture", "u_stone_spec"),
            "stone_ice": ("iceTexture", "u_stone_ice")}
UNIFORMS = ("u_stone", "u_stone_numbers", "u_stone_side", "u_stone_sun", "u_stone_sun_map",
            *(uniform for _slot, uniform in TEXTURES.values()))
_MARK = "@STONE_FUNCTIONS@"


# --- the material -----------------------------------------------------------

def drawn(game, record):
    """``{"variant", "numbers", "textures": {role: path}}`` of a prop's material
    record, or None for any other material."""
    if str(game) != GAME or str(record.get("prop_type") or "").lower() != PROP_TYPE:
        return None
    settings = dict(record.get("engine_settings") or record.get("prp_settings") or ())
    variant = sum(bit for bit in (STONE, FROST) if _on(settings.get(VARIANTS[bit][0])))
    if not variant:
        return None
    try:
        numbers = [float(settings[name]) if variant & needed else 0.0
                   for name, needed in NUMBERS]
    except (KeyError, ValueError) as exc:
        return _not_found(f"material setting {exc}")
    if (variant & STONE and not numbers[0]) or (variant & FROST and not numbers[1]):
        return _not_found("material setting: a texture size of 0")
    shipped = {name: path for name, _raw, path in record.get("texture_references") or () if path}
    textures = {}
    for role, name in texture_names(variant):
        textures[role] = shipped.get(name) or settings.get(name)
        if not textures[role]:
            return _not_found(name)
    return {"variant": variant, "numbers": numbers, "textures": textures}


def texture_names(variant):
    if variant & STONE:
        yield "stone_diffuse", "cPropTerrainDiffuseTex"
        yield "stone_normal", "cPropTerrainNormalTex"
    if variant & FROST:
        yield "stone_spec", ("cPropTerrainArcticSpecTex" if variant & STONE
                             else "cPropArcticSpecTex")
        yield "stone_ice", "cSubSurfaceTex"


def _on(value):
    return str(value or "").strip().lower() in ("1", "true")


def extras(stone, texture_index):
    """What the material's extras keep of ``drawn``; *texture_index* loads a
    ``(role, path)`` and gives its index. None when a texture did not load."""
    slots = {TEXTURES[role][0]: texture_index(role, path)
             for role, path in stone["textures"].items()}
    if any(index is None for index in slots.values()):
        return _not_found("texture " + ", ".join(
            path for role, path in stone["textures"].items()
            if slots[TEXTURES[role][0]] is None))
    return {"variant": stone["variant"], "numbers": stone["numbers"], **slots}


def surface(extra, has_texture):
    """The renderer's setting for a material's extras, or None: no rock, or
    something of it is missing. *has_texture* asks for a role."""
    stone = extra.get("terrainStone")
    if not isinstance(stone, dict) or not all(
            has_texture(role) for role, _name in texture_names(stone["variant"])):
        return None
    return stone if functions() else None


def _not_found(name):
    debug_tools.log("materials", f"NOT FOUND: {name}; the rock keeps its own plain texture",
                    level="WARN", code="NF-TERRAIN-STONE")
    return None


# --- the shader -------------------------------------------------------------

UNIFORMS_GLSL = """
uniform int u_stone;                // a variant
uniform vec4 u_stone_numbers;       // cTerrainTexRepetition, cSubSurfaceTiling, -Distortion, -Depth
uniform float u_stone_side;         // viewer to game space: the sign of x
uniform vec3 u_stone_sun;           // toward the sun, its height not capped
uniform sampler2D u_stone_diffuse;  // cPropTerrainDiffuseTex
uniform sampler2D u_stone_normal;   // cPropTerrainNormalTex
uniform sampler2D u_stone_spec;     // cPropTerrainArcticSpecTex or cPropArcticSpecTex
uniform sampler2D u_stone_ice;      // cSubSurfaceTex
uniform sampler2D u_stone_sun_map;  // u_shadow_map's depths, read without comparing
""" + _MARK + "\n"

# Before the colour is shown or lit. psProp works in game space.
COLOUR_GLSL = """
    vec3 stone_normal, stone_own_normal;
    float stone_gloss;
    vec2 stone_frost;
    {
        vec3 side = vec3(u_stone_side, 1.0, 1.0);
        stone_own_normal = geometric * side;
        stone_surface(StoneInput(ivec4(gl_FragCoord), v_uv, v_home * side, stone_own_normal,
                                 tbn[0] * side, tbn[1] * side),
                      (v_home - transpose(mat3(u_view)) * v_pos) * side,
                      albedo, stone_normal, stone_gloss, stone_frost);
        albedo *= tint;
    }
"""
# After the normal map, instead of what it gave.
SHAPE_GLSL = """
    wn = stone_normal * vec3(u_stone_side, 1.0, 1.0);
    gloss = stone_gloss;
"""
# Added to the lit colour of the game's own light.
SCATTERING_GLSL = """
    if (u_game_light > 0 && (u_stone & 2) != 0) {
        linear_lit += GetArcticTerrainSubSurfaceScattering(
            stone_frost.x, stone_frost.y, ivec2(gl_FragCoord.xy), v_home, stone_normal,
            stone_own_normal);
    }
"""

_GLOBALS = """
#define DYNAMIC_LOOP_HINT
#define SAMPLETEXTURE2D_UPSCALED(name, sampler_, at) texture(name, at)
#define SAMPLETEXTURE2D_UPSCALED_GRAD(name, sampler_, at, dx, dy) textureGrad(name, at, dx, dy)
#define SAMPLETEXTURE2D_LOD(name, sampler_, at, level) textureLod(name, at, float(level))
#define MatrixFromRowVectors(a, b, c) mat3(a, b, c)
#define ddx dFdx
#define cPropDiffuseTex u_tex
#define cPropTerrainDiffuseTex u_stone_diffuse
#define cPropTerrainNormalTex u_stone_normal
#define cPropArcticSpecTex u_stone_spec
#define cPropTerrainArcticSpecTex u_stone_spec
#define cSubSurfaceTex u_stone_ice
#define cTerrainTexRepetition u_stone_numbers.x
#define cSubSurfaceTiling u_stone_numbers.y
#define cSubSurfaceDistortion u_stone_numbers.z
#define cSubSurfaceDepth u_stone_numbers.w
#define cLgtDirectionUncapped (-u_stone_sun * vec3(u_stone_side, 1.0, 1.0))
#define cLgtDiffuse u_sun_col
#define cShadowMap u_stone_sun_map
#define BRDF_SHADOW_RADIUS u_shadow_radius
vec3 AbsPow(vec3 f, float e) { return pow(abs(f), vec3(e)); }
struct StoneInput {
    ivec4 Position;
    vec2 TexCoord;
    vec3 PositionWS, NormalWS, TangentWS, BitangentWS;
};
vec4 stone_prop_normal(vec2 at) {       // without a map the surface is flat
    return u_has_normal == 1 ? texture(u_normal_map, at) : vec4(0.5, 0.5, 1.0, 1.0);
}
"""
# SampleCascadedShadowmapDelta with the viewer's own way into the map (sun_place):
# how far, in metres, the occluder is ahead of this place. 0: outside of the map.
_SHADOW_DELTA = """
float GetShadowDelta(float radius, int count, vec3 place, ivec2 pixel) {
    vec3 at;
    if (radius <= 0.0 || count - 1 > u_shadow_poisson_count || !sun_place(v_world, at)) return 0.0;
    float metres = 2.0 / length(vec3(u_light_vp[0].z, u_light_vp[1].z, u_light_vp[2].z));
    for (int part = 0; part < u_sun_parts; ++part) {
        vec2 inside = (at.xy - u_sun_piece[part].xy) / u_sun_piece[part].zw;
        if (all(greaterThanEqual(inside, vec2(0.0))) && all(lessThanEqual(inside, vec2(1.0))))
            metres = u_sun_range[part].y - u_sun_range[part].x;
    }
    return (at.z - SampleShadowmapDelta(at.xy, at.z, radius, count)) * metres;
}
"""
_CHOICE = """
void stone_surface(StoneInput place, vec3 eye, out vec3 albedo, out vec3 normal, out float gloss,
                   out vec2 frost) {
    if (u_stone == 1) stone_1(place, eye, albedo, normal, gloss, frost);
    else if (u_stone == 2) stone_2(place, eye, albedo, normal, gloss, frost);
    else stone_3(place, eye, albedo, normal, gloss, frost);
}
"""
_HEADER = ("void stone_%d(StoneInput in_, vec3 cCamPosition, out vec3 made_albedo,\n"
           "    out vec3 made_normal, out float made_gloss, out vec2 made_frost) {\n"
           "    const bool simpleShader = false;")
_FOOTER = ("    made_albedo = albedo;\n    made_normal = normalWS;\n    made_gloss = gloss;\n"
           "    made_frost = %s;\n}\n")
# HLSL that has another form in GLSL.
_SPELLINGS = tuple((re.compile(pattern), text) for pattern, text in (
    (r"\bTexture2D\b", "sampler2D"),
    (r"\bpow\((abs\([\w.]+\)), 2\)", r"pow(\1, vec3(2.0))"),
    (r"SAMPLETEXTURE2D_UPSCALED\(cPropNormalTex, \w+,", "stone_prop_normal("),
    (r"cShadowSampleOffsets\[i\]\.xy",
     "(u_shadow_poisson[i] / vec2(textureSize(cShadowMap, 0)))"),
))
_made = {}      # the source's text -> functions()


def functions():
    """The shipped functions as GLSL, "" (reported once) when they are not found."""
    texts = [shader_sources.source_text(GAME, path)
             for path in (EFFECT, TERRAIN, _SHADOW, BASICS)]
    key = tuple(map(hash, texts))
    if key not in _made:
        try:
            if None in texts:
                raise hlsl_glsl.NotFound("shader source")
            _made[key] = _functions(*texts)
        except hlsl_glsl.NotFound as exc:
            _not_found(f"{exc} in {EFFECT}")
            _made[key] = ""
    return _made[key]


def _functions(effect, terrain, shadow, basics):
    terrain, shadow, basics = (hlsl_glsl.Source(material_params.preprocessed(text))
                               for text in (terrain, shadow, basics))
    parts = [hlsl_glsl.HEAD, _GLOBALS,
             *(basics.function(name) for name in ("ToFloat3", "AbsPow", "GammaToLinear",
                                                  "LinearStep")),
             *(terrain.function(name) for name in (
                 "GetTriPlanarWeights", "TransformTriPlanarNormalMapsToWS",
                 "GetArcticTerrainGloss", "AddArcticTerrainIceEffect")),
             shadow.function("SampleShadowmapDelta"), _SHADOW_DELTA,
             terrain.function("GetArcticTerrainSubSurfaceScattering")]
    parts += [_surface(effect, variant) for variant in VARIANTS]
    text = "\n".join([*parts, _CHOICE])
    for pattern, spelling in _SPELLINGS:
        text = pattern.sub(spelling, text)
    return text


def _surface(effect, variant):
    """psProp of one variant, up to where it is lit."""
    source = hlsl_glsl.Source(material_params.preprocessed(effect, VARIANTS[variant]))
    parts = []
    if variant & STONE:
        parts = [source.struct("TerrainTexSamples"), source.function("SampleTerrainTextures")]
    body = source.function("psProp")
    end = body.find("DitheredClip(")
    if end < 0:
        raise hlsl_glsl.NotFound("DitheredClip in psProp")
    parts += [_HEADER % variant, body[body.index("{") + 1:end],
              _FOOTER % ("specSample" if variant & FROST else "vec2(0.0)")]
    return re.sub(r"\b(TerrainTexSamples|SampleTerrainTextures)\b", rf"\1_{variant}",
                  "\n".join(parts))


def scene(fragment):
    """The scene's fragment shader with the shipped functions in their place, or ""
    without them: no material asks for it then."""
    found = functions()
    return fragment.replace(_MARK, found) if found else ""


# --- drawing ----------------------------------------------------------------

def bind(gl, locations, stone, side, textures):
    """Sets the uniforms of one rock; *textures*: (unit, uniform, texture)."""
    gl.glUniform1i(locations["u_stone"], stone["variant"])
    gl.glUniform4f(locations["u_stone_numbers"], *stone["numbers"])
    gl.glUniform1f(locations["u_stone_side"], side)
    for unit, name, texture in textures:
        gl.glActiveTexture(0x84C0 + unit)       # GL_TEXTURE0
        gl.glBindTexture(0x0DE1, texture)       # GL_TEXTURE_2D
        gl.glUniform1i(locations[name], unit)


def begin_frame(gl, locations, renderer, light, shadow_map, unit):
    """What all rocks of a frame share: the sun and its map, which *unit* reads as
    plain depths through a sampler of its own (the texture itself compares).
    *renderer* keeps that sampler."""
    if light is None or "uncapped_sun" not in light or not shadow_map:
        return
    if renderer.stone_sampler is None:
        made = (ctypes.c_uint * 1)()
        gl.glGenSamplers(1, made)
        renderer.stone_sampler = made[0]
        for setting, value in _DEPTH_SAMPLER:
            gl.glSamplerParameteri(made[0], setting, value)
        gl.glBindSampler(unit, made[0])
    gl.glUniform3f(locations["u_stone_sun"], *light["uncapped_sun"])
    gl.glUniform1i(locations["u_stone_sun_map"], unit)
    gl.glActiveTexture(0x84C0 + unit)
    gl.glBindTexture(0x0DE1, shadow_map)
    gl.glActiveTexture(0x84C0)


# cLinearClampSampler: linear both ways, clamped to the edge, no comparing.
_DEPTH_SAMPLER = ((0x2801, 0x2601), (0x2800, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F),
                  (0x884C, 0))
