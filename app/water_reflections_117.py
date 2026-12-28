"""Buildings and people mirrored in Anno 117's pools and channels.

``model_water.fx`` ``psModelWaterSSR`` stores the water's normal, ripples
included, and its roughness. ``depth_occlusion.fx`` makes a pyramid of the
nearest depths, and ``ssr.fx`` ``csTraceSSR`` follows the mirrored view through
it (AMD's FidelityFX SSSR, MIT licence, as shipped in ``amd_ffx_sssr.fxh``).
The numbers come from those shaders and the engine's settings from
Anno117.exe; without one of them the water mirrors only the sky (NF).

Not done here: rough water. The game takes one random direction per pixel and
frame and lets frames pile up until the noise is gone. A viewer frame stands
alone, so it averages RAYS directions at once. The game also marches its
terrain where the picture has no answer; a preview has none.
"""
from __future__ import annotations

import ctypes
from dataclasses import dataclass

import exe_instructions
import shader_sources
from gl_targets import (GL_COLOR_ATTACHMENT0, GL_FLOAT, GL_FRAMEBUFFER,
                        GL_FRAMEBUFFER_COMPLETE, GL_NEAREST, GL_RGBA16F, GL_TEXTURE_2D,
                        GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER)
from gl_water_reflections import CAMERA_GLSL, GL_TEXTURE0, ReflectionPass
from water_reflections_1800 import fill_in

GAME = "117"
GL_R32F = 0x822E
GL_RED = 0x1903
GL_NEAREST_MIPMAP_NEAREST = 0x2700
GL_TEXTURE_BASE_LEVEL = 0x813C
GL_TEXTURE_MAX_LEVEL = 0x813D

_SETTINGS = {}      # what engine_settings() found

# Directions averaged on rough water: a viewer choice, see above.
RAYS = 8

# Where the engine makes its reflection object (0x142582be0 in the analysed
# copy): the roughness limit (+0x1b8) and the thickness (+0x1c0). And its
# settings of lighting level 3 and up (0x14a079c20): the size as a shift; level
# 2 halves it, below there are no reflections. The viewer shows the highest.
_INSTRUCTIONS = {
    "made": exe_instructions.Instruction(
        "4489b3b001000066c783b4010000????4488b3b6010000c783b8010000????????"
        "c783bc010000????????c783c0010000????????c783c4010000????????66c783c8010000????",
        0x14258405B, "<29xf16xf"),
    "highest": exe_instructions.Instruction(
        "c681d8010000??c681fc010000??4183f801743cc78140010000????????66c78144010000????"
        "c781d4010000????????66c781ec010000????c681ee010000??c78100020000????????",
        0x14A1E7C90, "<71xI"),
}

_SSR = "data/shaders/fx/ssr.fx"
_MARCH = "data/shaders/include/amd_ffx_sssr.fxh"
_N = r"([0-9]*\.?[0-9]+)f?"
_NUMBERS = {
    "LIFT": (_SSR, rf"screen_uv_space_ray_origin \+= {_N} \* screen_space_ray_direction"),
    "STEPS": (_SSR, r"maxTraversalInterSections\s*=\s*([0-9]+)"),
    "FIRST_LEVEL": (_SSR, r"most_detailed_mip\s*=\s*([0-9]+)"),
    "LEVELS_LEFT": (_SSR, r"log2\(ssrSize\.y\)\)\s*-\s*([0-9]+)"),
    "BRIGHTEST": (_SSR, rf"if \(lr > {_N}\)"),
    "ROUGH_FADE": (_SSR, rf"cSSRRoughnessThreshold - {_N}\s*,"),
    "MIRROR": (_SSR, rf"NeedsFullResTracing\([^)]*\)\s*\{{\s*return roughness <= {_N}"),
    "NOISE_LOW": (_SSR, rf"u\.x = clamp\(u\.x, {_N}"),
    "NOISE_HIGH": (_SSR, rf"u\.x = clamp\(u\.x, [0-9.]+, {_N}"),
    "BEHIND": (_MARCH, rf"surface_z > {_N} \* position\.z"),
    "OVERSHOOT": (_MARCH, rf"uv_offset = {_N} \* exp2"),
    "NEAREST_HIT": (_MARCH, rf"manhattan_dist < \({_N} / screen_size\)"),
    "BORDER": (_MARCH, rf"fov = {_N} \* float2"),
    "BORDER_POWER": (_MARCH, rf"pow\(border\.x \* border\.y, {_N}\)"),
    "THICKNESS_START": (_MARCH, rf"smoothstep\({_N} \* depth_buffer_thickness"),
}

