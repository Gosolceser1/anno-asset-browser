"""The shadows the archers throw on the ground, so that they stand on it.

The building's own shadow map is drawn before they come and does not hold them. Their
shapes are laid flat along the sun into a small picture, which then darkens the ground
by the sun's share of the light there. The viewer's own, like the archers' visit.
"""
from __future__ import annotations

import ctypes
import math

import scene_light
from gl_targets import RenderTarget

GL_FRAMEBUFFER, GL_COLOR_BUFFER_BIT, GL_RGBA8 = 0x8D40, 0x4000, 0x8058
GL_TRIANGLES, GL_TRIANGLE_STRIP = 4, 5
GL_TEXTURE0, GL_TEXTURE_2D = 0x84C0, 0x0DE1
GL_BLEND, GL_CULL_FACE, GL_DEPTH_TEST = 0x0BE2, 0x0B44, 0x0B71
GL_ONE, GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA = 1, 0x0302, 0x0303
SIZE = 1024             # pixels of the small picture
LOWEST_SUN = 0.25       # its height, 1 is above: a lower one would throw endless shadows
SOFT = 0.03             # of an archer's height: how soft the edge is
ABOVE = 0.004           # the same: so far over the ground, which would flicker through
UNIFORMS = ("u_proj", "u_view", "u_field", "u_ground", "u_mask", "u_soft", "u_shown",
            *scene_light.UNIFORMS)

FLAT_FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec4 u_factor;
uniform float u_cutoff;
out vec4 frag;
void main() {
    if (texture(u_tex, v_uv).a * u_factor.a < u_cutoff) discard;
    frag = vec4(1.0);
}
"""

VERTEX_SHADER = """
#version 330 core
uniform mat4 u_proj, u_view;
uniform vec3 u_field;       // its middle on x and z, half its width
uniform float u_ground;
out vec2 v_uv;
out vec3 v_world;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_uv = corner;
    vec2 place = u_field.xy + (corner * 2.0 - 1.0) * u_field.z;
    v_world = vec3(place.x, u_ground, place.y);
    gl_Position = u_proj * u_view * vec4(v_world, 1.0);
}
"""

FRAGMENT_SHADER = """
#version 330 core
in vec2 v_uv;
in vec3 v_world;
uniform sampler2D u_mask;
uniform float u_soft, u_shown;
out vec4 frag;
""" + scene_light.GLSL + """
void main() {
    float dark = 0.0;
    for (int i = 0; i < 16; ++i) {
        float turn = float(i) * 2.39996323, away = sqrt((float(i) + 0.5) / 16.0) * u_soft;
        dark += texture(u_mask, v_uv + away * vec2(cos(turn), sin(turn))).r;
    }
    if (dark <= 0.0) discard;
    vec3 up = vec3(0.0, 1.0, 0.0), sun = sun_light(v_world, up);
    float share = dot(sun, vec3(1.0)) / max(dot(sun + sky_light(up), vec3(1.0)), 1e-5);
    frag = vec4(0.0, 0.0, 0.0, dark / 16.0 * share * u_shown);
}
"""


def lies(sun):
    """How the shadow lies: ``(x, z)`` from the foot of what is 1 high, for the way
    *sun* to the sun."""
    long = math.hypot(*sun) or 1.0
    high = max(sun[1] / long, LOWEST_SUN)
    return -sun[0] / long / high, -sun[2] / long / high


def field(places, tall, sun):
    """``(x, z, half its width)`` of a square that holds the shadows of figures *tall*
    high at *places*."""
    x, z = lies(sun)
    xs = [place[0] + part for place in places for part in (0.0, x * tall)]
    zs = [place[2] + part for place in places for part in (0.0, z * tall)]
    return ((min(xs) + max(xs)) / 2.0, (min(zs) + max(zs)) / 2.0,
            max(max(xs) - min(xs), max(zs) - min(zs)) / 2.0 + tall)


class FigureShadows:
    """The shadows of the figures that a gl_figures.FiguresPass draws."""

    def __init__(self, renderer, vertex_shader, uniforms):
        self.renderer, self.gl = renderer, renderer.gl
        self._mask = RenderTarget(self.gl, GL_RGBA8, has_depth=False)
        self._empty = ctypes.c_uint()
        self._made = None           # ((program, places of its uniforms), the same), () failed
        self._sources = vertex_shader, uniforms

    def ready(self):
        if self._made is None:
            from gl_viewer import GLUnavailable
            vertex, uniforms = self._sources
            self._made = ()
            try:
                found = [(self.renderer._build_program(*source, label="archers' shadows"), names)
                         for source, names in (((vertex, FLAT_FRAGMENT_SHADER), uniforms),
                                               ((VERTEX_SHADER, FRAGMENT_SHADER), UNIFORMS))]
            except GLUnavailable:       # _build_program has told the log
                return self._made
            self._made = tuple(
                (program, {name: self.gl.glGetUniformLocation(program, name.encode("ascii"))
                           for name in names}) for program, names in found)
            self.gl.glGenVertexArrays(1, ctypes.byref(self._empty))
        return self._made

    def draw(self, proj, view, hdr, light, tall, shown, places, paint):
        """Darken the ground beside the figures *tall* high at *places*; *paint(loc)*
        draws them with the program in use."""
        made = self.ready()
        if not made or not places or self._mask.ensure(SIZE, SIZE):
            return
        gl, ((flat, flat_loc), (ground, loc)) = self.gl, made
        square, foot = field(places, tall, light.sun), places[0][1]
        gl.glBindFramebuffer(GL_FRAMEBUFFER, self._mask.fbo)
        gl.glViewport(0, 0, SIZE, SIZE)
        gl.glClearColor(0.0, 0.0, 0.0, 0.0)
        gl.glClear(GL_COLOR_BUFFER_BIT)
        gl.glDisable(GL_BLEND)
        gl.glDisable(GL_CULL_FACE)
        gl.glDisable(GL_DEPTH_TEST)
        gl.glUseProgram(flat)
        gl.glUniform3f(flat_loc["u_lies"], *lies(light.sun), foot)
        gl.glUniform3f(flat_loc["u_field"], *square)
        paint(flat_loc)
        width, height = hdr.frame.shape[:2]
        gl.glBindFramebuffer(GL_FRAMEBUFFER, hdr.frame.fbo)
        gl.glViewport(0, 0, width, height)
        hdr.draw_to_scene()
        gl.glEnable(GL_DEPTH_TEST)
        gl.glUseProgram(ground)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        gl.glUniform3f(loc["u_field"], *square)
        gl.glUniform1f(loc["u_ground"], foot + ABOVE * tall)
        gl.glUniform1f(loc["u_soft"], SOFT * tall / (2.0 * square[2]))
        gl.glUniform1f(loc["u_shown"], shown)
        light.bind(gl, loc)
        gl.glUniform1i(loc["u_mask"], 0)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, self._mask.colors[0])
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                               GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glDepthMask(0)
        gl.glBindVertexArray(self._empty)
        gl.glDrawArrays(GL_TRIANGLE_STRIP, 0, 4)
        gl.glDepthMask(1)
        gl.glDisable(GL_BLEND)

