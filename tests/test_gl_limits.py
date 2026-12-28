"""Texture slots of the main shader, and the check of the card's limits.

OpenGL refuses a draw whose shader reads two kinds of texture (flat, cube,
array, shadow) from one slot. NVIDIA lets it pass, so the slots are compared
here and not by drawing.
"""
import ctypes
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_limits  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
import mesh_viewer  # noqa: E402

NEEDED = (3, 3)
FRAGMENTS = {version: gl_shader_versions.source(gl_viewer._FRAGMENT_SHADER, version)
             for version in gl_shader_versions.VERSIONS}


class FakeDriver:
    def __init__(self, version=b"4.6.0", limits=None, default=0):
        self.version, self.limits, self.default = version, limits or {}, default

    def glGetString(self, name):
        return self.version if name == gl_limits.GL_VERSION else b"Test card"

    def glGetIntegerv(self, name, pointer):
        pointer._obj.value = self.limits.get(name, self.default)


def limits(driver):
    return gl_limits.TextureLimits(driver, gl_viewer._VERTEX_SHADER,
                                   list(FRAGMENTS.values()), gl_viewer.LAST_TEXTURE_UNIT)


class Needs(unittest.TestCase):
    def test_samplers_are_read_without_comments(self):
        source = "uniform sampler2D a; // uniform sampler2D b;\n/* uniform samplerCube c; */\n" \
                 "uniform highp sampler2DShadow d;\nuniform float e;"
        self.assertEqual(gl_limits.samplers(source), {"a": "sampler2D", "d": "sampler2DShadow"})

    def test_shader_version(self):
        self.assertEqual(gl_limits.shader_version(gl_viewer._FRAGMENT_SHADER), NEEDED)

    def test_old_driver_is_named(self):
        problem = gl_limits.version_problem(FakeDriver(b"3.1.0 - Build 9.17"), NEEDED)
        self.assertIn("3.3", problem)
        self.assertIn("3.1", problem)
        self.assertIn("Test card", problem)

    def test_new_or_silent_driver_passes(self):
        for version in (b"3.3.0", b"4.6.0 NVIDIA 621.47", b"", None):
            self.assertEqual(gl_limits.version_problem(FakeDriver(version), NEEDED), "")


class Limits(unittest.TestCase):
    def test_sixteen_textures_are_too_few(self):
        few = {gl_limits.GL_MAX_TEXTURE_IMAGE_UNITS: 16}
        largest = max(len(gl_limits.samplers(text)) for text in FRAGMENTS.values())
        problem = limits(FakeDriver(limits=few, default=192)).problem()
        self.assertIn(f"{largest} textures in the main shader (it has 16)", problem)
        self.assertNotIn("slots", problem)

    def test_limits_of_current_cards_are_enough(self):
        """32 for one shader: GeForce RTX, Radeon RX, Intel Arc and UHD
        (opengl.gpuinfo.org); 48 slots: the least OpenGL 3.3 allows."""
        enough = {gl_limits.GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS: 48}
        self.assertEqual(limits(FakeDriver(limits=enough, default=32)).problem(), "")

    def test_untold_limit_is_no_problem(self):
        self.assertEqual(limits(FakeDriver()).problem(), "")


class Message(unittest.TestCase):
    def test_reason_is_shown_in_the_viewers_own_colours(self):
        """Only the first line: a driver's compile log can be pages long."""
        canvas = mock.Mock()
        canvas.winfo_width.return_value = 400
        viewer = SimpleNamespace(canvas=canvas, colors={
            name: name for name in ("bg", "panel", "fg", "soft", "accent")})
        mesh_viewer.MeshViewer._show_gl_problem(
            viewer, gl_viewer.GLUnavailable("too few textures\nlog line"))
        shown = canvas.create_text.call_args.kwargs
        self.assertIn("too few textures", shown["text"])
        self.assertNotIn("log line", shown["text"])


class Slots(unittest.TestCase):
    """The slots the driver holds for the main program."""

    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        canvas = tk.Canvas(cls.root, width=32, height=32)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        cls.renderer.gl._ext("glGetUniformiv", None, ctypes.c_uint, ctypes.c_int,
                             ctypes.POINTER(ctypes.c_int))

    @classmethod
    def tearDownClass(cls):
        cls.renderer.destroy()
        cls.root.destroy()

    def _clashes(self, program, *sources):
        """Slots of *program* that two kinds of texture share."""
        gl, kinds = self.renderer.gl, {}
        for source in sources:
            for name, kind in gl_limits.samplers(source).items():
                location = gl.glGetUniformLocation(program, name.encode())
                if location < 0:
                    continue
                unit = ctypes.c_int()
                gl.glGetUniformiv(program, location, ctypes.byref(unit))
                if unit.value:      # 0: not handed out before the first frame
                    kinds.setdefault(unit.value, {}).setdefault(kind, []).append(name)
        return {unit: found for unit, found in kinds.items() if len(found) > 1}

    def test_plant_wind_beside_the_sky(self):
        """The wind maps had the slots of the sky's cube maps (21 and 22)."""
        renderer, gl = self.renderer, self.renderer.gl
        self.addCleanup(renderer._use_version)
        for version, fragment in FRAGMENTS.items():
            with self.subTest(version):
                renderer._use_version(version)
                gl.glUniform1i(renderer.loc["u_env_diffuse"], gl_viewer.ENV_DIFFUSE_UNIT)
                gl.glUniform1i(renderer.loc["u_env_specular"], gl_viewer.ENV_SPECULAR_UNIT)
                renderer._plant_wind().bind(gl, renderer.loc, gl_viewer.GL_TEXTURE_2D,
                                            gl_viewer.GL_TEXTURE0, renderer._white)
                self.assertEqual(self._clashes(
                    renderer.program, gl_viewer._VERTEX_SHADER, fragment), {})


if __name__ == "__main__":
    unittest.main()
