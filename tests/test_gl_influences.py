"""The graphics card moves a vertex with every bone the model gives it."""
import ctypes
import os
import sys
import tkinter as tk
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import gl_influences  # noqa: E402
import gl_viewer  # noqa: E402
import shared_geometry  # noqa: E402
from rdm_skin import mat_translation, quat_to_matrix, mat_mul  # noqa: E402

GL_FEEDBACK_BUFFER, GL_INTERLEAVED = 0x8C8E, 0x8C8C
GL_DISCARD, GL_POINTS, GL_STREAM_READ = 0x8C89, 0x0000, 0x88E1
U, I, P = ctypes.c_uint, ctypes.c_int, ctypes.c_void_p
STILL = ((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))


def skinned_positions(renderer, source, corners):
    """Where the vertex shader *source* puts the uploaded corners (v_world)."""
    gl = renderer.gl
    for name, *types in (("glTransformFeedbackVaryings", U, I, P, U),
                         ("glBeginTransformFeedback", U), ("glEndTransformFeedback",),
                         ("glBindBufferBase", U, U, U),
                         ("glGetBufferSubData", U, ctypes.c_ssize_t, ctypes.c_ssize_t, P)):
        gl._ext(name, None, *types)
    program = renderer._build_program(source, gl_viewer._SHADOW_FRAGMENT_SHADER, "feedback")
    names = (ctypes.c_char_p * 1)(b"v_world")
    gl.glTransformFeedbackVaryings(program, 1, ctypes.cast(names, P), GL_INTERLEAVED)
    gl.glLinkProgram(program)
    out = ctypes.c_uint()
    gl.glGenBuffers(1, ctypes.byref(out))
    gl.glBindBuffer(GL_FEEDBACK_BUFFER, out.value)
    gl.glBufferData(GL_FEEDBACK_BUFFER, corners * 12, None, GL_STREAM_READ)
    gl.glBindBufferBase(GL_FEEDBACK_BUFFER, 0, out.value)
    gl.glUseProgram(program)
    gl.glActiveTexture(gl_viewer.GL_TEXTURE0)
    gl.glBindTexture(gl_viewer.GL_TEXTURE_2D, renderer._bone_tex)
    gl.glUniform1i(gl.glGetUniformLocation(program, b"u_bone_tex"), 0)
    gl.glUniform1i(gl.glGetUniformLocation(program, b"u_bone_count"), 256)
    gl.glBindVertexArray(renderer.vao)
    gl.glEnable(GL_DISCARD)
    gl.glBeginTransformFeedback(GL_POINTS)
    gl.glDrawArrays(GL_POINTS, 0, corners)
    gl.glEndTransformFeedback()
    gl.glDisable(GL_DISCARD)
    values = (ctypes.c_float * (corners * 3))()
    gl.glGetBufferSubData(GL_FEEDBACK_BUFFER, 0, corners * 12, values)
    gl.glDeleteProgram(program)
    return [tuple(values[k:k + 3]) for k in range(0, corners * 3, 3)]


def blended(matrices, record, point):
    out, total = [0.0] * 3, sum(record[1])
    for joint, weight in zip(*record):
        m = matrices[joint]
        for axis in range(3):
            out[axis] += weight / total * (sum(m[4 * k + axis] * point[k] for k in range(3))
                                           + m[12 + axis])
    return out


def model(skins, triangles=None):
    triangles = triangles or len(skins) // 3
    return SimpleNamespace(
        skin=object(), vertex_skin=skins, shared_runs=(), triangle_normals=[],
        triangles=[(((k, 0.0, 1.0), (k, 1.0, 0.0), (0.0, k, 2.0)), None, k % 2)
                   for k in range(triangles)], materials={0, 1}, material_info={})


def record(count):
    weights = [float(count - k) for k in range(count)]
    padding = max(0, 4 - count)
    return (tuple(range(count)) + (0,) * padding,
            tuple(w / sum(weights) for w in weights) + (0.0,) * padding)


class InfluenceDataTests(unittest.TestCase):
    def test_a_model_with_four_bones_a_vertex_gets_no_buffer(self):
        self.assertIsNone(gl_influences.interleave(model([record(4)] * 6), [0, 1]))

    def test_corners_follow_the_main_buffer(self):
        # Material 1 is drawn first; only the last corner of triangle 0 has more.
        made = model([STILL, STILL, record(6)] + [STILL] * 3)
        data = gl_influences.interleave(made, [1, 0])
        self.assertEqual(len(data), 6 * gl_influences.CORNER_FLOATS)
        self.assertFalse(any(data[:5 * 24]))
        joints, weights = record(6)
        self.assertEqual(data[5 * 24:], array("f", (
            joints[4], joints[5], 0, 0, weights[4], weights[5], *[0] * 18)))

    def test_repeated_primitives_are_searched_once(self):
        skins = shared_geometry.CornerSkins()
        skins.extend([record(5), STILL, STILL])
        skins.repeat(0, 3, 7)
        self.assertEqual(list(skins.records()), [record(5), STILL, STILL])
        self.assertEqual(skins[3][0], (7, 8, 9, 10, 11))


class InfluenceDrawTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.root.withdraw()
        canvas = tk.Canvas(cls.root, width=8, height=8)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        cls.renderer._build_skin_program()      # a shader that fails is no skip

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def check(self, skins):
        made = model(skins)
        self.renderer.upload(made)
        matrices = [mat_mul(mat_translation(0.5 * k, k * k * 0.1, -k),
                            quat_to_matrix((0.0, 0.6 if k % 2 else 0.0, 0.0, 0.8 if k % 2 else 1.0)))
                    for k in range(16)]
        self.renderer.set_bones(matrices)
        order = [k for material in (0, 1) for k in range(len(made.triangles)) if k % 2 == material]
        wanted = [blended(matrices, skins[k * 3 + c], made.triangles[k][0][c])
                  for k in order for c in range(3)]
        for source in (gl_viewer._SKINNED_VERTEX_SHADER, gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            for ours, theirs in zip(skinned_positions(self.renderer, source, len(skins)),
                                    wanted, strict=True):
                for a, b in zip(ours, theirs):
                    self.assertAlmostEqual(a, b, places=4)

    def test_one_to_sixteen_bones_in_the_picture_and_its_shadow(self):
        self.check([record(k) for k in range(1, 17)] + [STILL] * 2)

    def test_a_model_without_more_after_one_with_them(self):
        self.check([record(16)] * 6)
        self.check([record(3)] * 6)


if __name__ == "__main__":
    unittest.main()
