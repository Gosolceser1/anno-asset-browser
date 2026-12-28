"""The way of the film camera through a building that hangs in the air in pieces."""
import math
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import flown_through  # noqa: E402
import tumbling  # noqa: E402


def wall(x, low, high, z=(-6.0, 6.0)):
    """Two triangles that stand across the way, at *x*."""
    a, b, c, d = (x, low, z[0]), (x, high, z[0]), (x, high, z[1]), (x, low, z[1])
    return [(a, b, c), (a, c, d)]


# Two walls across the way, one with its gap at the bottom, the other with it at the top.
WALLS = [*wall(-3.0, 4.0, 10.0), *wall(3.0, 0.0, 6.0)]
FIRST, LAST = (-20.0, 3.0, 0.0), (20.0, 3.0, 0.0)


def crossings(way, count=2000):
    """Where the way goes through the plane of each wall."""
    points = [way.at(number / count) for number in range(count + 1)]
    return {x: [one for one, two in zip(points, points[1:]) if (one[0] - x) * (two[0] - x) <= 0.0]
            for x in (-3.0, 3.0)}


class WayTests(unittest.TestCase):
    def test_it_goes_through_the_gaps_and_not_through_a_wall(self):
        way = flown_through.find(WALLS, 0.0, FIRST, LAST)
        found = crossings(way)
        self.assertTrue(all(point[1] < 4.0 or abs(point[2]) > 6.0 for point in found[-3.0]))
        self.assertTrue(all(point[1] > 6.0 or abs(point[2]) > 6.0 for point in found[3.0]))
        self.assertEqual((way.at(0.0), way.at(1.0)), (FIRST, LAST))

    def test_it_has_no_jumps_and_stays_over_the_ground(self):
        way = flown_through.find(WALLS, 0.0, FIRST, LAST)
        points = [way.at(number / 400) for number in range(401)]
        self.assertLess(max(map(math.dist, points, points[1:])), 0.4)
        self.assertGreater(min(point[1] for point in points), 0.0)

    def test_it_goes_by_the_middle_and_is_slower_there(self):
        way = flown_through.find(WALLS, 0.0, FIRST, LAST)
        self.assertLess(min(math.dist(way.at(number / 200), (0.0, 5.0, 0.0))
                            for number in range(201)), 4.0)
        self.assertTrue(0.3 < way.inside < 0.7)
        out = math.dist(way.at(0.0), way.at(0.02))
        self.assertLess(math.dist(way.at(way.inside), way.at(way.inside + 0.02)), 0.8 * out)

    def test_it_goes_under_a_roof_that_hangs_there(self):
        roof = [((-5.0, 9.0, -5.0), (5.0, 9.0, -5.0), (5.0, 9.0, 5.0)),
                ((-5.0, 9.0, -5.0), (5.0, 9.0, 5.0), (-5.0, 9.0, 5.0))]
        way = flown_through.find([*wall(-5.0, 0.0, 3.0, (-5.0, 5.0)), *roof], 0.0, FIRST, LAST)
        self.assertTrue(all(3.0 < point[1] < 9.0 for point in map(
            way.at, (number / 500 for number in range(501))) if abs(point[0]) < 5.0
            and abs(point[2]) < 5.0 and point[0] < -4.0))
        self.assertLess(way.at(way.inside)[1], 9.0)

    def test_without_a_way_there_is_none(self):
        self.assertIsNone(flown_through.find([], 0.0, FIRST, LAST))
        box = [corners for x in (-3.0, 3.0) for corners in wall(x, -1.0, 10.0)]
        turned = [tuple((z, y, x) for x, y, z in corners)
                  for corners in (*wall(-6.0, -1.0, 10.0, (-3.0, 3.0)),
                                  *wall(6.0, -1.0, 10.0, (-3.0, 3.0)))]
        lid = [((-3.0, 10.0, -6.0), (3.0, 10.0, -6.0), (3.0, 10.0, 6.0)),
               ((-3.0, 10.0, -6.0), (3.0, 10.0, 6.0), (-3.0, 10.0, 6.0))]
        self.assertIsNone(flown_through.find([*box, *turned, *lid], 0.0, FIRST, LAST))


class MovedTests(unittest.TestCase):
    def test_each_triangle_is_where_its_piece_is_then(self):
        spin = tumbling.Spin((0.0, 1.0, 0.0), (0.0, 0.0, 0.0), 1.0)
        flight = SimpleNamespace(at=lambda _seconds: (
            [(1.0, 0.0, 0.0), (0.0, 2.0, 0.0), (0.0, 0.0, 0.0)], [0.0, 0.0, 1.0],
            {1: (spin, 0.5 * math.pi)}))
        corners = (1.0, 0.0, 0.0), (2.0, 0.0, 0.0), (1.0, 1.0, 0.0)
        found = flown_through.moved([(corners,)] * 4, [0, 1, 2, 7], flight, 0.0,
                                    lambda number: 0 if number == 7 else number)
        self.assertEqual(len(found), 3)                     # the third is not drawn
        self.assertEqual(found[0], found[2])                # a small thing goes with its piece
        self.assertEqual(found[0][0], (2.0, 0.0, 0.0))
        for value, right in zip(found[1][0], (0.0, 2.0, -1.0)):
            self.assertAlmostEqual(value, right)


if __name__ == "__main__":
    unittest.main()
