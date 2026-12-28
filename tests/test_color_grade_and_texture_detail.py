"""Anno 117's colour table (color_grade_117) and colour texture level (texture_detail_117)."""
import os
import struct
import sys
import tkinter as tk
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import color_grade_117  # noqa: E402
import exr_image  # noqa: E402
import game_lighting  # noqa: E402
import gl_color_grade  # noqa: E402
import gl_hdr  # noqa: E402
import gl_viewer  # noqa: E402
import texture_detail_117  # noqa: E402


def make_exr(width, height, pixel, compression=0, channels="ABGR", kind=1, flags=0):
    """An EXR whose channel values come from ``pixel(x, y) -> {name: value}``."""
    def attribute(name, kind_name, value):
        return (name.encode() + b"\0" + kind_name.encode() + b"\0"
                + struct.pack("<i", len(value)) + value)
    table = b"".join(name.encode() + b"\0" + struct.pack("<iIii", kind, 0, 1, 1)
                     for name in channels) + b"\0"
    header = (exr_image.MAGIC + struct.pack("<I", 2 | flags)
              + attribute("channels", "chlist", table)
              + attribute("compression", "compression", bytes([compression]))
              + attribute("dataWindow", "box2i", struct.pack("<4i", 0, 0, width - 1, height - 1))
              + b"\0")
    chunks, offsets = b"", []
    for y in range(height):
        offsets.append(len(header) + 8 * height + len(chunks))
        row = [pixel(x, y) for x in range(width)]
        body = b"".join(struct.pack("<e", values[name]) for name in channels for values in row)
        chunks += struct.pack("<ii", y, len(body)) + body
    return header + struct.pack(f"<{height}Q", *offsets) + chunks


def coordinates(x, y):
    return {"R": float(x), "G": float(y), "B": float(x + y), "A": 1.0}


class ExrTests(unittest.TestCase):
    def test_reads_the_top_left_part_in_rgb_order(self):
        for channels in ("ABGR", "BGR"):
            rows = exr_image.read_rgb_rows(make_exr(5, 4, coordinates, channels=channels), 3, 2)
            self.assertEqual([struct.unpack("<9e", row) for row in rows],
                             [(0, 0, 0, 1, 0, 1, 2, 0, 2), (0, 1, 1, 1, 1, 2, 2, 1, 3)])

    def test_unsupported_or_damaged_files_are_refused(self):
        good = make_exr(4, 4, coordinates)
        cases = {"not exr": b"PNG" + good, "cut off": good[:-30], "header only": good[:40],
                 "cut inside a name": good[:12],
                 "empty": b"", "compressed": make_exr(4, 4, coordinates, compression=4),
                 "full float": make_exr(4, 4, coordinates, kind=2),
                 "tiled": make_exr(4, 4, coordinates, flags=0x200),
                 "no red": make_exr(4, 4, coordinates, channels="BG"),
                 "too small": make_exr(3, 4, coordinates)}
        for name, data in cases.items():
            with self.subTest(name), self.assertRaises(exr_image.ExrError):
                exr_image.read_rgb_rows(data, 4, 4)


