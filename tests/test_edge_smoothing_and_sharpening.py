"""Edge smoothing (gl_antialias) and Anno 117's sharpening (gl_sharpen)."""
import ctypes
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_antialias  # noqa: E402
import gl_hdr  # noqa: E402
import gl_viewer  # noqa: E402
import sharpen_117  # noqa: E402
from gl_sharpen import SharpenPass  # noqa: E402

SETTINGS = sharpen_117.SharpenSettings(-0.125, 200.0, 0.1)


class SettingsTests(unittest.TestCase):
    def _load(self, peak, white_point, threshold):
        reader = SimpleNamespace(immediate_float=lambda *_args: peak)
        with mock.patch.object(sharpen_117.engine_runtime, "installed_root",
                               return_value="root"), \
                mock.patch.object(sharpen_117.engine_runtime, "open_reader",
                                  return_value=reader), \
                mock.patch.object(sharpen_117.shader_sources, "compiled_define",
                                  return_value=white_point), \
                mock.patch.object(sharpen_117.shader_sources, "source_define",
                                  return_value=threshold):
            return sharpen_117.load_settings()

    def test_settings_come_from_the_game(self):
        self.assertEqual(self._load(-0.125, "200", "0.1f"), SETTINGS)

    def test_a_missing_value_is_not_replaced(self):
        for values in ((None, "200", "0.1f"), (-0.125, None, "0.1f"), (-0.125, "200", None)):
            with self.subTest(values=values):
                self.assertIsNone(self._load(*values))

    def test_installed_exe_holds_the_mildest_strength(self):
        root = sharpen_117.engine_runtime.installed_root("117")
        if not root:
            self.skipTest("Anno 117 is not installed")
        reader = sharpen_117.engine_runtime.open_reader("117", root)
        self.assertEqual(reader.immediate_float(
            *sharpen_117.PEAK_INSTRUCTION, "peak"), -0.125)


class SampleChoiceTests(unittest.TestCase):
    def _smoothing(self, max_samples, refused=()):
        def set_limit(_name, pointer):
            pointer._obj.value = max_samples
        gl = SimpleNamespace(glTexImage2DMultisample=None, glBlitFramebuffer=None,
                             glGetIntegerv=set_limit)
        smoothing = gl_antialias.SceneAntialiasing(SimpleNamespace(gl=gl))
        smoothing.target = SimpleNamespace(
            fbo=7, ensure=lambda _w, _h, samples: 0x8CDD if samples in refused else 0)
        return smoothing

    def test_takes_the_highest_step_the_driver_allows(self):
        for limit, expected in ((32, 8), (8, 8), (4, 4), (3, 2)):
            smoothing = self._smoothing(limit)
            self.assertEqual(smoothing.ensure(64, 64), 7)
            self.assertEqual(smoothing.choices[0], expected)

    def test_steps_down_when_a_count_is_refused(self):
        smoothing = self._smoothing(8, refused=(8,))
        self.assertEqual(smoothing.ensure(64, 64), 7)
        self.assertEqual(smoothing.choices, [4, 2])

    def test_no_multisampling_means_no_target(self):
        self.assertIsNone(self._smoothing(0).ensure(64, 64))


class SharpenScopeTests(unittest.TestCase):
    """Only Anno 117 under the game's light is sharpened."""

    def _renderer(self, **attributes):
        renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        renderer._sharpen = "pass"
        renderer.__dict__.update(attributes)
        return renderer

    def test_scope(self):
        renderer = self._renderer()
        self.assertEqual(renderer._sharpen_pass({"game": "117"}), "pass")
        self.assertIsNone(renderer._sharpen_pass({"game": "1800"}))
        self.assertIsNone(renderer._sharpen_pass(None))
        self.assertIsNone(self._renderer(face_orientation=True)._sharpen_pass({"game": "117"}))


