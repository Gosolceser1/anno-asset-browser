"""Buildings and people mirrored in Anno 1800's lakes and pools.

``model_water.fx`` ``psScreenSpaceReflect`` follows the mirrored view of a flat
water surface through the picture (``functions_ssr.fxh``), at the reduced size
the engine asks for. ``posteffect_ssr.fx`` smooths the result across and down,
and ``GetScreenSpaceReflection`` shifts it by the ripples when the water is
drawn. The numbers come from those shaders, the camera range and the size from
Anno1800.exe; without one of them the water mirrors only the sky (NF).

The game has this at its highest water setting only (0x141e670d0). There every
frame looks into the next of four copies of the picture, each a texel further,
and is blended with the frames before (technique SSRBlurY_TAA, 0x141e4b7ca).
For a still view that is, over the cycle, the mean of the four; the viewer
draws a view once, so it takes that mean at once.
"""
from __future__ import annotations

from dataclasses import dataclass

import ambient_occlusion_1800
import engine_runtime
import shader_sources
from gl_targets import GL_RGBA16F
from gl_water_reflections import CAMERA_GLSL, ReflectionPass

GAME = "1800"
GL_RGBA32F = 0x8814
# cScreenReflectResFactor: the reflection object's size field +0xc, set where
# it is made (0x141e78050) and copied to the shaders at 0x141e6810c.
_SIZE_FACTOR = (0x141e78207, "c7400c")
_SIZE_ROUNDING = (0x14f98dcc4, "f30f5815")     # added before the size is cut to whole texels

_WATER = "data/shaders/fx/model_water.fx"
_TRACE = "data/shaders/include/functions_ssr.fxh"
_SMOOTH = "data/shaders/fx/posteffect_ssr.fx"
_LIGHT = "data/shaders/include/functions_pbr_lighting.fxh"
_N = r"([0-9]*\.?[0-9]+)f?"
_CALL = r"ComputeScreenSpaceReflection\([^;]*?viewAngleFac\s*,\s*" + r"\s*,\s*".join([_N] * 5)

# name -> (shader, pattern, group)
_NUMBERS = {
    "STEPS": (_WATER, _CALL, 1),
    "STEP_SIZE": (_WATER, _CALL, 2),
    "START": (_WATER, _CALL, 3),
    "STEP_POWER": (_WATER, _CALL, 4),
    "SKIP": (_WATER, _CALL, 5),
    "ANGLE_MAX": (_WATER, rf"viewAngleFac\s*=\s*AbsPow\(1\.0 - min\({_N}", 1),
    "ANGLE_POWER": (_WATER, rf"viewAngleFac\s*=\s*AbsPow\([^;]*,\s*{_N}\)", 1),
    "GLOSS": (_WATER, rf"psScreenSpaceReflect\(.*?float gloss\s*=\s*{_N}", 1),
    "GLOSS_ROOT": (_WATER, rf"AbsPow\(gloss, 1\.0 / {_N}\)", 1),
    "BLUR_GLOSS": (_WATER, rf"lerp\({_N} \* \(1 - gloss\) \* totalBlurIntensity", 1),
    "JITTER": (_TRACE, rf"startOffset \+= {_N} \* offsetFactor", 1),
    "DEPTH_POWER": (_TRACE, rf"AbsPow\(depthPS, {_N}\)", 1),
    "HIT": (_TRACE, rf"depthDiff >= {_N}", 1),
    "BEHIND": (_TRACE, rf"depthDiff > {_N} \* viewAngleFac", 1),
    "BORDER_POWER": (_TRACE, rf"saturate\(abs\(texCoord \* 2 - 1\)\), {_N}\)", 1),
    "BORDER_FADE": (_TRACE, rf"AbsPow\(reflectionIntensity, {_N}\)", 1),
    "END_FADE": (_TRACE, rf"AbsPow\(sampleIntensity, {_N}\)", 1),
    "BILINEAR_FLOOR": (_TRACE, rf"b0\s*=[^;]*\+\s*{_N}\s*;", 1),
    "KERNEL": (_SMOOTH, r"const int ke\s*=\s*([0-9]+)", 1),
    "KERNEL_POWER": (_SMOOTH, rf"AbsPow\(blurIntensity, {_N}\)", 1),
    "KERNEL_SCALE": (_SMOOTH, rf"AbsPow\(blurIntensity, [0-9.]+\) \* {_N}", 1),
    "COPY_LAST_X": (_SMOOTH, r"aaOffset\.x\s*=\s*\(cScreenReflectFrameCounter\)\s*&\s*([0-9]+)", 1),
    "COPY_LAST_Y": (_SMOOTH, r"aaOffset\.y\s*=\s*\(cScreenReflectFrameCounter >> 1\)\s*&\s*([0-9]+)", 1),
    "BLUR_FLOOR": (_SMOOTH, rf"blurIntensity\s*=\s*{_N} \+ blurIntensitySum", 1),
    "BLUR_BASE": (_SMOOTH, rf"blurIntensity\s*=\s*{_N} \+ [0-9.]+ \* blurIntensity", 1),
    "BLUR_SHARE": (_SMOOTH, rf"blurIntensity\s*=\s*[0-9.]+ \+ {_N} \* blurIntensity", 1),
    "RIPPLE_SHIFT": (_LIGHT, rf"PixelPos \+ N\.xz \* {_N}", 1),
    "RIPPLE_POWER": (_LIGHT, rf"AbsPow\(normalDifference, {_N}\)", 1),
}

