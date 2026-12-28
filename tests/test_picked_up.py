"""A piece of the burst building that is clicked or pushed (picked_up.py)."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import picked_up  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402

BOXES = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)), Box((-1, 6, -1), (11, 9, 11)),
         Box((3, 3.5, 10), (6, 5.5, 10.4))]
TOWARD = (0.8, 0.0, 0.6)


class PickedUpTests(unittest.TestCase):
    def setUp(self):
        self.house = Explosion(Split([0], [[0, 1, 2, 3]], BOXES, []), "Layers")
        self.house.open_to(1.0, at_once=True)
        self.now = 1.0
        self.play(4.0)

    def play(self, seconds):
        for _step in range(round(seconds * 50)):
            self.house.step(self.now, plays=True)
            self.now += 0.02

    def test_a_clicked_piece_comes_out_faces_the_camera_and_stops(self):
        self.house.lift(3, TOWARD)
        self.play(1.0)
        self.assertEqual(self.house.lifted, {3})
        out, turn = self.house.offsets[3], self.house.turns[3]
        self.play(2.0)
        self.assertLess(math.dist(self.house.offsets[3], out), 1.0e-9)
        self.assertAlmostEqual(self.house.turns[3][1], turn[1])
        spin, angle = turn
        middle = spin.pivot
        front = [b - a + c for a, b, c in zip(middle, (middle[0], middle[1], middle[2] + 1.0),
                                              tumbling.shift(spin, angle, (
                                                  middle[0], middle[1], middle[2] + 1.0)))]
        for a, b in zip(front, TOWARD):
            self.assertAlmostEqual(a, b)
        home = self.house.goal()[3]
        self.assertAlmostEqual(math.dist(out, home),
                               picked_up.OUT * self.house._home.diagonal)

    def test_it_comes_along_the_line_of_sight_and_stays_under_the_mouse(self):
        view = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -5, -4, -60, 1]
        eye = picked_up.eye_of([1] * 11 + [-1] + [0] * 4, view)
        self.assertEqual(eye, (5, 4, 60))
        self.assertIsNone(picked_up.eye_of([1] * 11 + [0] + [0] * 4, view))
        at = [a + b for a, b in zip(BOXES[3].middle, self.house.offsets[3])]
        self.house.lift(3, TOWARD, eye)
        self.play(1.0)
        now = [a + b for a, b in zip(BOXES[3].middle, self.house.offsets[3])]
        seen, before = ([(own[axis] - eye[axis]) / (own[2] - eye[2]) for axis in (0, 1)]
                        for own in (now, at))
        for a, b in zip(seen, before):
            self.assertAlmostEqual(a, b, delta=0.02)

    def test_in_the_view_of_another_lod_it_is_out_at_once(self):
        self.house.lift(3, TOWARD, at_once=True)
        out = self.house.offsets[3]
        self.play(1.0)
        self.assertLess(math.dist(self.house.offsets[3], out), 1.0e-9)
        self.assertGreater(math.dist(out, self.house.goal()[3]), 1.0)

    def test_let_go_it_drifts_with_the_others_again(self):
        self.house.lift(3, TOWARD)
        self.play(1.0)
        self.house.lift(None, TOWARD)
        self.play(1.0)
        self.assertEqual(self.house._lifts, [])
        self.assertLess(math.dist(self.house.offsets[3], self.house.goal()[3]),
                        0.03 * self.house._home.diagonal)

    def test_what_stays_on_its_floor_is_not_lifted(self):
        self.house.lift(1, TOWARD)
        self.assertEqual(self.house.lifted, frozenset())
        self.assertIsNone(self.house.flying(1))

    def test_a_push_glides_on_slower_and_slower_and_stays_there(self):
        self.assertEqual(self.house.held_with(3), [3])
        self.house.push([3], (6.0, 0.0, 0.0))
        ways = []
        for _step in range(4):
            self.play(0.5)
            ways.append(self.house._by_hand[3][0])
        steps = [b - a for a, b in zip([0.0, *ways], ways)]
        self.assertEqual(steps, sorted(steps, reverse=True))
        self.play(8.0)
        rests = self.house._by_hand[3]
        self.assertGreater(rests[0], 1.0)
        self.play(1.0)
        self.assertEqual(self.house._by_hand[3], rests)

    def test_closed_all_is_back_what_was_pushed_too(self):
        self.house.push([3], (6.0, 0.0, 0.0))
        self.play(0.3)
        self.house.open_to(0.0)
        self.play(9.0)
        self.assertEqual(self.house._by_hand, {})
        self.assertFalse(any(any(way) for way in self.house.offsets))

    def test_a_point_on_a_turned_piece_is_found_where_it_is_at_home(self):
        point = 4.0, 5.0, 10.4
        now = [a + b + c for a, b, c in zip(point, self.house.offsets[3],
                                            self.house.turned(3, point))]
        for a, b in zip(self.house.home_point(3, now), point):
            self.assertAlmostEqual(a, b)

    def test_what_is_as_deep_as_wide_is_only_set_upright(self):
        self.assertEqual(picked_up.front(BOXES[0], (0, 0, 0), TOWARD), (0.0, 0.0, 0.0, 1.0))


if __name__ == "__main__":
    unittest.main()
