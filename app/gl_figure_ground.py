"""The patch of earth under the archers: beside the building there is no ground.

The game's own earth, in the building's light and shadow. How large the patch is and how
it frays at its edge is the viewer's.
"""
from __future__ import annotations

import ctypes

import scene_light

GL_TRIANGLE_STRIP, GL_BLEND = 5, 0x0BE2
GL_TEXTURE0, GL_TEXTURE_2D = 0x84C0, 0x0DE1
GL_ONE, GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA = 1, 0x0302, 0x0303
MOST = 8                # figures that get a patch
REACH = 1.9             # of an archer's height: how far the earth goes around each
TILE = 5.0              # of his height: how large the picture is laid
UNDER = 0.004           # of his height: so far under the building's own ground
UNIFORMS = ("u_proj", "u_view", "u_field", "u_ground", "u_earth", "u_feet", "u_count",
            "u_reach", "u_tile", "u_shown", *scene_light.UNIFORMS)

FRAGMENT_SHADER = f"""
#version 330 core
in vec2 v_uv;
in vec3 v_world;
uniform sampler2D u_earth;
uniform vec2 u_feet[{MOST}];
uniform int u_count;
uniform float u_reach, u_tile, u_shown;
out vec4 frag;
""" + scene_light.GLSL + """
void main() {
    vec3 earth = pow(texture(u_earth, v_world.xz / u_tile).rgb, vec3(2.2));
    float coarse = texture(u_earth, v_world.zx / (u_tile * 2.7) + 0.37).g;
    float around = 0.0;             // the figures' patches melt into one
    for (int i = 0; i < u_count; ++i) {
        float away = distance(v_world.xz, u_feet[i]) / u_reach;
        around += pow(max(1.0 - away * away, 0.0), 2.0);
    }
    // It frays where the picture is dark: at its stones and cracks.
    float cover = smoothstep(0.10, 0.45, around + (coarse - 0.35) * 0.5 * step(0.001, around));
    if (cover <= 0.0) discard;
    vec3 up = vec3(0.0, 1.0, 0.0);
    frag = vec4(earth * (sky_light(up) + sun_light(v_world, up)), cover * u_shown);
}
"""


class FigureGround:
    """The earth under the figures that a gl_figures.FiguresPass draws."""

    def __init__(self, renderer, vertex_shader):
        self.renderer, self.gl = renderer, renderer.gl
        self._vertex_shader = vertex_shader     # gl_figure_shadows.VERTEX_SHADER
        self._program = None                    # 0: it could not be built
        self._loc, self._empty = {}, ctypes.c_uint()

    def ready(self):
        """Build the program, once; False when it cannot be."""
        if self._program is None:
            from gl_viewer import GLUnavailable
            try:
                self._program = self.renderer._build_program(
                    self._vertex_shader, FRAGMENT_SHADER, label="archers' ground")
            except GLUnavailable:       # _build_program has told the log
                self._program = 0
                return False
            self._loc = {name: self.gl.glGetUniformLocation(self._program, name.encode("ascii"))
                         for name in UNIFORMS}
            self.gl.glGenVertexArrays(1, ctypes.byref(self._empty))
        return bool(self._program)

    def draw(self, proj, view, light, texture, tall, shown, places, tile=None):
        """Lay the earth in *texture*, *tile* wide, under the figures *tall* high at *places*."""
        if not places or not self.ready():
            return
        gl, loc, feet = self.gl, self._loc, places[:MOST]
        reach = REACH * tall
        xs, zs = [place[0] for place in feet], [place[2] for place in feet]
        half = max(max(xs) - min(xs), max(zs) - min(zs)) / 2.0 + reach
        gl.glUseProgram(self._program)
        gl.glUniformMatrix4fv(loc["u_proj"], 1, 0, (ctypes.c_float * 16)(*proj))
        gl.glUniformMatrix4fv(loc["u_view"], 1, 0, (ctypes.c_float * 16)(*view))
        gl.glUniform3f(loc["u_field"], (min(xs) + max(xs)) / 2.0, (min(zs) + max(zs)) / 2.0,
                       half)
        gl.glUniform1f(loc["u_ground"], feet[0][1] - UNDER * tall)
        flat = [part for place in feet for part in (place[0], place[2])]
        gl.glUniform2fv(loc["u_feet"], len(feet), (ctypes.c_float * len(flat))(*flat))
        gl.glUniform1i(loc["u_count"], len(feet))
        gl.glUniform1f(loc["u_reach"], reach)
        gl.glUniform1f(loc["u_tile"], tile or TILE * tall)
        gl.glUniform1f(loc["u_shown"], shown)
        light.bind(gl, loc)
        gl.glUniform1i(loc["u_earth"], 0)
        gl.glActiveTexture(GL_TEXTURE0)
        gl.glBindTexture(GL_TEXTURE_2D, texture)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA,
                               GL_ONE, GL_ONE_MINUS_SRC_ALPHA)
        gl.glDepthMask(0)
        gl.glBindVertexArray(self._empty)
        gl.glDrawArrays(GL_TRIANGLE_STRIP, 0, 4)
        gl.glDepthMask(1)
        gl.glDisable(GL_BLEND)
