"""Blurs a studio world's picture on the graphics card, as EEVEE blurs a world
probe (mip_convolve in eevee_lightprobe_sphere_bake.bsl.hh): each level is the
one before it seen through a cone of directions.

The blur has to follow the Strength setting: EEVEE takes the sun out of the
picture and clamps what is left after the strength is applied.
"""
from __future__ import annotations

import ctypes
import math

from studio_worlds import SUN_THRESHOLD, SURFACE_INDIRECT_CLAMP

# eevee_defines.hh, eevee_lightprobe_sphere_bake.bsl.hh
MIP_LEVELS, MIP_MAX_ROUGHNESS, LEAST_ROUGHNESS, SAMPLES = 5, 0.7, 2e-2, 196

GL_TEXTURE_2D, GL_TEXTURE0, GL_FRAMEBUFFER = 0x0DE1, 0x84C0, 0x8D40
GL_COLOR_ATTACHMENT0, GL_FRAMEBUFFER_COMPLETE = 0x8CE0, 0x8CD5
GL_RGBA16F, GL_RGBA, GL_HALF_FLOAT = 0x881A, 0x1908, 0x140B
GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER = 0x2800, 0x2801
GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T = 0x2802, 0x2803
GL_TEXTURE_BASE_LEVEL, GL_TEXTURE_MAX_LEVEL = 0x813C, 0x813D
GL_LINEAR, GL_LINEAR_MIPMAP_LINEAR = 0x2601, 0x2703
GL_REPEAT, GL_CLAMP_TO_EDGE = 0x2901, 0x812F
GL_TRIANGLES = 0x0004
GL_DEPTH_TEST, GL_BLEND = 0x0B71, 0x0BE2

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_ndc;
uniform sampler2D u_source;
uniform float u_strength;
uniform vec2 u_limits;         // sun threshold (before the strength), clamp (after it)
uniform vec3 u_samples[%d];    // directions around +Z
uniform int u_count;
uniform float u_m2;            // the cone's roughness to the fourth
layout(location = 0) out vec4 frag;

