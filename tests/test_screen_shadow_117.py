"""Anno 117's contact shadows: numbers, who takes them, and the shader's GLSL form."""
import pathlib
import sys
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import engine_runtime  # noqa: E402
import gbuffer_effects_117 as gbuffer  # noqa: E402
import gl_screen_shadow_117 as gl_pass  # noqa: E402
import gl_viewer  # noqa: E402
import hlsl_glsl  # noqa: E402
import screen_shadow_117 as shadows  # noqa: E402
import shader_sources  # noqa: E402

RULES = shadows.ContactShadowRules(0.5, 0.25, 0.04, 5, 140.0, 200.0, 0.0, 0)
EFFECT = """
shared root_constant cbuffer cbScreenSpaceShadows
{
	float cObjectThickness;
	uint  cMaxSteps;
};
float ScreenFade(in float2 uv) { const float2 a = abs(uv); return a.x; }
float ComputeOcclusion(in uint2 texel, in uint2 dims, uint sample)
{
	const float depth = LOADDEPTH(cDepthBuffer, texel); // depth
	float4 posVS = mul(float4(depth, 0, 0, 1), cCameraBuffer[CAMERA_JITTERED].MtxProjInv);
	const float noise = InterleavedGradientNoise((int)texel.x, (int)texel.y, cFrameCounter);
	if (any(posVS.xy < 0.0)) { }
	float2 uv = posVS.xy;
	if (any(uv < 0.0) || any(uv > 1.0)) { return 0.0; }
	return SAMPLETEXTURE2D_LOD(cDepthBuffer, cLinearClampSampler, uv, 0);
}
[numthreads(SSS_THREAD_GROUPS_X, SSS_THREAD_GROUPS_Y, 1)]
void csScreenSpaceShadows(uint3 dtID : SV_DispatchThreadID)
{
	cOutTex[dtID.xy] = 1.0 - ComputeOcclusion(dtID.xy, dtID.xy, 0);
}
"""
TEXTS = {
    shadows.EFFECT: EFFECT,
    shadows.RANDOM: "float InterleavedGradientNoise(int pixelX, int pixelY, float frame)\n{ return 0.5f; }",
    shadows.FUNCTIONS: """
float  LinearStep(float  min, float  max, float  x) { return saturate((x - min) / (max - min)); }
half  LinearStep(half  min, half  max, half  x) { return x; }
float  DepthToViewZInf(float near, float depth)   { return (near / depth); }""",
    shadows.LIGHTING: """
	const half sssFactor = lerp(1.0, SampleScreenSpaceShadows(brdfInput), cSSSFactor); // share
	shadow = min(sssFactor, shadow);""",
}


def read(path):
    return TEXTS[path].encode() if path in TEXTS else None


class FreshSources(unittest.TestCase):
    def setUp(self):    # shader_sources remembers a file by its name
        for cache in (shader_sources._CACHE, shader_sources._CONSTANT_CACHE):
            patch = mock.patch.dict(cache, clear=True)
            patch.start()
            self.addCleanup(patch.stop)


class RulesTest(unittest.TestCase):
    def test_a_step_is_its_share_of_the_reach(self):
        self.assertAlmostEqual(RULES.constants()["cStepSize"], 0.05)
        self.assertEqual(RULES.constants()["cMaxDistanceFadeOutFactor"], 0.0)

    def test_the_games_numbers(self):
        root = engine_runtime.installed_root("117")
        if not root or engine_runtime.open_reader("117", root).executable is None:
            self.skipTest("Anno 117 is not installed")
        found = shadows.rules()
        self.assertEqual((found.share, found.steps, found.adaptive), (0.5, 6, 0))
        self.assertAlmostEqual(found.reach, 0.2, places=6)
        self.assertAlmostEqual(found.thickness, 0.04, places=6)
        self.assertEqual((found.fade_start, found.fade_end, found.fade_left), (140.0, 200.0, 0.0))

    def test_no_game_gives_none(self):
        shadows._read.cache_clear()
        self.addCleanup(shadows._read.cache_clear)
        with mock.patch.object(shadows.engine_runtime, "open_reader",
                               return_value=mock.Mock(executable=None)):
            self.assertIsNone(shadows.rules("nowhere"))


