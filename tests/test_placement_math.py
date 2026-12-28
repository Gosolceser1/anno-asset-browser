import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import package_glb


class PlacementMathTests(unittest.TestCase):
    def test_anno1800_placement_mirror_flips_world_x(self):
        world = [1.0, 0.0, 0.0, 0.0,
                 0.0, 1.0, 0.0, 0.0,
                 0.0, 0.0, 1.0, 0.0,
                 0.655, 0.396, 0.017, 1.0]
        mirrored = package_glb.mirror_1800_world_matrix(
            world)
        self.assertAlmostEqual(mirrored[12], -0.655)
        self.assertAlmostEqual(mirrored[13], 0.396)
        self.assertAlmostEqual(mirrored[14], 0.017)
        self.assertAlmostEqual(mirrored[0], 1.0)

    def test_anno1800_rotation_is_conjugated_not_only_translated(self):
        half = 0.7071067811865476
        world = [half, 0.0, -half, 0.0,
                 0.0, 1.0, 0.0, 0.0,
                 half, 0.0, half, 0.0,
                 0.0, 0.0, 0.0, 1.0]
        mirrored = package_glb.mirror_1800_world_matrix(
            world)
        self.assertAlmostEqual(mirrored[2], half)
        self.assertAlmostEqual(mirrored[8], -half)


if __name__ == "__main__":
    unittest.main()


class Anno117MirrorTests(unittest.TestCase):
    def test_117_and_1800_use_engine_x_mirror(self):
        uses = package_glb.uses_anno_1800_mesh_mirror
        self.assertTrue(uses("117"))
        self.assertTrue(uses("1800"))
        self.assertFalse(uses(""))
