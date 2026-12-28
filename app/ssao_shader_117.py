"""Runs Anno 117's own ambient occlusion shader text as OpenGL fragment shaders
(ssao_glsl): what is this game's own about it.

The first step keeps the distance and the view-space normal in one picture, and
only the darkening travels through the later steps. The game's depth is turned
round (near / distance, 0 at the sky); the viewer's is put in that form.
"""
from __future__ import annotations

import ssao_glsl

GAME = "117"
EFFECT = "data/shaders/fx/ambient_ssao.fx"
CONSTANTS = "data/shaders/include/constants_ssao.fxh"
FUNCTIONS = "data/shaders/include/functions.fxh"
DEFINES = "data/shaders/include/defines.fxh"

VIEW_MATRIX = "camera_MtxView"      # the uniform's name

# entry point -> its fragment output
ENTRY_POINTS = {
    "csLinearizeDepth": "vec4",
    "csAOCompute": "float",
    "csAOReInterleave": "float",
    "csAOBlurX": "float",
    "csAOBlurY": "float",
}

_PRELUDE = """
#define LOADDEPTH(map, at) game_depth(texel(map, vec2(at)).r)
#define cDeInterleavedDepthTex cViewDepthNormalTex
uniform vec2 camera_ProjDesc;
uniform mat4 camera_MtxView;
uniform vec2 u_depth_range;     // near and far of the depth buffer being read
uniform sampler2D cDepthBuffer;
uniform sampler2D cSceneNormalsBuffer;
uniform sampler2D cViewDepthNormalTex;
uniform sampler2D cDeInterleavedAOTex;
uniform sampler2D cAOTex;
float game_depth(float depth) {
    return camera_ProjDesc.x * (1.0 / u_depth_range.x
        + depth * (1.0 / u_depth_range.y - 1.0 / u_depth_range.x)) * float(depth < 1.0);
}
"""
_RESPELLED = (
    (r"cCameraBuffer\s*\[\s*\w+\s*\]\s*\.\s*", "camera_"),
    (r"\bconst\s+(?=(?:float|uint)[234]?\s)", ""),      # GLSL wants constants there
    (r"(TEXELFETCH2D\(\s*cSceneNormalsBuffer[^;]*\))\s*;", r"\1.xyz;"),
    (r"SAMPLETEXTURE2D_LOD\(\s*cAOTex\s*,\s*cPointClampSampler\s*,([^;]*?),\s*0\s*\)",
     r"nearest(cAOTex,\1).r"),
    (r"SAMPLETEXTURE2D_LOD\(\s*cAOTex\s*,\s*cLinearClampSampler\s*,([^;]*?),\s*0\s*\)",
     r"smooth_read(cAOTex,\1).r"),
    (r"SAMPLETEXTURE2D_LOD\(\s*(\w+)\s*,\s*cPointClampSampler\s*,([^;]*?),\s*0\s*\)",
     r"nearest(\1,\2)"),
)


def fragment_source(entry, defines):
    """GLSL of one compute shader of the effect, or None when it is NOT FOUND."""
    return ssao_glsl.fragment_source(
        GAME, (EFFECT, CONSTANTS, FUNCTIONS, DEFINES), entry, defines,
        output=ENTRY_POINTS[entry], prelude=_PRELUDE, respelled=_RESPELLED,
        borrowed=(r"float2\s+RotateVec2D\s*\(",
                  r"float\s+DepthToViewZInf\s*\(\s*float\s+near\s*,\s*float\s+depth\s*\)"))
