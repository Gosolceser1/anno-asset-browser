"""What hangs swings, what only stands on the ground falls over."""
import dataclasses
import math
import os
import sys
import unittest
from unittest import mock
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_shows  # noqa: E402
import loose_things  # noqa: E402
import small_things  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402


def sides(box):
    """The twelve triangles of *box*."""
    low, high = box.low, box.high
    found = []
    for axis in range(3):
        a, b = (axis + 1) % 3, (axis + 2) % 3
        for end in (low, high):
            corners = []
            for p, q in ((low, low), (high, low), (high, high), (low, high)):
                corner = [0.0] * 3
                corner[axis], corner[a], corner[b] = end[axis], p[a], q[b]
                corners.append(tuple(corner))
            found += [(corners[0], corners[1], corners[2]), (corners[0], corners[2], corners[3])]
    return found


HOUSE = Box((-5, 0, -5), (5, 8, 5))
YARD = Box((-10, -0.5, -10), (10, 0, 10))
BEAM = Box((5, 6, -0.1), (8, 6.2, 0.1))
SMALL = {
    "lamp": (Box((7, 5, -0.2), (7.4, 6, 0.2)), 0),
    "crate": (Box((8, 0, 6), (9, 1, 7)), 1),
    "window box": (Box((5, 3, 2), (5.5, 3.5, 3)), 0),       # on the wall
    "bird": (Box((-9, 5, -9), (-8.6, 5.4, -8.6)), 1),       # touches nothing
    "slab": (Box((-9, 0, 6), (-8, 0.1, 7)), 1),
}


def split():
    triangles, piece_of, numbers = [], [], []
    for piece, own in enumerate(((HOUSE, BEAM), (YARD,))):
        for box in own:
            triangles += sides(box)
            piece_of += [piece] * 12
            numbers += [piece] * 12
    for place, (box, host) in enumerate(SMALL.values()):
        triangles += sides(box)
        piece_of += [host] * 12
        numbers += [2 + place] * 12
    things = small_things.Things(array("H", numbers), 2, [host for _box, host in SMALL.values()],
                                 [box for box, _host in SMALL.values()])
    return SimpleNamespace(boxes=[HOUSE, YARD], things=things, piece_of=piece_of,
                           crowd=frozenset()), [(corners, None, 0) for corners in triangles]


class FindTests(unittest.TestCase):
    def test_it_waits_while_it_is_not_wanted_and_stops_when_the_model_is_gone(self):
        answers = [False, False, True]
        now = loose_things.time.perf_counter() - 1.0
        with mock.patch.object(loose_things.time, "sleep") as sleep:
            self.assertIsNotNone(loose_things._rested(now, lambda: answers.pop(0)))
            self.assertEqual(sleep.call_count, 3)
            self.assertIsNone(loose_things._rested(now, lambda: None))

    def test_the_plan_gives_all_that_may_touch(self):
        things = [(number, ((number, 0.0, 0.0), (number + 0.5, 1.0, 0.5))) for number in range(9)]
        plan = loose_things._Plan([(number, (whole, ())) for number, whole in things])
        for low, high in (((2.2, 0, 0), (2.4, 1, 0.2)), ((0.4, 0, 0), (1.1, 1, 0.2)),
                          ((-9, 0, -9), (99, 1, 99))):
            near = {thing[0] for thing in plan.near(low, high)}
            self.assertLessEqual({number for number, whole in things
                                  if loose_things._meet(low, high, *whole)}, near)

    def test_the_lamp_hangs_and_the_crate_stands_and_nothing_else_is_loose(self):
        hanging, standing = loose_things.find(*split())
        names = list(SMALL)
        self.assertEqual([names[number - 2] for number in hanging], ["lamp"])
        self.assertEqual({names[number - 2]: host for number, host in standing.items()},
                         {"crate": 1})
        (x, y, z), = hanging.values()
        self.assertAlmostEqual(x, 7.2)
        self.assertEqual((y, z), (6, 0))

    def test_a_large_wall_counts_though_all_its_corners_are_far_away(self):
        corners = ((-50.0, -50.0, 0.0), (50.0, -50.0, 0.0), (0.0, 90.0, 0.0))
        self.assertTrue(loose_things._cuts(corners, (-1, -1, -1), (1, 1, 1)))
        self.assertFalse(loose_things._cuts(corners, (-1, -1, 1), (1, 1, 2)))
        self.assertFalse(loose_things._cuts(corners, (40, 40, -1), (45, 45, 1)))

    def test_people_and_plants_are_left_alone(self):
        whole, triangles = split()
        whole.crowd = frozenset({2})
        self.assertEqual(loose_things.find(whole, triangles, plants={3}), ({}, {}))