# The game's depth is near / distance: 0 far away, larger is nearer. Only its
# ratios matter here, so the near distance drops out. A flat (orthographic)
# camera has no such depth; the plain one turned round is as straight there.
_DEPTH_GLSL = CAMERA_GLSL + """
float near_first(float ahead) {
    if (flat_camera())
        return 0.5 - 0.5 * (u_proj[2][2] * -ahead + u_proj[3][2]);
    return 1.0 / max(ahead, 1e-6);
}
float ahead_of(float z) {
    if (flat_camera())
        return -((1.0 - 2.0 * z) - u_proj[3][2]) / u_proj[2][2];
    return 1.0 / max(z, 1e-6);
}
"""

PYRAMID_BASE_SHADER = """#version 330 core
uniform sampler2D u_depth;
""" + _DEPTH_GLSL + """
out vec4 o_nearest;
float at(ivec2 texel) {
    float depth = texelFetch(u_depth, texel, 0).r;
    return depth < 1.0 ? near_first(distance_at(depth)) : 0.0;
}
float without_holes(ivec2 texel, ivec2 size) {      // SampleDepthFixHoles
    float least = 999999.0;
    if (texel.x > 0) least = min(least, at(texel - ivec2(1, 0)));
    if (texel.y > 0) least = min(least, at(texel - ivec2(0, 1)));
    if (texel.x < size.x - 1) least = min(least, at(texel + ivec2(1, 0)));
    if (texel.y < size.y - 1) least = min(least, at(texel + ivec2(0, 1)));
    return max(at(texel), least);
}
void main() {
    ivec2 size = textureSize(u_depth, 0);
    float nearest = 0.0;
    for (int y = 0; y < 2; ++y)
        for (int x = 0; x < 2; ++x)
            nearest = max(nearest, without_holes(
                min(ivec2(gl_FragCoord.xy) * 2 + ivec2(x, y), size - 1), size));
    o_nearest = vec4(nearest);
}
"""

PYRAMID_SHADER = """#version 330 core
uniform sampler2D u_pyramid;        // only the level before is readable
uniform int u_level;
out vec4 o_nearest;
void main() {
    ivec2 last = textureSize(u_pyramid, u_level) - 1;
    float nearest = 0.0;
    for (int y = 0; y < 2; ++y)
        for (int x = 0; x < 2; ++x)
            nearest = max(nearest, texelFetch(
                u_pyramid, min(ivec2(gl_FragCoord.xy) * 2 + ivec2(x, y), last), u_level).r);
    o_nearest = vec4(nearest);
}
"""

