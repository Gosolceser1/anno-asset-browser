"""The sun's shadow in a shader: functions_shadow.fxh SampleCascadedShadowmap.

The scene shader and the particle shaders (gl_particles) include the same GLSL and
get the same uniforms, so smoke lies in the shadow that the wall behind it lies in.
The map itself is drawn by gl_viewer and gl_shadow_partitions.
"""
from __future__ import annotations

import ctypes
from dataclasses import dataclass

import gl_shadow_partitions

GL_TEXTURE0 = 0x84C0
GL_TEXTURE_2D = 0x0DE1
GL_FALSE = 0

UNIFORMS = ("u_light_vp", "u_shadow_map", "u_shadow_radius", "u_shadow_samples",
            "u_shadow_bias", "u_shadow_poisson", "u_shadow_poisson_count",
            *gl_shadow_partitions.UNIFORMS)
UNIFORM_GLSL = """uniform mat4 u_light_vp;
uniform sampler2DShadow u_shadow_map;  // compared and filtered by the hardware
uniform float u_shadow_radius;
uniform int u_shadow_samples;
uniform float u_shadow_bias;        // functions_shadow.fxh zBias of this map
uniform vec2 u_shadow_poisson[16];  // cShadowSampleOffsets
uniform int u_shadow_poisson_count; // 0: not read, the golden-angle disc
""" + gl_shadow_partitions.GLSL
# After UNIFORM_GLSL.
GLSL = """
// Where *world* lies in the sun's map, with the bias taken off its depth.
// False: outside of it, where the sun shines.
bool sun_place(vec3 world, out vec3 proj) {
    if (u_sun_parts > 0) return sun_part(world, proj);
    vec4 light_pos = u_light_vp * vec4(world, 1.0);
    proj = light_pos.xyz / max(light_pos.w, 1e-6);
    proj = proj * 0.5 + 0.5;
    if (proj.z > 1.0 || proj.x < 0.0 || proj.x > 1.0 || proj.y < 0.0 || proj.y > 1.0) {
        return false;
    }
    proj.z -= u_shadow_bias;
    return true;
}

// functions_shadow.fxh SampleShadowmap: the centre and N - 1 table samples.
// Studio shading, and a game whose table was not read, use a rotated disc.
// A non-positive radius means the shadow target is unavailable: fully lit.
float shadow_pcf(vec3 world, float radius_texels) {
    vec3 proj;
    if (radius_texels <= 0.0 || !sun_place(world, proj)) {
        return 1.0;
    }
    vec2 texel = 1.0 / vec2(textureSize(u_shadow_map, 0));
    if (u_shadow_poisson_count > 0) {
        float sum = texture(u_shadow_map, proj);
        int rows = min(u_shadow_samples - 1, u_shadow_poisson_count);
        for (int i = 0; i < rows; ++i) {
            sum += texture(u_shadow_map, vec3(
                proj.xy + u_shadow_poisson[i] * radius_texels * texel, proj.z));
        }
        return sum / float(rows + 1);
    }
    float angle = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453)
                * 6.2831853;
    int taps = clamp(u_shadow_samples, 1, 12);
    float lit = 0.0;
    for (int i = 0; i < 12; ++i) {
        if (i >= taps) break;
        float fi = float(i);
        float r = sqrt((fi + 0.5) / float(taps)) * radius_texels;
        float a = angle + fi * 2.39996323;
        lit += texture(u_shadow_map, vec3(proj.xy + vec2(cos(a), sin(a)) * r * texel, proj.z));
    }
    return lit / float(taps);
}
"""


@dataclass(frozen=True)
class SunLook:
    """One frame's shadow map and how to read it."""
    map: int            # depth texture, 0: none
    matrix: list        # of the single box
    bias: float
    parts: tuple | None     # (SunShadowParts, camera view, light view, ShadowRules)
    height: int         # of the picture
    table: tuple        # the game's soft-shadow rows, () unread

    def bind(self, gl, loc, unit, radius, samples, rows):
        """Set GLSL's uniforms in the program in use; *radius* in texels. Without
        a map the sun shines everywhere."""
        if not self.map:
            radius = 0.0
        gl.glUniformMatrix4fv(loc["u_light_vp"], 1, GL_FALSE,
                              (ctypes.c_float * 16)(*self.matrix))
        gl.glUniform1f(loc["u_shadow_radius"], radius)
        gl.glUniform1i(loc["u_shadow_samples"], int(samples))
        gl.glUniform1f(loc["u_shadow_bias"], self.bias)
        gl.glUniform1i(loc["u_sun_parts"], 0)
        if self.parts is not None:
            parts, seen_from, light_view, rules = self.parts
            parts.bind(loc, parts.frame, seen_from, light_view, rules, self.height)
        gl.glUniform1i(loc["u_shadow_poisson_count"], len(rows))
        if rows:
            flat = [value for row in rows for value in row]
            gl.glUniform2fv(loc["u_shadow_poisson"], len(rows),
                            (ctypes.c_float * len(flat))(*flat))
        # Its kind differs from a colour texture's: also without a map, no other
        # sampler of the program may keep this slot.
        gl.glUniform1i(loc["u_shadow_map"], unit)
        if self.map:
            gl.glActiveTexture(GL_TEXTURE0 + unit)
            gl.glBindTexture(GL_TEXTURE_2D, self.map)
            gl.glActiveTexture(GL_TEXTURE0)
