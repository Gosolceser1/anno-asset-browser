"""Anno 117 ambient occlusion: numbers, taking part, and the shader's GLSL form."""
import struct
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import ambient_occlusion_117 as occlusion  # noqa: E402
import exe_instructions  # noqa: E402
import gbuffer_effects_117 as gbuffer  # noqa: E402
import gl_ambient_occlusion_117  # noqa: E402
import gl_shader_versions  # noqa: E402
import gl_viewer  # noqa: E402
import shader_sources  # noqa: E402
import ssao_shader_117  # noqa: E402

FOUND = {
    "OcclusionSettings": (2.0, 0.2, 1.0, 3.0, 10.0, 0.2, 1.0, 3.0, 1e-4, 0.35)[1:],
    "OcclusionQuality": (1, 8, 4, 4, 4.0, 1, 1),
    "OcclusionCameraNear": (0.5,), "OcclusionJitter": (0x17317, 16),
    "OcclusionRandom": (214013, 2531011, 16, 0x7FFF)}
HELD = {
    "OcclusionFactors": (1.0, 4.0, -1.0, 1e-6, 0.5), "OcclusionMinusTwo": (-2.0,),
    "OcclusionRadiusScale": (0.25,), "OcclusionForeground": (0.2,),
    "OcclusionBackground": (0.4,), "OcclusionPowerMax": (6.0,), "OcclusionNearDepth": (0.05,),
    "OcclusionFarDepth": (0.2,), "OcclusionLargeScale": (0.6,)}
LEVELS = """<Settings><ViewDistance><LODAreas/>
<QualityLevel0><ViewDistance>450.0</ViewDistance></QualityLevel0>
<QualityLevel1><ViewDistance>750.0</ViewDistance></QualityLevel1>
</ViewDistance></Settings>"""

EFFECTS = {
    "data/shaders/fx/model_pbr.fx": '#include "../include/model_pbr.fxh"\n',
    "data/shaders/include/model_pbr.fxh": """
technique ModelForward { pass p0 { SetPixelShader(psForward()); } }
technique ModelDeferred
{
#ifdef USING_DEFERRED_SHADING
    pass p0 { SetPixelShader(psSolid()); }
#endif
}
void psSolid(in In input, out Out output) { output.GBuffer = PackGBufferDitheredAO(data); }
""",
    "data/shaders/fx/decal_pbr.fx": """
void psDecal(in In input, out Out output) { output.GBuffer = PackGBufferAlphaBlend(data); }
void psDecalEarlyZ(in In input, out Out output) { psDecal(input, output); }
technique TerrainDecalDeferred { pass p0 { SetPixelShader(psDecalEarlyZ()); } }
""",
    "data/shaders/fx/model_hair.fx":
        "#define DISABLE_SSAO_SAMPLING\ntechnique ModelDeferred\n{\n}\n",
    "data/shaders/fx/model_cutout.fx": "technique CutOut { pass p0 { } }\n",
}

SHADER = {
    ssao_shader_117.EFFECT: """
#include "../include/global.fxh"
[numthreads(X, Y, 1)]
void csLinearizeDepth(uint3 dtID : SV_DispatchThreadID)
{
    const float depth = LOADDEPTH(cDepthBuffer, dtID.xy);
    float3 normalWS = TEXELFETCH2D(cSceneNormalsBuffer, dtID.xy, 0);
    const float near = cCameraBuffer[CAMERA_JITTERED].ProjDesc.x;
    cOutViewDepthNormalTex[dtID.xy] = float4(DepthToViewZInf(near, depth), normalWS);
}
[numthreads(X, Y, 1)]
void csAOBlurY(uint3 dtID : SV_DispatchThreadID)
{
    cOutAOTex[dtID.xy] = Weight(1);
}
float Weight(float r)
{
    const float  ao = SAMPLETEXTURE2D_LOD(cAOTex, cPointClampSampler, r * cOffset, 0);
    const float  so = SAMPLETEXTURE2D_LOD(cAOTex, cLinearClampSampler, r * cOffset, 0);
    const float  z  = SAMPLETEXTURE2D_LOD(cViewDepthNormalTex, cPointClampSampler, r * cOffset, 0).x;
    return ao + so + z;
}
technique AO { pass p0 { SetComputeShader(csAOBlurY()); } }
""",
    ssao_shader_117.CONSTANTS: """
shared cbuffer cbSSAOGlobal { float2 cInvFullRes; float cNDotVBias; }
shared root_descriptor cbuffer cbSSAOPerDraw { float4 cJitter; float2 cOffset; float cSliceIndex; }
""",
    ssao_shader_117.FUNCTIONS: """
float  DepthToViewZInf(float near, float depth)   { return (near / depth); }
float2 DepthToViewZInf(float near, float2 depths) { return near / depths; }
float2 RotateVec2D(float2 v, float2 r) { return v; }
""",
    ssao_shader_117.DEFINES: "#define PI\t\t3.14159\n"}


def installed(case, sources, game="117"):
    shader_sources.install(sources.get, key=repr(sorted(sources)), entries=list(sources), game=game)
    case.addCleanup(shader_sources.uninstall)