TRACE_SHADER = """#version 330 core
in vec2 v_uv;
uniform sampler2D u_mask;           // normal and roughness of the water
uniform sampler2D u_mask_depth;
uniform sampler2D u_depth;
uniform sampler2D u_pyramid;
uniform sampler2D u_scene;
uniform int u_downscale;            // cSSRDownscale
uniform float u_thickness;          // cSSRDepthThicknessScale
uniform float u_rough_limit;        // cSSRRoughnessThreshold
uniform float u_highest;            // hiZMaxLevel
""" + _DEPTH_GLSL + """
out vec4 o_color;
const float FAR = 3.4028234e37;
const float PI = 3.14159265358979;
float load_depth(vec2 texel, int level) {
    level += u_downscale - 1;       // the pyramid starts at the game's level 1
    return texelFetch(u_pyramid, clamp(ivec2(texel), ivec2(0),
                                       textureSize(u_pyramid, level) - 1), level).r;
}
// FFX_SSSR_HierarchicalRaymarch with FFX_SSSR_AdvanceRay, inverted depth.
vec3 march(vec3 origin, vec3 along, vec2 size, out bool valid) {
    // The game gives up a ray with a component of exactly zero. Behind its
    // jittered camera that is chance; here every ray of still water runs
    // straight up the screen, so such a component counts as next to nothing.
    along = mix(along, vec3(1e-9), equal(along, vec3(0.0)));
    vec3 inverse_along = 1.0 / along;
    int first = int(@FIRST_LEVEL@);
    int level = first;
    vec2 cells = size * pow(0.5, float(level));
    vec2 cell = 1.0 / cells;
    vec2 beyond = @OVERSHOOT@ * exp2(float(first)) / size;
    beyond = vec2(along.x < 0.0 ? -beyond.x : beyond.x, along.y < 0.0 ? -beyond.y : beyond.y);
    vec2 side = vec2(along.x < 0.0 ? 0.0 : 1.0, along.y < 0.0 ? 0.0 : 1.0);
    vec2 edge = (floor(cells * origin.xy) + side) * cell + beyond;
    vec2 to_edge = edge * inverse_along.xy - origin.xy * inverse_along.xy;
    float t = min(to_edge.x, to_edge.y);
    vec3 at = origin + t * along;
    valid = true;
    for (int i = 0; i < int(@STEPS@) && level >= first; ++i) {
        vec2 here = cells * at.xy;
        float surface = load_depth(here, level);
        vec3 planes = vec3((floor(here) + side) * cell + beyond, surface);
        vec3 to_plane = planes * inverse_along - origin * inverse_along;
        to_plane.z = along.z < 0.0 ? to_plane.z : FAR;
        float nearest = min(min(to_plane.x, to_plane.y), to_plane.z);
        bool above = surface < at.z;
        // Far behind what the picture shows: the ray passes behind it.
        bool passes = level == first && surface > @BEHIND@ * at.z;
        if (!above && passes) nearest = min(to_plane.x, to_plane.y);
        t = (above || passes) ? nearest : t;
        at = origin + t * along;
        bool at_surface = floatBitsToUint(nearest) == floatBitsToUint(to_plane.z);
        int moved = (passes && !above) ? 0
                  : (at_surface && !passes) ? -1
                  : (above && !at_surface) ? 1 : (passes ? 0 : -1);
        if (moved == -1 || (moved == 1 && level <= int(u_highest))) {
            level += moved;
            cells *= moved == 1 ? 0.5 : 2.0;
            cell *= moved == 1 ? 2.0 : 0.5;
        }
        if (at.xy != clamp(at.xy, 0.0, 1.0)) { valid = false; break; }
    }
    return at;
}
// FFX_SSSR_ValidateHit
float confidence_of(vec3 hit, vec2 uv, vec2 size) {
    if (any(lessThan(hit.xy, vec2(0.0))) || any(greaterThan(hit.xy, vec2(1.0)))) return 0.0;
    if (all(lessThan(abs(hit.xy - uv) * exp2(float(u_downscale)), @NEAREST_HIT@ / size))) return 0.0;
    float surface = load_depth(floor(floor(size * hit.xy) / 2.0), 1);
    if (surface <= 0.0) return 0.0;
    float apart = distance(view_at(hit.xy, ahead_of(surface)), view_at(hit.xy, ahead_of(hit.z)));
    vec2 rim = @BORDER@ * vec2(size.y / size.x, 1.0);
    vec2 border = smoothstep(vec2(0.0), rim, hit.xy)
                * (1.0 - smoothstep(1.0 - rim, vec2(1.0), hit.xy));
    float sure = 1.0 - smoothstep(@THICKNESS_START@ * u_thickness, u_thickness, apart);
    return pow(border.x * border.y, @BORDER_POWER@) * sure * sure;
}
// SampleGGXVNDF (Heitz 2018), as functions_pbr_lighting.fxh has it.
vec3 rough_normal(vec3 eye, float alpha, vec2 u) {
    vec3 v = normalize(vec3(alpha * eye.xy, eye.z));
    float flat_length = dot(v.xy, v.xy);
    vec3 t1 = flat_length > 0.0 ? vec3(-v.y, v.x, 0.0) * inversesqrt(flat_length)
                                : vec3(1.0, 0.0, 0.0);
    vec3 t2 = cross(v, t1);
    float r = sqrt(u.x);
    float p1 = r * cos(2.0 * PI * u.y);
    float p2 = r * sin(2.0 * PI * u.y);
    float s = 0.5 * (1.0 + v.z);
    p2 = (1.0 - s) * sqrt(1.0 - p1 * p1) + s * p2;
    vec3 n = p1 * t1 + p2 * t2 + sqrt(max(0.0, 1.0 - p1 * p1 - p2 * p2)) * v;
    return normalize(vec3(alpha * n.xy, max(0.0, n.z)));
}
vec3 mirrored(vec3 along, vec3 normal, float roughness, vec2 u) {
    float k = length(normal.yz);
    vec3 side = abs(normal.z) > 0.0 ? vec3(0.0, -normal.z, normal.y) / k
                                    : vec3(normal.y, -normal.x, 0.0) / length(normal.xy);
    mat3 frame = mat3(side, cross(normal, side), normal);
    vec3 eye = -along * frame;
    return frame * reflect(-eye, rough_normal(eye, roughness * roughness, u));
}
void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    vec2 size = vec2(textureSize(u_mask, 0));
    vec2 uv = gl_FragCoord.xy / size;
    o_color = vec4(0.0);
    float depth = texelFetch(u_mask_depth, texel, 0).r;
    if (depth >= 1.0) return;
    ivec2 full = min(texel << u_downscale, textureSize(u_depth, 0) - 1);
    if (texelFetch(u_depth, full, 0).r < depth) return;     // something stands before it
    vec4 water = texelFetch(u_mask, texel, 0);
    float roughness = water.a;
    if (roughness >= u_rough_limit) return;
    float ahead = distance_at(depth);
    vec3 at = view_at(uv, ahead);
    vec3 along = flat_camera() ? vec3(0.0, 0.0, -1.0) : normalize(at);
    vec3 normal = normalize(mat3(u_view) * normalize(water.xyz * 2.0 - 1.0));
    int rays = roughness <= @MIRROR@ ? 1 : @RAYS@;
    float turn = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    for (int i = 0; i < rays; ++i) {
        vec2 u = vec2((float(i) + 0.5) / float(rays), fract(turn + float(i) * 0.61803399));
        vec3 there = mirrored(along, normal, roughness, clamp(u, @NOISE_LOW@, @NOISE_HIGH@));
        vec3 next = at + there;
        vec4 clip = u_proj * vec4(next, 1.0);
        if (clip.w <= 0.0) continue;
        vec3 origin = vec3(uv, near_first(ahead));
        vec3 direction = vec3(clip.xy / clip.w * 0.5 + 0.5, near_first(-next.z)) - origin;
        origin += @LIFT@ * direction;
        bool valid;
        vec3 hit = march(origin, direction, size, valid);
        float sure = valid ? confidence_of(hit, uv, size) : 0.0;
        if (sure <= 0.0) continue;
        vec3 color = scene_color(textureLod(u_scene, hit.xy, 0.0)).rgb;
        color *= min(1.0, @BRIGHTEST@ / max(length(color), 1e-6));
        o_color += vec4(color, sure);
    }
    o_color /= float(rays);
    o_color.a *= clamp((u_rough_limit - roughness) / @ROUGH_FADE@, 0.0, 1.0);
}
"""


