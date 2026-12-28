import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

from rdm_formats import RDM4_VERTEX_FORMAT_ITEMS, validate_rdm4_export


class RdmFormatTests(unittest.TestCase):
    def test_ui_choices_match_bundled_rdm4_supported_formats(self):
        supported = {
            "P4h_N4b_G4b_B4b_T2h",
            "P4h_N4b_G4b_B4b_T2h_I4b",
            "P4h_N4b_G4b_B4b_T2h_I4b_W4b",
        }

        self.assertEqual({item[0] for item in RDM4_VERTEX_FORMAT_ITEMS}, supported)
        for vertex_format in supported:
            validate_rdm4_export("Model", vertex_format)

    def test_unlisted_format_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "does not support vertex format"):
            validate_rdm4_export("Model", "P3f_N3f_G3f_T2f_T1f_T1f_T1f")

    def test_cloth_rdm_export_is_rejected_instead_of_mislabeled(self):
        with self.assertRaisesRegex(ValueError, "Anno cloth vertex format"):
            validate_rdm4_export("Cloth", "P4h_N4b_G4b_B4b_T2h")

    def test_material_vertex_format_must_match_export_format(self):
        with self.assertRaisesRegex(ValueError, "does not match material"):
            validate_rdm4_export(
                "Model",
                "P4h_N4b_G4b_B4b_T2h",
                ("P4h", "P4h_N4b_G4b_B4b_T2h_C4b_C4b"),
            )


if __name__ == "__main__":
    unittest.main()
