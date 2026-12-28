"""Anno 117 .fxm material parameter declarations (app/material_params.py)."""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import material_params  # noqa: E402

SAMPLE = """
material ModelWater
[option: ENABLE_WATER]
{
    section Common
    {
        define FLOW_MAP_ENABLED
        {
            type = bool,
            name = "Flow map",
            default = false
        }
        float cFlowSpeed
        {
            name = "Flow speed",
            min = 0.01,
            max = 1.00,
            default = 0.25,
            define = FLOW_MAP_ENABLED,
        }
        float cWaterFoam
        {
            name = "Foam",
            default = 0.0
        }
        color cDiffuseColor
        {
            min = color(0.0),
            max = color(2.0),
            default = color(1.0)
        }
        Texture2D cWaterFlowTex
        {
            default = "data/base/graphics/engine/default_model_transparent_diff.psd",
            define = FLOW_MAP_ENABLED,
        }
        float2 cTiling
        [required: ENABLE_TILING]
        {
            default = float2(1.0, 2.0)
        }
    }
    section River
    [required: ENABLE_RIVER]
    {
        float cMoveAmount
        {
            min = 0.0,
            max = 1.0,
            default = 0.4
        }
    }
}
// #define OUTSIDE 1
material ModelGlass
{
    section Common
    {
        float cGlassReflectivity
        {
            min = 0.0,
            max = 1.0,
            default = 0.1
        }
    }
}
"""


