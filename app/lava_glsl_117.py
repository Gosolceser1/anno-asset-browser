"""Anno 117's flowing lava as GLSL, made of the shipped shaders' own text.

water_cluster_flow.fx draws the rivers' flow picture (direction and speed, one
texel a metre), water_inland_water.fx's LavaRiverDefault the lava on it: vsRiver,
hsRiverLava, dsRiverLava, psRiverLava. This module takes those functions as they
are and supplies what the engine's globals supply; only spellings that GLSL
does not know are changed (hlsl_glsl and _SPELLINGS).

What the game has and the viewer does not: the terrain. It hides the parts of a
river under the ground there, so the surface shader drops those itself. Left out
of PbrLighting, by name: shadows, point and spot lights.
"""
from __future__ import annotations

import re

import hlsl_glsl
import shader_sources

GAME = "117"
_FX, _INCLUDE = "data/shaders/fx/", "data/shaders/include/"
FLOW, SURFACE = _FX + "water_cluster_flow.fx", _FX + "water_inland_water.fx"
_BASIC = r"(?:void|bool|u?int|float[234]?)"

# HLSL that has another form in GLSL: vector comparisons, whole numbers as truth
# values, a number given to a vector.
_SPELLINGS = tuple((re.compile(pattern), text) for pattern, text in (
    (r"\buint3\b", "ivec3"),
    (r"\b0u\b", "0"),
    (r"\bTexture2D\b", "sampler2D"),
    (r"(?m)^[ \t]+const ", ""),        # there: whatever does not change
    (r"\bconst (?=OutputPatch|InputPatch|sampler2D)", ""),
    (r"\bin (?=InputPatch)", ""),
    (r"\b(?:Input|Output)Patch<(\w+), 4>\s+(\w+)", r"\1 \2[4]"),
    (r"\bvec4 (sum) = 0\.f;", r"vec4 \1 = vec4(0.0);"),
    (r"(\.Pos\d\d\s*=\s*)([^;]+);", r"\1ivec2(\2);"),
    (r"\b(vec2 insideTessFactors = )([^;]+);", r"\1vec2(\2);"),
    (r"\bany\(([\w.]+) < 0\)", r"any(lessThan(\1, ivec2(0)))"),
    (r"\b(any|all)\(([\w.]+) >= (\w+)\)", r"\1(greaterThanEqual(\2, \3))"),
    (r"\ball\(([\w.]+) > (ivec2\(0, 0\))\)", r"all(greaterThan(\1, \2))"),
    (r"\ball\(([\w.]+) <= (\w+)\)", r"all(lessThanEqual(\1, \2))"),
    (r"\(([\w.]+) & (\w+|\([^()]*\))\)(?!\s*==)", r"((\1 & \2) != 0)"),
))

_HEAD = """#version 400 core
#define TEXELFETCH2D(name, at, level) fetched(name, ivec2(at))
#define GetTextureSize(name) textureSize(name, 0)
#define DYNAMIC_LOOP_HINT
// Outside a picture Direct3D reads zero.
vec4 fetched(sampler2D name, ivec2 at) {
    return any(lessThan(at, ivec2(0))) || any(greaterThanEqual(at, textureSize(name, 0)))
        ? vec4(0.0) : texelFetch(name, at, 0);
}
"""

# The heights as the file has them, int16 from the lowest to the highest, given
# as the first of the two channels UnpackTerrainHeightSample puts together. That
# channel is exact here, so the second one corrects by nothing.
_TERRAIN = """
uniform vec2 cClusterFlowRecTerrainSize;
uniform sampler2D cFlowTerrainHeightTex;
const bool g_UseHighPrecisionTerrainHeightSampling = false;
#define SAMPLETEXTURE2D_LOD(name, sampler_, at, level) \\
    vec4((textureLod(name, at, level).r * 32767.0 + 32768.0) / 65536.0, 0.5, 0.0, 0.0)
#define GATHERTEXTURE2D_R(name, sampler_, at) textureGather(name, at, 0)
#define GATHERTEXTURE2D_G(name, sampler_, at) vec4(0.5)
"""

