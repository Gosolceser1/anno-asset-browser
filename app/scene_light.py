"""The light the open model stands in, for what the viewer puts beside it.

The archers get the same sky, sun and shadows as the building, by the formula of Anno
117's functions_lighting_base.fxh that gl_viewer uses: colour x (sky + sun x shadow).
"""
from __future__ import annotations

import ctypes
from typing import NamedTuple

import gl_figure_surface
import gl_sun_shadow

UNIFORMS = ("u_sh", "u_sun_dir", "u_sun_col", *gl_sun_shadow.UNIFORMS)
SHADOW_UNIT = 1
GLSL = """
uniform vec3 u_sh[9], u_sun_dir, u_sun_col;
""" + gl_sun_shadow.UNIFORM_GLSL + gl_sun_shadow.GLSL + """
vec3 sky_light(vec3 n) {
    return max(u_sh[0] + u_sh[1] * n.y + u_sh[2] * n.z + u_sh[3] * n.x + u_sh[4] * (n.x * n.z)
             + u_sh[5] * (n.y * n.z) + u_sh[6] * (3.0 * n.y * n.y - 1.0)
             + u_sh[7] * (n.x * n.y) + u_sh[8] * (n.x * n.x - n.z * n.z), vec3(0.0));
}
vec3 sun_light(vec3 place, vec3 n) {
    float facing = max(dot(n, normalize(u_sun_dir)), 0.0);
    return u_sun_col * facing * (facing > 0.001 ? shadow_pcf(place, u_shadow_radius) : 0.0);
}
"""


class SceneLight(NamedTuple):
    """The sky by direction (*sh*, 9 colours), the way to the sun and its colour, and
    the building's shadow (gl_sun_shadow.SunLook) with how it is read; *shine*: what else
    a surface of metal or polished stone needs of it."""
    sh: tuple
    sun: tuple
    colour: tuple
    look: object
    radius: float
    samples: int
    rows: tuple
    shine: gl_figure_surface.Shine = gl_figure_surface.Shine()

    def bind(self, gl, loc):
        """Set GLSL's uniforms in the program in use."""
        gl.glUniform3fv(loc["u_sh"], 9,
                        (ctypes.c_float * 27)(*(part for rgb in self.sh for part in rgb)))
        gl.glUniform3f(loc["u_sun_dir"], *self.sun)
        gl.glUniform3f(loc["u_sun_col"], *self.colour)
        self.look.bind(gl, loc, SHADOW_UNIT, self.radius, self.samples, self.rows)
