"""Sun shadow rules (functions_shadow.fxh, shadow.fx), read from the shaders.

User report (Anno 1800 sugar cane farm): "ground and all things look flat".
The viewer pushed every shadow lookup 2 % of the scene's radius along the
surface, so shadows hung beside the feet and sacks that cast them.
"""
import math
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer  # noqa: E402
import shader_sources  # noqa: E402
import shadow_rules  # noqa: E402

BIAS = """
    // zBias = 9.0 * AbsPow(avgLength, 9.0 / 9.0) is only a comment
    float zBias = 0.0004 * AbsPow(avgLength, 1.0 / 3.0);
    const float maxScaling = 7.5;
    slopeScale = pow(slopeScale, 3) * maxScaling;
"""
FILES = {
    "data/shaders/include/functions_shadow.fxh": BIAS,
    "data/shaders/fx/shadow.fx": "float zOffset = 10.0;",
    "data/shaders/include/model_footer.fxh":
        "vsObj2ShadowNormalOffsetBias(float4(positionWS, 1), output.Position, d, 0.0, normalWS, 0.05);",
    "data/shaders/include/model_base.fxh":
        "vsObj2ShadowNormalOffsetBiasEx(float4(positionWS, 1), positionPS, d, 0.0, normalWS, 0.05, i);",
    "data/shaders/fx/prop_plant.fx":
        "vsObj2ShadowNormalOffsetBias(float4(positionWS, 1), output.PositionPS, d, 0.0, normalWS, 0.10);",
}
NO_VIEW = (0.0, 0.0, 0.0)


def read(files):
    return lambda path: (files[path].encode() if path in files else None)


def look_down():
    """A light straight above: view x = world x, depth = -world y."""
    return gl_viewer._look_at(NO_VIEW, (0.0, -1.0, 0.0), (0.0, 0.0, -1.0))


class RulesTest(unittest.TestCase):
    def rules(self, game="1800", **changes):
        for cache in (shader_sources._CACHE, shader_sources._CONSTANT_CACHE):
            self.addCleanup(cache.clear)  # keyed by path, not by this text
            cache.clear()
        return shadow_rules.rules(game, read=read({**FILES, **changes}))

    def test_every_number_comes_from_the_shaders(self):
        found = self.rules()
        self.assertEqual(
            (found.bias_scale, found.slope_scale, found.slope_power,
             found.model_offset, found.plant_offset, found.depth_margin),
            (0.0004, 7.5, 3.0, 0.05, 0.10, 10.0))
        self.assertAlmostEqual(found.bias_power, 1.0 / 3.0)

    def test_anno_117_reads_its_own_model_shader(self):
        found = self.rules("117", **{
            "data/shaders/include/functions_shadow.fxh":
                BIAS.replace("pow(slopeScale, 3)", "Pow3(slopeScale)")})
        self.assertEqual(found.slope_power, 3.0)
        self.assertEqual(found.model_offset, 0.05)
        self.assertIn(len(found.samples), (0, 16))   # Anno117.exe holds them

    def test_a_missing_number_gives_no_rules(self):
        self.assertIsNone(self.rules(**{"data/shaders/fx/shadow.fx": "nothing"}))
        self.assertIsNone(shadow_rules.rules("2205"))

    def test_bias_grows_with_the_cube_root_of_the_view(self):
        box = shadow_rules.LightBox(0, 10, 0, 6, 0, 1)
        self.assertAlmostEqual(self.rules().depth_bias(box), 0.0004 * 2.0)

    def test_only_models_and_plants_are_offset(self):
        found = self.rules()
        self.assertAlmostEqual(found.caster_offset({"shader_name": "model"}), 0.375)
        self.assertAlmostEqual(found.caster_offset({"prop_type": "Plant"}), 0.75)
        for info in ({"prop_type": "Simple PBR"}, {"prop_type": "Decal Detail"},
                     {"shader_name": "cloth"}):
            self.assertEqual(found.caster_offset(info), 0.0, info)


class FitBoxTest(unittest.TestCase):
    LOW, HIGH = (-3.2, 0.0, -3.2), (3.2, 2.0, 3.2)

    def fit(self, corners=()):
        return shadow_rules.fit_box(look_down(), self.LOW, self.HIGH, list(corners), 10.0)

    def test_whole_scene_in_whole_units_with_the_depth_margin(self):
        box = self.fit()
        self.assertEqual((box.left, box.right, box.bottom, box.top), (-4, 4, -4, 4))
        self.assertAlmostEqual(box.near, -12.0)
        self.assertAlmostEqual(box.far, 10.0)

    def test_a_close_camera_narrows_the_box_but_not_its_depth(self):
        corners = [(x, y, z) for x in (0.2, 0.8) for y in (0.0, 1.0) for z in (0.2, 0.8)]
        box = self.fit(corners)
        self.assertEqual((box.left, box.right, box.width, box.height), (0, 1, 1, 1))
        self.assertAlmostEqual(box.near, -12.0)

    def test_a_camera_beside_the_scene_keeps_the_whole_box(self):
        self.assertEqual(self.fit([(50.0, 0.0, 50.0), (51.0, 1.0, 51.0)]), self.fit())

    def test_camera_corners_undo_the_projection(self):
        proj = gl_viewer._perspective(math.radians(45.0), 1.0, 1.0, 5.0)
        corners = shadow_rules.camera_corners(gl_viewer._mat_inv(proj))
        depths = sorted(round(-z, 4) for _x, _y, z in corners)
        self.assertEqual(depths, [1.0] * 4 + [5.0] * 4)


class ViewerShaderTest(unittest.TestCase):
    def test_receivers_are_not_moved(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertNotIn("offset_light_pos", source)
        self.assertIn("proj.z -= u_shadow_bias;", source)
        self.assertIn("uniform sampler2DShadow u_shadow_map;", source)

    def test_both_shadow_passes_move_the_caster(self):
        for source in (gl_viewer._SHADOW_VERTEX_SHADER, gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            self.assertIn("pow(slope, u_slope_power) * u_caster_offset", source)
            self.assertIn("caster_position(", source)


if __name__ == "__main__":
    unittest.main()
