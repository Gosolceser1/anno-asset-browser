"""The bloom numbers of both games, each by its own rule."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import banding_1800
import bloom_117
import bloom_1800
import gl_bloom

SHADER_1800 = """
const float MAX_BRIGHTNESS = 8.0;
offsets[0] = float2(0.0, 0.0);                    weights[0] = 1.0;
offsets[1] = dir * (texelSize *  1.0 * scale + ht); weights[1] = 0.5;
offsets[2] = dir * (texelSize * -1.0 * scale - ht); weights[2] = 0.5;
float3 bloomFactors = float3(1, 0.5, 0.25);
float3 blurFactors  = float3(0, 0.5, 0.25);
SetPixelShader(psBlur(float2(1.0, 0.0), 1.0));
SetPixelShader(psBlur(float2(0.0, 1.0), 1.0));
SetPixelShader(psBlur(float2(1.0, 0.0), 3.0));
SetPixelShader(psBlur(float2(0.0, 1.0), 3.0));
"""
SHADER_117 = """
CONST_ARRAY_BEGIN(bloomOffsets, float2, 3)
    float2(-2, -2),
    // float2(9, 9),
    float2(0, 2),
    float2(0, 0),
CONST_ARRAY_END;
void csBloomDownscale() { float w = (i < 1) ? 0.2 : (i < 2) ? 0.3 : 0.5; }
"""


class Reader:
    """Stands in for the exe: the numbers a test gives it."""

    def __init__(self, number=2.0, whole=3, words=None):
        self.number, self.whole, self.words = number, whole, words or {}

    def rip_float(self, *_args):
        return self.number

    def immediate_float(self, *_args):
        return self.number

    def immediate(self, *_args):
        return self.whole

    def dword(self, address, _name):
        return self.words.get(address)


class Bloom1800Tests(unittest.TestCase):
    def setUp(self):
        self.enterContext(mock.patch.dict(bloom_1800.shader_sources._CACHE, clear=True))

    def bloom(self, text, power=2.0):
        with mock.patch.object(bloom_1800.engine_runtime, "open_reader", return_value=Reader(power)), \
                mock.patch.object(bloom_1800.debug_tools, "log") as log:
            return bloom_1800.of_ambient(text, lambda _path: SHADER_1800), log

    def test_bias_and_brightness_are_raised_and_the_rest_is_the_shaders(self):
        bloom, _log = self.bloom("<BloomBias>3</>\n<BloomBrightness>0.5</>\n<PostBlur>0.5</>")
        self.assertEqual((bloom.bias, bloom.brightness, bloom.post_blur), (9.0, 0.25, 0.5))
        self.assertEqual((bloom.limit, bloom.steps, bloom.weights), (8.0, (1.0,), (1.0, 0.5)))
        self.assertEqual([scale for _x, _y, scale in bloom.passes], [1.0, 1.0, 3.0, 3.0])
        self.assertEqual(bloom.factors, (0.5, 0.5, 0.25))

    def test_a_missing_number_is_reported(self):
        for text, power in (("<BloomBias>3</>", 2.0),
                            ("<BloomBias>3</><BloomBrightness>1</><PostBlur>0</>", None)):
            bloom, log = self.bloom(text, power)
            self.assertIsNone(bloom)
            self.assertEqual(log.call_args.kwargs["code"], "NF-BLOOM-1800")


class Bloom117Tests(unittest.TestCase):
    def setUp(self):
        self.enterContext(mock.patch.dict(bloom_117.shader_sources._CACHE, clear=True))

    def test_samples_come_from_the_shader_without_its_comments(self):
        self.assertEqual(bloom_117.shader_samples(SHADER_117),
                         ((-2.0, -2.0, 0.2), (0.0, 2.0, 0.3), (0.0, 0.0, 0.5)))

    def test_the_threshold_is_used_as_written(self):
        flare = object()
        with mock.patch.object(bloom_117.engine_runtime, "open_reader"), \
                mock.patch.object(bloom_117, "engine_flare", return_value=flare), \
                mock.patch.object(bloom_117, "engine_numbers", return_value={
                    "strength": 1.0, "power": 1.0, "radius": 1.0, "weight": 1.0, "dirt": 1.0,
                    "least_size": 3}):
            bloom = bloom_117.of_ambient("<BloomThreshold>4</>", lambda _path: SHADER_117)
        self.assertEqual((bloom.threshold, bloom.flare), (4.0, flare))

    def test_a_missing_number_is_reported(self):
        with mock.patch.object(bloom_117.engine_runtime, "open_reader", return_value=Reader()), \
                mock.patch.object(bloom_117.debug_tools, "log") as log:
            self.assertIsNone(bloom_117.of_ambient("<BloomThreshold>4</>", lambda _path: SHADER_117))
        self.assertEqual(log.call_args.kwargs["code"], "NF-BLOOM-117")

    def test_a_light_without_a_threshold_takes_the_engines_own(self):
        reader = Reader(number=6.0)
        with mock.patch.object(bloom_117.engine_runtime, "open_reader", return_value=reader), \
                mock.patch.object(bloom_117, "engine_flare", return_value=object()), \
                mock.patch.object(bloom_117, "engine_numbers", return_value={
                    "strength": 1.0, "power": 1.0, "radius": 1.0, "weight": 1.0, "dirt": 1.0,
                    "least_size": 3}):
            bloom = bloom_117.of_ambient("<BloomBias>9</>", lambda _path: SHADER_117)
        self.assertEqual(bloom.threshold, 6.0)

    def test_the_flares_blur_keeps_all_the_light(self):
        table = bloom_117.blur_table(6, 2.5, -0.5)
        self.assertEqual(len(table), 4)
        self.assertAlmostEqual(table[0][1] + 2 * sum(weight for _offset, weight in table[1:]), 1.0)
        self.assertTrue(1.0 < table[1][0] < 2.0 < 3.0 < table[2][0] < 4.0)

    def test_other_flags_than_the_drawn_ones_are_refused(self):
        self.assertIsNone(bloom_117.engine_flare(Reader(whole=0x10)))

    def test_levels_stop_before_a_side_gets_too_small(self):
        self.assertEqual(gl_bloom.level_sizes(64, 32, 3), [(32, 16), (16, 8), (8, 4)])
        self.assertEqual(gl_bloom.level_sizes(1, 1, 3), [(1, 1)])


class Banding1800Tests(unittest.TestCase):
    SHADER = "color.rgb += ((noise * 2 - 1) / 64.0) * color.a; // / 9.0"

    def setUp(self):
        self.enterContext(mock.patch.dict(banding_1800.shader_sources._CACHE, clear=True))

    def load(self, data, source=SHADER):
        reader = SimpleNamespace(wide_string=lambda *_args: "noise.png")
        with mock.patch.object(banding_1800.debug_tools, "log") as log:
            return banding_1800.load(lambda _path: data, reader, lambda _path: source), log

    def test_the_picture_and_the_shaders_strength(self):
        from io import BytesIO
        from PIL import Image
        image, data = Image.new("RGB", (2, 1)), BytesIO()
        image.putdata([(10, 0, 0), (200, 0, 0)])
        image.save(data, "PNG")
        noise, _log = self.load(data.getvalue())
        self.assertEqual(noise, ((2, 1), bytes((10, 200)), 1 / 64))

    def test_anything_missing_is_reported(self):
        for data, source in ((None, self.SHADER), (b"not a picture", self.SHADER), (b"x", "")):
            noise, log = self.load(data, source)
            self.assertIsNone(noise)
            self.assertEqual(log.call_args.kwargs["code"], "NF-BANDING-1800")

    def test_only_anno_1800_gets_it(self):
        import gl_banding
        gl = mock.MagicMock()
        noise = gl_banding.BandingNoise(gl)
        noise.strength = 0.5
        where = {name: name for name in gl_banding.UNIFORMS}
        for wanted, strength in ((True, 0.5), (False, 0.0)):
            noise.bind(where, 7, 10, wanted)
            gl.glUniform1f.assert_called_with("u_noise_strength", strength)
        # Anno 117 has its lens dirt on that unit.
        gl.glBindTexture.assert_called_once()

    def test_the_final_step_keeps_off_the_bone_palette(self):
        import gl_hdr
        import gl_viewer
        used = {gl_hdr.GRADE_UNIT, gl_hdr.BANDING_UNIT, *range(gl_hdr.BLOOM_UNIT, gl_hdr.BLOOM_UNIT + 3)}
        self.assertLess(max(used), gl_viewer.BONE_TEXTURE_UNIT)


class InstalledGameTests(unittest.TestCase):
    def test_every_exe_number_is_found(self):
        root = bloom_117.engine_runtime.installed_root("117")
        if not root:
            self.skipTest("Anno 117 is not installed")
        reader = bloom_117.engine_runtime.open_reader("117", root)
        numbers = bloom_117.engine_numbers(reader)
        self.assertNotIn(None, numbers.values())
        self.assertTrue(0.0 < numbers["weight"] < 1.0 and 0.0 < numbers["dirt"] <= 1.0)
        self.assertIsNotNone(bloom_117.engine_flare(reader))
        root = bloom_117.engine_runtime.installed_root("1800")
        if root:
            reader = bloom_117.engine_runtime.open_reader("1800", root)
            self.assertGreater(reader.rip_float(*bloom_1800._POWER, "BloomPower"), 1.0)


class CompositeTests(unittest.TestCase):
    def test_117_adds_bloom_after_its_colour_table_and_1800_to_the_light(self):
        import gl_hdr
        source = gl_hdr.COMPOSITE_FRAGMENT_SHADER
        self.assertIn("anno117_tonemap(color_grade(c) + bloom)", source)
        self.assertIn("anno1800_tonemap(c * (u_bloom_game == 2", source)
        # A studio world never gets a game's bloom.
        self.assertIn("display_of(scene.rgb + glow, vec3(0.0))", source)

    def test_each_game_runs_its_own_passes(self):
        done = gl_bloom.BloomPass(SimpleNamespace(gl=mock.MagicMock()))
        done.dirt = 7
        frame = SimpleNamespace(shape=(64, 32, 0))
        for bloom, name in ((SimpleNamespace(threshold=1.0), "_run_117"),
                            (SimpleNamespace(bias=1.0), "_run_1800")):
            with mock.patch.object(done, name, return_value=(1, 0, 0, 0, (1.0, 0.0, 0.0))) as run:
                done.run(bloom, frame, 1, 2, 3)
                run.assert_called_once()


if __name__ == "__main__":
    unittest.main()
