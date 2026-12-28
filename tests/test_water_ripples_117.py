"""Anno 117's ripples come from its ocean simulation (ocean_simulation.fx).

The viewer took them from ``waves_small_y.dds``, which made still bath water
look like crumpled foil.
"""
import cmath
import ctypes
import math
import os
import re
import struct
import sys
import tempfile
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import engine_runtime  # noqa: E402
import exe_instructions  # noqa: E402
import gl_viewer  # noqa: E402
import shader_sources  # noqa: E402
import water_ripples_117  # noqa: E402
import wave_settings_117  # noqa: E402

AMBIENT = "data/base/config/engine/ambientsettings/amb_celtic_01.xml"
WATER = (b"<WaveSeed>1</>\r\n<Water><CoastalWaveFetch>16000</>\r\n<CoastalWaveWindSpeed>2</>\r\n"
         b"<CoastalWaveChoppiness>1</>\r\n<CoastalWaveDirectionality>0.819</>\r\n"
         b"<CoastalWaveOceanDepth>100</>\r\n<OffshoreWaveFetch>120000</>\r\n<WaveSeed>51</>\r\n</>")
# The numbers of the shipped shaders, as read on 2026-12-22.
NUMBERS = {
    "gamma": 3.3, "sigma_below": 0.07, "sigma_above": 0.09, "gravity": 9.81,
    "peak_falloff": -1.25, "shallow_end": 1.0, "shallow_divisor": 2.0, "deep_start": 2.0,
    "deep_curve": 0.5, "deep_centre": 2.0, "spread_low_end": 0.95, "spread_low_scale": 2.61,
    "spread_low_power": 1.3, "spread_mid_end": 1.6, "spread_mid_scale": 2.28,
    "spread_mid_power": -1.3, "spread_high_base": 10, "spread_high_offset": -0.4,
    "spread_high_scale": 0.8393, "spread_high_decay": -0.567, "spread_share": 0.5,
    "alpha_scale": 0.076, "alpha_power": 0.22, "peak_scale": 22.0, "peak_power": 0.33,
    "energy_scale": 2.0, "difference_span": 2.0, "tea_delta": 0x9E3779B9,
    "tea_key0": 0xA341316C, "tea_key1": 0xC8013EA4, "tea_key2": 0xAD90777D,
    "tea_key3": 0x7E95761E, "tea_left": 4, "tea_right": 5, "gauss_floor": 0.000001,
    "gauss_scale": -2, "meters_per_unit": 4.0, "ior_air": 1.0, "ior_water": 1.333,
    "caustic_step": 0.5, "caustic_base": 0.3, "caustic_share": 0.7, "caustic_top": 1.5,
    "caustic_power": 1.5}
# Spelled as shipped where comments, braces and line breaks are in the way.
SHIPPED = {
    "directional spread": ("""
	if (frac < 0.95)
	{
		beta = 2.61 * pow(frac, 1.3);
	}
	else if (frac < 1.6)
	{
		beta = 2.28 * pow(frac, -1.3);
	}
	else
	{
		beta = pow(10, -0.4 + 0.8393 * exp(-0.567 * log(frac * frac)));
	}""", "spread_low_end"),
    "random numbers": ("""
uint TeaRand(uint v0, uint v1)
{
	const uint delta = 0x9e3779b9;
	const uint k[4]  = { 0xa341316c, 0xc8013ea4, 0xad90777d, 0x7e95761e };

	//STATIC_LOOP_HINT
	//for (uint i = 0; i < 1; ++i)
	//{
		v0 += ((v1 << 4) + k[0]) ^ (v1 + delta) ^ ((v1 >> 5) + k[1]);""", "tea_delta"),
    "floor": ("	if (u1 < 0.000001/*1e-6f*/) \n	{", "gauss_floor"),
}


def settings(size=16, **changed):
    values = {"size": size, "mips": 3, "patch": 31.0, "min_k": 1.19, "max_k": 3.4028234663852886e38,
              "band": 3, "start_seconds": 0.0, "wind": (0.6, 0.8), "fetch": 16000.0,
              "wind_speed": 2.0, "directionality": 0.819, "ocean_depth": 100.0, "seed": 51,
              "numbers": NUMBERS}
    return wave_settings_117.WaveSettings(**(values | changed))


def shipped_sources(numbers):
    """Shader path -> text holding every statement that is read."""
    sources = {}
    for path, statement in wave_settings_117._STATEMENTS:
        text = re.sub(r"@(\w+)", lambda name: str(numbers[name.group(1)]), statement)
        sources[path] = sources.get(path, "") + text + "\n"
    return sources


