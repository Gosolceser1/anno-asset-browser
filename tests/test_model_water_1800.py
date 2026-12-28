"""Anno 1800's model_water.fx: the reflection box, the detail map, the wave
gradients and the numbers read from Anno1800.exe."""
import ctypes
import math
import os
import struct
import sys
import tkinter as tk
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cfg_text  # noqa: E402
import engine_runtime  # noqa: E402
import gl_viewer  # noqa: E402
import material_params  # noqa: E402
import model_water_1800  # noqa: E402
import shader_sources  # noqa: E402
import water_gradients_1800  # noqa: E402
import water_waves  # noqa: E402

TEMPLATE = {"cUseLocalEnvironmentBox": "1", "cEnvironmentBoundingBox.x": "0.0",
            "cEnvironmentBoundingBox.y": "0.0", "cEnvironmentBoundingBox.z": "0.0",
            "cEnvironmentBoundingBox.w": "4.0", "DETAIL_MAP_ENABLED": "0",
            "cWaterDetailTex": "clear.psd", "cWaterDetailNormTex": "flat.png"}
SUN_RULE = "return -normalize(cLgtDirectionUncapped + cLgtDirection * 0.5);"
IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]


def schema():
    made = material_params.parse_fxm("")
    made.effect_templates[model_water_1800.EFFECT] = dict(TEMPLATE)
    return made


def moved(x, y, z):
    return IDENTITY[:12] + [x, y, z, 1.0]


class GameCase(unittest.TestCase):
    GAME = "1800"

    def setUp(self):
        path = model_water_1800._FUNCTIONS_WATER
        shader_sources.install({path: SUN_RULE}.get, lambda: (self.GAME, "fixture"),
                               entries={path: None}, game=self.GAME)
        self.addCleanup(shader_sources.uninstall)


class RecordTests(GameCase):
    def record(self, chunk):
        return model_water_1800.record(chunk, schema(), cfg_text.cfg_field)

    def test_the_shipped_default_is_a_box_and_no_detail(self):
        self.assertEqual(self.record("<ShaderID>7</ShaderID>"), {"box": [0.0, 0.0, 0.0, 4.0]})

    def test_the_material_sets_its_own(self):
        found = self.record(
            "<cEnvironmentBoundingBox.x>6.0</cEnvironmentBoundingBox.x>"
            "<cEnvironmentBoundingBox.z>2.444</cEnvironmentBoundingBox.z>"
            "<DETAIL_MAP_ENABLED>1</DETAIL_MAP_ENABLED>"
            "<cWaterDetailTex>algae.psd</cWaterDetailTex>")
        self.assertEqual(found, {"box": [6.0, 0.0, 2.444, 4.0], "detail": "algae.psd",
                                 "detail_normal": "flat.png"})

    def test_a_box_that_is_off_or_not_found_is_left_out(self):
        self.assertEqual(self.record("<cUseLocalEnvironmentBox>0</cUseLocalEnvironmentBox>"), {})
        self.assertEqual(model_water_1800.record(
            "<cUseLocalEnvironmentBox>1</cUseLocalEnvironmentBox>", None, cfg_text.cfg_field), {})


class OtherGameTests(GameCase):
    GAME = "117"

    def test_nothing_applies_to_anno_117(self):
        self.assertEqual(model_water_1800.record("", schema(), cfg_text.cfg_field), {})
        self.assertEqual(model_water_1800.surface(
            {"box": [0, 0, 0, 4], "boxCenter": [0, 0, 0]}, {}, 0), {})


