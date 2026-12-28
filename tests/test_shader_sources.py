"""Shipped shader-source reads: USE_ALPHA_REF and ALPHA_REF from game data."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import shader_sources  # noqa: E402


class ShaderSourceTests(unittest.TestCase):
    def tearDown(self):
        shader_sources.uninstall()

    def test_comments_do_not_define_a_switch(self):
        text = "//#define USE_ALPHA_REF\n/*\n#define USE_ALPHA_REF\n*/\n"
        self.assertIsNone(shader_sources.parse_effect_define(text, "USE_ALPHA_REF"))
        self.assertEqual(shader_sources.strip_comments(text).strip(), "")

    def test_effect_uses_alpha_ref_and_threshold(self):
        sources = {
            "data/shaders/fx/model_pbr.fx": "#define USE_ALPHA_REF\n",
            "data/shaders/fx/model_glass.fx": "//#define USE_ALPHA_REF\n",
            "data/shaders/include/model_materials.fxh": "#define ALPHA_REF\t0.3\n",
        }
        shader_sources.install(lambda path: sources.get(path, ""),
                               lambda: "test")
        self.assertTrue(shader_sources.effect_uses_alpha_ref(
            "1800", "data/shaders/fx/model_pbr.fx"))
        self.assertFalse(shader_sources.effect_uses_alpha_ref(
            "1800", "data/shaders/fx/model_glass.fx"))
        self.assertIsNone(shader_sources.effect_uses_alpha_ref(
            "1800", "data/shaders/fx/missing.fx"))
        self.assertEqual(shader_sources.alpha_ref_value("1800"), 0.3)
        self.assertIsNone(shader_sources.alpha_ref_value("117"))

    def test_expression_valued_define(self):
        self.assertAlmostEqual(
            shader_sources._parse_number("50.0 / 255.0"), 50.0 / 255.0)
        self.assertEqual(shader_sources._parse_number("0.25f"), 0.25)

    def test_117_alpha_ref_comes_from_compiled_fxo_defines(self):
        blob = (b"\x01\x00\x00\x00\x12\x00\x00\x00\x01\x80\x00\x00"
                b"MATERIAL_ALPHA_REF" + b"\x00" * 6
                + b"\x03\x00\x00\x00\x02\x80\x00\x000.3" + b"\x00" * 8)
        shader_sources.install(
            lambda path: "", lambda: "fxo-test",
            read_bytes=lambda path: blob, entries={
                "data/shaders/cache/windx12/a.fxo": None})
        self.assertEqual(shader_sources.compiled_define(
            "117", "MATERIAL_ALPHA_REF"), "0.3")
        self.assertEqual(shader_sources.alpha_ref_value("117"), 0.3)

    def test_uninstalled_reader_reports_not_found(self):
        shader_sources.uninstall()
        self.assertIsNone(shader_sources.source_text(
            "1800", "data/shaders/fx/model_pbr.fx"))


if __name__ == "__main__":
    unittest.main()