class ParserTests(unittest.TestCase):
    def test_parse_material_sections_annotations_and_properties(self):
        schema = material_params.parse_fxm(SAMPLE, "memory.fxm")
        self.assertEqual(sorted(schema.materials), ["ModelGlass", "ModelWater"])
        water = schema.material("ModelWater")
        self.assertEqual(water.sections["Common"]["cFlowSpeed"].section, "Common")
        self.assertEqual(water.sections["River"]["cMoveAmount"].section, "River")
        speed = schema.parameter("ModelWater", "cFlowSpeed")
        self.assertEqual((speed.kind, speed.default, speed.minimum, speed.maximum,
                          speed.define), ("float", 0.25, 0.01, 1.0, "FLOW_MAP_ENABLED"))
        self.assertEqual(schema.parameter("ModelWater", "FLOW_MAP_ENABLED").kind, "define")
        self.assertFalse(schema.bool_default("ModelWater", "FLOW_MAP_ENABLED"))
        self.assertEqual(schema.float_default("ModelWater", "cMoveAmount"), 0.4)
        self.assertEqual(schema.float_default("ModelGlass", "cGlassReflectivity"), 0.1)
        self.assertEqual(schema.default("ModelWater", "cDiffuseColor"), (1.0,))
        self.assertEqual(
            schema.texture_default("ModelWater", "cWaterFlowTex"),
            "data/base/graphics/engine/default_model_transparent_diff.psd")
        self.assertEqual(schema.parameter("ModelWater", "cTiling").default,
                         material_params.Call("float2", (1.0, 2.0)))
        self.assertIsNone(schema.float_default("ModelWater", "missing"))
        self.assertIsNone(schema.parameter("Missing", "x"))

    def test_malformed_document_raises_parse_error(self):
        with self.assertRaises(material_params.FxmParseError):
            material_params.parse_fxm("material Broken { section Common { float x")

    def test_load_schema_reads_fxm_entries_and_reports_bad_files(self):
        entries = {
            "data/shaders/materials/model_water.fxm": (0, None),
            "data/shaders/materials/model_glass.fxm": (0, None),
            "data/shaders/materials/broken.fxm": (0, None),
            "data/shaders/include/defines.fxh": (0, None),
        }
        calls = []

        def read_entry(path):
            calls.append(path)
            if path.endswith("broken.fxm"):
                raise OSError("missing")
            return ("material ModelWater { section Common { float cFlowSpeed "
                    "{ default = 0.25 } } }") if path.endswith("model_water.fxm") else (
                "material ModelGlass { section Common { float cGlassReflectivity "
                "{ default = 0.2 } } }")

        logged = []
        with mock.patch.object(material_params, "_log",
                               side_effect=lambda *a, **k: logged.append((a, k))):
            schema = material_params.load_schema(entries, read_entry)
        self.assertEqual(calls, [
            "data/shaders/materials/broken.fxm",
            "data/shaders/materials/model_glass.fxm",
            "data/shaders/materials/model_water.fxm",
        ])
        self.assertEqual(schema.float_default("ModelGlass", "cGlassReflectivity"), 0.2)
        self.assertEqual(schema.float_default("ModelWater", "cFlowSpeed"), 0.25)
        self.assertEqual(len(logged), 1)
        self.assertEqual(logged[0][1]["code"], "NF-MATERIAL-PARAM")

    def test_cfg_records_use_schema_defaults_not_typed_ones(self):
        schema = material_params.parse_fxm("""
material ModelCommon
{
    section HeightMap
    {
        float cParallaxScale { default = 2.5 }
        define PARALLAX_MAPPING_ENABLED { type = bool, default = true }
        define SELF_SHADOWING_ENABLED { type = bool, default = false }
        float cHeightmapLowestPoint { default = 0.2 }
        float cHeightmapHighestPoint { default = 0.9 }
    }
    section Glow
    {
        color cEmissiveColor { default = color(3.0) }
    }
    section WindRipples
    {
        float cWindRippleTiling { default = 0.33 }
        float cWindRippleSpeed { default = 2.0 }
        float cWindRippleNormalIntensity { default = 0.4 }
        float cWindRippleMeshIntensity { default = 0.5 }
        Texture2D cWindRippleTex { default = "ripple.psd" }
    }
}
material ModelPlant
{
    section Wind
    {
        float cGlobalWindHeightExponent { default = 2.0 }
        float cBranchWindMoveDistance { default = 0.05 }
        float cGlobalWindDirectionalAdherence { default = 0.3 }
        float cGlobalWindFrequency { default = 0.1 }
        float cGlobalWindMoveDistance { default = 0.4 }
    }
    section RiverPlant
    {
        float cMoveAmount { default = 0.25 }
        float cMoveFrequency { default = 4.0 }
        define ENABLE_RIVER_PLANT { type = bool, default = false }
    }
}
""")
        import cfg_text
        records = cfg_text.material_records(
            "<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            "<ShaderID>8</ShaderID><HEIGHT_MAP_ENABLED>1</HEIGHT_MAP_ENABLED>"
            "<cHeightMap>h.psd</cHeightMap><GLOW_ENABLED>1</GLOW_ENABLED>"
            "<WIND_RIPPLES_ENABLED>1</WIND_RIPPLES_ENABLED>"
            "<DIFFUSE_ENABLED>0</DIFFUSE_ENABLED></Config></Materials>", schema=schema)
        record = records[0]
        self.assertEqual(record["parallax"]["scale"], 2.5)
        self.assertEqual(record["emissive"], (3.0, 3.0, 3.0))
        self.assertEqual(record["wind_ripple"]["tiling"], 0.33)
        self.assertEqual(record["wind_ripple"]["speed"], 2.0)
        self.assertEqual(record["wind_ripple"]["normal_intensity"], 0.4)
        self.assertEqual(record["wind_ripple"]["mesh_intensity"], 0.5)
        self.assertEqual(record["wind_ripple"]["texture"], "ripple.psd")
        self.assertEqual(record["model_plant"]["cGlobalWindHeightExponent"], "2.0")
        self.assertEqual(record["model_plant"]["cMoveFrequency"], "4.0")
        self.assertEqual(record["model_plant"]["ENABLE_RIVER_PLANT"], "0")

    def test_game_archive_loads_and_caches_the_117_schema(self):
        from game_archive import GameArchive

        class FakeArchive(GameArchive):
            def __init__(self):
                super().__init__(
                    entries={"data/shaders/materials/model_glass.fxm": (0, None)},
                    game_source=lambda: "117")
                self.reads = 0

            def read_entry(self, path):
                self.reads += 1
                return ("material ModelGlass { section Common { float "
                        "cGlassReflectivity { default = 0.1 } } }")

        archive = FakeArchive()
        first = archive.material_schema()
        second = archive.material_schema()
        self.assertIs(first, second)
        self.assertEqual(archive.reads, 1)
        self.assertEqual(first.float_default("ModelGlass", "cGlassReflectivity"), 0.1)
        archive.unload()
        self.assertIsNone(archive._material_schema)


if __name__ == "__main__":
    unittest.main()
