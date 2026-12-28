"""Anno 1800's props: which texels are cut away in the picture and the shadow."""
import pathlib
import sys
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import gl_ambient_occlusion_1800  # noqa: E402
import gl_viewer  # noqa: E402
import prop_alpha_1800 as props  # noqa: E402
import shader_sources  # noqa: E402

FX = "data/shaders/fx/"
SHARED = """
#define NO_AA_ALPHA_REF_MULTIPLIER	18.0	// raises it
void psGrass(in V input, out P output)
{
#ifdef MSAA_ENABLED
	AlphaTest(diffuseMap.a, cAlphaRef * 0.25);
	diffuseMap.a = saturate(lerp(cAlphaRef, diffuseMap.a, 2));
#else
	AlphaTest(diffuseMap.a, min(cAlphaRef * NO_AA_ALPHA_REF_MULTIPLIER, 0.9));
#endif
}
void psGrassShadow(in V input) { AlphaTest(alphaSample, cAlphaRef); }
technique GrassShadow
{
#ifdef ENABLE_PROP_SHADOW_CASTING
	pass p0 { SetVertexShader(vsGrassShadow()); }
#endif
}
"""
TEXTS = {
    FX + "prop_grass.fx": '//#define ENABLE_PROP_SHADOW_CASTING\n'
                          '#include "../include/prop_terrain_object.fxh"\n',
    FX + "prop_pebble.fx": '#define ENABLE_PROP_SHADOW_CASTING\n'
                           '#include "../include/prop_terrain_object.fxh"\n',
    "data/shaders/include/prop_terrain_object.fxh": SHARED,
    FX + "prop_plant.fx": """
float Edge() { const float edgeAlphaIntensity = 1.0; return edgeAlphaIntensity; }
void psPlant(in V input)
{
	AlphaTest(diffuseSample.a * cameraAlpha, alphaRef * 0.25);
	diffuseSample.a = saturate(lerp(alphaRef, diffuseSample.a, 2));
}
void psPlantShadow(in V input)
{ const float alphaRef = Modify(input.IsTree, cShadowAlphaRef); AlphaTest(alphaSample, alphaRef); }
technique PlantShadow { pass p0 { SetVertexShader(vsPlantShadow()); } }
""",
    FX + "prop_simple_pbr.fx": """
void psPropShadow(in V input) { AlphaTest(alphaSample, ALPHA_REF); }
technique PropShadow { pass p0 { SetVertexShader(vsPropShadow()); } }
""",
    FX + "prop_decal.fx": "technique PropShadow\n{\n	// - Not needed -\n}\n",
    FX + "model_pbr.fx": SHARED,
}


def prop(effect, **settings):
    return {"prop_type": "any", "shader_effect": FX + effect, "prp_settings": settings}


class PropAlphaTest(unittest.TestCase):
    def setUp(self):
        for cache in (shader_sources._CACHE, shader_sources._CONSTANT_CACHE):
            patch = mock.patch.dict(cache, clear=True)
            patch.start()
            self.addCleanup(patch.stop)
        patch = mock.patch.object(shader_sources, "source_text",
                                  side_effect=lambda _game, path, read=None: TEXTS.get(path))
        patch.start()
        self.addCleanup(patch.stop)
        props._read.cache_clear()
        self.addCleanup(props._read.cache_clear)

    def test_grass_unsmoothed_raises_its_limit_up_to_a_most(self):
        for effect in ("prop_grass.fx", "prop_pebble.fx"):
            for own, limit in (("0.01", 0.18), ("0.3", 0.9)):
                found = props.tests(prop(effect, cAlphaRef=own), 0.5, False)
                self.assertAlmostEqual(found.limit, limit)
                self.assertEqual((found.single, found.soft), (found.limit, (0.0, 0.0)))

    def test_smoothed_props_show_a_share_of_the_samples(self):
        for effect in ("prop_grass.fx", "prop_plant.fx"):
            found = props.tests(prop(effect, cAlphaRef="0.4"), 0.4, True)
            self.assertEqual(found.soft, (0.4, 2.0))
            self.assertAlmostEqual(found.limit, 0.1)
            # lerp(0.4, alpha, 2) is above 0 from here on.
            self.assertAlmostEqual(found.single, 0.2)

    def test_other_effects_keep_theirs(self):
        for smooth in (False, True):
            for effect in ("prop_simple_pbr.fx", "unread.fx", "model_pbr.fx"):
                found = props.tests(prop(effect, cAlphaRef="0.4"), 0.3, smooth)
                self.assertEqual((found.limit, found.single, found.soft), (0.3, 0.3, (0.0, 0.0)))
        self.assertEqual(props.tests(prop("prop_grass.fx"), 0.5, True).limit, 0.5)

    def test_who_casts_a_shadow(self):
        for effect, casts in (("prop_grass.fx", False), ("prop_pebble.fx", True),
                              ("prop_plant.fx", True), ("prop_simple_pbr.fx", True),
                              ("prop_decal.fx", False)):
            with self.subTest(effect=effect):
                self.assertEqual(props.tests(prop(effect), 0.3, True).casts, casts)

    def test_a_shadow_has_its_own_limit(self):
        plant = prop("prop_plant.fx", cAlphaRef="0.74", cShadowAlphaRef="0.39")
        for smooth in (False, True):
            self.assertEqual(props.tests(plant, 0.74, smooth).shadow, 0.39)
            self.assertEqual(props.tests(prop("prop_plant.fx"), 0.74, smooth).shadow, 0.74)
            self.assertEqual(
                props.tests(prop("prop_pebble.fx", cAlphaRef="0.05"), 0.9, smooth).shadow, 0.05)

    def test_leaves_from_the_side(self):
        for smooth in (False, True):
            self.assertEqual(
                props.tests(prop("prop_plant.fx", cAlphaRef="0.4"), 0.4, smooth).edge, (0.1, 1.0))
            self.assertEqual(
                props.tests(prop("prop_grass.fx", cAlphaRef="0.4"), 0.4, smooth).edge, (0.0, 0.0))

    def test_models_and_the_other_game_are_left_alone(self):
        model = {"prop_type": "", "shader_effect": FX + "prop_plant.fx",
                 "prp_settings": {"cAlphaRef": "0.4"}}
        for info in (None, {}, model):
            self.assertEqual(props.tests(info, 0.3, True),
                             props.Tests(0.3, 0.3, (0.0, 0.0), (0.0, 0.0), True, 0.3))

    def test_a_factor_that_cannot_be_read_changes_nothing(self):
        broken = SHARED.replace("#define NO_AA", "#define SOME_AA")
        with mock.patch.dict(TEXTS, {"data/shaders/include/prop_terrain_object.fxh": broken}):
            for smooth in (False, True):
                self.assertEqual(
                    props.tests(prop("prop_grass.fx", cAlphaRef="0.3"), 0.3, smooth).limit, 0.3)

    def test_both_shaders_drop_them(self):
        self.assertIn("u_edge_alpha", gl_viewer._MAIN_UNIFORMS)
        for text in (gl_viewer._FRAGMENT_SHADER, gl_ambient_occlusion_1800.NORMALS_FRAGMENT_SHADER):
            self.assertRegex(text, r"u_edge_alpha\.y \* v_color_leaf\) < u_edge_alpha\.x\) discard")

    def test_the_picture_fills_samples_by_alpha(self):
        self.assertIn("u_soft_alpha", gl_viewer._MAIN_UNIFORMS)
        self.assertIn("gl_SampleMask[0] &= covered", gl_viewer._FRAGMENT_SHADER)


if __name__ == "__main__":
    unittest.main()
