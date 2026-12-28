"""Draws a studio world's picture behind the model, as EEVEE draws a world
(eevee_surf_world.bsl.hh): faded by World Opacity, blurred by Blur. The ground
grid lies on it (gl_ground_grid)."""
from __future__ import annotations

import ctypes
import math
import os

import gl_ground_grid
from gl_studio_blur import StudioBlur

PICTURES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "studio_pictures")
# gpu_shader_math_spherical_harmonics.bsl.hh, dering: the constant band
# must stay this much above the slope of the next.
DERING_BAND, DERING_MARGIN = 0.488602512 * 2.0 / 3.0, 0.05

GL_TEXTURE_2D = 0x0DE1
GL_TEXTURE0 = 0x84C0
GL_RGB = 0x1907
GL_RGB9_E5 = 0x8C3D
GL_UNSIGNED_INT_5_9_9_9_REV = 0x8C3E
GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER = 0x2800, 0x2801
GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T = 0x2802, 0x2803
GL_TEXTURE_MAX_LEVEL = 0x813D
GL_LINEAR = 0x2601
GL_REPEAT, GL_CLAMP_TO_EDGE = 0x2901, 0x812F
GL_TRIANGLES, GL_FALSE, GL_TRUE = 0x0004, 0, 1
GL_DEPTH_TEST, GL_BLEND = 0x0B71, 0x0BE2

VERTEX_SHADER = """
#version 330 core
out vec2 v_ndc;
void main() {
    v_ndc = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
    gl_Position = vec4(v_ndc, 0.0, 1.0);
}
"""

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_ndc;
uniform sampler2D u_picture;
uniform sampler2D u_blurred; // gl_studio_blur's levels, strength included
uniform mat3 u_to_picture;   // world direction -> picture direction
uniform mat3 u_camera;       // camera axes in the world
uniform vec2 u_slope;        // view slope at the frame's edge; 0 in a parallel view
uniform vec3 u_sky[4];       // the sky by normal: 1, y, z, x
uniform float u_strength;
uniform float u_opacity;
uniform float u_blur;        // the Blur setting squared: a roughness
layout(location = 0) out vec4 frag;
""" + gl_ground_grid.GLSL + """

