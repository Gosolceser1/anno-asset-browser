"""The leaves of a door that stand in the ground go with the building, not with the ground."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import model_parts  # noqa: E402
from exploded_layout import Box  # noqa: E402

GROUND, WALL, FLOOR = range(3)
BOXES = [Box((-2, -0.1, -2), (2, 0, 2)), Box((-1, 0, -1), (1, 0.8, 1)),
         Box((-1.2, 0.8, -1.2), (1.2, 1.4, 1.2))]


def piece_of(low, high, piece=GROUND):
    """The piece that a small thing from *low* to *high* has in the end."""
    made = model_parts._Numbers(1)
    made.boxes = list(BOXES)
    made.piece_of[0] = piece
    made.small = [(Box(low, high), [0], piece)]
    made.take_off_the_ground()
    assert made.small[0][2] == made.piece_of[0]
    return made.piece_of[0]


class DoorTests(unittest.TestCase):
    def test_a_leaf_goes_with_the_wall_beside_it_not_with_the_floor_on_it(self):
        self.assertEqual(piece_of((1.05, -0.7, -0.5), (1.1, 0.8, 0.5)), WALL)

    def test_a_leaf_away_from_the_walls_stays(self):
        self.assertEqual(piece_of((1.6, -0.7, -0.5), (1.65, 0.8, 0.5)), GROUND)

    def test_a_fence_that_only_stands_on_the_ground_stays(self):
        self.assertEqual(piece_of((1.05, -0.1, -0.5), (1.1, 0.8, 0.5)), GROUND)

    def test_a_thick_thing_stays(self):
        self.assertEqual(piece_of((1.05, -0.7, -0.5), (1.4, 0.8, 0.5)), GROUND)

    def test_what_is_on_the_building_stays_there(self):
        self.assertEqual(piece_of((1.05, -0.7, -0.5), (1.1, 0.8, 0.5), FLOOR), FLOOR)


if __name__ == "__main__":
    unittest.main()