_CLUSTER = """
uniform vec2 cClusterFlowOriginWS, cClusterFlowRecSizeWS;
uniform vec4 cClusterFlowTextureSize;
"""

_VERTEX_INPUT = """
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec4 a_normal;
layout(location = 2) in vec4 a_tangent;
layout(location = 3) in vec4 a_bitangent;
layout(location = 4) in vec2 a_uv;
layout(location = 5) in vec3 a_speeds;
layout(location = 6) in float a_flags;
VSInputInlandWater corner() {
    return VSInputInlandWater(a_position, a_normal, a_tangent, a_bitangent, a_uv,
                              a_speeds, int(a_flags));
}
"""

# Rows of the flow picture count up with z, as in Direct3D's texture.
_FLOW_VERTEX = """
out VSOutputClusterFlow v_flow;
void main() {
    VSOutputClusterFlow made;
    vsClusterFlow(corner(), made);
    v_flow = made;
    gl_Position = vec4(made.Position.x, -made.Position.y, 0.0, 1.0);
}
"""
_FLOW_FRAGMENT = """
in VSOutputClusterFlow v_flow;
layout(location = 0, index = 0) out vec4 frag;
layout(location = 0, index = 1) out vec4 share;
void main() {
    PSOutputClusterFlow made;
    psClusterFlow(v_flow, made);
    frag = made.Color;
    share = made.BlendFactor;
}
"""
WHOLE = """#version 400 core
void main() {
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
"""
_STILL = """
out vec4 frag;
void main() { frag = PackFlow(vec4(0.0)); }
"""
# The picture read and the one written are of one size.
_BETWEEN = """
uniform sampler2D cExpandFlowSrc;
#define cExpandFlowDst cExpandFlowSrc
vec4 g_made;
"""
# The compute passes write one texel each: the one a fragment stands for. Dilate
# leaves texels that flow as they are.
_COMPUTE = """
out vec4 frag;
void main() {
    g_made = texelFetch(cExpandFlowSrc, ivec2(gl_FragCoord.xy), 0);
    %s(ivec3(gl_FragCoord.xy, 0));
    frag = g_made;
}
"""

_CAMERA = """
struct Camera { vec4 CamPosition; mat4 MtxView, MtxProj; };
uniform Camera cCameraBuffer[1];
#define CAMERA_JITTERED 0
uniform vec4 cTimer;
uniform float cLavaTimer;
uniform sampler2D cInlandWaterClusterFlowTex;
uniform int cIWFlags, cIWShaderFlags;
uniform float cIWWaveSize, cIWWaveSpeed, cIWLavaFlowOffset;
"""

_VERTEX = """
out VSOutputRiver v_corner;
void main() {
    VSOutputRiver made;
    vsRiver(corner(), made);
    v_corner = made;
    gl_Position = made.Position;
}
"""
_CONTROL = """
layout(vertices = 4) out;
in VSOutputRiver v_corner[];
out VSOutputRiver v_patch[];
void main() {
    v_patch[gl_InvocationID] = v_corner[gl_InvocationID];
    if (gl_InvocationID == 0) {
        VSOutputRiver corners[4] = VSOutputRiver[4](v_corner[0], v_corner[1], v_corner[2],
                                                    v_corner[3]);
        HSOutputRiver_PatchConst made = hsRiverConstant(corners);
        for (int n = 0; n < 4; ++n) gl_TessLevelOuter[n] = made.Edges[n];
        gl_TessLevelInner[0] = made.Inside[0];
        gl_TessLevelInner[1] = made.Inside[1];
    }
}
"""
# Direct3D drops a triangle with a corner that is no number; here its fragments
# are dropped.
_EVALUATION = """
layout(quads, equal_spacing, ccw) in;
in VSOutputRiver v_patch[];
out VSOutputRiver v_river;
out float v_gone;
void main() {
    HSOutputRiver_PatchConst unused;
    VSOutputRiver corners[4] = VSOutputRiver[4](v_patch[0], v_patch[1], v_patch[2], v_patch[3]);
    VSOutputRiver made;
    dsRiverLava(unused, corners, made, gl_TessCoord.xy);
    v_river = made;
    v_gone = g_gone;
    gl_Position = made.Position;
}
"""

