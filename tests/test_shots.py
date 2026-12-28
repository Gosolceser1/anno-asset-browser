"""The shots that fly through the picture in slow motion."""
import math
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import disassembly  # noqa: E402
import figures  # noqa: E402
import gl_shots  # noqa: E402
import shots  # noqa: E402
import targets  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

SCENE = SimpleNamespace(whole=Box((-5, 0, -4), (5, 8, 4)), ground=0.0, size=15.0, height=8.0,
                        toward=(0.0, 1.0))
BOXES = [Box((-5, -0.1, -5), (5, 0, 5)), Box((-4, 0, -4), (4, 4, 4)), Box((-4, 4, -4), (4, 7, 4))]


class VolleyTests(unittest.TestCase):
    """The user: "they fly over the building not into the building"."""

    def setUp(self):
        self.points = {piece: own for piece, own in targets.on_boxes(BOXES).items() if piece}
        self.volley = shots.Volley(SCENE, self.points, 4.0)

    def test_every_shot_ends_on_a_wall_that_nothing_is_in_front_of(self):
        ends = {}
        for step in range(5000):
            for shot in self.volley.at(3.5 + step / 5000):
                ends[shot.way] = shot
        self.assertEqual(len(ends), shots.COUNT)
        places = [place for own in self.points.values() for place in own]
        for shot in ends.values():
            place = min(places, key=lambda at: math.dist(at, shot.place))
            self.assertLess(math.dist(place, shot.place), 0.05)
            x, y, z = (a + 0.5 * b for a, b in zip(place, shot.way))        # it goes into it
            self.assertTrue(any(all(low < at < high for low, at, high in zip(
                box.low, (x, y, z), box.high)) for box in BOXES[1:]), place)
            x, y, z = (a - 0.5 * b for a, b in zip(place, shot.way))        # out of the open
            self.assertFalse(any(all(low < at < high for low, at, high in zip(
                box.low, (x, y, z), box.high)) for box in BOXES[1:]), place)
        self.assertEqual(self.volley.at(self.volley.last + 1e-6), [])

    def test_what_they_hit_goes_when_they_are_there(self):
        self.assertAlmostEqual(min(own.at for own in self.volley.strikes.values()), 4.0)
        self.assertLessEqual(self.volley.last, 4.0 + shots.SPREADS)
        self.assertTrue(all(own.place in self.points[piece]
                            for piece, own in self.volley.strikes.items()))

    def test_they_fly_straight_and_none_hits_the_ground(self):
        one, two = self.volley.at(3.9), self.volley.at(3.91)
        for a, b in zip(one, two):
            self.assertAlmostEqual(math.dist(a.place, b.place), 0.01 * shots.FAST * 15.0)
            self.assertAlmostEqual(math.hypot(*a.way), 1.0)
        self.assertTrue(all(shot.place[1] > 0.0 for step in range(300)
                            for shot in self.volley.at(3.0 + step / 200)))


class SightTests(unittest.TestCase):
    def test_what_is_behind_a_wall_is_not_seen(self):
        points = {0: [(x / 10, 1.0, 2.0) for x in range(-20, 21)], 1: [(0.0, 1.0, -2.0)],
                  2: [(5.0, 1.0, -2.0)]}
        sight = targets.Sight(points, (0.0, 0.0, -1.0), 0.2)
        self.assertEqual({number for _u, _v, number, _point in sight.seen}, {0, 2})
        self.assertIsNone(sight.middle_of(1))
        self.assertAlmostEqual(sight.middle_of(0)[0], 0.0)

    def test_the_points_are_on_the_walls_and_large_walls_have_more(self):
        triangles = [(((0, 0, 0), (size, 0, 0), (0, size, 0)), (), 0) for size in (1.0, 4.0)]
        split = SimpleNamespace(boxes=BOXES[:2], piece_of=[0, 1])
        found = targets.on_walls(split, triangles * 1)
        self.assertGreater(len(found[1]), 0)
        self.assertGreaterEqual(len(found[1]), len(found.get(0, ())))
        self.assertTrue(all(z == 0.0 and x >= 0.0 and y >= 0.0 and x + y <= 4.0
                            for x, y, z in found[1]))


class EffectTests(unittest.TestCase):
    def flight(self, name=disassembly.FIRE):
        return disassembly.Disassembly(BOXES, box_around(BOXES), [[1], [2]], frozenset({0}), name)

    def test_they_come_in_while_time_nearly_stands_and_then_it_bursts(self):
        flight = self.flight()
        slow = [step / 50 for step in range(int(50 * flight.seconds))
                if flight.runs(step / 50) < 0.04]
        self.assertGreater(slow[-1] - slow[0], 4.0)
        self.assertTrue(all(len(flight.shots(at)) == shots.COUNT for at in slow))
        self.assertLess(max(math.hypot(*way) for way in flight.at(slow[-1])[0][1:]), 0.5)
        self.assertEqual(flight.shots(flight.seconds - 0.1), [])

    def test_other_effects_have_none(self):
        self.assertIsNone(self.flight("Blown up").shots(1.0))


class SlugTests(unittest.TestCase):
    def test_its_tip_is_where_the_shot_is_and_it_points_ahead(self):
        shot = shots.Shot((1.0, 2.0, 3.0), (0.6, 0.0, 0.8), 5.0, 0.5)
        matrix = gl_shots.stands(shot)
        self.assertEqual(matrix[12:15], shot.place)
        self.assertEqual(matrix[8:11], (0.3, 0.0, 0.4))
        side, up, ahead = matrix[0:3], matrix[4:7], matrix[8:11]
        for a, b in ((side, up), (up, ahead), (side, ahead)):
            self.assertAlmostEqual(sum(x * y for x, y in zip(a, b)), 0.0)

    def test_the_slug_is_whole(self):
        figure = gl_shots.slug()
        self.assertEqual(len(figure.corners) % (9 * figures.FLOATS) % 3, 0)
        self.assertTrue(all(map(math.isfinite, figure.corners)))
        self.assertLessEqual(max(figure.corners[2::figures.FLOATS]), 0.0)


if __name__ == "__main__":
    unittest.main()
