"""Skinned normals reach the fragment shader with length 1 (model_common.fxh:181).

Units are placed at scale 0.5. Their unnormalized normals had length 0.5, which
the fragment shader reads as "no normal": it lit every triangle flat.
"""
import ctypes
import os
import sys
import tkinter as tk
import unittest
from array import array

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import gl_hdr  # noqa: E402
import gl_viewer  # noqa: E402

FRAGMENT = """
#version 330 core
in vec3 v_normal;
out vec4 result;
void main() { result = vec4(v_normal, 1.0); }
"""


def scaled(scale):
    return [scale, 0, 0, 0, 0, scale, 0, 0, 0, 0, scale, 0, 0, 0, 0, 1.0]


class SkinnedNormalTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        canvas = tk.Canvas(cls.root, width=8, height=8)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        # Not in the try: a shader that does not build is a failure, no skip.
        cls.addClassCleanup(cls.root.destroy)
        cls.addClassCleanup(cls.renderer.destroy)
        cls.renderer._build_skin_program()

    def drawn_normal(self, scale, normal):
        """v_normal in the middle of a triangle skinned to one scaled bone."""
        renderer, gl = self.renderer, self.renderer.gl
        program = renderer._build_program(gl_viewer._SKINNED_VERTEX_SHADER, FRAGMENT, "normal test")
        self.addCleanup(gl.glDeleteProgram, program)
        target = gl_hdr.HdrTarget(renderer)
        self.addCleanup(target.destroy)
        self.assertTrue(target.ensure(4, 4))
        renderer.set_bones([scaled(scale)])
        gl.glBindFramebuffer(0x8D40, target.frame.fbo)
        gl.glViewport(0, 0, 4, 4)
        gl.glDisable(0x0B71)
        gl.glDisable(0x0BE2)
        gl.glUseProgram(program)
        matrix = (ctypes.c_float * 16)(*gl_viewer.IDENTITY_MAT4)
        for name in ("u_proj", "u_view", "u_light_vp"):
            gl.glUniformMatrix4fv(gl.glGetUniformLocation(program, name.encode()), 1, 0, matrix)
        gl.glUniform1i(gl.glGetUniformLocation(program, b"u_bone_count"), 1)
        gl.glUniform1i(gl.glGetUniformLocation(program, b"u_bone_tex"), 0)
        gl.glActiveTexture(0x84C0)
        gl.glBindTexture(0x0DE1, renderer._bone_tex)
        corners = array("f")
        for x, y in ((-9.0, -9.0), (9.0, -9.0), (0.0, 9.0)):
            corners.extend((x / scale, y / scale, 0.0, *normal, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0))
        vao, vbo = ctypes.c_uint(), ctypes.c_uint()
        gl.glGenVertexArrays(1, ctypes.byref(vao))
        gl.glGenBuffers(1, ctypes.byref(vbo))
        gl.glBindVertexArray(vao)
        gl.glBindBuffer(0x8892, vbo)
        pointer, count = corners.buffer_info()
        gl.glBufferData(0x8892, count * 4, ctypes.c_void_p(pointer), 0x88E4)
        for location, size, offset in ((0, 3, 0), (4, 3, 3), (2, 4, 6), (3, 4, 10)):
            gl.glEnableVertexAttribArray(location)
            gl.glVertexAttribPointer(location, size, 0x1406, 0, 14 * 4,
                                     ctypes.c_void_p(offset * 4))
        gl.glDrawArrays(4, 0, 3)
        pixel = (ctypes.c_float * 4)()
        gl.glReadBuffer(0x8CE0)
        gl.glReadPixels(2, 2, 1, 1, 0x1908, 0x1406, pixel)
        gl.glBindFramebuffer(0x8D40, 0)
        self.assertEqual(gl.glGetError(), 0)
        self.assertEqual(pixel[3], 1.0, "nothing drawn")
        return tuple(pixel[:3])

    def test_placement_scale_does_not_change_the_normal(self):
        for scale in (0.01, 0.5, 1.0, 3.0):
            with self.subTest(scale=scale):
                for got, expected in zip(self.drawn_normal(scale, (0.6, 0.0, 0.8)),
                                         (0.6, 0.0, 0.8)):
                    self.assertAlmostEqual(got, expected, delta=0.002)

    def test_missing_normal_stays_missing(self):
        self.assertEqual(self.drawn_normal(0.5, (0.0, 0.0, 0.0)), (0.0, 0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
