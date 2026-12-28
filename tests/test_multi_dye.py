"""117 MULTI_DYE materials: palette colours per mask channel, per instance."""
import io
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import cfg_text  # noqa: E402
import glb_materials  # noqa: E402

SKIN = """<Materials><Config><ConfigType>MATERIAL</ConfigType>
<Name>01_unit</Name><ShaderID>8</ShaderID>
<cModelDiffTex>data/base/graphics/library/units/skin/plus/m_plus_01_gray_diff.psd</cModelDiffTex>
<DYE_MASK_ENABLED>1</DYE_MASK_ENABLED>
<cDyeMask>data/base/graphics/library/units/skin/plus/m_plus_01_mask.psd</cDyeMask>
<MULTI_DYE_ENABLED>1</MULTI_DYE_ENABLED>
<cMultiDyeColorVariationTex>data/base/graphics/library/units/skin/dye/skin_dye_01.psd</cMultiDyeColorVariationTex>
<MULTI_DYE_CHANNEL_COUNT>{channels}</MULTI_DYE_CHANNEL_COUNT>
</Config></Materials>"""

PALETTE = [[(225, 144, 138), (190, 115, 100), (167, 98, 83), (132, 81, 69)],
           [(138, 92, 48), (45, 29, 15), (25, 12, 9), (11, 8, 8)]]


def palette_png():
    from PIL import Image
    image = Image.new("RGB", (4, 2))
    for row, colours in enumerate(PALETTE):
        for column, colour in enumerate(colours):
            image.putpixel((column, row), colour)
    out = io.BytesIO()
    image.save(out, "PNG")
    return out.getvalue()


def raw(colour):
    return tuple(round(channel * 255) for channel in colour)


class MultiDyeTests(unittest.TestCase):
    def test_record_keeps_mask_palette_and_channel_count(self):
        record = cfg_text.material_records(SKIN.format(channels=1))[0]
        self.assertFalse(record["dye_mask_enabled"])  # not the owner colour
        self.assertTrue(record["dye_mask"].endswith("m_plus_01_mask.psd"))
        self.assertTrue(record["multi_dye_palette"].endswith("skin_dye_01.psd"))
        self.assertEqual(record["multi_dye_channels"], 1)

    def test_one_channel_reads_only_the_first_row(self):
        columns = glb_materials.multi_dye_columns(
            lambda _path, _cfg: palette_png(), "skin_dye_01.psd", "a.cfg", channels=1)
        self.assertEqual([[raw(colour) for colour in column] for column in columns],
                         [[colour] for colour in PALETTE[0]])

    def test_two_channels_take_one_column_for_skin_and_hair(self):
        columns = glb_materials.multi_dye_columns(
            lambda _path, _cfg: palette_png(), "skin_dye_01.psd", "a.cfg", channels=2)
        self.assertEqual([tuple(map(raw, column)) for column in columns],
                         list(zip(*PALETTE)))

    def test_unreadable_palette_gives_no_colours(self):
        self.assertEqual(glb_materials.multi_dye_columns(
            lambda _path, _cfg: b"", "missing.psd", "a.cfg"), [])


class TransparentDecalTests(unittest.TestCase):
    def test_detail_only_decal_draws_nothing(self):
        import package_glb
        self.assertTrue(package_glb.decal_draws_nothing(
            {"diffuse": "data/base/graphics/engine/default_model_transparent_v2_diff.psd"}))
        self.assertFalse(package_glb.decal_draws_nothing(
            {"diffuse": "data/base/graphics/celtic/maps/ground_diff.psd"}))
        self.assertFalse(package_glb.decal_draws_nothing({"diffuse": ""}))


if __name__ == "__main__":
    unittest.main()
