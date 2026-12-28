"""The dashed lines between the floors of an open building (plumb_lines.py)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import plumb_lines  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402

FLOORS = [Box((0, 0, 0), (10, 3, 10)), Box((1, 5, 1), (9, 8, 9))]


class PlumbLineTests(unittest.TestCase):
    def test_they_go_from_the_top_of_one_floor_to_the_foot_of_the_next(self):
        lines = plumb_lines.of(FLOORS, 20.0)
        self.assertEqual({(x, z) for (x, _y, z), _end in lines},
                         {(x, z) for x in (1.24, 8.76) for z in (1.24, 8.76)})
        self.assertEqual(min(start[1] for start, _end in lines), 3.0)
        self.assertLessEqual(max(end[1] for _start, end in lines), 5.0)
        self.assertGreater(max(end[1] for _start, end in lines), 4.8)

    def test_none_while_the_floors_are_together_or_side_by_side(self):
        self.assertEqual(plumb_lines.of([FLOORS[0], FLOORS[1].at((0, -2, 0))], 20.0), [])
        self.assertEqual(plumb_lines.of([FLOORS[0], FLOORS[1].at((30, 0, 0))], 20.0), [])

    def test_the_open_layers_have_them_and_one_floor_alone_has_none(self):
        boxes = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)),
                 Box((-1, 6, -1), (11, 9, 11))]
        house = Explosion(Split([0], [[0, 1, 2]], boxes, []), "Layers")
        self.assertEqual(house.guides(), [])
        house.open_to(1.0, at_once=True)
        self.assertGreater(len(house.guides()), 8)
        house.open_alone(0, 1)
        self.assertEqual(house.guides(), [])


if __name__ == "__main__":
    unittest.main()