class PixelTests(unittest.TestCase):
    """Draws into real targets and reads the pixels back."""

    SIZE = 16

    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        canvas = tk.Canvas(cls.root, width=cls.SIZE, height=cls.SIZE)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def _read(self, target):
        import ctypes
        gl, size = self.renderer.gl, self.SIZE
        data = (ctypes.c_float * (size * size * 4))()
        gl.glBindFramebuffer(0x8D40, target.fbo)
        gl.glReadBuffer(0x8CE0)
        gl.glReadPixels(0, 0, size, size, 0x1908, 0x1406, data)
        gl.glBindFramebuffer(0x8D40, 0)
        return lambda x, y: tuple(data[(y * size + x) * 4 + i] for i in range(4))

    def _frame(self, shader_body):
        """An HDR frame holding what *shader_body* writes to scene and mark."""
        gl, size = self.renderer.gl, self.SIZE
        hdr = gl_hdr.HdrTarget(self.renderer)
        self.addCleanup(hdr.destroy)
        self.assertTrue(hdr.ensure(size, size))
        program = self.renderer._build_program(gl_hdr.COMPOSITE_VERTEX_SHADER, f"""
#version 330 core
layout(location = 0) out vec4 scene;
layout(location = 1) out vec4 mark;
void main() {{ ivec2 p = ivec2(gl_FragCoord.xy); mark = vec4(0.0); {shader_body} }}
""", "test frame")
        self.addCleanup(gl.glDeleteProgram, program)
        gl.glViewport(0, 0, size, size)
        hdr.begin(mark_water=True)
        gl.glDisable(0x0B71)
        gl.glUseProgram(program)
        gl.glBindVertexArray(hdr.vao)
        gl.glDrawArrays(4, 0, 3)
        return hdr

    def _sharpened(self, shader_body):
        hdr = self._frame(shader_body)
        sharpen = SharpenPass(self.renderer, SETTINGS)
        self.addCleanup(sharpen.destroy)
        sharpen.run(hdr.frame, hdr.frame, hdr.vao)
        self.assertFalse(sharpen.failed)
        return self._read(sharpen.output)

    def test_flat_light_keeps_its_value(self):
        pixel = self._sharpened("scene = vec4(0.3, 0.3, 0.3, 1.0);")(8, 8)
        for value in pixel[:3]:
            self.assertAlmostEqual(value, 0.3, delta=0.003)

    def test_soft_detail_gains_contrast(self):
        dot = "scene = vec4(vec3(p == ivec2(8, 8) ? 0.34 : 0.30), 1.0);"
        self.assertGreater(self._sharpened(dot)(8, 8)[1], 0.345)

    def test_water_and_backdrop_neighbours_stay_unsharpened(self):
        dot = "scene = vec4(vec3(p == ivec2(8, 8) ? 0.34 : 0.30), 1.0);"
        for extra in (" mark.a = 1.0;", " if (p.x == 9) scene = vec4(0.0);"):
            with self.subTest(extra=extra):
                self.assertAlmostEqual(self._sharpened(dot + extra)(8, 8)[1], 0.34, places=3)

    def test_frame_edges_are_smoothed(self):
        smoothing = gl_antialias.SceneAntialiasing(self.renderer)
        self.addCleanup(smoothing.destroy)
        fbo = smoothing.ensure(self.SIZE, self.SIZE)
        if fbo is None:
            self.skipTest("the driver has no multisampling")
        gl, size = self.renderer.gl, self.SIZE
        program = self.renderer._build_program("""
#version 330 core
void main() {
    vec2 corner[3] = vec2[3](vec2(-1.0, -1.0), vec2(1.0, -0.6), vec2(-1.0, 1.0));
    gl_Position = vec4(corner[gl_VertexID], 0.0, 1.0);
}
""", "\n#version 330 core\nout vec4 c;\nvoid main() { c = vec4(1.0); }\n", "test triangle")
        self.addCleanup(gl.glDeleteProgram, program)
        hdr = self._frame("scene = vec4(0.0);")      # any ready single-sampled frame
        gl.glBindFramebuffer(0x8D40, fbo)
        gl.glClearColor(0.0, 0.0, 0.0, 1.0)
        gl.glClear(0x4100)
        gl.glUseProgram(program)
        gl.glDrawArrays(4, 0, 3)
        smoothing.resolve(hdr.frame.fbo)
        pixel = self._read(hdr.frame)
        levels = {round(pixel(x, y)[0], 2) for x in range(size) for y in range(size)}
        self.assertIn(0.0, levels)
        self.assertIn(1.0, levels)
        self.assertGreater(len(levels), 3)

    def test_the_window_gets_the_plain_average(self):
        """The driver brightened half white, half black to 0.74 there."""
        smoothing = gl_antialias.SceneAntialiasing(self.renderer)
        self.addCleanup(smoothing.destroy)
        gl = self.renderer.gl
        width, height = gl.client_size()
        fbo = smoothing.ensure(width, height)
        if fbo is None:
            self.skipTest("the driver has no multisampling")
        half = smoothing.samples // 2
        program = self.renderer._build_program(
            gl_hdr.COMPOSITE_VERTEX_SHADER,
            "\n#version 400 core\nout vec4 c;\n"
            f"void main() {{ c = vec4(vec3(gl_SampleID < {half} ? 1.0 : 0.0), 1.0); }}\n",
            "half covered")
        self.addCleanup(gl.glDeleteProgram, program)
        vao = self._frame("scene = vec4(0.0);").vao      # any vertex array
        gl.glBindFramebuffer(0x8D40, fbo)
        gl.glViewport(0, 0, width, height)
        gl.glDisable(0x0B71)
        gl.glDisable(0x0BE2)
        gl.glUseProgram(program)
        gl.glBindVertexArray(vao)
        gl.glDrawArrays(4, 0, 3)
        smoothing.resolve(gl_antialias.WINDOW)
        gl.glBindFramebuffer(0x8CA8, gl_antialias.WINDOW)
        gl.glReadBuffer(0x0405)      # GL_BACK
        pixel = (ctypes.c_float * 4)()
        gl.glReadPixels(width // 2, height // 2, 1, 1, 0x1908, 0x1406, pixel)
        self.assertEqual(gl.glGetError(), 0)
        self.assertAlmostEqual(pixel[0], 0.5, delta=0.01)


class ToggleTests(unittest.TestCase):
    def test_every_frame_reaches_the_window_with_smoothing_on_or_off(self):
        """With smoothing off, an old smoothed frame once replaced the new one."""
        try:
            root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(root.destroy)
        canvas = tk.Canvas(root, width=32, height=32)
        canvas.pack()
        root.update()
        try:
            renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            self.skipTest(str(exc))
        self.addCleanup(renderer.destroy)
        viewer = SimpleNamespace(
            center=(0.0, 0.0, 0.0), radius=1.0, yaw=0.0, pitch=0.0, zoom=1.0, pan=[0.0, 0.0],
            perspective=SimpleNamespace(get=lambda: True), hidden_materials=(),
            selected_material=None)
        renderer.model = SimpleNamespace()
        drawn = []

        def read_then_swap():
            import ctypes
            pixel = (ctypes.c_ubyte * 4)()
            renderer.gl.glReadBuffer(0x0405)
            renderer.gl.glReadPixels(1, 1, 1, 1, 0x1908, 0x1401, pixel)
            drawn.append(tuple(round(value / 255, 1) for value in pixel[:3]))

        colors = [(0.6, 0.2, 0.2), (0.2, 0.6, 0.2), (0.2, 0.2, 0.6), (0.6, 0.6, 0.2)]
        renderer._camera = lambda _viewer: (gl_viewer._IDENTITY_MAT4,) * 2 + (1.0,)
        with mock.patch.object(renderer.gl, "swap", read_then_swap):
            for color, smooth in zip(colors, (True, False, True, False)):
                renderer.background, renderer.edge_smoothing = color, smooth
                renderer.render(viewer)
        self.assertEqual(drawn, colors)


if __name__ == "__main__":
    unittest.main()
