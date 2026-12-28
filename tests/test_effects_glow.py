"""Model day glow and the DisableEffects flag (user: "do the glow").

model_common.fxh psBasePrepare (1800 :468, 117 :870): a GLOW_ENABLED
material glows by day where its normal map's blue channel says, after
FixBC7GlowArtifacts, times cEmissiveColor; the instance's EffectsEnabled bit,
cleared by a sequence with DisableEffects, multiplies that day glow before the
night glow is added. CFG models never got the day glow (their records had no
emissive colour), so 117 malt and 1800 agriculture_02 glowed in no sequence.
"""
import io
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import cfg_text  # noqa: E402
import glb_materials  # noqa: E402
import package_glb  # noqa: E402


def material(fields):
    return ("<Materials><Config><ConfigType>MATERIAL</ConfigType><ShaderID>8</ShaderID>"
            + fields + "</Config></Materials>")


class GlowColorTest(unittest.TestCase):
    def test_glow_enabled_reads_the_emissive_colour(self):
        record = cfg_text.material_records(material(
            "<GLOW_ENABLED>1</GLOW_ENABLED><cEmissiveColor.r>0.65</cEmissiveColor.r>"
            "<cEmissiveColor.g>0.5</cEmissiveColor.g><cEmissiveColor.b>0.25</cEmissiveColor.b>"))[0]
        self.assertEqual(record["emissive"], (0.65, 0.5, 0.25))

    def test_without_a_colour_the_engine_default_is_2(self):
        record = cfg_text.material_records(material("<GLOW_ENABLED>1</GLOW_ENABLED>"),
                                           schema=shipped_fixtures.SCHEMA_117)[0]
        self.assertEqual(record["emissive"], (2.0, 2.0, 2.0))

    def test_no_glow_without_glow_enabled(self):
        record = cfg_text.material_records(material(
            "<GLOW_ENABLED>0</GLOW_ENABLED><cEmissiveColor.r>1</cEmissiveColor.r>"))[0]
        self.assertIsNone(record["emissive"])

    def test_cfg_night_glow_map_is_kept_as_a_night_slot(self):
        # CFG material_records used to drop cNightGlowMap completely; binding
        # it as the day glow made windows glow at noon with the night mask.
        shipped_fixtures.install_sources(self)
        import io
        import json
        import struct
        import tempfile
        from pathlib import Path
        from PIL import Image
        record = cfg_text.material_records(material(
            "<GLOW_ENABLED>1</GLOW_ENABLED>"
            "<NIGHT_GLOW_ENABLED>1</NIGHT_GLOW_ENABLED>"
            "<cNightGlowMap>data/x/night.psd</cNightGlowMap>"),
            schema=shipped_fixtures.SCHEMA_117)[0]
        self.assertIn("cNightGlowMap", [ref[0] for ref in record["texture_references"]])
        record["texture_references"] = (
            ("cModelNormalTex", "n.psd", "n_0.dds"),
            ("cNightGlowMap", "night.psd", "night_0.dds"),
        )
        normal = Image.new("RGBA", (8, 8), (128, 128, 0, 200))
        normal.putpixel((0, 0), (128, 128, 255, 200))
        out = io.BytesIO()
        normal.save(out, "PNG")
        normal_png = out.getvalue()
        night_png = io.BytesIO()
        Image.new("RGBA", (8, 8), (255, 255, 255, 255)).save(night_png, "PNG")

        def loader(path, _cfg):
            return normal_png if "n_0.dds" in path else night_png.getvalue()

        document = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
                    "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                                "material": 0}]}],
                    "materials": [{"pbrMetallicRoughness": {}}]}
        import glb_io
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "m.glb"
            glb_io.write_glb_file(path, document, b"")
            glb_materials.patch_glb_materials(
                path, [record], model_path="m.rdm", cfg_path="m.cfg",
                texture_loader=loader)
            got = glb_io.read_glb_file(path).doc["materials"][0]
        info = got["extras"]["annoRda"]
        self.assertIsInstance(info.get("nightGlowTexture"), int)
        self.assertNotEqual(info["nightGlowTexture"], info["glowMaskTexture"])
        self.assertEqual(info["glowMaskSource"], "normal blue")
        self.assertEqual(got["emissiveTexture"]["index"], info["glowMaskTexture"])


class Bc7CurveTest(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.install_sources(self)

    def test_low_values_square_toward_black(self):
        curve = glb_materials.bc7_glow_curve()
        self.assertEqual(curve[0], 0)
        self.assertEqual(curve[44], round(((44 / 255 / 0.35) ** 2) * 0.35 * 255))
        self.assertEqual(curve[90], 90)
        self.assertEqual(curve[255], 255)

    def test_the_mask_png_applies_it(self):
        try:
            from PIL import Image
        except ImportError:
            self.skipTest("Pillow not installed")
        out = io.BytesIO()
        Image.new("RGB", (1, 1), (128, 128, 44)).save(out, "PNG")
        mask = Image.open(io.BytesIO(glb_materials.normal_glow_png(out.getvalue())))
        self.assertEqual(mask.getpixel((0, 0))[0], glb_materials.bc7_glow_curve()[44])


class DisableDayGlowTest(unittest.TestCase):
    def glowing(self, source="normal blue"):
        return {"emissiveFactor": [1.0, 1.0, 1.0],
                "extras": {"annoRda": {"glowMaskSource": source}}}

    def test_a_normal_blue_glow_goes_out(self):
        mat = self.glowing()
        self.assertTrue(package_glb.disable_day_glow(mat, 100691457))
        self.assertEqual(mat["emissiveFactor"], [0.0, 0.0, 0.0])
        self.assertEqual(mat["extras"]["annoRda"]["glowDisabledBySequence"], 100691457)

    def test_a_night_map_glow_stays(self):
        mat = self.glowing(source=None)
        mat["extras"]["annoRda"].pop("glowMaskSource")
        self.assertFalse(package_glb.disable_day_glow(mat, 1000))
        self.assertEqual(mat["emissiveFactor"], [1.0, 1.0, 1.0])

    def test_a_material_without_glow_is_untouched(self):
        self.assertFalse(package_glb.disable_day_glow({"extras": {}}, 1000))


if __name__ == "__main__":
    unittest.main()
