"""Runs a game's own ambient occlusion shader text as OpenGL fragment shaders.

``ambient_ssao.fx`` of both games is a chain of compute shaders. Its functions are taken from
the installed game and only respelled for GLSL (type names, texture reads,
output writes); no formula is written here. The game splits the picture into 16
quarter-size slices so its texture cache works better and puts them together
again; here one pass computes each pixel with its own slice's numbers, which
gives the same values.

The game counts rows from the top of the picture, OpenGL from the bottom:
``dtID`` and every read are turned over, so the jitter pattern lies the same way.
"""
from __future__ import annotations

import re

import shader_sources

_PRELUDE = """
#define float2 vec2
#define float3 vec3
#define float4 vec4
#define uint2 uvec2
#define uint3 uvec3
#define lerp mix
#define rsqrt inversesqrt
#define round roundEven
#define STATIC_LOOP_HINT
#define DYNAMIC_BRANCH_HINT
#define MUL(v, m) ((v) * (m))
#define TEXELFETCH2D(map, at, lod) texel(map, vec2(at))
uniform ivec2 u_size;
uniform vec4 u_jitter[SLICES];
float saturate(float x) { return x > 0.0 ? min(x, 1.0) : 0.0; }  // NaN gives 0
vec4 texel(sampler2D map, vec2 at) {
    return texelFetch(map, ivec2(int(at.x), u_size.y - 1 - int(at.y)), 0);
}
vec4 nearest(sampler2D map, vec2 uv) {
    ivec2 at = clamp(ivec2(floor(uv * vec2(u_size))), ivec2(0), u_size - 1);
    return texelFetch(map, ivec2(at.x, u_size.y - 1 - at.y), 0);
}
vec4 smooth_read(sampler2D map, vec2 uv) {
    return textureLod(map, vec2(uv.x, 1.0 - uv.y), 0.0);
}
// The texel of one quarter-size slice, read from the full-size picture.
vec4 slice_texel(sampler2D map, ivec2 at, int slice) {
    ivec2 pixel = min(at * 4 + ivec2(slice & 3, slice >> 2), u_size - 1);
    return texelFetch(map, ivec2(pixel.x, u_size.y - 1 - pixel.y), 0);
}
vec4 slice_nearest(sampler2D map, vec2 uv, float slice) {
    ivec2 quarter = (u_size + 3) >> 2;
    ivec2 at = clamp(ivec2(floor(uv * vec2(quarter))), ivec2(0), quarter - 1);
    return slice_texel(map, at, int(slice));
}
"""


def fragment_source(game, paths, entry, defines, output, prelude, respelled, borrowed):
    """GLSL of the compute shader *entry*, or None when a part is NOT FOUND.

    *paths*: the game's effect, constants, functions and defines files.
    *output*: the GLSL type the shader writes. *prelude*: the game's own names
    for the pictures it reads. *respelled*: ``(pattern, new)`` spellings only
    this game's text has. *borrowed*: starts of the functions it calls.
    """
    texts = [shader_sources.source_text(game, path) for path in paths[:3]]
    pi = shader_sources.source_constant(
        game, paths[3], r"#define\s+PI\s+([0-9.]+)", "PI")
    if None in texts or pi is None:
        return None
    effect, constants, functions = (
        shader_sources.strip_comments(text).replace("\r", "") for text in texts)
    called = [function_text(functions, start) for start in borrowed]
    main = function_text(effect, rf"\bvoid\s+{entry}\s*\(")
    uniforms = _buffer(constants, "cbSSAOGlobal")
    per_slice = _buffer(constants, "cbSSAOPerDraw")
    if not (all(called) and main and uniforms and per_slice):
        return None
    quarter = entry == "csAOCompute"
    header = "".join(f"#define {name} {value}\n" for name, value in defines.items())
    return "\n".join((
        "#version 400 core", header + f"#define PI {pi}", _PRELUDE + prelude,
        "".join(f"uniform {kind} {name};\n" for kind, name in uniforms),
        "".join(f"{kind} {name};\n" for kind, name in per_slice),
        f"layout(location = 0) out {output} frag;",
        *(_respell(text, respelled) for text in (*called, _helpers(effect), main)),
        _MAIN % (_SLICE if quarter else "", entry, ">> 2" if quarter else "")))


_SLICE = """
    int slice = (pixel.x & 3) + (pixel.y & 3) * 4;
    cJitter = u_jitter[slice];
    cOffset = vec2(float(pixel.x & 3) + 0.5, float(pixel.y & 3) + 0.5);
    cSliceIndex = float(slice);"""
_MAIN = """
void main() {
    ivec2 pixel = ivec2(int(gl_FragCoord.x), u_size.y - 1 - int(gl_FragCoord.y));%s
    %s(uvec3(uvec2(pixel %s), 0u));
}
"""


def function_text(text, start):
    """One function's text from its first word to its closing brace."""
    found = re.search(start, text)
    if found is None:
        return ""
    depth, at = 0, text.index("{", found.end())
    for end in range(at, len(text)):
        depth += {"{": 1, "}": -1}.get(text[end], 0)
        if depth == 0:
            return text[found.start():end + 1]
    return ""


def _buffer(text, name):
    """(GLSL type, name) of a constant buffer's fields."""
    body = re.search(rf"cbuffer\s+{name}\s*\{{(.*?)\}}", text, re.S)
    kinds = {"float": "float", "float2": "vec2", "float4": "vec4"}
    return [(kinds[kind], field) for kind, field in
            re.findall(r"(float[24]?)\s+(\w+)\s*;", body.group(1))] if body else []


def _helpers(effect):
    """The effect without its includes, compute shaders and techniques."""
    text = effect[:effect.index("technique")]
    text = re.sub(r'(?m)^\s*#include.*$', "", text)
    for name in re.findall(r"\]\s*void\s+(\w+)\s*\(", text):
        text = text.replace(function_text(text, rf"\bvoid\s+{name}\s*\("), "")
    return re.sub(r"\[numthreads\([^]]*\]", "", text)


def _respell(text, own):
    """HLSL spellings GLSL does not know: the game's *own*, then those of both."""
    for pattern, new in (
            *own,
            (r"uint3\s+dtID\s*:\s*SV_DispatchThreadID", "uint3 dtID"),
            (r"\bcOut\w+\s*\[(?:[^][]|\[[^]]*\])*\]\s*=", "frag ="),
            (r"\(float\)\s*(\w+)", r"float(\1)"),
            (r"&\s*(\d+)\b", r"& \1u"),
            (r"SAMPLETEXTURE2DARRAY_LOD\(\s*(\w+)\s*,\s*cPointClampSampler\s*,\s*(\w+)\s*,"
             r"\s*(\w+)\s*,\s*0\s*\)", r"slice_nearest(\1, \2, \3).r"),
            (r"TEXELFETCH2DARRAY\(\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*,\s*0\s*\)",
             r"slice_texel(\1, ivec2(\2), int(\3)).r")):
        text = re.sub(pattern, new, text)
    return text
