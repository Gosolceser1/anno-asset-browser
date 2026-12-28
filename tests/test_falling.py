"""How something heavy comes down and comes to rest (falling.py)."""
import math
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import falling  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402


def same(one, other):
    """1 where two quaternions are the same turn."""
    return abs(sum(a * b for a, b in zip(one, other)))


class TurnTests(unittest.TestCase):
    def test_two_turns_one_after_the_other(self):
        """The same as to turn a point twice."""
        chance = random.Random(5)
        for _round in range(50):
            spins = []
            for _turn in range(2):
                way = [chance.uniform(-1, 1) for _axis in range(3)]
                long = math.hypot(*way)
                spins.append((tumbling.Spin(tuple(value / long for value in way), (0, 0, 0), 1.0),
                              chance.uniform(-3, 3)))
            point = tuple(chance.uniform(-5, 5) for _axis in range(3))
            want = point
            for spin, angle in spins:
                want = [a + b for a, b in zip(want, tumbling.shift(spin, angle, want))]
            axis, angle = tumbling.axis_angle(tumbling.then(*(
                tumbling.quaternion(*spin) for spin in spins)))
            found = tumbling.shift(tumbling.Spin(axis, (0, 0, 0), 1.0), angle, point)
            for a, b, c in zip(point, found, want):
                self.assertAlmostEqual(a + b, c)

    def test_no_turn_has_some_axis(self):
        self.assertEqual(tumbling.axis_angle((0.0, 0.0, 0.0, 1.0))[1], 0.0)


class RestTests(unittest.TestCase):
    def test_a_wall_falls_flat_and_outwards_and_a_slab_stays_as_it_is(self):
        wall, slab = Box((0, 0, 0), (0.4, 4, 6)), Box((0, 0, 0), (6, 0.4, 6))
        turn, half = falling.rest(wall, falling.UNTURNED, (1.0, 0.0), 0.0)
        self.assertAlmostEqual(half, 0.2)
        axis, angle = tumbling.axis_angle(turn)
        self.assertAlmostEqual(angle, 0.5 * math.pi)
        top = tumbling.shift(tumbling.Spin(axis, (0.2, 0, 3), 1.0), angle, (0.2, 4, 3))
        self.assertGreater(top[0], 3.9)         # its top went over to the outside
        turn, half = falling.rest(slab, falling.UNTURNED, (1.0, 0.0), 0.0)
        self.assertAlmostEqual(half, 0.2)
        self.assertAlmostEqual(same(turn, falling.UNTURNED), 1.0)

    def test_what_comes_leaning_lies_flat_too(self):
        box, chance = Box((0, 0, 0), (1, 2, 4)), random.Random(7)
        for _round in range(60):
            axis = [chance.uniform(-1, 1) for _axis in range(3)]
            long = math.hypot(*axis)
            leans = tumbling.about([value / long for value in axis], chance.uniform(-3, 3))
            turn, half = falling.rest(box, leans, (0.6, 0.8), chance.uniform(-1, 1))
            self.assertAlmostEqual(half, falling.halves(box, turn)[1])
            self.assertTrue(any(math.isclose(half, side) for side in (0.5, 1.0)), half)
            # It goes on over the side that is nearest to the ground, by a quarter turn at most.
            square = falling.squared(leans)
            self.assertGreater(same(square, leans), math.cos(math.radians(32)))

    def test_it_lies_askew_by_that_much(self):
        slab = Box((0, 0, 0), (6, 0.4, 6))
        turn, _half = falling.rest(slab, falling.UNTURNED, (1.0, 0.0), 0.5)
        self.assertAlmostEqual(tumbling.axis_angle(turn)[1], 0.5)


class TurningTests(unittest.TestCase):
    def test_it_goes_the_shorter_way_round(self):
        for sign in (1.0, -1.0):        # both quaternions are the same turn
            rests = tuple(sign * value for value in tumbling.about((0.0, 1.0, 0.0), 1.0))
            half = falling.Turning(falling.UNTURNED, rests).at(0.5)
            self.assertAlmostEqual(same(half, tumbling.about((0.0, 1.0, 0.0), 0.5)), 1.0)


class LandingTests(unittest.TestCase):
    def test_it_hits_the_ground_that_it_reaches_into(self):
        box = Box((0, -3, 0), (4, 5, 2))
        hit = falling.landing(box, 1.5, 0.4, 0.2)
        self.assertEqual(hit, falling.Landing(1.5, 0.4, (2.0, 0.2, 1.0), (2.0, 1.0), 1.0))
        self.assertEqual(falling.landing(box, 1.5, 0.4, -9.0, 0.3).place[1], -3)
        self.assertEqual(falling.landing(box, 1.5, 0.4, -9.0, 0.3).dusty, 0.3)


class FallTests(unittest.TestCase):
    RESTS = tumbling.about((1.0, 0.0, 0.0), 0.5 * math.pi)

    def fall(self, **more):
        return falling.Fall((0.0, 8.0, 0.0), falling.UNTURNED, (3.0, 0.0, 0.0), self.RESTS, 4.0,
                            **more)

    def test_it_falls_faster_and_faster_and_stops_where_it_hits(self):
        fall = self.fall()
        self.assertAlmostEqual(fall.lasts, 2.0)         # 8 = 4 / 2 * 2 ** 2
        heights = [fall.at(fall.lasts * step / 20)[0][1] for step in range(21)]
        steps = [a - b for a, b in zip(heights, heights[1:])]
        self.assertEqual(steps, sorted(steps))
        self.assertAlmostEqual(heights[-1], 0.0)
        self.assertEqual({fall.at(fall.lasts + more)[0][1] for more in (0.01, 0.2, 9.0)}, {0.0})

    def test_it_slides_on_a_little_and_then_lies_still(self):
        fall = self.fall()
        hit, slid, ended = (fall.at(at)[0][0] for at in (fall.lasts, fall.lasts + 0.1, fall.ends))
        self.assertTrue(2.0 < hit < slid < ended)
        self.assertAlmostEqual(ended, 3.0)
        self.assertEqual(fall.at(fall.ends), fall.at(fall.ends + 5.0))

    def test_it_turns_from_how_it_was_to_how_it_lies_also_once_more_round(self):
        leans = tumbling.about((0.0, 0.0, 1.0), 1.1)
        for over in (0, 1, 3):
            fall = falling.Fall((0, 8, 0), leans, (0, 0, 0), self.RESTS, 4.0, over=over)
            self.assertAlmostEqual(same(fall.at(0.0)[1], leans), 1.0)
            self.assertAlmostEqual(same(fall.at(fall.lasts)[1], self.RESTS), 1.0)

    def test_what_is_thrown_up_goes_up_first(self):
        fall = self.fall(up=6.0)
        self.assertGreater(fall.at(0.5)[0][1], 8.0)
        self.assertGreater(fall.lasts, 2.0)

    def test_even_the_shortest_fall_takes_a_moment(self):
        fall = falling.Fall((0, 0, 0), falling.UNTURNED, (0, 0, 0), self.RESTS, 4.0)
        self.assertEqual(fall.lasts, falling.LEAST)


if __name__ == "__main__":
    unittest.main()
