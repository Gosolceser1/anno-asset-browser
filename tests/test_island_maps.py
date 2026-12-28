import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

import island_maps


class IslandMapTests(unittest.TestCase):
    def test_bitmask_expands_bits_lsb_first_to_grayscale_rgba(self):
        pixels = island_maps.bitmask_rgba(3, 2, "1")

        self.assertEqual(list(pixels), [
            1.0, 1.0, 1.0, 1.0,
            0.0, 0.0, 0.0, 1.0,
            0.0, 0.0, 0.0, 1.0,
            0.0, 0.0, 0.0, 1.0,
            0.0, 0.0, 0.0, 1.0,
            0.0, 0.0, 0.0, 1.0,
        ])

    def test_packed_values_split_high_and_low_bytes(self):
        pixels = island_maps.packed_values_rgba(2, 1, "4660 43981")

        self.assertAlmostEqual(pixels[0], 0x12 / 255.0)
        self.assertAlmostEqual(pixels[1], 0x34 / 255.0)
        self.assertEqual(list(pixels[2:4]), [0.0, 1.0])
        self.assertAlmostEqual(pixels[4], 0xAB / 255.0)
        self.assertAlmostEqual(pixels[5], 0xCD / 255.0)
        self.assertEqual(list(pixels[6:8]), [0.0, 1.0])

    def test_rejects_bad_dimensions_or_incomplete_map_data(self):
        with self.assertRaises(ValueError):
            island_maps.bitmask_rgba(0, 1, "0")

        with self.assertRaises(ValueError):
            island_maps.bitmask_rgba(9, 1, "0")

        with self.assertRaises(ValueError):
            island_maps.packed_values_rgba(2, 1, "1")


if __name__ == "__main__":
    unittest.main()