class SwingTests(unittest.TestCase):
    STILL = (0.0, 0.0, 0.0)

    def swing(self, seconds, speed=lambda _at: (0.0, 0.0, 0.0), wind=lambda _at: (0.0, 0.0)):
        """How far its foot has gone to x, picture by picture."""
        lamp = loose_things.Swinging({7: (0.0, 5.0, 0.0)}, {7: Box((-.2, 4, -.2), (.2, 5, .2))})
        found = []
        for step in range(round(60 * seconds)):
            at = step / 60
            lamp.step(1 / 60, lambda _number, _point: speed(at), lambda _x, _z: wind(at))
            turn = lamp.turns().get(7)
            found.append(tumbling.shift(*turn, (0.0, 4.0, 0.0))[0] if turn else 0.0)
        return found

    def test_it_hangs_still_without_anything(self):
        self.assertEqual(set(self.swing(2.0)), {0.0})

    def test_a_gust_pushes_it_and_it_swings_back_less_each_time_until_it_hangs(self):
        found = self.swing(12.0, wind=lambda at: (12.0 if at < 0.4 else 0.0, 0.0))
        self.assertGreater(max(found[:60]), 0.1)
        self.assertLess(min(found), -0.05)
        self.assertGreater(max(found[:60]), -min(found))
        self.assertLess(max(map(abs, found[-60:])), 0.02)

    def test_it_stays_behind_when_its_wall_sets_off_and_swings_on_when_that_stops(self):
        found = self.swing(2.0, speed=lambda at: (2.0 if at < 0.5 else 0.0, 0.0, 0.0))
        self.assertEqual(found[0], 0.0)         # it went from the start on
        found = self.swing(2.0, speed=lambda at: (2.0 if 0.1 < at < 1.0 else 0.0, 0.0, 0.0))
        self.assertLess(min(found[:20]), -0.1)
        self.assertGreater(max(found[61:80]), found[60])

    def test_it_never_goes_over_what_it_hangs_on(self):
        found = self.swing(3.0, wind=lambda _at: (500.0, 0.0))
        self.assertLessEqual(max(found), math.sin(loose_things.MOST_TURNED) + 1e-6)


class PlayedTests(unittest.TestCase):
    """In a real effect, with a lamp on the wall and a crate in the yard."""

    def setUp(self):
        whole, triangles = split()
        self.loose = loose_things.find(whole, triangles)
        self.split = Split(whole.piece_of, [[0], [1]], whole.boxes, [], things=whole.things)
        self.explosion = Explosion(self.split)

    def play(self, flight, seconds):
        """Every sixtieth of a second ``(turns, how far each small thing is)``."""
        self.explosion.assemble(flight)
        self.explosion.loosen(self.loose)
        found = []
        for step in range(round(60 * seconds)):
            self.explosion.step(step / 60)
            found.append((dict(self.explosion.turns), dict(self.explosion.things_moved)))
        return found

    def test_a_blast_sets_the_lamp_swinging_without_a_jerk_and_throws_the_crate(self):
        flight = exploded_shows.flight_of(self.split, "Blown up", frozenset(), 30.0, (0.0, 1.0))
        (lamp,), (crate,) = self.loose
        found = self.play(flight, min(6.0, flight.calm))
        self.assertTrue(any(lamp in turns for turns, _moved in found))
        self.assertTrue(any(crate in turns and moved.get(crate, (0, 0, 0))[0]
                            for turns, moved in found))
        host = [tumbling.quaternion(*turns[lamp]) if lamp in turns else (0, 0, 0, 1)
                for turns, _moved in found]
        for one, two in zip(host, host[1:]):
            same = min(1.0, abs(sum(a * b for a, b in zip(one, two))))
            self.assertLess(2.0 * math.acos(same), 0.5)

    def test_turning_with_its_wall_and_by_itself_is_one_turn(self):
        wall = tumbling.Spin((0.0, 1.0, 0.0), (3.0, 0.0, 1.0), 1.0), 0.8
        own = tumbling.Spin((1.0, 0.0, 0.0), (0.0, 5.0, 0.0), 1.0), 0.4
        spin, angle = tumbling.both(own, wall)
        point = 0.5, 4.0, 0.2
        swung = [a + b for a, b in zip(point, tumbling.shift(*own, point))]
        right = [a + b for a, b in zip(swung, tumbling.shift(*wall, swung))]
        one = dataclasses.replace(spin, pivot=own[0].pivot)
        got = [a + b + c for a, b, c in zip(point, tumbling.shift(one, angle, point),
                                            tumbling.shift(*wall, own[0].pivot))]
        for a, b in zip(got, right):
            self.assertAlmostEqual(a, b)


if __name__ == "__main__":
    unittest.main()
