"""The games' colour grading in the HDR composite (gl_hdr).

Each game has its own posteffect_colorgrade.fx ``psColorGrade``, here for one
table: Anno 117 grades the scene-linear colour (``color_grade``), Anno 1800 the
finished display colour (``color_grade_1800``). :class:`ColorGrade` owns the
table's 3D texture.
"""
from __future__ import annotations

import ctypes

from gl_sharpen import COLOR_GLSL

GL_TEXTURE0 = 0x84C0
GL_TEXTURE_3D = 0x806F
GL_RGB16F = 0x881B
GL_RGB8 = 0x8051
GL_RGB = 0x1907
GL_UNSIGNED_BYTE = 0x1401
GL_HALF_FLOAT = 0x140B
GL_LINEAR = 0x2601
GL_CLAMP_TO_EDGE = 0x812F
GL_TEXTURE_MAG_FILTER, GL_TEXTURE_MIN_FILTER = 0x2800, 0x2801
GL_TEXTURE_WRAP_S, GL_TEXTURE_WRAP_T, GL_TEXTURE_WRAP_R = 0x2802, 0x2803, 0x8072

UNIFORMS = ("u_graded", "u_grade_table", "u_white_point", "u_grade_weight")
# Bytes of one texel -> how the texture keeps it and how it arrives.
_FORMATS = {3: (GL_RGB8, GL_UNSIGNED_BYTE), 6: (GL_RGB16F, GL_HALF_FLOAT)}

COLOR_GRADE_GLSL = """
uniform int u_graded;            // 1: u_grade_table holds the ambient's table
uniform sampler3D u_grade_table;
uniform float u_white_point;     // Anno 117
uniform float u_grade_weight;    // Anno 1800: cLUTWeights[0]
""" + COLOR_GLSL + """
vec3 color_grade(vec3 color) {
    if (u_graded == 0) return color;
    vec3 coords = pq_curve(to_normalized_2020(color))
                + 0.5 / float(textureSize(u_grade_table, 0).x);
    return texture(u_grade_table, coords).rgb;
}
// Anno 1800: the colour itself is the coordinate, without a half texel.
vec3 color_grade_1800(vec3 shown) {
    return (1.0 - u_grade_weight) * shown
         + texture(u_grade_table, shown).rgb * u_grade_weight;
}
"""


class ColorGrade:
    """One colour table (color_grade_117 or color_table_1800) on the GPU."""

    def __init__(self, gl, table):
        self.gl = gl
        # What only one of the games has stays 0 for the other.
        self.white_point = getattr(table, "white_point", 0.0)
        self.weight = getattr(table, "weight", 0.0)
        texture = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        self.texture = texture.value
        gl.glBindTexture(GL_TEXTURE_3D, self.texture)
        size = table.size
        kept, given = _FORMATS[len(table.texels) // size ** 3]
        gl.glTexImage3D(GL_TEXTURE_3D, 0, kept, size, size, size, 0,
                        GL_RGB, given, table.texels)
        for name, value in ((GL_TEXTURE_MIN_FILTER, GL_LINEAR),
                            (GL_TEXTURE_MAG_FILTER, GL_LINEAR),
                            (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
                            (GL_TEXTURE_WRAP_R, GL_CLAMP_TO_EDGE)):
            gl.glTexParameteri(GL_TEXTURE_3D, name, value)
        gl.glBindTexture(GL_TEXTURE_3D, 0)

    def bind(self, locations, unit):
        """Set the grading uniforms of the program in use."""
        gl = self.gl
        gl.glActiveTexture(GL_TEXTURE0 + unit)
        gl.glBindTexture(GL_TEXTURE_3D, self.texture)
        gl.glUniform1f(locations["u_white_point"], self.white_point)
        gl.glUniform1f(locations["u_grade_weight"], self.weight)

    def destroy(self):
        if self.texture:
            self.gl.glDeleteTextures(1, ctypes.byref(ctypes.c_uint(self.texture)))
            self.texture = 0