@dataclass(frozen=True)
class Rules:
    """Every number was read; none is a default."""
    shader: dict             # the numbers of the shipped shaders, by name
    roughness_limit: float   # cSSRRoughnessThreshold
    thickness: float         # cSSRDepthThicknessScale, metres
    downscale: int           # cSSRDownscale: 1 halves the size


def rules(read=None):
    """The :class:`Rules`, or None when a number is NOT FOUND."""
    numbers = {name: shader_sources.source_number(GAME, path, pattern,
                                                  f"water reflection {name}", read=read)
               for name, (path, pattern) in _NUMBERS.items()}
    engine = engine_settings()
    if engine is None or None in numbers.values():
        return None
    return Rules(numbers, *engine)


class Pyramid:
    """The nearest depth of every 2 x 2, 4 x 4 ... pixels (cHiZBuffer)."""

    def __init__(self, gl):
        self.gl = gl
        self.shape = None
        self.sizes = []
        self.texture = 0
        self.fbo = 0

    def ensure(self, width, height):
        if self.shape == (width, height):
            return
        self.release()
        gl, made, fbo = self.gl, ctypes.c_uint(), ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(made))
        gl.glGenFramebuffers(1, ctypes.byref(fbo))
        self.texture, self.fbo = made.value, fbo.value
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        size = (max(1, width >> 1), max(1, height >> 1))
        self.sizes = [size]
        while max(size) > 1:
            size = (max(1, size[0] >> 1), max(1, size[1] >> 1))
            self.sizes.append(size)
        for level, (across, down) in enumerate(self.sizes):
            gl.glTexImage2D(GL_TEXTURE_2D, level, GL_R32F, across, down, 0, GL_RED, GL_FLOAT, None)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_NEAREST_MIPMAP_NEAREST),
                            (GL_TEXTURE_MAG_FILTER, GL_NEAREST),
                            (GL_TEXTURE_MAX_LEVEL, len(self.sizes) - 1)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        self.shape = (width, height)

    def draw_to(self, level):
        """Draw to *level*; only the level before it stays readable."""
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.fbo)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D,
                                  self.texture, level)
        if level == 0 and (status := gl.glCheckFramebufferStatus(
                GL_FRAMEBUFFER)) != GL_FRAMEBUFFER_COMPLETE:
            raise RuntimeError(f"depth pyramid refused ({status:#x})")
        self.readable(max(0, level - 1), max(0, level - 1))
        gl.glViewport(0, 0, *self.sizes[level])

    def readable(self, first, last):
        gl = self.gl
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_BASE_LEVEL, first)
        gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_LEVEL, last)

    def release(self):
        gl = self.gl
        if self.fbo:
            gl.glDeleteFramebuffers(1, ctypes.byref(ctypes.c_uint(self.fbo)))
        if self.texture:
            gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.texture)))
        self.shape, self.sizes, self.texture, self.fbo = None, [], 0, 0