class NumbersTests(unittest.TestCase):
    def read(self, **changes):
        installed(self, {occlusion._SETTINGS_FILE: LEVELS})
        found, held = {**FOUND, **changes}, dict(HELD)
        held["OcclusionTurn"] = None

        def loads(_executable, name, _wanted, _not_found):
            if name == "OcclusionTurn":
                return struct.pack("<d", 32767.0), struct.pack("<f", 6.2831855)
            return tuple(struct.pack("<f", value) for value in held[name])

        occlusion._read.cache_clear()
        self.addCleanup(occlusion._read.cache_clear)
        with (mock.patch.object(exe_instructions, "operands", lambda _exe, name, *_: found[name]),
              mock.patch.object(exe_instructions, "loads", loads),
              mock.patch.object(occlusion.engine_runtime, "open_reader"),
              mock.patch.object(occlusion.debug_tools, "log") as log):
            rules = occlusion.rules("somewhere")
        return rules, log

    def test_the_buffer_the_exe_writes(self):
        rules, _log = self.read()
        self.assertEqual((rules.directions, rules.steps, rules.kernel, rules.adaptive),
                         (8, 4, 4, True))
        self.assertEqual(rules.camera_far, 750.0)       # the highest level's
        self.assertAlmostEqual(rules.jitter[0][0], 0.93304914, 6)
        found = rules.constants(1920, 1080, 2.0, 4.0, 0.5, 750.0)
        for name, value in {"cNegInvRadius2": -1.0, "cRadiusToScreen": 2160.0,
                            "cPowerExponent": 1.0, "cSmallScaleAOFac": 2.5,
                            "cLargeScaleAOFac": 2.25, "cForegroundRadiusPixels": 4320.0,
                            "cBackgroundRadiusPixels": 2160.0 / 105.0}.items():
            self.assertAlmostEqual(found[name], value, 3, name)

    def test_a_missing_or_strange_number_gives_no_rules(self):
        for changes in ({"OcclusionJitter": None},
                        {"OcclusionQuality": (1, 8, 4, 4, 4.0, 1, 2)},      # made smaller
                        {"OcclusionQuality": (0, 8, 4, 4, 4.0, 1, 1)}):     # switched off
            with self.subTest(changes=changes):
                self.assertIsNone(self.read(**changes)[0])
        self.assertTrue(self.read(OcclusionQuality=(0, 8, 4, 4, 4.0, 1, 1))[1].called)


class PartsTests(unittest.TestCase):
    def setUp(self):
        installed(self, EFFECTS)
        self.rules = occlusion.OcclusionRules(
            settings={}, literals={}, directions=8, steps=4, kernel=4, adaptive=True,
            jitter=(), camera_far=750.0)

    def test_how_an_effect_gets_into_the_pictures(self):
        for effect, expected in (("model_pbr.fx", gbuffer.FILLS), ("decal_pbr.fx", gbuffer.BLENDS),
                                 ("model_hair.fx", None), ("model_cutout.fx", None),
                                 ("unread.fx", None), ("", None), (None, None)):
            with self.subTest(effect=effect):
                self.assertEqual(gbuffer.way(effect), expected)

    def test_who_takes_part(self):
        for effect, alpha, drawn, receives in (
                ("model_pbr.fx", "OPAQUE", gbuffer.FILLS, True),
                ("model_pbr.fx", "BLEND", None, False),     # see-through: BRDF_FLAG_DISABLE_AO
                ("decal_pbr.fx", "BLEND", gbuffer.BLENDS, True),
                ("model_hair.fx", "MASK", None, False), ("unread.fx", "MASK", None, False)):
            with self.subTest(effect=effect, alpha=alpha):
                info = {"shader_effect": effect}
                self.assertEqual(self.rules.way(info, alpha), drawn)
                self.assertEqual(self.rules.receives(info, alpha), receives)


class ShaderTests(unittest.TestCase):
    def source(self, entry, texts=None):
        installed(self, SHADER if texts is None else texts)
        return ssao_shader_117.fragment_source(entry, {"SLICES": 16})

    def test_the_games_text_is_respelled(self):
        text = self.source("csAOBlurY")
        self.assertIn("ao = nearest(cAOTex, r * cOffset).r;", text)
        self.assertIn("so = smooth_read(cAOTex, r * cOffset).r;", text)
        self.assertIn("z  = nearest(cViewDepthNormalTex, r * cOffset).x;", text)
        self.assertIn("out float frag;", text)
        self.assertNotIn("SAMPLETEXTURE", text)
        text = self.source("csLinearizeDepth")
        self.assertIn("float near = camera_ProjDesc.x;", text)
        self.assertIn("normalWS = TEXELFETCH2D(cSceneNormalsBuffer, dtID.xy, 0).xyz;", text)
        self.assertIn("frag = float4(DepthToViewZInf(near, depth), normalWS);", text)
        self.assertNotIn("const float", text)
        self.assertNotIn("depths", text)

    def test_a_missing_shader_gives_none(self):
        self.assertIsNone(self.source("csAOBlurY", {"x": "y"}))

    def test_every_scene_version_can_draw_its_normal(self):
        for version in gl_shader_versions.VERSIONS:
            text = gl_ambient_occlusion_117.normals_source(
                gl_shader_versions.source(gl_viewer._FRAGMENT_SHADER, version))
            self.assertLess(text.index("frag = vec4(wn * 0.5 + 0.5"),
                            text.index("frag = vec4(linear_lit, alpha)"))
        with self.assertRaises(ValueError):
            gl_ambient_occlusion_117.normals_source("void main() {}")


if __name__ == "__main__":
    unittest.main()
