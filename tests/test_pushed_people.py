"""Who stands on the ground when a building is taken apart comes to lie on that ground."""
import math
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import pushed_people  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402

GROUND = Box((0.0, -1.0, 0.0), (10.0, 0.0, 10.0))
PERSON = Box((7.0, 0.0, 4.0), (8.0, 2.0, 6.0))


class HeldTests(unittest.TestCase):
    def test_a_way_ends_within_the_ground(self):
        held = pushed_people.held
        self.assertEqual(held((5.0, 0.0, 5.0), (2.0, 0.0, -2.0), GROUND), 1.0)
        for feet, way in (((5.0, 0.0, 5.0), (9.0, 0.0, 1.0)), ((5.0, 0.0, 3.0), (1.0, 0.0, -30.0))):
            share = held(feet, way, GROUND)
            for axis in (0, 2):
                self.assertTrue(1.3 - 1e-9 <= feet[axis] + share * way[axis] <= 8.7 + 1e-9)
        self.assertEqual(held((12.0, 0.0, 5.0), (3.0, 0.0, 0.0), GROUND), 0.0)

    def flight(self, gone):
        def push(_feet):
            return (20.0, 1.0, 0.0), None, 0.5, gone
        return SimpleNamespace(uncut={0}, calm=5.0, pushes=lambda seconds: push,
                               on_the_ground=lambda: {1: 0})

    def test_who_would_lie_beyond_the_edge_goes_less_far(self):
        split = SimpleNamespace(boxes=[GROUND, PERSON], crowd=())
        [(way, _spin, angle, _gone)] = pushed_people.PushedPeople(
            split, self.flight(0.0)).at(1.0).values()
        self.assertAlmostEqual(way[0], 8.7 - 7.5)
        self.assertEqual((way[1], angle), (1.0, 0.5))

    def test_who_is_swept_away_goes_as_far_as_ever(self):
        split = SimpleNamespace(boxes=[GROUND, PERSON], crowd=())
        [found] = pushed_people.PushedPeople(split, self.flight(1.0)).at(1.0).values()
        self.assertEqual(found[0], (20.0, 1.0, 0.0))


class CrateTests(unittest.TestCase):
    def test_it_falls_on_its_side_and_never_goes_into_the_ground(self):
        sides = 1.0, 2.0, 0.6
        for spin in (tumbling.Spin((0.0, 0.0, -1.0), (0, 0, 0), 1.0),
                     tumbling.Spin((0.6, 0.0, 0.8), (0, 0, 0), 1.0)):
            for step in range(9):
                way, _spin, angle, _gone = pushed_people._on_its_side(
                    sides, (1.0, 0.0, 0.0), spin, step * math.pi / 8, 0.0)
                lowest = min(way[1] + y + tumbling.shift(spin, angle, (x, y, z))[1]
                             for x in (-.5, .5) for y in (0, 2) for z in (-.3, .3))
                self.assertAlmostEqual(lowest, 0.0)
                self.assertAlmostEqual(way[0], pushed_people.HEAVY)


if __name__ == "__main__":
    unittest.main()
