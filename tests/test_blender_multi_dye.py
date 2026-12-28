"""Blender previews tint 117 MULTI_DYE people the way the built-in viewer does."""
import os
import sys
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

from blender_preview_utils import configure_anno_multi_dye, multi_dye_tint


class MultiDyeTintTests(unittest.TestCase):
    """model_common.fxh: albedo_linear *= lerp(1, raw palette texel, mask)."""

    def test_palette_value_is_the_linear_multiplier(self):
        self.assertEqual(multi_dye_tint((0.88, 0.56, 0.54)), [0.88, 0.56, 0.54])

    def test_white_palette_leaves_the_texture_unchanged(self):
        self.assertEqual(multi_dye_tint((1.0, 1.0, 1.0)), [1.0, 1.0, 1.0])

    def test_extra_alpha_and_out_of_range_values_are_clamped(self):
        self.assertEqual(multi_dye_tint((-1.0, 2.0, 0.5, 1.0)), [0.0, 1.0, 0.5])


class ConfigureMultiDyeTests(unittest.TestCase):
    def _material(self, anno_data):
        return SimpleNamespace(node_tree=object(),
                               get=lambda key, default=None: anno_data if key == "annoRda" else default)

    def test_material_without_palette_colours_is_left_alone(self):
        self.assertFalse(configure_anno_multi_dye(self._material({"dyeMaskTexture": 3}), None, {}))

    def test_material_without_mask_texture_is_left_alone(self):
        self.assertFalse(configure_anno_multi_dye(
            self._material({"multiDyeColors": [[0.5, 0.4, 0.3]]}), None, {}))


if __name__ == "__main__":
    unittest.main()