TRACE_SHADER = """#version 330 core
in vec2 v_uv;
uniform sampler2D u_mask;     // view position of the water, its step size (w)
uniform sampler2D u_depth;
uniform sampler2D u_scene;
uniform vec2 u_range;         // near and far distance of the game's camera
""" + CAMERA_GLSL + """
layout(location = 0) out vec4 o_color;
layout(location = 1) out vec4 o_blur;       // blur strength, 1 on water
float game_depth(float ahead) {
    ahead = max(ahead, u_range.x);
    return u_range.y / (u_range.y - u_range.x) * (1.0 - u_range.x / ahead);
}
ivec2 full_texel(vec2 uv, ivec2 copied) {
    // The game looks into a copy of the last frame of the reduced size, made
    // of every second texel or so, from the *copied* first one on.
    vec2 small = vec2(textureSize(u_mask, 0));
    vec2 texel = min(floor(clamp(uv, 0.0, 1.0) * small), small - 1.0);
    return min(ivec2(texel / @SIZE_FACTOR@) + copied,
               textureSize(u_depth, 0) - 1);
}
vec4 trace(vec3 at, vec3 along, float step_size, float angle, float jitter, ivec2 copied,
           out float blur) {
    blur = 0.0;
    float start = @START@ + @JITTER@ * jitter * (1.0 - angle);
    at += start * step_size * along;
    for (int i = 1; i <= int(@STEPS@); ++i) {
        float reach = step_size * float(i) / @STEPS@;
        step_size *= @STEP_POWER@;
        at += along * reach;
        vec4 clip = u_proj * vec4(at, 1.0);
        vec2 uv = clamp(clip.xy / clip.w * 0.5 + 0.5, 0.0, 1.0);
        ivec2 texel = full_texel(uv, copied);
        float seen = texelFetch(u_depth, texel, 0).r;
        seen = seen < 1.0 ? game_depth(distance_at(seen)) : 1.0;
        float behind = pow(abs(game_depth(-at.z)), @DEPTH_POWER@) - pow(abs(seen), @DEPTH_POWER@);
        if (behind < @HIT@) continue;
        if (behind > @SKIP@) return vec4(0.0);
        if (behind > @BEHIND@ * angle) continue;
        vec3 color = scene_color(texelFetch(u_scene, texel, 0)).rgb;
        // csSSRCopyDefault keeps the hue of colours brighter than one.
        color /= max(1.0, max(color.r, max(color.g, color.b)));
        float used = clamp(float(i - 1) / @STEPS@, 0.0, 1.0);
        vec2 border = 1.0 - pow(pow(abs(uv * 2.0 - 1.0), vec2(@BORDER_POWER@)), vec2(@BORDER_FADE@));
        float strength = (1.0 - pow(used, @END_FADE@)) * min(border.x, border.y);
        blur = used * used;
        return vec4(color, clip.w < 0.0 ? 0.0 : strength);
    }
    return vec4(0.0);
}
void main() {
    vec4 water = texelFetch(u_mask, ivec2(gl_FragCoord.xy), 0);
    o_color = vec4(0.0);
    o_blur = vec4(0.0);
    if (water.w <= 0.0) return;
    vec3 up = normalize(mat3(u_view) * vec3(0.0, 1.0, 0.0));
    vec3 to_eye = flat_camera() ? vec3(0.0, 0.0, 1.0) : normalize(-water.xyz);
    float angle = pow(1.0 - min(@ANGLE_MAX@, abs(dot(to_eye, up))), @ANGLE_POWER@);
    ivec2 texel = ivec2(gl_FragCoord.xy);
    float jitter = float((texel.x & 1) | ((texel.y & 1) << 2));
    float blur = 0.0;
    float copies = 0.0;
    for (int y = 0; y <= int(@COPY_LAST_Y@); ++y)
        for (int x = 0; x <= int(@COPY_LAST_X@); ++x) {
            float strength;
            o_color += trace(water.xyz, reflect(-to_eye, up), @STEP_SIZE@ * water.w, angle,
                             jitter, ivec2(x, y), strength);
            blur += strength;
            copies += 1.0;
        }
    o_color /= copies;
    blur /= copies;
    o_color.a *= pow(@GLOSS@, 1.0 / @GLOSS_ROOT@);
    o_blur = vec4(mix(@BLUR_GLOSS@ * (1.0 - @GLOSS@) * blur, 0.0, @GLOSS@), 1.0, 0.0, 0.0);
}
"""