_LIGHT = """
struct BRDFInput {
    vec2 PixelPos; vec3 PositionWS, NormalWS; float Albedo, Glow, Metallic, Gloss;
};
struct PSOutRTTDefault { vec4 Color; };
struct SceneInfo { float RefractionDepthWS; };
#define PackRTTDefault(made)
uniform vec3 u_sh[9];
uniform vec3 u_sun_dir, u_sun_col;
const float M_PI = 3.14159265359;
float g_spec_scale = 1.0;
"""
# ComputeAmbientLighting and ComputeDirectionalLighting with the flags the lava
# sets: no ambient occlusion, no reflections of the scene, no bounced light.
_PBR_LIGHTING = """
uniform samplerCube u_env_specular;
uniform sampler2D u_brdf_map;
uniform int u_has_sky;              // the sky's cube and the BRDF table are there
uniform float u_env_max_lod;
// The viewer's scene, and with it its light, is the game's mirrored along X.
vec3 in_scene(vec3 direction) { return vec3(-direction.x, direction.yz); }
vec3 PbrLighting(BRDFInput rock) {
    vec3 view = in_scene(normalize(cCameraBuffer[CAMERA_JITTERED].CamPosition.xyz
                                   - rock.PositionWS));
    rock.NormalWS = in_scene(rock.NormalWS);
    float roughness = 1.0 - rock.Gloss;
    vec3 shine = vec3(%(dielectric)s);
    g_spec_scale = LinearStep(0.0, %(zero_gloss)s, 1.0 - roughness);
    vec3 lit = max(world_irradiance(rock.NormalWS), vec3(0.0)) * rock.Albedo
             + engine_analytical_lighting(rock.NormalWS, normalize(u_sun_dir), view, u_sun_col,
                                          vec3(rock.Albedo), shine, 1.0, roughness, true);
    if (u_has_sky != 0) {
        float facing = clamp(dot(rock.NormalWS, view), 0.0, 1.0);
        vec2 table = texture(u_brdf_map, vec2(facing, 1.0 - roughness)).rg;
        vec3 sky = textureLod(u_env_specular, reflect(-view, rock.NormalWS),
                              u_env_max_lod * roughness).rgb;
        vec3 fresnel = shine + (max(vec3(1.0 - roughness), shine) - shine)
                             * pow(clamp(1.0 - facing, 0.0, 1.0), 5.0);
        lit += sky * (fresnel * table.x + table.y) * g_spec_scale;
    }
    return lit;
}
"""
# The rock's grain is about as fine as a pixel; the game averages it over its
# frames (TAA). The viewer averages samples instead, so each is worked out alone.
_FRAGMENT = """
sample in VSOutputRiver v_river;
in float v_gone;
out vec4 frag;
void main() {
    vec3 place = v_river.PositionWS;
    float ground = UnpackTerrainHeightSample(
        SampleTerrainHeightMapEx(place, cFlowTerrainHeightTex, cClusterFlowRecTerrainSize));
    if (v_gone > 0.0 || place.y < ground) discard;
    VSOutputRiver river = v_river;
    river.Position = gl_FragCoord;
    PSOutRTTDefault made;
    psRiverLava(river, made);
    frag = made.Color;
}
"""
# Of psRiverLava: what only water needs. The depth behind is asked for a stopped
# river alone, whose alpha the line before already took.
_WATER_ONLY = re.compile(
    r"^\s*\w+\s+(?:waterInfo|scatterStrength|surface|rays|shadow|shadowFinal)\s*=.*?;"
    r"|^\s*brdfInput\.Flags\s*=.*?;", re.M | re.S)