class BoxPlaceTests(GameCase):
    def document(self):
        water = {"extras": {"annoRda": {"water": {"box": [6.0, 1.0, 2.0, 4.0]}}}}
        return {"materials": [{"name": "stone"}, water],
                "meshes": [{"primitives": [{"material": 0}, {"material": 1}]}],
                "nodes": [{"mesh": 0}, {"mesh": 0}, {"mesh": 0}]}

    def test_each_model_reflects_from_its_own_origin(self):
        document = self.document()
        model_water_1800.place_boxes(document, {0: moved(1.0, 2.0, 3.0), 1: moved(5.0, 0.0, 0.0),
                                                2: moved(1.0, 2.0, 3.0)})
        used = [document["meshes"][node["mesh"]]["primitives"][1]["material"]
                for node in document["nodes"]]
        self.assertEqual(used, [1, 2, 1])
        centers = [material["extras"]["annoRda"]["water"]["boxCenter"]
                   for material in document["materials"][1:]]
        self.assertEqual(centers, [[1.0, 2.0, 3.0], [5.0, 0.0, 0.0]])
        self.assertEqual(document["meshes"][1]["primitives"][0]["material"], 0)

    def test_the_viewer_gets_the_box_mirrored(self):
        surface = model_water_1800.surface(
            {"box": [6.0, 1.0, 2.0, 4.0], "boxCenter": [1.0, 2.0, 3.0]},
            {"water_detail": {7: object()}}, 7)
        self.assertEqual(surface, {"box": (-5.0, 3.0, 5.0, 4.0), "detail": 1})


class SunTests(GameCase):
    def test_the_highlight_leans_to_the_uncapped_sun(self):
        capped, uncapped = (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)
        sun = model_water_1800.sun_direction(capped, uncapped)
        for got, wanted in zip(sun, (2 / math.sqrt(5), 1 / math.sqrt(5), 0.0)):
            self.assertAlmostEqual(got, wanted)

    def test_without_the_shipped_rule_there_is_none(self):
        shader_sources.uninstall()
        self.assertIsNone(model_water_1800.sun_direction((0, 1, 0), (0, 1, 0)))


class ExecutableTests(unittest.TestCase):
    """Numbers at the decoded instructions of a made-up executable."""

    def reader(self, code):
        class Executable:
            path = "Anno1800.exe"

            def read(self, address, length):
                for start, data in code.items():
                    if start <= address and address + length <= start + len(data):
                        return data[address - start:address - start + length], "test"
                return None, "outside"

            def float(self, address):
                data, where = self.read(address, 4)
                return (struct.unpack("<f", data)[0] if data else None), where

        return engine_runtime.EngineConstantReader(Executable(), "1800")

    def code(self):
        lea, divisor = water_waves._PATHS_1800["foam"], water_waves._CLOCK_DIVISOR[0]
        path = "data/foam.psd".encode("utf-16-le")
        return {lea: bytes.fromhex("488d15") + struct.pack("<i", 0x100),
                lea + 7 + 0x100: path.ljust(600, b"\0"),
                divisor: bytes.fromhex("f30f5e05") + struct.pack("<i", 0x100)
                         + bytes.fromhex("f30f5905") + struct.pack("<i", 0x200),
                divisor + 8 + 0x100: struct.pack("<f", 500.0),
                divisor + 16 + 0x200: struct.pack("<f", 0.25),
                water_waves._GRADIENT_MIPS[0]: bytes.fromhex("83c803")}

    def test_paths_clock_and_levels_are_read(self):
        with mock.patch.object(water_waves, "_reader", return_value=self.reader(self.code())):
            self.assertEqual(water_waves.engine_water_file("1800", "foam"), "data/foam.psd")
            self.assertEqual(water_waves.wave_clock("1800"), water_waves.WaveClock(0.5, 3))

    def test_another_instruction_is_not_found(self):
        code = {address: b"\x90" * len(data) for address, data in self.code().items()}
        with mock.patch.object(water_waves, "_reader", return_value=self.reader(code)):
            self.assertEqual(water_waves.engine_water_file("1800", "foam"), "")
            self.assertIsNone(water_waves.wave_clock("1800"))

    def test_the_installed_game_has_every_instruction(self):
        if not engine_runtime.installed_root("1800"):
            self.skipTest("Anno 1800 is not installed")
        for role in water_waves._PATHS_1800:
            self.assertRegex(water_waves.engine_water_file("1800", role), r"^data/.+\.\w+$")
        self.assertIsNotNone(water_waves.wave_clock("1800"))

    def test_anno_117_reads_nothing_here(self):
        with mock.patch.object(water_waves, "_reader", side_effect=AssertionError):
            self.assertIsNone(water_waves.wave_clock("117"))
            self.assertTrue(water_waves.engine_water_file("117", "foam"))
            self.assertEqual(water_waves.engine_water_file("117", "waves"), "")