class SlowOcean:
    """ocean_simulation.fx written out as sums, with the numbers typed in."""

    def __init__(self, wave):
        self.wave, self.n = wave, wave.size
        self.h0, self.speed = {}, {}
        for x in range(self.n):
            for y in range(self.n):
                self._start(x, y)

    def random(self, x, y):
        mask = 0xFFFFFFFF

        def tea(a, b):
            a = (a + (((b << 4) + 0xA341316C & mask) ^ (b + 0x9E3779B9 & mask)
                      ^ ((b >> 5) + 0xC8013EA4 & mask))) & mask
            return (b + (((a << 4) + 0xAD90777D & mask) ^ (a + 0x9E3779B9 & mask)
                         ^ ((a >> 5) + 0x7E95761E & mask))) & mask
        first, second = (tea(*pair) % self.wave.seed / self.wave.seed for pair in ((x, y), (y, x)))
        return math.sqrt(-2.0 * math.log(max(first, 1e-6))) * math.cos(math.tau * second)

    def _start(self, x, y):
        wave, g = self.wave, 9.81
        step = math.tau / wave.patch
        kx, ky = (x - self.n / 2) * step, (y - self.n / 2) * step
        k = math.hypot(kx, ky)
        w = self.speed[x, y] = math.sqrt(g * k)
        self.h0[x, y] = 0j
        if not w or not wave.min_k <= k <= wave.max_k:
            return
        u, fetch = wave.wind_speed, wave.fetch
        peak = 22.0 * (g * g / (u * fetch)) ** 0.33
        sigma = 0.07 if w <= peak else 0.09
        height = (0.076 * (u * u / (fetch * g)) ** 0.22 * g * g / w ** 5
                  * math.exp(-1.25 * (peak / w) ** 4)
                  * 3.3 ** math.exp(-(w - peak) ** 2 / (2 * sigma ** 2 * peak ** 2)))
        deep = w * math.sqrt(wave.ocean_depth / g)
        height *= deep ** 2 / 2 if deep <= 1 else 1 - (2 - deep) ** 2 / 2 if deep < 2 else 1
        ratio = w / peak
        beta = (2.61 * ratio ** 1.3 if ratio < 0.95 else 2.28 * ratio ** -1.3 if ratio < 1.6
                else 10 ** (-0.4 + 0.8393 * math.exp(-0.567 * math.log(ratio ** 2))))
        turn = math.remainder(math.atan2(ky, kx) - math.atan2(*wave.wind), math.tau)
        narrow = 0.5 * beta / math.cosh(beta * turn) ** 2 / math.tanh(beta * math.pi)
        spread = (1 - wave.directionality) / math.tau + wave.directionality * narrow
        size = math.sqrt(2 * height * g / (2 * w) / k * spread) * step
        self.h0[x, y] = (self.random(x, y) * size
                         * cmath.exp(1j * math.tau * self.random(wave.band, y)))

    def slopes(self, seconds):
        """{(x, y): (slope along x, slope along y)} of every texel."""
        n, half = self.n, self.n // 2
        waves = {}
        for x in range(n):
            for y in range(n):
                turn = cmath.exp(1j * self.speed[x, y] * seconds)
                waves[x, y] = (self.h0[y, x] * turn
                               + self.h0[n - 1 - y, n - 1 - x] * turn.conjugate())
        height = {(px, py): sum(value * cmath.exp(-2j * math.pi * (
            (x - half) * px + (y - half) * py) / n) for (x, y), value in waves.items() if value).real
                  for px in range(n) for py in range(n)}
        span = 2 * self.wave.patch / n
        return {(x, y): ((height[(x - 1) % n, y] - height[(x + 1) % n, y]) / span,
                         (height[x, (y - 1) % n] - height[x, (y + 1) % n]) / span)
                for x in range(n) for y in range(n)}


