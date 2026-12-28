"""Anno 117's sharpening pass: AMD CAS on the scene-linear frame.

Port of posteffect_fsr.fx ``csAmdOldCasSharpenOnly`` with amd_ffx_cas.fxh
``CasFilter`` (sharpen only) and the edge contrasts of smaa.fx
``csSMAAEdges``. As in the game, smoothed edges and water are not sharpened.
Pixels next to the preview's empty backdrop are not sharpened either, because
the backdrop is a display colour and not part of the scene.

Screen rows run upwards here and downwards in the game's shaders, so every
offset goes through ``game_offset``.
"""
from __future__ import annotations

import ctypes

from gl_targets import (GL_FRAMEBUFFER, GL_RGBA16F, GL_TEXTURE_2D, RenderTarget)

GL_TEXTURE0 = 0x84C0
GL_TRIANGLES = 0x0004
GL_BLEND = 0x0BE2
GL_DEPTH_TEST = 0x0B71

EDGE_FRAGMENT_SHADER = """
#version 330 core
#define MULTISAMPLED @MULTISAMPLED@
#if MULTISAMPLED
uniform sampler2DMS u_scene;
uniform sampler2DMS u_glow;
#else
uniform sampler2D u_scene;
uniform sampler2D u_glow;
#endif
uniform float u_white_point;
uniform float u_edge_threshold;
uniform ivec2 u_size;
out vec4 frag;
@COLOR@
// smaa.fx reads the frame before it is smoothed: one sample of it here.
float luma_at(ivec2 offset) {
    ivec2 p = clamp(ivec2(gl_FragCoord.xy) + game_offset(offset), ivec2(0), u_size - 1);
    vec3 color = texelFetch(u_scene, p, 0).rgb + texelFetch(u_glow, p, 0).rgb;
    return dot(vec3(0.2627, 0.6780, 0.0593), pq_curve(to_normalized_2020(color)));
}
void main() {
    float center = luma_at(ivec2(0, 0));
    float left1 = luma_at(ivec2(-1, 0));
    float top1 = luma_at(ivec2(0, -1));
    vec2 contrast = abs(vec2(center) - vec2(left1, top1));
    float direct = max(max(contrast.x, contrast.y),
                       max(abs(center - luma_at(ivec2(0, 1))),
                           abs(center - luma_at(ivec2(1, 0)))));
    vec2 largest = max(vec2(direct), vec2(abs(left1 - luma_at(ivec2(-2, 0))),
                                          abs(top1 - luma_at(ivec2(0, -2)))));
    bvec2 candidate = greaterThan(contrast, vec2(u_edge_threshold));
    bvec2 dominant = greaterThan(contrast, 0.5 * largest);
    bool edge = (candidate.x && dominant.x) || (candidate.y && dominant.y);
    frag = edge ? vec4(contrast, 0.0, 0.0) : vec4(0.0);
}
"""

SHARPEN_FRAGMENT_SHADER = """
#version 330 core
uniform sampler2D u_scene;
uniform sampler2D u_glow;   // rgb: additive light, a: water
uniform sampler2D u_edges;
uniform float u_white_point;
uniform float u_peak;
uniform ivec2 u_size;
out vec4 frag;
@COLOR@
// amd_ffx_a.fxh approximations, which the game's build uses.
float rcp_low(float a) { return uintBitsToFloat(0x7ef07ebbu - floatBitsToUint(a)); }
float rcp_medium(float a) {
    float b = uintBitsToFloat(0x7ef19fffu - floatBitsToUint(a));
    return b * (-b * a + 2.0);
}
float sqrt_low(float a) {
    return uintBitsToFloat((floatBitsToUint(a) >> 1u) + 0x1fbc4639u);
}
// Scene light at a neighbour; *covered* drops to 0 beside the backdrop.
vec3 light_at(ivec2 offset, inout float covered) {
    ivec2 p = ivec2(gl_FragCoord.xy) + game_offset(offset);
    if (any(lessThan(p, ivec2(0))) || any(greaterThanEqual(p, u_size))) {
        covered = 0.0;
        return vec3(0.0);
    }
    vec4 scene = texelFetch(u_scene, p, 0);
    covered = min(covered, scene.a);
    return clamp(to_normalized_2020(scene.rgb + texelFetch(u_glow, p, 0).rgb), 0.0, 1.0);
}
vec2 edges_at(ivec2 offset) {
    ivec2 p = clamp(ivec2(gl_FragCoord.xy) + game_offset(offset), ivec2(0), u_size - 1);
    return texelFetch(u_edges, p, 0).xy;
}
void main() {
    ivec2 here = ivec2(gl_FragCoord.xy);
    vec4 source = texelFetch(u_scene, here, 0);
    vec4 glow = texelFetch(u_glow, here, 0);
    frag = source;
    float covered = 1.0;
    vec3 b = light_at(ivec2(0, -1), covered);
    vec3 d = light_at(ivec2(-1, 0), covered);
    vec3 e = light_at(ivec2(0, 0), covered);
    vec3 f = light_at(ivec2(1, 0), covered);
    vec3 h = light_at(ivec2(0, 1), covered);
    if (covered < 0.999 || glow.a > 0.0) return;

    float lowest = min(min(min(d.g, e.g), min(f.g, b.g)), h.g);
    float highest = max(max(max(d.g, e.g), max(f.g, b.g)), h.g);
    float amount = clamp(min(lowest, 1.0 - highest) * rcp_low(highest), 0.0, 1.0);
    float weight = sqrt_low(amount) * u_peak;
    vec3 sharp = clamp(((b + d + f + h) * weight + e) * rcp_medium(1.0 + 4.0 * weight),
                       0.0, 1.0);

    vec2 contrasts = 0.25 * (edges_at(ivec2(0, 0)) + edges_at(ivec2(1, 0))
                             + edges_at(ivec2(0, 1)) + edges_at(ivec2(1, 1)));
    float keep = clamp(contrasts.x + contrasts.y, 0.0, 1.0);
    vec3 light = source.rgb + glow.rgb;
    frag.rgb = mix(from_normalized_2020(sharp), light, keep) - glow.rgb;
}
"""

