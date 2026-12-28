"""Anno 1800's colour table: how it is read (color_table_1800) and applied (gl_hdr)."""
import ctypes
import io
import os
import struct
import sys
import tkinter as tk
import unittest
from unittest import mock

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import color_table_1800 as rules  # noqa: E402
import game_lighting  # noqa: E402
import gl_color_grade  # noqa: E402
import gl_hdr  # noqa: E402
import gl_viewer  # noqa: E402
from gl_targets import RenderTarget  # noqa: E402

SIZE = 4


class Reader:
    """An exe whose table is SIZE wide; *missing* names what cannot be read."""

    def __init__(self, missing="", start=100.0):
        self.missing, self.start = missing, start

    def immediate(self, address, _form, _size, name):
        if name == self.missing:
            return None
        return {rules._WIDTH_HEIGHT[0]: SIZE | SIZE << 16, rules._DEPTH[0]: SIZE,
                rules._TILE_SHIFT[0]: 2}[address]

    def immediate_float(self, _address, _form, name):
        return None if name == self.missing else self.start

    def rip_float(self, address, _form, name):
        if name == self.missing:
            return None
        return 100.0 if address == rules._FULL_VALUE[0] else 1.0


def screenshot(width=40, height=30, mode="RGBA"):
    """A picture with the table in its top left corner, as shipped."""
    image = Image.new(mode, (width, height), (9, 9, 9, 0)[:len(mode)])
    for x in range(min(width, SIZE * SIZE)):
        for y in range(min(height, SIZE)):
            image.putpixel((x, y), (x % SIZE, 100 + y, 200 + x // SIZE, 0)[:len(mode)])
    data = io.BytesIO()
    image.save(data, "PNG")
    return data.getvalue()


def load(data, path="a.png", **reader):
    with mock.patch.object(rules.shader_sources, "_log") as log:
        return rules.load_table(path, lambda _path: data, Reader(**reader)), log


class ReadingTests(unittest.TestCase):
    def test_red_is_the_column_green_the_row_and_blue_the_tile(self):
        for mode in ("RGBA", "RGB"):
            with self.subTest(mode=mode):
                table, log = load(screenshot(mode=mode))
                log.assert_not_called()
                expected = bytes(value for blue in range(SIZE) for green in range(SIZE)
                                 for red in range(SIZE)
                                 for value in (red, 100 + green, 200 + blue))
                self.assertEqual(table, (SIZE, 1.0, expected))

    def test_the_share_never_passes_the_whole_picture(self):
        self.assertEqual(load(screenshot(), start=25.0)[0].weight, 0.25)
        self.assertEqual(load(screenshot(), start=250.0)[0].weight, 1.0)

    def test_an_ambient_without_a_table_is_no_error(self):
        table, log = load(b"", path="")
        self.assertIsNone(table)
        log.assert_not_called()

    def test_what_is_missing_is_logged_and_not_graded(self):
        names = ("colour table width and height", "colour table depth",
                 "colour table tile step", "colour table value at the start",
                 "colour table value for the whole picture",
                 "largest share of the colour table")
        cases = [(screenshot(), {"missing": name}) for name in names]
        cases += [(b"", {}), (b"no picture", {}), (screenshot(width=SIZE), {}),
                  (screenshot(height=SIZE - 1), {})]
        for data, reader in cases:
            with self.subTest(size=len(data), **reader):
                table, log = load(data, **reader)
                self.assertIsNone(table)
                self.assertEqual(log.call_args.kwargs["code"], "NF-COLOR-TABLE-1800")

    def test_installed_game_has_every_number(self):
        root = rules.engine_runtime.installed_root("1800")
        if not root:
            self.skipTest("Anno 1800 is not installed")
        reader = rules.engine_runtime.open_reader("1800", root)
        read = rules._rules(reader)
        self.assertEqual((read.size, read.tile, read.weight), (32, 32, 1.0))


class LightTests(unittest.TestCase):
    def test_path_is_the_ambients_own_and_may_be_empty(self):
        for text, path in ((r"<LUTTexturePath>data\Graphics\T.png</LUTTexturePath>"
                            r"<LUTTexturePath1>other.png</LUTTexturePath1>",
                            "data/graphics/t.png"),
                           ("<LUTTexturePath></LUTTexturePath>", "")):
            self.assertEqual(game_lighting._path(text, "LUTTexturePath"), path)


class PixelTests(unittest.TestCase):
    """The composite averages the tone mapped samples, then looks them up."""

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

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def _pixel(self, table, scene, samples=0, game_light=2):
        """One composited pixel; *scene*: GLSL of the scene's colour."""
        gl = self.renderer.gl
        target = gl_hdr.HdrTarget(self.renderer)
        self.addCleanup(target.destroy)
        if not target.ensure(4, 4, samples):
            self.skipTest("no multisampling")
        gl.glViewport(0, 0, 4, 4)
        target.begin()
        program = self.renderer._build_program(
            gl_hdr.COMPOSITE_VERTEX_SHADER,
            f"\n#version 400 core\nout vec4 f;\nvoid main() {{ f = {scene}; }}\n", "scene")
        self.addCleanup(gl.glDeleteProgram, program)
        gl.glDisable(0x0B71)
        gl.glDisable(0x0BE2)
        gl.glUseProgram(program)
        gl.glBindVertexArray(target.vao)
        gl.glDrawArrays(4, 0, 3)
        grade = gl_color_grade.ColorGrade(gl, table) if table else None
        if grade:
            self.addCleanup(grade.destroy)
        drawn, shown = RenderTarget(gl, 0x8058), RenderTarget(gl, 0x8058)
        self.addCleanup(drawn.release)
        self.addCleanup(shown.release)
        drawn.ensure(4, 4, samples)
        shown.ensure(4, 4)
        target.composite(drawn.fbo, (0.2, 0.2, 0.2), game_light, (1.0, 2.0, 3.0), grade=grade)
        drawn.resolve(shown.fbo)
        gl.glBindFramebuffer(0x8CA8, shown.fbo)
        pixel = (ctypes.c_float * 4)()
        gl.glReadPixels(1, 1, 1, 1, 0x1908, 0x1406, pixel)
        gl.glBindFramebuffer(0x8D40, 0)
        self.assertEqual(gl.glGetError(), 0)
        return tuple(pixel[:3])

    @staticmethod
    def _table(rule, weight=1.0, size=32):
        """A table holding ``rule(level)`` of each channel's own level."""
        level = [max(0, min(255, round(255 * rule(n / (size - 1))))) for n in range(size)]
        return rules.ColorTable(size, weight, b"".join(
            struct.pack("3B", level[r], level[g], level[b])
            for b in range(size) for g in range(size) for r in range(size)))

    def _assert_close(self, got, expected):
        for a, b in zip(got, expected):
            self.assertAlmostEqual(a, b, delta=0.012)

    def test_finished_colour_is_the_coordinate(self):
        # Without a half texel: level v lies at (32 v - 0.5) / 31 of the table.
        display = (0.25, 0.5, 0.75)
        scene = "vec4(pow(vec3(0.25, 0.5, 0.75), vec3(2.2)), 1.0)"
        expected = [1.0 - (32 * v - 0.5) / 31 for v in display]
        self._assert_close(self._pixel(self._table(lambda v: 1.0 - v), scene), expected)
        half = self._pixel(self._table(lambda v: 1.0 - v, weight=0.5), scene)
        self._assert_close(half, [(a + b) / 2 for a, b in zip(display, expected)])
        self._assert_close(self._pixel(None, scene), display)

    def test_samples_are_averaged_before_the_table(self):
        # Half white, half black is 0.5, which this table makes white; graded
        # one by one the samples would average to 0.5 again.
        table = self._table(lambda v: 1.0 if 0.2 < v < 0.8 else v)
        half = "vec4(vec3(gl_SampleID < 2 ? 1.0 : 0.0), 1.0)"
        self._assert_close(self._pixel(table, half, samples=4), (1.0, 1.0, 1.0))
        self._assert_close(self._pixel(None, half, samples=4), (0.5, 0.5, 0.5))

    def test_background_is_not_graded(self):
        black = self._table(lambda _v: 0.0)
        self._assert_close(self._pixel(black, "vec4(0.0)"), (0.2, 0.2, 0.2))
        covered = "gl_SampleID < 2 ? vec4(1.0) : vec4(0.0)"
        self._assert_close(self._pixel(black, covered, samples=4), (0.1, 0.1, 0.1))


if __name__ == "__main__":
    unittest.main()
