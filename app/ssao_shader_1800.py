"""Runs Anno 1800's own ambient occlusion shader text as OpenGL fragment shaders
(ssao_glsl): what is this game's own about it."""
from __future__ import annotations

import re

import ssao_glsl

GAME = "1800"
EFFECT = "data/shaders/fx/ambient_ssao.fx"
CONSTANTS = "data/shaders/include/constants_ssao.fxh"
FUNCTIONS = "data/shaders/include/functions.fxh"
DEFINES = "data/shaders/include/defines.fxh"

VIEW_MATRIX = "cMtxView"      # the uniform's name

# entry point -> its fragment output
ENTRY_POINTS = {
    "csLinearizeDepth": "float",
    "csAOCompute": "float",
    "csAOReInterleave": "vec2",
    "csAOBlurX": "vec2",
    "csAOBlurY": "vec2",
}

_PRELUDE = """
#define LOADDEPTH(map, at) texel(map, vec2(at)).r
#define cDeInterleavedDepthTex cLinearDepthTex
#define cDeInterleavedAOTex cQuarterSizeAO
uniform vec2 cProjDesc;
uniform float u_eye_distance;   // parallel view only
uniform mat4 cMtxView;
uniform sampler2D cDepthBuffer;
uniform sampler2D cSceneNormalsBuffer;
uniform sampler2D cLinearDepthTex;
uniform sampler2D cQuarterSizeAO;
uniform sampler2D cAOZTex;
"""
_RESPELLED = (
    (r"SAMPLETEXTURE2D_LOD\(\s*(\w+)\s*,\s*cPointClampSampler\s*,(.*?),\s*0\s*\)\s*;",
     r"nearest(\1,\2).xy;"),
    (r"SAMPLETEXTURE2D_LOD\(\s*(\w+)\s*,\s*cLinearClampSampler\s*,(.*?),\s*0\s*\)\s*;",
     r"smooth_read(\1,\2).xy;"),
    (r"(float\s+depthVS\s*=\s*TEXELFETCH2D\([^;]*\))\s*;", r"\1.r;"),
)

# The app's parallel view, which the game does not have: a pixel's place and the
# radius no longer shrink with the distance, and the depth buffer is even. The
# rest of the shader stays. entry -> the spellings it must have.
_PARALLEL = {
    "csLinearizeDepth": (
        (r"=\s*1\.0\s*/\s*(\(\s*depth\s*\*\s*cLinearizeDepth0\s*\+\s*cLinearizeDepth1\s*\))",
         r"= \1"),),
    "csAOCompute": (
        (r"(\(\s*cUVToView0\s*\*\s*uv\s*\+\s*cUVToView1\s*\)\s*\*\s*)depthVS",
         r"\1u_eye_distance"),
        (r"(cRadiusToScreen\s*/\s*)depthVS", r"\1u_eye_distance")),
}


def fragment_source(entry, defines, parallel=False):
    """GLSL of one compute shader of the effect, or None when it is NOT FOUND."""
    text = ssao_glsl.fragment_source(
        GAME, (EFFECT, CONSTANTS, FUNCTIONS, DEFINES), entry, defines,
        output=ENTRY_POINTS[entry], prelude=_PRELUDE, respelled=_RESPELLED,
        borrowed=(r"float2\s+RotateVec2D\s*\(",))
    if not parallel or text is None:
        return text
    for pattern, new in _PARALLEL.get(entry, ()):
        text, count = re.subn(pattern, new, text)
        if count != 1:
            return None
    return text
