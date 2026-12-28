"""Scrolling textures, back-face normals and each game's parallax numbers."""
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402,F401

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import mesh_viewer  # noqa: E402
import parallax_rules  # noqa: E402
import shader_sources  # noqa: E402

MODEL_PBR = "data/shaders/fx/model_pbr.fx"


class TextureScrollTest(unittest.TestCase):
    def test_the_speed_is_read_as_a_number(self):
        self.assertEqual(cfg_text.tex_scroll_speed("-0.35"), -0.35)
        self.assertEqual(cfg_text.tex_scroll_speed(""), 0.0)
        self.assertEqual(cfg_text.tex_scroll_speed("fast"), 0.0)

    def test_the_material_surface_carries_it(self):
        document = {"materials": [{"extras": {"annoRda": {"texScroll": 0.5}}}, {}]}
        surfaces = mesh_viewer.GlbModel._material_surfaces(document, {})
        self.assertEqual([surfaces[index]["uv_scroll"] for index in (0, 1)], [0.5, 0.0])

    def test_both_vertex_shaders_move_u(self):
        for source in (gl_viewer._VERTEX_SHADER, gl_viewer._SKINNED_VERTEX_SHADER):
            self.assertIn("v_uv = a_uv + vec2(u_uv_scroll, 0.0);", source)


BACK_FACE_SOURCES = {
    "data/shaders/fx/model_pbr.fx": '#include "../include/model_pbr.fxh"\n',
    "data/shaders/include/model_pbr.fxh": "if (!input.IsFrontFace && flipBackFaceNormal) n = -n;\n",
    "data/shaders/fx/cloth.fx": "if (!isFrontFace)\n    normalWS = -normalWS;\n",
    "data/shaders/fx/prop_plant.fx": "void psPlant(in bool isFrontFace : SV_IsFrontFace) {}\n// if (!isFrontFace) n = -n;\n",
}


class BackFaceNormalTest(unittest.TestCase):
    def setUp(self):
        shader_sources.install(BACK_FACE_SOURCES.get, entries=list(BACK_FACE_SOURCES), game="117")
        self.addCleanup(shader_sources.uninstall)

    def test_only_a_flagged_double_sided_part_turns_it(self):
        mode = mesh_viewer.back_face_normal_mode
        self.assertEqual(mode(MODEL_PBR, True, True), 2)
        self.assertEqual(mode(MODEL_PBR, True, False), 1)
        self.assertEqual(mode(MODEL_PBR, None, True), 1)  # 1800 has no such flag

    def test_the_effects_own_code_decides(self):
        mode = mesh_viewer.back_face_normal_mode
        self.assertEqual(mode("data/shaders/fx/cloth.fx", None, True), 2)
        self.assertEqual(mode("data/shaders/fx/prop_plant.fx", None, True), 1)
        self.assertEqual(mode("data/shaders/fx/unknown.fx", None, True), 0)


class ParallaxRulesTest(unittest.TestCase):
    FUNCTIONS = ("{number} const float MIN_SAMPLES = 3;\n const float MAX_SAMPLES = 12;\n"
                 "float ParallaxSelfShadowing(x)\n{{\n const float MIN_SAMPLES = 2;\n"
                 " const float MAX_SAMPLES = 8;\n")
    FADE = (" const float maxParallaxDistance = 60.0;\n"
            " const float parallaxFadeDistance = 16.0;\n")

    def read(self, sources, game="1800"):
        saved = dict(shader_sources._SOURCE)
        self.addCleanup(lambda: (shader_sources._SOURCE.update(saved),
                                 shader_sources._CACHE.clear()))
        shader_sources.install(sources.get, key=game, game=game)
        return parallax_rules.rules(game)

    def test_the_numbers_come_from_the_shader_text(self):
        found = self.read({parallax_rules.PARALLAX: self.FUNCTIONS.format(number=""),
                           parallax_rules.MODEL_PBR_1800: self.FADE})
        self.assertEqual(found, ((3.0, 12.0), (2.0, 8.0), (60.0, 16.0)))

    def test_a_missing_number_turns_parallax_off(self):
        self.assertIsNone(self.read({parallax_rules.PARALLAX: self.FUNCTIONS.format(number="")}))

    def test_the_renderer_asks_once(self):
        renderer = object.__new__(gl_viewer.GLMeshRenderer)
        with mock.patch.object(parallax_rules, "rules", return_value=None) as rules:
            self.assertIsNone(renderer._parallax_rules())
            self.assertIsNone(renderer._parallax_rules())
        self.assertEqual(rules.call_count, 1)


if __name__ == "__main__":
    unittest.main()