class GradientPassTests(unittest.TestCase):
    """The drawn slopes against the shader's formula, worked out here."""
    SIZE, SLICES = 8, 4
    CLOCK = water_waves.WaveClock(rate=0.1, mips=3)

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
        cls.addClassCleanup(cls.root.destroy)
        cls.addClassCleanup(cls.renderer.destroy)

    def height(self, x, y, z):
        return math.sin((x % self.SIZE) * 1.3 + (y % self.SIZE) * 0.7 + (z % self.SLICES) * 2.1)

    def gradients(self):
        gl, size, slices = self.renderer.gl, self.SIZE, self.SLICES
        data = (ctypes.c_float * (size * size * slices * 4))(*(
            self.height(x, y, z) for z in range(slices) for y in range(size)
            for x in range(size) for _channel in range(4)))
        texture = ctypes.c_uint()
        gl.glGenTextures(1, ctypes.byref(texture))
        kind = water_gradients_1800.GL_TEXTURE_2D_ARRAY
        gl.glBindTexture(kind, texture.value)
        gl.glTexImage3D(kind, 0, 0x822E, size, size, slices, 0, 0x1908, 0x1406, data)
        for name in (0x2800, 0x2801):
            gl.glTexParameteri(kind, name, 0x2600)
        made = water_gradients_1800.GradientPass(self.renderer, texture.value, (size, size),
                                                 self.CLOCK)
        self.addCleanup(made.destroy)
        return made

    def level(self, gradients, level=0):
        gl, size = self.renderer.gl, self.SIZE >> level
        frame = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(frame))
        gl.glBindFramebuffer(0x8D40, frame.value)
        gl.glFramebufferTextureLayer(0x8D40, 0x8CE0, gradients.texture, level, 0)
        pixels = (ctypes.c_float * (size * size * 4))()
        gl.glReadPixels(0, 0, size, size, 0x1908, 0x1406, pixels)
        gl.glBindFramebuffer(0x8D40, 0)
        gl.glDeleteFramebuffers(1, ctypes.byref(frame))
        return {(at % size, at // size): (pixels[at * 4], pixels[at * 4 + 1])
                for at in range(size * size)}

    def wanted(self, seconds):
        at = (seconds * self.CLOCK.rate) % 1.0 * self.SLICES - 0.5
        low = math.floor(at)

        def height(x, y):
            return (self.height(x, y, low) * (1 - at + low)
                    + self.height(x, y, low + 1) * (at - low))
        return {(x, y): (height(x - 1, y) - height(x + 1, y), height(x, y - 1) - height(x, y + 1))
                for x in range(self.SIZE) for y in range(self.SIZE)}

    def test_the_slopes_follow_the_clock_and_wrap(self):
        gradients = self.gradients()
        for seconds in (0.0, 3.0, 9.9, 23.4):
            with self.subTest(seconds=seconds):
                self.assertTrue(gradients.update(seconds))
                drawn = self.level(gradients)
                for texel, pair in self.wanted(seconds).items():
                    for ours, theirs in zip(drawn[texel], pair, strict=True):
                        self.assertAlmostEqual(ours, theirs, delta=2e-3)

    def test_smaller_levels_are_means(self):
        gradients = self.gradients()
        self.assertTrue(gradients.update(1.0))
        above, here = self.level(gradients), self.level(gradients, 1)
        for (x, y), pair in here.items():
            for channel, value in enumerate(pair):
                mean = sum(above[2 * x + dx, 2 * y + dy][channel]
                           for dx in (0, 1) for dy in (0, 1)) / 4
                self.assertAlmostEqual(value, mean, delta=1e-3)

    def test_a_refused_shader_leaves_no_waves(self):
        gradients = self.gradients()
        with mock.patch.object(self.renderer, "_build_program", side_effect=RuntimeError("no")):
            self.assertEqual(gradients.update(0.0), 0)
        self.assertTrue(gradients.failed)
        self.assertEqual(gradients.update(1.0), 0)


if __name__ == "__main__":
    unittest.main()