// eevee_defines.hh / eevee_lightprobe_sphere.bsl.hh
const float MIP_LEVELS = 5.0, MIP_MAX_ROUGHNESS = 0.7;
const float MIX_START_ROUGHNESS = 0.7, MIX_END_ROUGHNESS = 0.9;
float roughness_to_lod(float roughness) {
    float ratio = clamp(roughness / MIP_MAX_ROUGHNESS, 0.0, 1.0);
    return mix(ratio, sqrt(ratio), 0.4) * (MIP_LEVELS - 1.0);
}
float roughness_to_mix_fac(float roughness) {
    float f = clamp((roughness - MIX_START_ROUGHNESS)
                    / (MIX_END_ROUGHNESS - MIX_START_ROUGHNESS), 0.0, 1.0);
    return f * f;
}
void main() {
    const float PI = 3.14159265358979;
    vec3 ray = normalize(u_camera * vec3(v_ndc * u_slope, -1.0));
    vec3 d = normalize(u_to_picture * ray);
    vec2 uv = vec2(0.5 - atan(-d.z, d.x) / (2.0 * PI), asin(clamp(d.y, -1.0, 1.0)) / PI + 0.5);
    vec3 color = textureLod(u_picture, uv, 0.0).rgb * u_strength;
    if (u_blur > 0.0) {
        float lod = roughness_to_lod(u_blur);
        color = mix(color, textureLod(u_blurred, uv, max(1.0, lod)).rgb,
                    min(1.0, lod));
        vec3 sky = max(u_sky[0] + u_sky[1] * ray.y + u_sky[2] * ray.z + u_sky[3] * ray.x,
                       vec3(0.0));
        color = mix(color, sky, roughness_to_mix_fac(u_blur));
    }
    color = light_with_ground(min(color, vec3(65504.0)));   // the largest half float
    frag = vec4(color, 1.0) * u_opacity;   // colour already covered, as in EEVEE's film
}
"""

UNIFORMS = ("u_picture", "u_blurred", "u_to_picture", "u_camera", "u_slope", "u_sky", "u_strength",
            "u_opacity", "u_blur") + gl_ground_grid.UNIFORMS


def load_picture(world):
    """``(width, height, texels)`` of a studio picture, as
    tools/blender-scripts/studio_worlds_from_blender.py packs it."""
    from PIL import Image
    with Image.open(os.path.join(PICTURES, world + ".png")) as image:
        return image.width, image.height, image.tobytes()


def dering(sky):
    """The sky by normal (bands 1, y, z, x) without the dip below black a
    strong sun-side slope gives it (dering, same file)."""
    keep = 1.0
    for mean, *slope in zip(*sky):
        size = math.hypot(*slope)
        if size > 0.0:
            keep = min(keep, mean / (size / DERING_BAND * (DERING_BAND + DERING_MARGIN)))
    return (tuple(sky[0]), *(tuple(value * keep for value in band) for band in sky[1:]))


class StudioBackground:
    """The background pass of one renderer; keeps the last world's picture."""

    def __init__(self, renderer):
        self.renderer = renderer
        self.gl = renderer.gl
        self.program = 0
        self.loc = {}
        self.vao = ctypes.c_uint()
        self.texture = ctypes.c_uint()
        self.world = None
        self.size = (0, 0)
        self.blur = StudioBlur(renderer, VERTEX_SHADER)
        self.failed = set()

    def ready(self, world, strength):
        """True when *world*'s picture can be drawn; a refusal is logged once."""
        if world in self.failed:
            return False
        try:
            if not self.program:
                self._build()
            if world != self.world:
                self._upload(world)
            self.blur.make(self.texture, world, self.size, strength, self.vao)
        except Exception as exc:  # noqa: BLE001 - the model still draws without it
            from gl_viewer import _dbg_viewer
            self.failed.add(world)
            _dbg_viewer("studio background not drawn", world=world, error=str(exc), level="WARN")
            return False
        return True

    def draw(self, light, settings, proj, view, ground=None):
        """Fill the bound frame. *light* is studio_lighting.studio_light's, *ground* the
        ground_grid.Floor to show, if any."""
        gl, loc = self.gl, self.loc
        gl.glUseProgram(self.program)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glDisable(GL_BLEND)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        gl.glUniform1i(loc["u_picture"], 0)
        gl.glActiveTexture(GL_TEXTURE0 + 1)
        gl.glBindTexture(GL_TEXTURE_2D, self.blur.texture)
        gl.glUniform1i(loc["u_blurred"], 1)
        gl.glActiveTexture(GL_TEXTURE0)
        # Rows of a rotation are the columns of its inverse.
        gl.glUniformMatrix3fv(loc["u_to_picture"], 1, GL_TRUE,
                              (ctypes.c_float * 9)(*light["to_picture"]))
        axes = [view[column * 4 + row] for column in range(3) for row in range(3)]
        gl.glUniformMatrix3fv(loc["u_camera"], 1, GL_TRUE, (ctypes.c_float * 9)(*axes))
        perspective = proj[11] != 0.0
        gl.glUniform2f(loc["u_slope"], 1.0 / proj[0] if perspective else 0.0,
                       1.0 / proj[5] if perspective else 0.0)
        sky = [value for band in dering(light["sh"][:4]) for value in band]
        gl.glUniform3fv(loc["u_sky"], 4, (ctypes.c_float * 12)(*sky))
        gl.glUniform1f(loc["u_strength"], settings.strength)
        gl.glUniform1f(loc["u_opacity"], settings.opacity)
        gl.glUniform1f(loc["u_blur"], settings.blur ** 2)
        gl_ground_grid.bind(gl, loc, ground)
        gl.glBindVertexArray(self.vao)
        gl.glDrawArrays(GL_TRIANGLES, 0, 3)
        gl.glEnable(GL_DEPTH_TEST)

    def destroy(self):
        if self.program:
            self.gl.glDeleteProgram(self.program)
            self.program = 0
        if self.vao.value:
            self.gl.glDeleteVertexArrays(1, ctypes.byref(self.vao))
            self.vao = ctypes.c_uint()
        self._drop_texture()
        self.blur.destroy()

    # -- internals ------------------------------------------------------
    def _build(self):
        gl = self.gl
        self.program = self.renderer._build_program(VERTEX_SHADER, FRAGMENT_SHADER,
                                                    "studio background")
        self.loc = {name: gl.glGetUniformLocation(self.program, name.encode("ascii"))
                    for name in UNIFORMS}
        gl.glGenVertexArrays(1, ctypes.byref(self.vao))

    def _upload(self, world):
        width, height, texels = load_picture(world)
        gl = self.gl
        self._drop_texture()
        gl.glGenTextures(1, ctypes.byref(self.texture))
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self.texture)
        gl.glTexImage2D(GL_TEXTURE_2D, 0, GL_RGB9_E5, width, height, 0, GL_RGB,
                        GL_UNSIGNED_INT_5_9_9_9_REV, texels)
        for name, value in ((GL_TEXTURE_MAX_LEVEL, 0), (GL_TEXTURE_MIN_FILTER, GL_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_REPEAT), (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_2D, name, value)
        self.world, self.size = world, (width, height)

    def _drop_texture(self):
        if self.texture.value:
            self.gl.glDeleteTextures(1, ctypes.byref(self.texture))
            self.texture = ctypes.c_uint()
        self.world = None