SMOOTH_SHADER = """#version 330 core
uniform sampler2D u_color;
uniform sampler2D u_blur;
uniform vec2 u_axis;
out vec4 o_color;
void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    ivec2 size = textureSize(u_color, 0);
    // Where there is no water the result says so: the water shader leaves
    // those texels out, as the game does by their normal.
    if (texelFetch(u_blur, texel, 0).g <= 0.0) { o_color = vec4(0.0, 0.0, 0.0, -1.0); return; }
    float blur = 0.0;
    for (int y = -1; y <= 1; ++y)
        for (int x = -1; x <= 1; ++x)
            blur += texelFetch(u_blur, clamp(texel + ivec2(x, y) * 2, ivec2(0), size - 1), 0).r;
    blur = @BLUR_BASE@ + @BLUR_SHARE@ * (@BLUR_FLOOR@ + blur / 9.0);
    vec4 sum = vec4(0.0);
    float weights = 0.0;
    int reach = int(@KERNEL@);
    for (int i = -reach; i <= reach; ++i) {
        vec2 at = (gl_FragCoord.xy + float(i) * u_axis * pow(blur, @KERNEL_POWER@) * @KERNEL_SCALE@)
                / vec2(size);
        float weight = float(reach - abs(i) + 1) * textureLod(u_blur, at, 0.0).g;
        sum += max(textureLod(u_color, at, 0.0), 0.0) * weight;
        weights += weight;
    }
    o_color = weights > 0.0 ? sum / weights : sum;
}
"""


_SIZES = {}      # install folder -> what target_size() found


@dataclass(frozen=True)
class Rules:
    """Every number was read; none is a default."""
    shader: dict             # the numbers of the shipped shaders, by name
    camera: tuple            # near and far distance of the game's camera
    size_factor: float       # cScreenReflectResFactor
    size_rounding: float


def rules(read=None):
    """The :class:`Rules`, or None when a number is NOT FOUND."""
    numbers = {}
    for name, (path, pattern, group) in _NUMBERS.items():
        numbers[name] = shader_sources.source_number(
            GAME, path, pattern, f"water reflection {name}", read=read, group=group,
            flags=16)                                   # re.DOTALL
    camera = ambient_occlusion_1800.rules()
    size = target_size()
    if None in (*numbers.values(), *size) or camera is None:
        return None
    return Rules(numbers, (camera.settings["camera_near"], camera.camera_far), *size)


def fill_in(source, numbers):
    """*source* with every ``@NAME@`` replaced by its number."""
    for name, value in numbers.items():
        source = source.replace(f"@{name}@", repr(float(value)))
    return source


class Reflections(ReflectionPass):
    """Anno 1800's passes: trace, smooth across, smooth down."""

    GAME = GAME
    MASK_FORMAT = GL_RGBA32F        # positions in metres

    def __init__(self, renderer, found):
        super().__init__(renderer, found)
        self.traced = self.target(GL_RGBA16F, 2)
        self.across = self.target(GL_RGBA16F)
        self.result = self.target(GL_RGBA16F)
        self.trace_source = fill_in(
            TRACE_SHADER, {**found.shader, "SIZE_FACTOR": found.size_factor})
        self.smooth_source = fill_in(SMOOTH_SHADER, found.shader)

    def mask_size(self, width, height):
        rules = self.rules
        return tuple(max(1, int(side * rules.size_factor + rules.size_rounding))
                     for side in (width, height))

    @property
    def use(self):
        """What the water shader needs to look the result up: how far ripples
        shift it, how they weaken it, and the floor of the four weights."""
        numbers = self.rules.shader
        return (numbers["RIPPLE_SHIFT"], numbers["RIPPLE_POWER"], numbers["BILINEAR_FLOOR"],
                self.rules.size_factor)

    def _trace(self, frame):
        for target in (self.traced, self.across, self.result):
            # Smoothing across reads between the texels, smoothing down does not.
            self.ensure(target, *self.mask.shape[:2], linear=target is self.traced)
        self.fill("trace", self.trace_source, self.traced,
                  (("u_mask", self.mask.colors[0]), ("u_depth", frame.depth),
                   ("u_scene", frame.scene)),
                  (("u_proj", frame.proj), ("u_view", frame.view),
                   ("u_range", self.rules.camera)))
        for source, target, axis in ((self.traced, self.across, (1.0, 0.0)),
                                     (self.across, self.result, (0.0, 1.0))):
            self.fill("smooth", self.smooth_source, target,
                      (("u_color", source.colors[0]), ("u_blur", self.traced.colors[1])),
                      (("u_axis", axis),))
        return self.result.colors[0]


def target_size():
    """(cScreenReflectResFactor, what rounds the size); None: NOT FOUND."""
    root = engine_runtime.installed_root(GAME)
    if root not in _SIZES:
        reader = engine_runtime.open_reader(GAME, root)
        _SIZES[root] = (reader.immediate_float(*_SIZE_FACTOR, "cScreenReflectResFactor"),
                        reader.rip_float(*_SIZE_ROUNDING, "render target size rounding"))
    return _SIZES[root]