const float PI = 3.14159265358979;
vec3 at_most(vec3 color, float limit) {   // colorspace_brightness_clamp_max
    return color * min(1.0, limit / max(max(color.r, max(color.g, color.b)), 1e-9));
}
void main() {
    float around = -PI * v_ndc.x, up = 0.5 * PI * v_ndc.y;
    vec3 n = vec3(cos(up) * cos(around), sin(up), -cos(up) * sin(around));
    float s = n.z >= 0.0 ? 1.0 : -1.0;
    float a = -1.0 / (s + n.z), b = n.x * n.y * a;
    vec3 right = vec3(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
    vec3 front = vec3(b, s + n.y * n.y * a, -n.y);
    vec3 total = vec3(0.0);
    float weights = 0.0;
    for (int i = 0; i < u_count; ++i) {
        vec3 d = right * u_samples[i].x + front * u_samples[i].y + n * u_samples[i].z;
        vec2 uv = vec2(0.5 - atan(-d.z, d.x) / (2.0 * PI),
                       asin(clamp(d.y, -1.0, 1.0)) / PI + 0.5);
        float weight = exp(2.0 * (sqrt((1.0 + u_samples[i].z) / 2.0) - 1.0) / u_m2);
        vec3 color = textureLod(u_source, uv, 0.0).rgb;
        total += at_most(at_most(color, u_limits.x) * u_strength, u_limits.y) * weight;
        weights += weight;
    }
    frag = vec4(total / weights, 1.0);
}
""" % SAMPLES

UNIFORMS = ("u_source", "u_strength", "u_limits", "u_samples", "u_count", "u_m2")


def lod_to_roughness(lod):
    """sphere_probe_lod_to_roughness."""
    a, b, c2 = lod / (MIP_LEVELS - 1), 0.6, 0.4 ** 2
    return ((-math.sqrt(4.0 * a * b * c2 + c2 * c2) + 2.0 * a * b + c2) / (2.0 * b * b)
            * MIP_MAX_ROUGHNESS)


def cone(lod):
    """``(directions around +Z, m^2)`` that turn level *lod* - 1 into *lod*;
    level 0 is the picture itself, clamped."""
    if lod == 0:
        return [(0.0, 0.0, 1.0)], 1.0
    before, after = lod_to_roughness(lod - 1), lod_to_roughness(lod)
    m = max((after ** 3 - before ** 3) ** (1.0 / 3.0), LEAST_ROUGHNESS) ** 2
    half = 1.0 + math.log(0.01 + (0.14 - 0.01) * m) * m * m / 2.0
    widest = 2.0 * half * half - 1.0
    samples = []
    for index in range(SAMPLES):  # Hammersley points
        turn = int(f"{index:032b}"[::-1], 2) / 2.0 ** 32 * 2.0 * math.pi
        cosine = widest + (1.0 - widest) * index / SAMPLES
        sine = math.sqrt(max(0.0, 1.0 - cosine * cosine))
        samples.append((sine * math.cos(turn), sine * math.sin(turn), cosine))
    return samples, m * m


class StudioBlur:
    """``texture``: one picture without its sun, at one strength, and its
    blurred levels."""

    def __init__(self, renderer, vertex_shader):
        self.renderer, self.gl = renderer, renderer.gl
        self.vertex_shader = vertex_shader
        self.program = 0
        self.loc = {}
        self.texture = ctypes.c_uint()
        self.frame = ctypes.c_uint()
        self.made_for = None

    def make(self, picture, world, size, strength, vao):
        """Blur the GL texture *picture* of *world* (*size* texels) at *strength*."""
        if self.made_for == (world, strength):
            return
        gl = self.gl
        if not self.program:
            self._build(size)
        bound = ctypes.c_int()
        gl.glGetIntegerv(0x8CA6, ctypes.byref(bound))  # GL_DRAW_FRAMEBUFFER_BINDING
        view = (ctypes.c_int * 4)()
        gl.glGetIntegerv(0x0BA2, view)  # GL_VIEWPORT
        gl.glUseProgram(self.program)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_BLEND)
        gl.glBindVertexArray(vao)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self.frame)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glUniform1i(self.loc["u_source"], 0)
        for lod in range(MIP_LEVELS):
            first = lod == 0
            samples, m2 = cone(lod)
            gl.glBindTexture(GL_TEXTURE_2D, picture if first else self.texture)
            if not first:  # only the level that is read, never the one being drawn
                self._levels(lod - 1, lod - 1)
            gl.glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D,
                                      self.texture, lod)
            if gl.glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE:
                raise RuntimeError(f"studio blur level {lod} cannot be drawn into")
            gl.glViewport(0, 0, size[0] >> lod, size[1] >> lod)
            gl.glUniform1f(self.loc["u_strength"], strength if first else 1.0)
            limits = (SUN_THRESHOLD, SURFACE_INDIRECT_CLAMP) if first else (65504.0, 65504.0)
            gl.glUniform2f(self.loc["u_limits"], *limits)
            gl.glUniform1i(self.loc["u_count"], len(samples))
            gl.glUniform3fv(self.loc["u_samples"], len(samples), (ctypes.c_float * (3 * len(samples)))(
                *(value for sample in samples for value in sample)))
            gl.glUniform1f(self.loc["u_m2"], m2)
            gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        self._levels(0, MIP_LEVELS - 1)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, bound.value)
        gl.glViewport(*view)
        gl.glEnable(GL_DEPTH_TEST)
        self.made_for = (world, strength)

    def destroy(self):
        gl = self.gl
        if self.program:
            gl.glDeleteProgram(self.program)
            self.program = 0
        if self.frame.value:
            gl.glDeleteFramebuffers(1, ctypes.byref(self.frame))
            self.frame = ctypes.c_uint()
        if self.texture.value:
            gl.glDeleteTextures(1, ctypes.byref(self.texture))
            self.texture = ctypes.c_uint()
        self.made_for = None

    # -- internals ------------------------------------------------------
    def _build(self, size):
        gl = self.gl
        self.program = self.renderer._build_program(self.vertex_shader, FRAGMENT_SHADER,
                                                    "studio blur")
        self.loc = {name: gl.glGetUniformLocation(self.program, name.encode("ascii"))
                    for name in UNIFORMS}
        gl.glGenFramebuffers(1, ctypes.byref(self.frame))
        gl.glGenTextures(1, ctypes.byref(self.texture))
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        for lod in range(MIP_LEVELS):
            gl.glTexImage2D(GL_TEXTURE_2D, lod, GL_RGBA16F, size[0] >> lod, size[1] >> lod,
                            0, GL_RGBA, GL_HALF_FLOAT, None)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_REPEAT), (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)

    def _levels(self, first, last):
        self.gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_BASE_LEVEL, first)
        self.gl.glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_LEVEL, last)