class WaveSettingTests(unittest.TestCase):
    def setUp(self):
        saved = dict(shader_sources._SOURCE)
        self.addCleanup(lambda: (shader_sources.uninstall(),
                                 shader_sources._SOURCE.update(saved)))

    def open_sources(self, sources):
        shader_sources.install(lambda path: sources.get(path, ""), key="ripples", game="117")

    def test_the_sea_state_is_the_regions_coastal_water(self):
        sea = wave_settings_117._sea_state({AMBIENT: WATER}.get, AMBIENT)
        self.assertEqual(sea, {"fetch": 16000.0, "wind_speed": 2.0, "directionality": 0.819,
                               "ocean_depth": 100.0, "seed": 51})

    def test_a_missing_field_or_file_is_not_found(self):
        without = WATER.replace(b"CoastalWaveFetch", b"Other")
        self.assertIsNone(wave_settings_117._sea_state({AMBIENT: without}.get, AMBIENT))
        self.assertIsNone(wave_settings_117._sea_state({}.get, AMBIENT))
        self.assertIsNone(wave_settings_117._sea_state({}.get, None))

    def test_every_shader_number_is_read(self):
        wanted = {name: number + index if isinstance(number, int) else number + index / 8
                  for index, (name, number) in enumerate(NUMBERS.items())}
        self.open_sources(shipped_sources(wanted))
        found = wave_settings_117._shader_numbers()
        self.assertEqual(found.keys(), NUMBERS.keys())
        for name, number in wanted.items():
            self.assertAlmostEqual(found[name], number, places=9, msg=name)

    def test_statements_are_found_as_they_are_shipped(self):
        for label, (text, first) in SHIPPED.items():
            path, statement = next(item for item in wave_settings_117._STATEMENTS
                                   if "@" + first + " " in item[1] or "@" + first + ")" in item[1]
                                   or "@" + first + ";" in item[1])
            pattern, names = wave_settings_117._statement_pattern(statement)
            match = re.search(pattern, shader_sources.strip_comments(text))
            with self.subTest(label):
                self.assertIsNotNone(match)
                for name, raw in zip(names, match.groups(), strict=True):
                    self.assertEqual(wave_settings_117._parse_number(raw), NUMBERS[name])

    def test_a_changed_formula_is_not_found(self):
        sources = shipped_sources(NUMBERS)
        path = wave_settings_117._SIMULATION
        sources[path] = sources[path].replace("* pow(gamma, r)", "* pow(gamma, 2 * r)")
        self.open_sources(sources)
        self.assertIsNone(wave_settings_117._shader_numbers())

    def executable(self, codes, base=0x140001000):
        """A stand-in for GameExecutable whose one code section holds *codes*."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = os.path.join(folder.name, "game.exe")
        body = b"\xcc" * 7 + b"\xcc".join(codes)
        with open(path, "wb") as file:
            file.write(body)
        section = SimpleNamespace(virtual_address=base, raw_offset=0, raw_size=len(body))
        return SimpleNamespace(path=path, sections=(section,), is_executable=lambda _at: True,
                               read=lambda _at, _size: (None, "elsewhere"))

    def operands(self, executable, wanted):
        return exe_instructions.operands(executable, "band", wanted, wave_settings_117._not_found)

    def test_engine_numbers_are_found_by_their_instruction(self):
        band = wave_settings_117._INSTRUCTIONS["band"]
        code = bytearray.fromhex(band.code.replace("?", "0"))
        struct.pack_into("<f", code, 2, 32.0)
        struct.pack_into("<f", code, 9, 1.5)
        struct.pack_into("<f", code, 16, 8.0)
        once = self.executable([bytes(code)])
        self.assertEqual(self.operands(once, band), (32.0, 1.5, 8.0))
        for codes in ([], [bytes(code)] * 2):
            self.assertIsNone(self.operands(self.executable(codes), band))

    def test_the_installed_game_has_every_instruction(self):
        root = engine_runtime.installed_root("117")
        if not engine_runtime.executable_path("117", root):
            self.skipTest("Anno 117 is not installed")
        engine = wave_settings_117._engine_numbers(None)
        self.assertEqual(engine["size"], (256,))
        self.assertEqual(engine["mips"], (6,))
        self.assertEqual(engine["start"], (200.0,))
        self.assertAlmostEqual(engine["band"][1], 1.19, places=6)

    def test_caustic_numbers(self):
        caustics = settings(size=256).caustics()
        self.assertAlmostEqual(caustics.tiles_per_unit, 4.0 / 31.0)
        self.assertAlmostEqual(caustics.step, 0.5 * 31.0 / (256 * 4.0))
        self.assertAlmostEqual(caustics.refraction, 1.0 / 1.333)
        self.assertEqual(caustics[3:], (0.3, 0.7, 1.5, 1.5))

    def test_anno_1800_gets_nothing(self):
        def read(path):
            raise AssertionError(f"{path} was read")
        with mock.patch.object(wave_settings_117, "_engine_numbers", side_effect=AssertionError):
            self.assertIsNone(wave_settings_117.load("1800", read, AMBIENT))
            self.assertIsNone(water_ripples_117.open_ripples(None, ("1800", read), {"path": AMBIENT}))
        self.assertIsNone(water_ripples_117.open_ripples(None, None, None))

    def test_a_number_not_found_gives_no_ripples(self):
        self.open_sources({})
        with mock.patch.object(wave_settings_117, "_engine_numbers", return_value=None):
            self.assertIsNone(water_ripples_117.open_ripples(
                None, ("117", {AMBIENT: WATER}.get), {"path": AMBIENT}))


class RippleDrawingTests(unittest.TestCase):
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

    def ripples(self, wave):
        made = water_ripples_117.RipplePass(self.renderer, wave)
        self.addCleanup(made.destroy)
        return made

    def level(self, ripples, level=0):
        """{(x, y): (red, green)} of a mip of the ripple texture."""
        gl, size = self.renderer.gl, ripples.settings.size >> level
        frame = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(frame))
        gl.glBindFramebuffer(0x8D40, frame.value)
        gl.glFramebufferTextureLayer(0x8D40, 0x8CE0, ripples.texture, level, 0)
        pixels = (ctypes.c_float * (size * size * 4))()
        gl.glReadPixels(0, 0, size, size, 0x1908, 0x1406, pixels)
        gl.glBindFramebuffer(0x8D40, 0)
        gl.glDeleteFramebuffers(1, ctypes.byref(frame))
        return {(at % size, at // size): (pixels[at * 4], pixels[at * 4 + 1])
                for at in range(size * size)}

    def test_the_slopes_are_those_of_the_sums(self):
        for wave in (settings(), settings(size=32, wind=(1.0, 0.0), wind_speed=1.0,
                                          directionality=0.441, seed=35)):
            ocean, ripples = SlowOcean(wave), self.ripples(wave)
            for seconds in (0.0, 1.75):
                with self.subTest(size=wave.size, seconds=seconds):
                    self.assertTrue(ripples.update(seconds))
                    drawn, wanted = self.level(ripples), ocean.slopes(seconds)
                    largest = max(abs(value) for pair in wanted.values() for value in pair)
                    self.assertGreater(largest, 0.005)
                    for texel, pair in wanted.items():
                        for ours, theirs in zip(drawn[texel], pair, strict=True):
                            self.assertAlmostEqual(ours, theirs, delta=largest * 0.02)

    def test_each_mip_is_the_mean_of_four_texels(self):
        ripples = self.ripples(settings())
        self.assertTrue(ripples.update(0.5))
        for level in (1, 2):
            above, here = self.level(ripples, level - 1), self.level(ripples, level)
            for (x, y), pair in here.items():
                for channel, value in enumerate(pair):
                    mean = sum(above[2 * x + dx, 2 * y + dy][channel]
                               for dx in (0, 1) for dy in (0, 1)) / 4
                    self.assertAlmostEqual(value, mean, delta=2e-5)

    def test_the_state_of_the_frame_is_kept(self):
        gl = self.renderer.gl
        names = {"program": (0x8B8D, 1), "vertex array": (0x85B5, 1), "unit": (0x84E0, 1),
                 "frame": (0x8CA6, 1), "read frame": (0x8CAA, 1), "viewport": (0x0BA2, 4),
                 "polygon mode": (0x0B40, 1), "blend": (0x0BE2, 1), "depth test": (0x0B71, 1),
                 "cull face": (0x0B44, 1), "scissor": (0x0C11, 1), "texture": (0x8069, 1),
                 "array": (0x8C1D, 1)}

        def state():
            found = {}
            for name, (number, count) in names.items():
                values = (ctypes.c_int * 4)()
                gl.glGetIntegerv(number, values)
                found[name] = list(values)[:count]
            return found
        gl.glUseProgram(self.renderer.program)
        gl.glBindVertexArray(self.renderer.vao)
        gl.glEnable(0x0BE2)
        gl.glEnable(0x0B71)
        gl.glPolygonMode(0x0408, 0x1B01)
        gl.glViewport(1, 2, 3, 4)
        gl.glActiveTexture(0x84C0)
        gl.glBindTexture(0x0DE1, self.renderer._white)
        self.addCleanup(gl.glDisable, 0x0BE2)
        self.addCleanup(gl.glPolygonMode, 0x0408, 0x1B02)
        for unit in (0, 5):
            gl.glActiveTexture(0x84C0 + unit)
            before = state()
            ripples = self.ripples(settings())
            self.assertTrue(ripples.update(0.0))
            self.assertTrue(ripples.update(1.0))
            self.assertEqual(state(), before)
        self.assertEqual(gl.glGetError(), 0)

    def test_a_grid_without_an_fft_draws_nothing(self):
        ripples = self.ripples(settings(size=24))
        self.assertEqual(ripples.update(0.0), 0)
        self.assertTrue(ripples.failed)


if __name__ == "__main__":
    unittest.main()