# functions.fxh colour conversions around the filter (ST.2084 tops out at
# 10000 nits) and the row direction, shared with gl_color_grade.
COLOR_GLSL = """
ivec2 game_offset(ivec2 offset) { return ivec2(offset.x, -offset.y); }
vec3 to_normalized_2020(vec3 color) {
    return mat3(0.6274040, 0.0690970, 0.0163916,
                0.3292820, 0.9195400, 0.0880132,
                0.0433136, 0.0113612, 0.8955950) * color * u_white_point / 10000.0;
}
vec3 from_normalized_2020(vec3 color) {
    return mat3(1.6604903, -0.1245500, -0.0181511,
                -0.5876391, 1.1328999, -0.1005787,
                -0.0728516, -0.0083480, 1.1187299) * color * 10000.0 / u_white_point;
}
// functions.fxh ApplyST2048PQToNormalizedRec2020.
vec3 pq_curve(vec3 color) {
    vec3 cp = pow(abs(color), vec3(0.1593017578125));
    return pow((0.8359375 + 18.8515625 * cp) / (1.0 + 18.6875 * cp), vec3(78.84375));
}
"""


class SharpenPass:
    """Sharpens an HDR scene texture with the game's settings."""

    def __init__(self, renderer, settings):
        self.renderer = renderer
        self.gl = renderer.gl
        self.settings = settings
        self.edges = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        self.output = RenderTarget(self.gl, GL_RGBA16F, has_depth=False)
        self.programs = {}
        self.failed = False

    def run(self, source, resolved, vao):
        """Sharpen *resolved* (an HDR RenderTarget: scene, glow).

        *source* is the same frame before smoothing. Returns the sharpened
        scene texture, or the unsharpened one when the pass is unavailable.
        """
        width, height, _samples = resolved.shape
        if self.failed or self.edges.ensure(width, height) or self.output.ensure(width, height):
            self._fail("sharpening target refused")
            return resolved.colors[0]
        try:
            edge = self._program("edges", bool(source.samples))
            sharpen = self._program("sharpen", False)
        except Exception as exc:  # noqa: BLE001 - the frame still draws unsharpened
            self._fail("sharpening program failed", error=str(exc))
            return resolved.colors[0]
        gl = self.gl
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glBindVertexArray(vao)
        self._draw(edge, self.edges, source.texture_target,
                   (("u_scene", source.colors[0]), ("u_glow", source.colors[1])))
        self._draw(sharpen, self.output, GL_TEXTURE_2D,
                   (("u_scene", resolved.colors[0]), ("u_glow", resolved.colors[1]),
                    ("u_edges", self.edges.colors[0])))
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glEnable(GL_DEPTH_TEST)
        return self.output.colors[0]

    def destroy(self):
        self.edges.release()
        self.output.release()
        for program in self.programs.values():
            self.gl.glDeleteProgram(program)
        self.programs = {}

    def _draw(self, program, target, texture_target, textures):
        gl = self.gl
        gl.glBindFramebuffer(GL_FRAMEBUFFER, target.fbo)
        gl.glUseProgram(program)
        for unit, (name, texture) in enumerate(textures):
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(texture_target, texture)
            gl.glUniform1i(self._location(program, name), unit)
        for name, value in (("u_white_point", self.settings.white_point),
                            ("u_peak", self.settings.peak),
                            ("u_edge_threshold", self.settings.edge_threshold)):
            gl.glUniform1f(self._location(program, name), value)
        size = (ctypes.c_int * 2)(*target.shape[:2])
        gl.glUniform2iv(self._location(program, "u_size"), 1, size)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)

    def _location(self, program, name):
        return self.gl.glGetUniformLocation(program, name.encode("ascii"))

    def _program(self, name, multisampled):
        key = (name, multisampled)
        if key not in self.programs:
            from gl_hdr import COMPOSITE_VERTEX_SHADER
            source = EDGE_FRAGMENT_SHADER if name == "edges" else SHARPEN_FRAGMENT_SHADER
            source = source.replace("@COLOR@", COLOR_GLSL).replace(
                "@MULTISAMPLED@", "1" if multisampled else "0")
            self.programs[key] = self.renderer._build_program(
                COMPOSITE_VERTEX_SHADER, source, f"117 {name}")
        return self.programs[key]

    def _fail(self, message, **fields):
        if not self.failed:
            from gl_viewer import _dbg_viewer
            _dbg_viewer(message + "; Anno 117 is drawn unsharpened", level="WARN", **fields)
        self.failed = True
