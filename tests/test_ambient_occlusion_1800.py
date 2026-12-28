"""Anno 1800 ambient occlusion: numbers, taking part, and the shader's GLSL form."""
import math
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import ambient_occlusion_1800 as occlusion  # noqa: E402
import gl_uniforms  # noqa: E402
import occlusion_numbers  # noqa: E402
import shader_sources  # noqa: E402
import ssao_shader_1800  # noqa: E402

COUNTS = {"rows": 16, "seed": 0x17317, "multiplier": 214013, "increment": 2531011,
          "shift": 16, "mask": 0x7FFF, "directions": 8}
EFFECT = """
#include "../include/global.fxh"
[numthreads(X, Y, 1)]
void csAOBlurY(uint3 dtID : SV_DispatchThreadID)
{
    cOutAOZTex[dtID.xy] = float2(Weight(1), 0);
}
[numthreads(X, Y, 1)]
void csAOCompute(uint3 dtID : SV_DispatchThreadID)
{
    uint offset = dtID.x & 3;
    cOutQuarterSizeAOTex[uint3(dtID.xy, 0)] = Weight(2);
}
float Weight(float r)
{
    float2 aoz = SAMPLETEXTURE2D_LOD(cAOZTex, cPointClampSampler, r * cOffset, 0);
    return ((float)KERNEL_RADIUS + aoz.x);
}
technique AO { pass p0 { SetComputeShader(csAOCompute()); } }
"""
CONSTANTS = """
shared cbuffer cbSSAOGlobal { float2 cInvFullRes; float cNDotVBias; }
shared root_descriptor12 cbuffer cbSSAOPerDraw { float4 cJitter; float2 cOffset; float cSliceIndex; }
"""
FUNCTIONS = "float2 RotateVec2D(float2 v, float2 r)\n{\n    return v;\n}\n"
DEFINES = "#define PI\t\t3.14159\n"


def rules(**changes):
    values = dict(
        settings={"radius": 2.0, "bias": 0.2, "power": 2.0, "sharpness": 3.0,
                  "near_sharpness": 10.0, "near_depth": 0.0, "far_depth": 0.2,
                  "small_scale": 1.0, "large_scale": 1.0, "foreground": 0.05,
                  "background": 0.35, "camera_near": 0.5},
        literals={"one": 1.0, "four": 4.0, "minus_one": -1.0, "epsilon": 1e-6, "half": 0.5,
                  "minus_two": -2.0, "radius_scale": 0.25, "fifth": 0.2, "two_fifths": 0.4,
                  "power_max": 6.0, "near_depth_scale": 0.05, "large_factor": 0.6,
                  "two_pi": 2 * math.pi},
        directions=8, steps=4, kernel=4, adaptive=True, jitter=(), camera_far=750.0,
        model_ids=frozenset({8, 18, 19}), prop_types=frozenset({"plant", "decal detail"}),
        skip_flag=1 << 22, prop_cutoff=0.95)
    values.update(changes)
    return occlusion.OcclusionRules(**values)


class ConstantsTests(unittest.TestCase):
    def constants(self, **changes):
        zoom = 1.0 / math.tan(0.275)
        return rules(**changes).constants(1920, 1080, zoom / (16 / 9), zoom, 0.5, 750.0)

    def test_the_buffer_the_exe_writes(self):
        found = self.constants()
        for name, value in {"cRadiusToScreen": 956.942, "cForegroundRadiusPixels": 127.592,
                            "cBackgroundRadiusPixels": 9.1137, "cNegInvRadius2": -4.0,
                            "cSmallScaleAOFac": 2.5, "cLargeScaleAOFac": 0.75,
                            "cBlurSharpnessNear": 120.0, "cBlurSharpnessFarDepth": 30.48,
                            }.items():
            self.assertAlmostEqual(found[name], value, 2, name)

    def test_without_adaptive_sampling_the_radius_halves(self):
        found = self.constants(adaptive=False)
        self.assertAlmostEqual(found["cNegInvRadius2"], -16.0)
        self.assertAlmostEqual(found["cSmallScaleAOFac"], 1.5)

    def test_the_jitter_of_the_c_runtime(self):
        rows = occlusion_numbers.jitter(COUNTS, 6.2831855, 32767.0)
        self.assertEqual(len(rows), 16)
        for value, expected in zip(rows[0], (0.93304914, 0.35974899, 0.36405531, 0.37156284)):
            self.assertAlmostEqual(value, expected, 6)
        self.assertAlmostEqual(rows[15][2], 0.51576281, 6)

    def test_an_unreadable_exe_gives_no_rules(self):
        reader = mock.Mock(executable=None)
        for name in ("immediate", "immediate_float", "rip_float"):
            getattr(reader, name).return_value = None
        with mock.patch.object(shader_sources, "source_number", return_value=0.95):
            self.assertIsNone(occlusion._read_rules(reader))


