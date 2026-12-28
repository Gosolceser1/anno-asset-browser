"""Anno 117's small contact shadows: numbers, who takes them, and the shader.

``screen_space_shadows.fx`` walks from every pixel a short way towards the sun
through the depth picture; what stands in the way shades it. PROVEN (Anno117.exe,
addresses of the analysed copy): the numbers are written by the shadow manager's
constructor 0x14ada9520, the pass 0x142480d30 hands them to the shader, 0x142563a80
gives the share (cSSSFactor) to the light. Every Shadow level but the lowest has
them (0x14a07ab40). They fade out far away while no upscaler and no forward
shading is on (0x14adaa950), which is how the app draws everything else.
The shader's text is the shipped one, spelled as GLSL (hlsl_glsl).
"""
from __future__ import annotations

import functools
import re
import struct
from typing import NamedTuple

import debug_tools
import engine_runtime
import exe_instructions
import gbuffer_effects_117
import hlsl_glsl
import shader_sources

GAME = "117"
EFFECT = "data/shaders/fx/screen_space_shadows.fx"
RANDOM = "data/shaders/include/functions_random.fxh"
FUNCTIONS = "data/shaders/include/functions.fxh"
LIGHTING = "data/shaders/include/functions_lighting_base.fxh"

_I = exe_instructions.Instruction
_NUMBERS = {    # addresses: the installed build of 2026-12
    # mov [made+0x78..0x94]. The store at +0x8c is 64 bits wide and also fills +0x90,
    # what is left of the shadows behind the fade's end.
    "ContactShadowNumbers": _I(
        "c74078????????c7407c????????c78080000000????????c78084000000????????"
        "c78088000000????????48c7808c000000????????c78094000000????????",
        0x14AF2F8DD, "<3xf3xf6xf6xI6xf7xi6xBBB"),
    "ContactShadowLevels": _I("c68194010000??83ea01", 0x14A1EBB1A, "<6xB"),
    "ContactShadowFade": _I(
        "80bb3c0100000075??83bb80000000007517c68794000000??", 0x14AF3391D, "<24xB"),
}


class ContactShadowRules(NamedTuple):
    """The fields of cbScreenSpaceShadows, and the light's share."""
    share: float        # cSSSFactor
    reach: float        # of all steps together, in world units
    thickness: float    # cObjectThickness
    steps: int          # cMaxSteps
    fade_start: float
    fade_end: float
    fade_left: float    # cMaxDistanceFadeOutFactor
    adaptive: int       # cUseAdaptiveOcclusion

    def constants(self):
        """The shader's floats by name."""
        return {"cObjectThickness": self.thickness, "cStepSize": self.reach / self.steps,
                "cDistanceFadeOutStartWS": self.fade_start,
                "cDistanceFadeOutEndWS": self.fade_end,
                "cMaxDistanceFadeOutFactor": self.fade_left}


def _not_found(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; no contact shadows", level="WARN",
                    code="NF-LIGHTING", name=name, game=GAME, **fields)


def rules(install_root=None):
    """The :class:`ContactShadowRules`, or None (reported) when one is NOT FOUND."""
    return _read(install_root or engine_runtime.installed_root(GAME))


@functools.lru_cache(maxsize=2)
def _read(root):
    executable = engine_runtime.open_reader(GAME, root).executable
    if executable is None:
        _not_found("Anno117.exe")
        return None
    found = {name: exe_instructions.operands(executable, name, wanted, _not_found)
             for name, wanted in _NUMBERS.items()}
    if None in found.values():
        return None
    share, reach, thickness, steps, start, ends, fades, adaptive, used = (
        found["ContactShadowNumbers"])
    if not (used and fades and found["ContactShadowLevels"][0]
            and found["ContactShadowFade"][0] and steps):
        _not_found("ContactShadowNumbers", used=used, fades=fades, steps=steps)
        return None
    end, left = struct.unpack("<ff", struct.pack("<q", ends))
    return ContactShadowRules(share, reach, thickness, steps, start, end, left, adaptive)


def receives(info, alpha):
    """Whether a material's light takes them: all that is lit from the shared
    surface pictures, and of the effects lit on their own those that leave
    BRDF_FLAG_DISABLE_AO alone (SampleScreenSpaceShadows)."""
    effect = (info or {}).get("shader_effect")
    way = gbuffer_effects_117.way(effect)
    if way is not None:     # a model that blends is drawn later, with the see-through things
        return way != gbuffer_effects_117.FILLS or alpha != "BLEND"
    return _lit_alone(str(effect).lower(), shader_sources._source_version()) if effect else False


@functools.lru_cache(maxsize=256)
def _lit_alone(effect, _version):
    path = shader_sources.effect_path_for_basename(effect)
    text = shader_sources.source_text(GAME, path) if path else None
    if text is None:
        return False
    text = shader_sources.strip_comments(text)
    return bool(re.search(r"\bbrdfInput\.Flags\s*=\s*0\s*;", text)) and not re.search(
        r"\b(?:BRDF_FLAG_DISABLE_AO|SHADER_COMPLEXITY_TRANSPARENT)\b", text)