_SCENE = re.compile(r"^\s*SceneInfo\s+scene\s*=.*?;", re.M | re.S)
_VIEWER_LIGHT = (("world_irradiance", "vec3"), ("engine_d_ggx", "float"),
                 ("engine_g1", "float"), ("engine_vis_schlick", "float"),
                 ("engine_fresnel_schlick_spherical", "vec3"),
                 ("engine_analytical_lighting", "vec3"))


class _Text:
    """A shipped file whose parts come out as GLSL."""

    def __init__(self, path, read):
        text = shader_sources.source_text(GAME, path, read=read)
        if not text:
            raise hlsl_glsl.NotFound(path)
        self.source = hlsl_glsl.Source(re.sub(r"\\[ \t]*\r?\n", " ", text))

    def functions(self, *names, returns=_BASIC):
        return _spelled("".join(self.source.function(name, returns) for name in names))

    def structs(self, *names):
        return _spelled("".join(map(self.source.struct, names)))

    def defines(self, *names):
        return "".join(map(self.source.define, names))

    def macro(self, name):
        """A ``#define`` with arguments."""
        found = re.search(rf"^[ \t]*(#define\s+{name}\([^)]*\).+)$", self.source.text, re.M)
        if found is None:
            raise hlsl_glsl.NotFound(name)
        return hlsl_glsl.converted(found[1]) + "\n"


def _spelled(text):
    for pattern, replacement in _SPELLINGS:
        text = pattern.sub(replacement, text)
    return text