class PartsTests(unittest.TestCase):
    def setUp(self):
        texts = {"wild.cfg": "<RenderPropertyFlags>4194304</RenderPropertyFlags>",
                 "house.cfg": "<RenderPropertyFlags>134349312</RenderPropertyFlags>"}
        for name, stub in (("source_text", lambda _game, path: texts.get(path)),
                           ("effect_defines", lambda _game, effect: {
                               "model_pbr.fx": set(),
                               "prop_plant.fx": {"DISABLE_SSAO_SAMPLING"}}.get(effect))):
            patch = mock.patch.object(shader_sources, name, stub)
            patch.start()
            self.addCleanup(patch.stop)

    def test_who_casts(self):
        for expected, info in (
                (True, {"shader_id": 8, "cfg_path": "house.cfg"}),
                (False, {"shader_id": 8, "cfg_path": "wild.cfg"}),
                (False, {"shader_id": 2}),
                (True, {"shader_id": 1, "terrain_decal": True}),
                (True, {"shader_id": -1, "prop_type": "Plant"}),
                (False, {"shader_id": -1, "prop_type": "SimplePBR"}),
                (True, {"shader_id": -1, "prop_type": "SimplePBR", "force_z_pre_pass": True})):
            with self.subTest(info=info):
                self.assertEqual(rules().casts(info), expected)

    def test_who_receives(self):
        for expected, info in (
                (True, {"shader_effect": "model_pbr.fx", "cfg_path": "house.cfg"}),
                (False, {"shader_effect": "model_pbr.fx", "cfg_path": "wild.cfg"}),
                (False, {"shader_effect": "prop_plant.fx", "prop_type": "Plant"}),
                (False, {"shader_effect": "unread.fx"}), (False, {})):
            with self.subTest(info=info):
                self.assertEqual(rules().receives(info), expected)

    def test_forced_props_use_their_own_alpha_limit(self):
        self.assertEqual(rules().cutoff({"prop_type": "SimplePBR"}, 0.3), 0.95)
        self.assertEqual(rules().cutoff({"prop_type": "Plant"}, 0.3), 0.3)
        self.assertEqual(rules().cutoff({}, 0.3), 0.3)


class LocationsTests(unittest.TestCase):
    def test_get_asks_for_a_name_it_has_not_seen(self):
        """The wind binders look names up with get(name, -1)."""
        gl = mock.Mock()
        gl.glGetUniformLocation.return_value = 7
        locations = gl_uniforms.Locations(gl, 3)
        self.assertEqual(locations.get("u_wind_on", -1), 7)
        self.assertEqual(locations["u_wind_on"], 7)
        gl.glGetUniformLocation.assert_called_once_with(3, b"u_wind_on")


class ShaderTests(unittest.TestCase):
    def source(self, entry, texts=None):
        texts = texts or {
            ssao_shader_1800.EFFECT: EFFECT, ssao_shader_1800.CONSTANTS: CONSTANTS,
            ssao_shader_1800.FUNCTIONS: FUNCTIONS,
            "data/shaders/include/defines.fxh": DEFINES}
        shader_sources._CACHE.clear()
        shader_sources._CONSTANT_CACHE.clear()
        self.addCleanup(shader_sources._CACHE.clear)
        self.addCleanup(shader_sources._CONSTANT_CACHE.clear)
        with mock.patch.object(shader_sources, "source_text",
                               lambda _game, path, read=None: texts.get(path)):
            return ssao_shader_1800.fragment_source(entry, {"SLICES": 16})

    def test_the_games_text_is_respelled(self):
        text = self.source("csAOCompute")
        self.assertTrue(text.startswith("#version 400"))
        self.assertIn("frag = Weight(2);", text)
        self.assertIn("dtID.x & 3u", text)
        self.assertIn("nearest(cAOZTex, r * cOffset).xy;", text)
        self.assertIn("float(KERNEL_RADIUS)", text)
        self.assertIn("uniform vec2 cInvFullRes;", text)
        self.assertNotIn("SV_DispatchThreadID", text)
        self.assertNotIn("csAOBlurY", text)
        self.assertNotIn("#include", text)

    def test_a_parallel_view_keeps_its_size_with_the_distance(self):
        steps = {
            "csLinearizeDepth":
                ("frag = 1.0 / (depth * cLinearizeDepth0 + cLinearizeDepth1);",
                 "frag = (depth * cLinearizeDepth0 + cLinearizeDepth1);"),
            "csAOCompute":
                ("x = cRadiusToScreen / depthVS; return vec3((cUVToView0 * uv + cUVToView1) * depthVS, depthVS);",
                 "x = cRadiusToScreen / u_eye_distance; return vec3("
                 "(cUVToView0 * uv + cUVToView1) * u_eye_distance, depthVS);"),
            "csAOBlurX": ("same", "same")}
        for entry, (shipped, expected) in steps.items():
            with mock.patch.object(ssao_shader_1800.ssao_glsl, "fragment_source",
                                   return_value=shipped):
                self.assertEqual(ssao_shader_1800.fragment_source(entry, {}), shipped)
                self.assertEqual(ssao_shader_1800.fragment_source(entry, {}, True), expected)
        with mock.patch.object(ssao_shader_1800.ssao_glsl, "fragment_source",
                               return_value="another text"):
            self.assertIsNone(ssao_shader_1800.fragment_source("csAOCompute", {}, True))

    def test_a_missing_shader_gives_none(self):
        self.assertIsNone(self.source("csAOCompute", {"x": ""}))


if __name__ == "__main__":
    unittest.main()