_HEAD = """#version 330 core
#define uint3 ivec3
#define fmod(x, y) ((x) - (y) * trunc((x) / (y)))
#define ENABLE_INTERLEAVED_GRADIENT_NOISE   // USING_DEFERRED_SHADING, as the app's other passes
#define GET_TEXTURE2D_SIZE(map, size) size = u_size
#define LOADDEPTH(map, at) game_depth(map, at)
#define SAMPLETEXTURE2D_LOD(map, how, at, level) smooth_depth(map, at)
#define WriteDebugOverlay(overlay, at, value)
#define cOutTex 0
uniform ivec2 u_size;
uniform vec2 u_depth_range;     // near and far of the depth buffer being read
uniform sampler2D cDepthBuffer;
uniform vec4 camera_ProjDesc;
uniform mat4 camera_MtxView, camera_MtxProj, camera_MtxProjInv;
uniform vec3 cLgtDirection;
uniform float cFrameCounter;
layout(location = 0) out float frag;
// The game's depth is turned round: near / distance, 0 at the sky. It counts
// the rows from the top.
float game_depth(sampler2D map, ivec2 at) {
    float depth = texelFetch(map, ivec2(at.x, u_size.y - 1 - at.y), 0).r;
    return camera_ProjDesc.x * (1.0 / u_depth_range.x
        + depth * (1.0 / u_depth_range.y - 1.0 / u_depth_range.x)) * float(depth < 1.0);
}
// cLinearClampSampler: between four pixels, each in the game's form.
float smooth_depth(sampler2D map, vec2 uv) {
    vec2 at = uv * vec2(u_size) - 0.5;
    ivec2 low = clamp(ivec2(floor(at)), ivec2(0), u_size - 1);
    ivec2 high = clamp(ivec2(floor(at)) + 1, ivec2(0), u_size - 1);
    vec2 share = at - floor(at);
    return mix(mix(game_depth(map, low), game_depth(map, ivec2(high.x, low.y)), share.x),
               mix(game_depth(map, ivec2(low.x, high.y)), game_depth(map, high), share.x),
               share.y);
}
"""
_MAIN = """
void main() {
    csScreenSpaceShadows(ivec3(int(gl_FragCoord.x), u_size.y - 1 - int(gl_FragCoord.y), 0));
}
"""
# Spellings GLSL does not know, beyond hlsl_glsl's.
_RESPELLED = (
    (r"cCameraBuffer\s*\[\s*\w+\s*\]\s*\.\s*", "camera_"),
    (r"\bconst\s+(?=(?:float|vec[234]|int|ivec2)\s)", ""),      # GLSL wants constants there
    (r"\((int|float)\)\s*(\w+(?:\.\w+)?)", r"\1(\2)"),
    (r"\bmul\(", "MUL("),
    (r"any\(\s*uv\s*<\s*0\.0\s*\)", "any(lessThan(uv, vec2(0.0)))"),
    (r"any\(\s*uv\s*>\s*1\.0\s*\)", "any(greaterThan(uv, vec2(1.0)))"),
    (r"\bcOutTex\s*\[[^]]*\]\s*=", "frag ="),
)
_FIELD = re.compile(r"\b(float|uint)\s+(\w+)\s*;")


def fragment_source(read=None):
    """The effect as a fragment shader. Raises hlsl_glsl.NotFound when a part is missing."""
    texts = {}
    for path in (EFFECT, RANDOM, FUNCTIONS):
        text = shader_sources.source_text(GAME, path, read)
        if text is None:
            raise hlsl_glsl.NotFound(path)
        texts[path] = hlsl_glsl.Source(text.replace("\r", ""))
    effect = texts[EFFECT]
    fields = re.search(r"cbuffer\s+cbScreenSpaceShadows\s*\{(.*?)\}", effect.text, re.S)
    if fields is None:
        raise hlsl_glsl.NotFound("cbScreenSpaceShadows")
    parts = [_HEAD, hlsl_glsl.HEAD,
             *(f"uniform {'int' if kind == 'uint' else kind} {name};\n"
               for kind, name in _FIELD.findall(fields[1])),
             texts[RANDOM].function("InterleavedGradientNoise"),
             texts[FUNCTIONS].function("LinearStep", "float"),
             texts[FUNCTIONS].function("DepthToViewZInf", "float")]
    for name in ("ScreenFade", "ComputeOcclusion", "csScreenSpaceShadows"):
        text = effect.function(name)
        for pattern, new in _RESPELLED:
            text = re.sub(pattern, new, text)
        parts.append(text)
    return "".join((*parts, _MAIN))


def combines(read=None):
    """Whether the light still uses them as the scene shader does:
    ``shadow = min(lerp(1.0, sss, cSSSFactor), shadow)``."""
    text = shader_sources.source_text(GAME, LIGHTING, read)
    text = re.sub(r"\s+", " ", shader_sources.strip_comments(text or ""))
    return ("sssFactor = lerp(1.0, SampleScreenSpaceShadows(brdfInput), cSSSFactor); "
            "shadow = min(sssFactor, shadow);") in text
