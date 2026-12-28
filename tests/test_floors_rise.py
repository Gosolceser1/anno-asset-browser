"""The floors that lift off one after another (floors_rise.py, opening_shot.py)."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import floors_rise  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from opening_shot import AROUND, OpeningShot  # noqa: E402

BOXES = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)), Box((-1, 6, -1), (11, 9, 11))]


class RiseTests(unittest.TestCase):
    def setUp(self):
        self.house = Explosion(Split([0], [[0, 1, 2]], BOXES, []), "Layers")
        self.now = 1.0

    def play(self, seconds):
        for _step in range(round(seconds * 50)):
            self.house.step(self.now)
            self.now += 0.02

    def test_a_floor_shoots_up_fast_and_only_slows_down(self):
        way = [floors_rise.shoots(step / 100) for step in range(101)]
        self.assertEqual((way[0], way[-1]), (0.0, 1.0))
        self.assertEqual(way, sorted(way))
        self.assertGreater(way[35], 0.6)

    def test_the_pieces_go_off_with_a_bang_and_then_drift(self):
        way = [floors_rise.bursts(step / 100) for step in range(101)]
        self.assertEqual((way[0], way[-1]), (0.0, 1.0))
        self.assertEqual(way, sorted(way))
        self.assertGreater(way[20], 0.7)            # the bang
        self.assertLess(way[60], 0.99)              # still on their way

    def test_a_floor_hangs_still_at_the_top_before_it_bursts(self):
        rise = floors_rise.Rise(3, False)
        rise.now = floors_rise.ONE + 0.5 * floors_rise.HANGS
        self.assertEqual((rise.floor(0.0), rise.front(0.0)), (1.0, 0.0))
        self.assertLess(rise.floor(1.0), 1.0)       # the lowest is still going up

    def test_the_roof_leaves_first_and_all_arrive(self):
        self.house.open_to(1.0)
        self.play(0.5 * floors_rise.NEXT)
        ways = [offset[1] for offset in self.house.offsets]
        self.assertEqual(ways[1], 0.0)
        self.assertGreater(ways[2], 0.0)
        self.play(8.0)
        self.assertIsNone(self.house.rise)
        self.assertEqual(self.house.offsets, list(self.house.goal()))
        self.assertFalse(self.house.step(self.now))

    def test_floors_never_run_into_each_other(self):
        self.house.open_to(1.0)
        for _step in range(200):
            self.play(0.02)
            boxes = self.house.boxes()
            for below, above in zip(boxes, boxes[1:]):
                self.assertGreaterEqual(above.low[1] - below.high[1], -1e-9)

    def test_closing_half_way_goes_on_from_there(self):
        self.house.open_to(1.0)
        self.play(0.8)
        before = self.house.offsets[2][1]
        self.house.open_to(0.0)
        self.play(0.04)
        self.assertLess(abs(self.house.offsets[2][1] - before), 0.15 * before)
        self.play(3.0)
        self.assertEqual(self.house.boxes(), BOXES)

    def test_drawing_the_slider_does_not_play_it(self):
        self.house.open_to(0.4)
        self.assertIsNone(self.house.rise)


class ShotTests(unittest.TestCase):
    def setUp(self):
        self.viewer = SimpleNamespace(yaw=0.5, pitch=0.2)
        self.shot, self.rise = OpeningShot(self.viewer), floors_rise.Rise(3, False)

    def test_it_goes_around_and_settles(self):
        now = 1.0
        while self.shot.step(self.rise, now):
            now += 0.02
            self.assertLess(now, 9.0)
        self.assertAlmostEqual(self.viewer.yaw, 0.5 + AROUND)
        self.assertGreater(self.viewer.pitch, 0.4)

    def test_it_leaves_the_camera_to_the_film_camera(self):
        self.shot.step(self.rise, 0.0)
        self.shot.step(self.rise, 0.05)
        there = self.viewer.yaw, self.viewer.pitch
        self.shot.skip(self.rise)
        self.assertFalse(self.shot.step(self.rise, 0.1))        # nor does it begin late
        self.assertEqual((self.viewer.yaw, self.viewer.pitch), there)

    def test_it_lets_go_when_the_user_takes_the_camera(self):
        self.shot.step(self.rise, 1.0)
        self.shot.step(self.rise, 1.04)
        self.viewer.yaw = 2.0
        self.assertFalse(self.shot.step(self.rise, 1.08))
        self.assertFalse(self.shot.step(self.rise, 1.12))
        self.assertEqual(self.viewer.yaw, 2.0)


if __name__ == "__main__":
    unittest.main()