class TableTests(unittest.TestCase):
    """The strip holds red in x, green in y and one blue slice after another."""

    def _load(self, data, size=2.0, white_point="200", path="table.exr"):
        sources = color_grade_117.shader_sources
        with mock.patch.object(sources, "source_number", return_value=size), \
                mock.patch.object(sources, "compiled_define", return_value=white_point), \
                mock.patch.object(sources, "_log") as log:
            return color_grade_117.load_table(path, lambda _path: data), log

    def test_layout(self):
        data = make_exr(4, 2, lambda x, y: {"R": x % 2, "G": y, "B": x // 2, "A": 1})
        table, log = self._load(data)
        texels = list(struct.iter_unpack("<3e", table.texels))
        self.assertEqual(texels, [(r, g, b) for b in (0, 1) for g in (0, 1) for r in (0, 1)])
        self.assertEqual((table.size, table.white_point), (2, 200.0))
        log.assert_not_called()

    def test_anything_missing_means_no_table_and_a_log_line(self):
        good = make_exr(4, 2, coordinates)
        for case in ({"data": None}, {"data": b"bad"}, {"data": good, "size": None},
                     {"data": good, "white_point": None}, {"data": good, "path": ""}):
            with self.subTest(case=sorted(case)):
                table, log = self._load(**case)
                self.assertIsNone(table)
                log.assert_called_once()

    def test_path_comes_from_the_ambient_preset(self):
        text = "<LUTTexturePath>Data\\Table.EXR</LUTTexturePath><LUTTextureTwoPath>b</LUTTextureTwoPath>"
        self.assertEqual(game_lighting._path(text, "LUTTexturePath"), "data/table.exr")
        self.assertEqual(game_lighting._path("", "LUTTexturePath"), "")


class TextureDetailTests(unittest.TestCase):
    COMMON = """
#ifdef USING_DEFERRED_SHADING
 // comment
 float mipBiasFactor = 0.5;
#else
 float mipBiasFactor = 0.8;
#endif
vec4 GetDiffuseColor(x);"""
    FILES = {
        texture_detail_117.MODEL_COMMON: COMMON,
        "data/shaders/include/body.fxh": "c = GetDiffuseColor(interface);",
        "data/shaders/fx/house.fx": '#include "../include/body.fxh"',
        "data/shaders/fx/tree.fx":
            '#define OVERRIDE_ALBEDO_MIP_BIAS_FACTOR 1.0\n#include "../include/body.fxh"',
        "data/shaders/fx/skin.fx": "const float mipBiasFactor = 0.25;",
        "data/shaders/fx/glass.fx":
            '#include "../include/model_common.fxh"\n// GetDiffuseColor(old)\nc = Sample(uv);',
    }

    def _scale(self, name, files=None):
        files = self.FILES if files is None else files
        sources = texture_detail_117.shader_sources
        with mock.patch.dict(sources._CONSTANT_CACHE, clear=True), \
                mock.patch.object(sources, "source_text",
                                  side_effect=lambda _game, path, read=None: files.get(path)):
            return texture_detail_117.colour_gradient_scale("data/shaders/fx/" + name)

    def test_factor_per_effect(self):
        for name, expected in (("house.fx", 0.5), ("tree.fx", 1.0), ("skin.fx", 0.25),
                               ("glass.fx", 1.0)):
            with self.subTest(name):
                self.assertEqual(self._scale(name), expected)

    def test_missing_sources_mean_plain_sampling(self):
        self.assertEqual(self._scale("unknown.fx"), 1.0)
        without_common = {path: text for path, text in self.FILES.items()
                          if path != texture_detail_117.MODEL_COMMON}
        self.assertEqual(self._scale("house.fx", without_common), 1.0)
        self.assertEqual(texture_detail_117.colour_gradient_scale(""), 1.0)


def _bare_renderer(**attributes):
    renderer = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
    renderer.__dict__.update(attributes)
    return renderer


class ScopeTests(unittest.TestCase):
    def test_only_anno_117_is_sampled_sharper(self):
        model = mock.Mock(material_info={0: {"shader_effect": "house.fx"}})
        for game, expected in (("117", 0.5), ("1800", 1.0), (None, 1.0)):
            with self.subTest(game=game), \
                    mock.patch.object(gl_viewer.shader_sources, "current_game",
                                      return_value=game), \
                    mock.patch.object(texture_detail_117, "colour_gradient_scale",
                                      return_value=0.5):
                self.assertEqual(_bare_renderer(model=model)._color_detail_of(0), expected)

    def test_each_game_is_graded_by_its_own_table(self):
        viewer = mock.Mock(engine_files=("117", None))
        for game in ("117", "1800"):
            light = {"game": game, "color_table": "a"}
            ready = {"_color_table": ((game, "a"), "grade")}
            self.assertEqual(_bare_renderer(**ready)._color_grade(viewer, light), "grade")
            self.assertIsNone(_bare_renderer(**ready)._color_grade(viewer, None))
            self.assertIsNone(
                _bare_renderer(face_orientation=True, **ready)._color_grade(viewer, light))

    def test_a_table_is_read_with_the_rules_of_its_own_game(self):
        import color_table_1800
        viewer = mock.Mock(engine_files=("", None))
        with mock.patch.object(color_grade_117, "load_table", return_value=None) as of_117, \
                mock.patch.object(color_table_1800, "load_table", return_value=None) as of_1800:
            renderer = _bare_renderer()
            renderer._color_grade(viewer, {"game": "117", "color_table": "a"})
            of_1800.assert_not_called()
            renderer._color_grade(viewer, {"game": "1800", "color_table": "a"})
            of_1800.assert_called_once_with("a", None)
            of_117.assert_called_once_with("a", None)


class GradePixelTests(unittest.TestCase):
    """The composite shader finds the table entry the game's formula names."""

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

    def _graded(self, color, table):
        import ctypes
        gl = self.renderer.gl
        fragment = ("\n#version 330 core\nout vec4 result;\nuniform vec3 u_color;\n"
                    + gl_color_grade.COLOR_GRADE_GLSL
                    + "void main() { result = vec4(color_grade(u_color), 1.0); }\n")
        program = self.renderer._build_program(
            gl_hdr.COMPOSITE_VERTEX_SHADER, fragment, "grade test")
        self.addCleanup(gl.glDeleteProgram, program)
        target = gl_hdr.HdrTarget(self.renderer)
        self.addCleanup(target.destroy)
        self.assertTrue(target.ensure(4, 4))
        gl.glBindFramebuffer(0x8D40, target.frame.fbo)
        gl.glViewport(0, 0, 4, 4)
        gl.glDisable(0x0B71)
        gl.glDisable(0x0BE2)
        gl.glUseProgram(program)
        locations = {name: gl.glGetUniformLocation(program, name.encode())
                     for name in gl_color_grade.UNIFORMS + ("u_color",)}
        gl.glUniform3f(locations["u_color"], *color)
        gl.glUniform1i(locations["u_graded"], int(table is not None))
        gl.glUniform1i(locations["u_grade_table"], 3)
        if table is not None:
            grade = gl_color_grade.ColorGrade(gl, table)
            self.addCleanup(grade.destroy)
            grade.bind(locations, 3)
        gl.glBindVertexArray(target.vao)
        gl.glDrawArrays(4, 0, 3)
        pixel = (ctypes.c_float * 4)()
        gl.glReadBuffer(0x8CE0)
        gl.glReadPixels(1, 1, 1, 1, 0x1908, 0x1406, pixel)
        gl.glBindFramebuffer(0x8D40, 0)
        self.assertEqual(gl.glGetError(), 0)
        return tuple(pixel[:3])

    def test_table_is_read_at_the_games_coordinates(self):
        size = 32
        texels = b"".join(struct.pack("<3e", r / size, g / size, b / size)
                          for b in range(size) for g in range(size) for r in range(size))
        table = color_grade_117.ColorTable(size, 200.0, texels)
        for color in ((0.18, 0.18, 0.18), (0.6, 0.2, 0.05), (0.02, 0.1, 0.5)):
            with self.subTest(color=color):
                for got, expected in zip(self._graded(color, table), game_coordinates(color)):
                    self.assertAlmostEqual(got, expected, delta=0.003)

    def test_without_a_table_the_colour_is_unchanged(self):
        for got, expected in zip(self._graded((0.3, 0.2, 0.1), None), (0.3, 0.2, 0.1)):
            self.assertAlmostEqual(got, expected, places=3)


def game_coordinates(color, white_point=200.0):
    """functions.fxh LinearToHDR10: Rec.709 to Rec.2020, scaled to 10000 nits, PQ curve."""
    rows = ((0.6274040, 0.3292820, 0.0433136), (0.0690970, 0.9195400, 0.0113612),
            (0.0163916, 0.0880132, 0.8955950))
    result = []
    for row in rows:
        light = sum(a * b for a, b in zip(row, color)) * white_point / 10000.0
        power = light ** 0.1593017578125
        result.append(((0.8359375 + 18.8515625 * power) / (1 + 18.6875 * power)) ** 78.84375)
    return result


if __name__ == "__main__":
    unittest.main()