class Shaders:
    """The five programs' texts. Raises hlsl_glsl.NotFound when a part of the
    shipped source is not there."""

    def __init__(self, read, numbers, viewer_fragment):
        self._read, self._numbers = read, numbers
        flow, self._surface = _Text(FLOW, read), _Text(SURFACE, read)
        common = _Text(_INCLUDE + "functions.fxh", read)
        self._water = _Text(_INCLUDE + "functions_water.fxh", read)
        self._common = common
        terrain = _Text(_INCLUDE + "functions_terrain.fxh", read)
        corners = self._water.defines("IVF_IS_RIGHT_SHORE", "IVF_IS_START", "IVF_IS_END")
        self._ground = (_TERRAIN + terrain.defines("COARSE_HEIGHT_MAP_RESOLUTION")
                        + "#define ToFloat2(value) vec2(value)\n"
                        + terrain.functions("SampleTerrainHeightMapEx",
                                            "UnpackTerrainHeightSample"))
        head = (_HEAD + hlsl_glsl.HEAD + common.functions("LinearStep", "UnBias", "BGRAToRGBA")
                + _CLUSTER + corners)
        packing = (flow.defines("MAX_WATER_HEIGHT")
                   + "#define MAX_RIVER_FLOW_SPEED %f\n" % numbers.most_speed
                   + flow.functions("UnpackFlow", "PackFlow"))
        structs = flow.structs("VSInputInlandWater", "VSOutputClusterFlow", "PSOutputClusterFlow")
        self.flow = (
            head + packing + structs + flow.functions("UnpackVertexInput", "vsClusterFlow")
            + _VERTEX_INPUT + _FLOW_VERTEX,
            head + packing + structs + self._ground
            + flow.functions("GetFlowSpeed", "psClusterFlow") + _FLOW_FRAGMENT)
        self.still = head + packing + _STILL
        self.expand, self.dilate = (
            head + packing + _BETWEEN
            + re.sub(r"cExpandFlowDst\[\w+\.xy\]", "g_made", flow.functions(name))
            + _COMPUTE % name for name in ("csExpandFlow", "csDilateFlow"))
        self.surface = self._river(head, viewer_fragment)

    def _river(self, head, viewer_fragment):
        """(vertex, tessellation control, evaluation, fragment)."""
        surface, read = self._surface, self._read
        inland, noise, patches = (_Text(_INCLUDE + name, read) for name in (
            "functions_inland_water.fxh", "functions_noise.fxh", "functions_tessellation.fxh"))
        flags = "".join(f"#define {name} {value}\n" for name, value in re.findall(
            r"\b((?:IWF|ISF)_\w+)\s*=\s*(\w+)", inland.source.text))
        fields = "".join("uniform %s %s;\n" % ("float" if isinstance(value, float) else "vec3",
                                               name)
                         for name, value in self._numbers.fields.items())
        shared = (head + _CAMERA + flags + fields
                  + surface.structs("FlowTexels", "RiverFlow", "VSInputInlandWater",
                                    "VSOutputRiver", "HSOutputRiver_PatchConst"))
        moving = (inland.functions("LavaAppearFac", "LavaDisappearFac", "GetLavaTime")
                  + surface.functions("DetermineRiverFlow", returns="RiverFlow")
                  + noise.functions("mod289", "permute", "taylorInvSqrt", "SNoiseGrad")
                  + _spelled(_of_three(noise.source.function("SNoise")))
                  + noise.functions("FbmGrad") + surface.functions("LavaNoiseGrad"))
        # The game adds cIWHeightOffset, which no lava river of the islands has.
        vertex = re.sub(r"#ifdef ENABLE_HEIGHT_OFFSET.*?#endif", "",
                        surface.functions("UnpackVertexInput", "vsRiver"), flags=re.S)
        domain = surface.functions("dsRiverLava").replace("o.Position = FLT_NAN;",
                                                          "g_gone = 1.0;")
        pixel = _SCENE.sub("SceneInfo scene = SceneInfo(0.0);",
                           _WATER_ONLY.sub("", surface.functions("psRiverLava")))
        return (shared + vertex + _VERTEX_INPUT + _VERTEX,
                shared + surface.functions("TessFactor")
                + surface.functions("hsRiverConstant", returns="HSOutputRiver_PatchConst")
                + _CONTROL,
                shared + moving + "float g_gone = 0.0;\n" + patches.macro("MIX_QUAD_UV")
                + surface.functions("LavaDisplacement") + domain + _EVALUATION,
                shared + moving + self._ground + surface.functions("LavaMaterial")
                + self._common.functions("Blackbody") + self._light(viewer_fragment)
                + pixel + _FRAGMENT)

    def _light(self, viewer_fragment):
        """PbrLighting on the viewer's own 117 light functions."""
        base = _Text(_INCLUDE + "functions_lighting_base.fxh", self._read).source.text
        pbr = _Text(_INCLUDE + "functions_pbr_lighting.fxh", self._read).source.text
        found = {"dielectric": re.search(
                     r"dielectricColor\s*=\s*half3\(([\d.]+), \1, \1\)", base),
                 "zero_gloss": re.search(
                     r"zeroGlossFactor = LinearStep\(0\.0, ([\d.]+), 1\.0 - roughness\)", pbr)}
        for name, match in found.items():
            if match is None:
                raise hlsl_glsl.NotFound(name)
        own = hlsl_glsl.Source(viewer_fragment)
        return (_LIGHT + "".join(own.function(*wanted) for wanted in _VIEWER_LIGHT)
                + _PBR_LIGHTING % {name: match[1] for name, match in found.items()})


def _of_three(text):
    """Of SNoise's versions the one for three coordinates; the other one, not
    used by the lava, is written in a way GLSL does not take."""
    at = text.find("float SNoise(vec3")
    if at < 0:
        raise hlsl_glsl.NotFound("SNoise")
    return text[at:text.index("}", at) + 1] + "\n"