class ReceiverTest(FreshSources):
    ALONE = {"skin.fx": "brdfInput.Flags = 0;",
             "glass.fx": "brdfInput.Flags = BRDF_FLAG_DISABLE_AO;",
             "hair.fx": "psForward(SHADER_COMPLEXITY_TRANSPARENT); brdfInput.Flags = 0;"}

    def receives(self, effect, alpha, way):
        shadows._lit_alone.cache_clear()
        self.addCleanup(shadows._lit_alone.cache_clear)
        with (mock.patch.object(shadows.gbuffer_effects_117, "way", return_value=way),
              mock.patch.object(shader_sources, "effect_path_for_basename", side_effect=lambda n: n),
              mock.patch.object(shader_sources, "source_text",
                                side_effect=lambda _game, path: self.ALONE.get(path))):
            return shadows.receives({"shader_effect": effect}, alpha)

    def test_who_takes_them(self):
        for effect, alpha, way, expected in (
                ("model_pbr.fx", "MASK", gbuffer.FILLS, True),
                ("model_pbr.fx", "BLEND", gbuffer.FILLS, False),
                ("decal_pbr.fx", "BLEND", gbuffer.BLENDS, True),
                ("skin.fx", "OPAQUE", None, True), ("glass.fx", "BLEND", None, False),
                ("hair.fx", "MASK", None, False), ("unread.fx", "OPAQUE", None, False),
                (None, "OPAQUE", None, False)):
            with self.subTest(effect=effect, alpha=alpha):
                self.assertEqual(self.receives(effect, alpha, way), expected)


class ShaderTest(FreshSources):
    def test_the_games_text_is_respelled(self):
        text = shadows.fragment_source(read)
        for part in ("uniform float cObjectThickness;", "uniform int cMaxSteps;",
                     "MUL(vec4(depth, 0, 0, 1), camera_MtxProjInv)",
                     "InterleavedGradientNoise(int(texel.x), int(texel.y), cFrameCounter)",
                     "any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))",
                     "frag = 1.0 - ComputeOcclusion("):
            self.assertIn(part, text)
        self.assertNotRegex(text, r"\bconst\b|\bfloat[234]\b|\bhalf\b|numthreads")

    def test_a_missing_part_is_an_error(self):
        with self.assertRaises(hlsl_glsl.NotFound):
            shadows.fragment_source(lambda _path: None)

    def test_how_the_light_uses_them(self):
        self.assertTrue(shadows.combines(read))
        shader_sources._CACHE.clear()
        self.assertFalse(shadows.combines(lambda path: read(path).replace(b"min(", b"max(")))

    def test_the_scene_takes_the_smaller_light(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertRegex(source, r"shadow = min\(shadow, mix\(1\.0, clamp\(\s*texelFetch\(u_sss")
        for name in ("u_sss", "u_sss_factor"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)


class CameraTest(unittest.TestCase):
    def test_the_games_camera_looks_along_plus_z(self):
        proj = [2.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, -1.0, -1.0, 0, 0, -0.2, 0]
        view = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 5.0, 6.0, -7.0, 1.0]
        turned, forth, back = gl_pass.camera(0.5, proj, view)

        def times(matrix, point):
            return [sum(matrix[4 * c + r] * point[c] for c in range(4)) for r in range(4)]
        seen = times(turned, (0.0, 0.0, 0.0, 1.0))
        self.assertEqual(seen, [5.0, 6.0, 7.0, 1.0])
        shown = times(forth, seen)
        self.assertEqual(shown[2] / shown[3], 0.5 / 7.0)     # near / distance
        again = times(back, [value / shown[3] for value in shown])
        for axis in range(3):
            self.assertAlmostEqual(again[axis] / again[3], seen[axis])


class SwitchTest(unittest.TestCase):
    def test_no_occlusion_depth_no_contact_shadows(self):
        made = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        made._occlusion_tex, made._contact_tex = 0, 9
        made._update_contact_shadows(None, 8, 8)
        self.assertEqual(made._contact_tex, 0)
        self.assertEqual(made._contact_share("any"), 0.0)


if __name__ == "__main__":
    unittest.main()
