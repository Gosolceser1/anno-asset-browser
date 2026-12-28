"""Anno 1800 .fx/.fxh material-block schema parser (material_params)."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text  # noqa: E402
import engine_runtime  # noqa: E402
import material_params  # noqa: E402

KEYWORDS = {
    "material": "material",
    "category": "Category",
    "define": "define",
    "types": frozenset({
        "int", "int2", "int3", "float", "float2", "float3", "float4",
        "bool", "color", "Texture1D", "Texture2D", "Texture3D", "TextureCube",
    }),
    "vector_suffixes": {2: (".x", ".y"), 3: (".x", ".y", ".z"),
                        4: (".x", ".y", ".z", ".w")},
    "color_suffixes": (".r", ".g", ".b"),
}

COMMON = """
material mModelCommon
{
    Category Common;
    define DIFFUSE_ENABLED
    {
        type = bool,
        name = "Diffuse + Alpha",
        default = false,
    };
    Texture2D cModelDiffTex
    {
        name = "Diffuse",
        default = "data/graphics/effects/default_model_diffuse.png",
        define = DIFFUSE_ENABLED,
    };
    color cDiffuseColor
    {
        min = color(0.0),
        max = color(2.0),
        default = color(1.0)
    };
#ifndef DISABLE_GLOSS_FACTOR
    float cGlossinessFactor
    {
        min = 0.0,
        max = 2.0,
        default = 1.0
    };
#endif
#ifdef MODEL_ALPHA_BLEND_AVAILABLE
    define ALPHA_BLEND_ENABLED { type = bool, default = false };
#endif
    float cParallaxScale { default = 1.0 };
    define PARALLAX_MAPPING_ENABLED { type = bool, default = true };
    float3 cTint { default = float3(1.0, 0.5, 0.25) };
}
"""

WATER = """
#include "../include/common.fxh"
material mModelWater
{
    Category Water;
    float cWaterDepth { default = 0.6 };
    float cWaterDepthFade { default = 0.05 };
    define DETAIL_MAP_ENABLED { type = bool, default = false };
}
"""


class FxMaterialParserTests(unittest.TestCase):
    def test_preprocessor_conditionals_and_includes(self):
        entries = {
            "data/shaders/fx/model_water.fx": WATER,
            "data/shaders/include/common.fxh": COMMON,
        }
        calls = []

        def read(path):
            calls.append(path)
            return entries[path]

        schema = material_params.load_fx_schema(
            entries, read, game="1800", keywords=KEYWORDS)
        self.assertIn("mModelCommon", schema.materials)
        self.assertIn("mModelWater", schema.materials)
        common = schema.material("ModelCommon")   # mModelCommon alias
        self.assertIsNotNone(common)
        self.assertIsNone(common.parameter("ALPHA_BLEND_ENABLED"))
        self.assertEqual(schema.float_default("ModelCommon", "cGlossinessFactor"), 1.0)
        self.assertEqual(schema.float_default("ModelCommon", "cParallaxScale"), 1.0)
        self.assertTrue(schema.bool_default("ModelCommon", "PARALLAX_MAPPING_ENABLED"))
        self.assertFalse(schema.bool_default("ModelCommon", "DIFFUSE_ENABLED"))
        self.assertEqual(schema.texture_default("ModelCommon", "cModelDiffTex"),
                         "data/graphics/effects/default_model_diffuse.png")
        self.assertEqual(schema.default("ModelCommon", "cDiffuseColor"), (1.0,))
        tint = schema.parameter("ModelCommon", "cTint")
        self.assertEqual(tint.kind, "float3")
        self.assertEqual(tint.default, material_params.Call("float3", (1.0, 0.5, 0.25)))
        self.assertEqual(schema.float_default("ModelWater", "cWaterDepth"), 0.6)
        self.assertFalse(schema.bool_default("ModelWater", "DETAIL_MAP_ENABLED"))
        self.assertEqual(schema.material("ModelWater").path,
                         "data/shaders/fx/model_water.fx")
        self.assertIn("data/shaders/include/common.fxh", calls)

    def test_parse_material_entries_order_and_fields(self):
        text = """
        material mThing { Category X; int i { default = -2 };
          float f { default = 0.5, min = 0.0, max = 1.0, define = FLAG };
          define FLAG { type = bool, default = true }; }
        """
        entries, problems = material_params.parse_fx_materials(text, KEYWORDS, "x.fx")
        self.assertEqual(problems, [])
        self.assertEqual([(e[0], e[1]) for e in entries], [
            ("category", "X"), ("int", "i"), ("float", "f"), ("define", "FLAG")])
        self.assertEqual(entries[1][2]["default"], "-2")
        self.assertEqual(entries[2][2]["define"], "FLAG")

    def test_schema_defaults_feed_cfg_records(self):
        def read(path):
            return COMMON if path.endswith("common.fxh") else WATER

        entries = {
            "data/shaders/fx/model_water.fx": WATER,
            "data/shaders/include/common.fxh": COMMON,
        }
        schema = material_params.load_fx_schema(
            entries, read, game="1800", keywords=KEYWORDS)
        records = cfg_text.material_records(
            "<Models><Config><ConfigType>MODEL</ConfigType><Materials>"
            "<Config><ConfigType>MATERIAL</ConfigType><ShaderID>7</ShaderID>"
            "</Config></Materials></Config></Models>", schema=schema)
        water = records[0]["water"]
        self.assertEqual(water["cWaterDepth"], 0.6)
        self.assertEqual(water["cWaterDepthFade"], 0.05)
        self.assertFalse(water["DETAIL_MAP_ENABLED"])

    def test_game_archive_loads_and_caches_the_1800_schema(self):
        from unittest import mock
        from game_archive import GameArchive

        class FakeArchive(GameArchive):
            def __init__(self):
                super().__init__(
                    entries={
                        "data/shaders/fx/model_water.fx": (0, None),
                        "data/shaders/include/common.fxh": (0, None),
                    },
                    game_source=lambda: "1800")
                self.reads = 0

            def read_entry(self, path):
                self.reads += 1
                return WATER if path.endswith("model_water.fx") else COMMON

        archive = FakeArchive()
        with mock.patch.object(material_params, "_fx_open_executable",
                               return_value=None), \
                mock.patch.object(material_params, "load_fx_keywords",
                                  return_value=KEYWORDS):
            first = archive.material_schema()
            second = archive.material_schema()
        self.assertIs(first, second)
        self.assertEqual(archive.reads, 2)   # model_water.fx + common.fxh once
        self.assertEqual(first.float_default("ModelWater", "cWaterDepth"), 0.6)
        self.assertEqual(first.float_default("ModelCommon", "cGlossinessFactor"), 1.0)

    def test_effect_template_components_and_defaults(self):
        entries = {
            "data/shaders/fx/model_water.fx": WATER,
            "data/shaders/include/common.fxh": COMMON,
        }
        schema = material_params.load_fx_schema(
            entries, lambda path: entries[path], game="1800",
            keywords=KEYWORDS)
        template = schema.effect_template("data/shaders/fx/model_water.fx")
        self.assertEqual(template["cDiffuseColor.r"], "1.0")
        self.assertEqual(template["cDiffuseColor.g"], "1.0")
        self.assertEqual(template["cDiffuseColor.b"], "1.0")
        self.assertEqual(template["cTint.x"], "1.0")
        self.assertEqual(template["cTint.y"], "0.5")
        self.assertEqual(template["cTint.z"], "0.25")
        self.assertEqual(template["cModelDiffTex"],
                         "data/graphics/effects/default_model_diffuse.png")
        self.assertEqual(template["DIFFUSE_ENABLED"], "0")
        self.assertEqual(template["PARALLAX_MAPPING_ENABLED"], "1")
        self.assertEqual(template["cWaterDepth"], "0.6")

    def test_prop_material_records_merge_effect_template(self):
        import xml.etree.ElementTree as ET
        import prop_assets
        entries = {
            "data/shaders/fx/model_water.fx": WATER,
            "data/shaders/include/common.fxh": COMMON,
        }
        schema = material_params.load_fx_schema(
            entries, lambda path: entries[path], game="1800",
            keywords=KEYWORDS)
        node = ET.fromstring(
            "<Material><cDiffuseColor.r>0.5</cDiffuseColor.r>"
            "<cOpacity>0.75</cOpacity></Material>")
        records, _ = prop_assets.prop_material_records(
            "x.prp", [node], "SimplePBR", "",
            resolve_refs=lambda path, refs: [""] * len(refs),
            schema=schema,
            effect_path="data/shaders/fx/model_water.fx")
        self.assertEqual(records[0]["color"], (0.5, 1.0, 1.0))
        self.assertEqual(records[0]["opacity"], 0.75)
        # raw document fields stay visible for PRP classification
        self.assertIn(("cDiffuseColor.r", "0.5"),
                      records[0]["prp_settings"])

    def test_installed_1800_keywords_are_read_from_exe(self):
        root = engine_runtime.installed_root("1800")
        if not root:
            self.skipTest("Anno 1800 install not found")
        exe = engine_runtime.GameExecutable.open(
            engine_runtime.executable_path("1800", root))
        self.assertIsNotNone(exe)
        keywords = material_params.load_fx_keywords(exe)
        self.assertEqual(keywords["material"], "material")
        self.assertEqual(keywords["category"], "Category")
        self.assertEqual(keywords["define"], "define")
        self.assertTrue({"float", "bool", "color", "Texture2D"} <= keywords["types"])


if __name__ == "__main__":
    unittest.main()
