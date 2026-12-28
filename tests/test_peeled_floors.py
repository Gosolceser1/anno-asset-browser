"""Taking the top floors off a building (peeled_floors.py)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402

BOXES = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)), Box((-1, 6, -1), (11, 9, 11))]


class PeeledFloorTests(unittest.TestCase):
    def setUp(self):
        self.house = Explosion(Split([0], [[0, 1, 2]], BOXES, []), "Layers")

    def play(self):
        now = 1.0
        while self.house.step(now):
            now += 0.04
            self.assertLess(now, 9.0)

    def test_the_roof_floats_up_and_is_gone(self):
        self.assertTrue(self.house.peel(1))
        self.play()
        self.assertEqual(self.house.faded, [0.0, 0.0, 1.0])
        self.assertGreater(self.house.offsets[2][1], 0.0)
        self.assertEqual(self.house.offsets[:2], [(0.0, 0.0, 0.0)] * 2)
        self.assertTrue(self.house.is_hidden([2]))
        self.assertFalse(self.house.is_hidden([1]))
        self.assertEqual(self.house.arranged_boxes(), BOXES)        # the camera stays

    def test_the_lowest_floor_always_stays_and_all_comes_back(self):
        self.house.peel(9)
        self.play()
        self.assertEqual((self.house.peeled.number, self.house.faded), (2, [0.0, 1.0, 1.0]))
        self.house.peel(0)
        self.play()
        self.assertEqual((self.house.boxes(), self.house.faded), (BOXES, [0.0] * 3))

    def test_another_direction_has_no_floors(self):
        self.house.peel(1)
        self.house.turn_to("Outward")
        self.play()
        self.assertEqual(self.house.faded, [0.0] * 3)
        self.assertFalse(self.house.peel(1))


if __name__ == "__main__":
    unittest.main()
