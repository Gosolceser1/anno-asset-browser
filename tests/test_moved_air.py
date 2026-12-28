"""The waves of air that blasts and heavy blows send out, and the cloth that feels them."""
import math
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cloth  # noqa: E402
import cloth_rides  # noqa: E402
import moved_air  # noqa: E402
import tumbling  # noqa: E402
from falling import Landing  # noqa: E402

SIZE = 10.0


def strike(at, hard, x=0.0, z=0.0):
    return Landing(at, hard, (x, 0.0, z), (1.0, 1.0))


class WavesTests(unittest.TestCase):
    def blown(self, seconds, x, strikes=(strike(1.0, 1.0),)):
        air = moved_air.Air.at(moved_air.blows(strikes), seconds, SIZE)
        return air.push(x, 0.0)

    def test_what_hits_at_once_is_one_blow_and_soft_ones_are_none(self):
        found = moved_air.blows([strike(2.0, 0.6, 2.0), strike(1.0, 0.05), strike(2.05, 0.6),
                                 strike(3.0, 1.0)])
        self.assertEqual([blow.at for blow in found], [2.0, 3.0])
        self.assertAlmostEqual(found[0].place[0], 1.0)
        self.assertAlmostEqual(found[0].hard, math.sqrt(0.72))
        self.assertLessEqual(moved_air.blows([strike(0.0, 1.0)] * 50)[0].hard, moved_air.TOGETHER)

    def test_it_runs_out_pushes_away_and_then_sucks(self):
        reaches = 1.0 + 3.0 / (moved_air.FAST * SIZE)
        self.assertEqual(self.blown(reaches - 0.01, 3.0), (0.0, 0.0))
        self.assertGreater(self.blown(reaches + moved_air.FRONT, 3.0)[0], 5.0)
        self.assertLess(self.blown(reaches + moved_air.FRONT, -3.0)[0], -5.0)
        self.assertLess(self.blown(reaches + 2.0 * moved_air.LASTS, 3.0)[0], 0.0)
        self.assertEqual(self.blown(1.0 + moved_air.OVER, 3.0), (0.0, 0.0))
        near, far = (max(self.blown(1.0 + step / 100, x)[0] for step in range(200))
                     for x in (1.0, 12.0))
        self.assertGreater(near, 3.0 * far)

    def test_smoke_is_carried_off_but_not_what_is_born_later(self):
        def carried(seconds, age):
            return moved_air.Air.at(moved_air.blows([strike(1.0, 1.0)]), seconds, SIZE).drift(
                3.0, 0.0, age)[0]
        there = 1.0 + 3.0 / (moved_air.FAST * SIZE)
        self.assertEqual(carried(there - 0.01, 9.0), 0.0)
        far = [carried(there + step / 50, 99.0) for step in range(100)]
        self.assertGreater(max(far), 0.05 * SIZE)
        self.assertLess(far[-1], 0.75 * max(far))       # sucked back, not all the way
        self.assertLess(max(abs(b - a) for a, b in zip(far, far[1:])), 0.2 * max(far))
        self.assertLess(abs(carried(there + 1.9, 0.1)), 0.05 * max(far))
        self.assertLess(carried(there + 0.3, 0.05), 0.4 * carried(there + 0.3, 9.0))   # a flame

    def test_no_more_than_the_card_has_room_for(self):
        found = moved_air.blows([strike(0.2 * number, 1.0) for number in range(12)])
        self.assertEqual(len(moved_air.waves(found, 2.5)), moved_air.MOST)

    def test_the_mirrored_model_has_its_waves_on_the_other_side(self):
        air = moved_air.Air((moved_air.Wave(2.0, 1.0, 0.3, 5.0),), SIZE)
        x, z = air.push(4.0, 3.0)
        self.assertEqual(air.mirrored().push(-4.0, 3.0), (-x, z))


class Explosion:
    """One piece that is *away* and turned."""

    def __init__(self):
        self.split = SimpleNamespace(things=None, piece_of=[0])
        self.away, self.turns = (0.0, 0.0, 0.0), {}

    def offset_of(self, _number):
        return self.away

    def turned(self, _number, _point, _piece):
        return 0.0, 0.0, 0.0


class RidesTests(unittest.TestCase):
    def setUp(self):
        self.run = SimpleNamespace(steps=True, slots=[0], feels=None)
        model = SimpleNamespace(triangles=[(((0, 0, 0), (3, 0, 0), (0, 3, 0)), None, 0)])
        self.rides, self.explosion = cloth_rides.Rides([self.run], model), Explosion()

    def fly(self, steps, speed):
        for _step in range(steps):
            self.explosion.away = tuple(a + b / 60 for a, b in zip(self.explosion.away, speed))
            self.rides.feel(self.explosion, moved_air.STILL, 1 / 60)

    def test_it_feels_nothing_while_all_stands(self):
        self.fly(5, (0.0, 0.0, 0.0))
        self.assertIsNone(self.run.feels)

    def test_it_feels_how_fast_its_piece_goes_until_that_stands_again(self):
        self.fly(60, (6.0, 0.0, 0.0))
        self.assertAlmostEqual(self.run.feels[1][0], 6.0, 2)
        self.fly(90, (0.0, 0.0, 0.0))
        self.assertIsNone(self.run.feels)

    def test_nothing_is_faster_than_it_may(self):
        self.fly(60, (900.0, 0.0, 0.0))
        self.assertLessEqual(math.hypot(*self.run.feels[1]), cloth_rides.MOST + 1e-6)

    def test_on_a_piece_upside_down_it_hangs_to_the_top_of_that(self):
        self.explosion.turns = {0: (tumbling.Spin((1.0, 0.0, 0.0), (0, 0, 0), 1.0), math.pi)}
        self.fly(2, (0.0, 0.0, 0.0))
        for found, wanted in zip(self.run.feels[2], (0.0, 1.0, 0.0)):
            self.assertAlmostEqual(found, wanted)

    def test_it_forgets_all_when_the_model_is_whole(self):
        self.fly(30, (6.0, 0.0, 0.0))
        self.rides.feel(None, moved_air.STILL, 1 / 60)
        self.assertIsNone(self.run.feels)


class TurnedTests(unittest.TestCase):
    def test_a_way_turns_as_a_point_does(self):
        spin, way = tumbling.Spin((0.6, 0.0, 0.8), (0, 0, 0), 1.0), (1.0, 2.0, 3.0)
        turned = tumbling.turned(way, tumbling.quaternion(spin, 0.7))
        for a, b, c in zip(turned, way, tumbling.shift(spin, 0.7, way)):
            self.assertAlmostEqual(a, b + c)


if __name__ == "__main__":
    unittest.main()