class Reflections(ReflectionPass):
    """Anno 117's passes: depth pyramid, trace."""

    GAME = GAME

    def __init__(self, renderer, found):
        super().__init__(renderer, found)
        self.pyramid = Pyramid(self.gl)
        self.targets.append(self.pyramid)
        self.result = self.target(GL_RGBA16F)
        self.trace_source = fill_in(TRACE_SHADER.replace("@RAYS@", str(RAYS)), found.shader)

    def mask_size(self, width, height):
        return (max(1, width >> self.rules.downscale), max(1, height >> self.rules.downscale))

    @property
    def use(self):
        """Unused by this game's lookup (the ripples are traced already)."""
        return (0.0, 0.0, 0.0, 0.0)

    def _trace(self, frame):
        camera = (("u_proj", frame.proj), ("u_view", frame.view))
        self._build_pyramid(frame, camera)
        self.ensure(self.result, *self.mask.shape[:2], linear=True)
        highest = max(max(size.bit_length() - 1 for size in frame.size)
                      - int(self.rules.shader["LEVELS_LEFT"]), 1)
        self.fill("trace", self.trace_source, self.result,
                  (("u_mask", self.mask.colors[0]), ("u_mask_depth", self.mask.depth),
                   ("u_depth", frame.depth), ("u_pyramid", self.pyramid.texture),
                   ("u_scene", frame.scene)),
                  (*camera, ("u_downscale", self.rules.downscale),
                   ("u_thickness", self.rules.thickness),
                   ("u_rough_limit", self.rules.roughness_limit),
                   ("u_highest", float(highest))))
        return self.result.colors[0]

    def _build_pyramid(self, frame, camera):
        self.pyramid.ensure(*frame.size)
        for level in range(len(self.pyramid.sizes)):
            self.pyramid.draw_to(level)
            if level == 0:
                self.draw_full_screen("pyramid base", PYRAMID_BASE_SHADER,
                                      (("u_depth", frame.depth),), camera)
            else:
                # texelFetch counts from the base level, the one before.
                self.draw_full_screen("pyramid", PYRAMID_SHADER,
                                      (("u_pyramid", self.pyramid.texture),), (("u_level", 0),))
        self.pyramid.readable(0, len(self.pyramid.sizes) - 1)


def engine_settings():
    """(roughness limit, thickness, downscale) of cbSSR, or None: NOT FOUND."""
    if "ssr" not in _SETTINGS:
        found = exe_instructions.read_all(GAME, _INSTRUCTIONS, _not_found)
        _SETTINGS["ssr"] = found and (*found["made"], *found["highest"])
    return _SETTINGS["ssr"]


def _not_found(name, **fields):
    shader_sources._log("water.reflections", f"Anno 117 reflection setting {name} NOT FOUND; "
                        "the water mirrors only the sky", level="WARN",
                        code="NF-REFLECTIONS-117", name=name, **fields)
