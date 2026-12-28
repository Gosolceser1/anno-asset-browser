"""Shells from a gun far away, each to the piece that it breaks."""
import math
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import artillery  # noqa: E402
import disassembly  # noqa: E402
import exploded_shows  # noqa: E402
import film_camera  # noqa: E402
import gun_crew  # noqa: E402
import shell_ride  # noqa: E402
import shelling  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

GROUND = Box((-8, -0.2, -8), (8, 0, 8))
FLOORS = [Box((-5, 4 * n, -5), (5, 4 * n + 4, 5)) for n in range(3)]
TOPS = [Box((-5, 12, -5), (-2, 15, 5)), Box((2, 12, -5), (5, 14, 5)), Box((-1, 12, -1), (1, 18, 1))]
BOXES = [GROUND, *FLOORS, *TOPS]


GUN = artillery.Artillery((), (), None, 0.5, (-2.0, 2.0, 0.0), (-0.8, 0.6, 0.0), math.radians(30.0),
                          ((-2.0, 0.0, -1.0), (2.0, 2.0, 1.0)))


def flight(name=disassembly.SHELLED, toward=(0.0, 1.0), gun=None):
    return disassembly.Disassembly(BOXES, box_around(BOXES), [[n] for n in range(len(BOXES))],
                                   frozenset({0}), name, toward=toward, gun=gun)


class ShellingTests(unittest.TestCase):
    def test_each_shell_ends_at_the_piece_that_breaks_then(self):
        shown = flight()
        found = {}
        for step in range(int(100 * shown.calm)):
            seconds = step / 100
            for shot in shown.shots(seconds):
                found[round(shot.thick, 6), shot.place[0]] = shot
        hits = [(way, hit) for way in set(shown._ways.values()) for hit in way.strikes if hit.way]
        self.assertEqual(len(hits), len(shown.gun.fires))
        for way, hit in hits:
            self.assertAlmostEqual(way.starts, hit.at)
            self.assertAlmostEqual(way.box.high[2], hit.place[2], 3)       # its side to the gun
            before = shown._barrage.at(hit.at - 0.01)
            self.assertLess(min(math.dist(shot.place, hit.place) for shot in before),
                            0.02 * shelling.FAR * box_around(BOXES).diagonal)
            self.assertLess(hit.way[2], 0.0)

    def test_nothing_moves_before_it_is_hit_and_the_last_one_takes_the_rest(self):
        shown = flight()
        self.assertEqual({way for way in shown.at(shown.bursts_at - 0.02)[0]}, {(0.0, 0.0, 0.0)})
        starts = [shown._ways[piece].starts for piece in range(1, len(BOXES))]
        last = shown._barrage.hits[-1]
        self.assertGreaterEqual(min(starts[:3]), last)
        self.assertLess(min(starts[3:]), last - 1.0)
        self.assertGreaterEqual(len(shown.gun.fires), 3)

    def test_nothing_that_stands_on_something_stays_when_that_goes(self):
        shown = flight()
        self.assertGreaterEqual(shown._ways[1].starts, shown._ways[4].starts)

    def test_the_gun_is_far_away_on_the_side_of_the_camera_and_has_time(self):
        for toward in ((0.0, 1.0), (0.6, -0.8)):
            shown = flight(toward=toward)
            gun, size = shown.gun, box_around(BOXES).diagonal
            x, _y, z = gun.places[0]
            self.assertAlmostEqual(math.hypot(x, z), shelling.FAR * size)
            self.assertGreater(x * toward[0] + z * toward[1], 0.0)
            self.assertEqual(gun.toward, tuple(-value for value in toward))
            self.assertGreaterEqual(gun.fires[0], 2.5)
            self.assertTrue(all(b - a >= 1.19 for a, b in zip(gun.fires, gun.fires[1:])))

    def test_every_gun_fires_once_and_stands_beside_the_others(self):
        gun = flight(gun=GUN).gun
        self.assertEqual(len(gun.fires), len(gun.places))
        for one, two in zip(gun.places, gun.places[1:]):
            self.assertGreaterEqual(math.dist(one, two), 1.4 * GUN.size)
        for place, muzzle in zip(gun.places, gun.muzzles):
            self.assertLess(math.dist(place, muzzle), GUN.size)
        self.assertLess(gun.ways[0][2], 0.0)            # to the building, and up
        self.assertGreater(gun.ways[0][1], 0.0)


class RideTests(unittest.TestCase):
    """The user: "we have to start camera from big berta till it shoots a shell and camera needs to
    follow the shell"."""

    def setUp(self):
        self.shown = flight(gun=GUN)
        self.whole = box_around(BOXES)
        self.last = (0.0, 6.0, 1.5 * self.whole.diagonal), self.whole.middle
        self.first = self.shown.gun.fires[0]
        self.hit = self.shown._clock.shown(self.shown._barrage.hits[0])

    def test_it_begins_close_to_the_gun_and_ends_on_the_whole_building(self):
        eye, at = self.shown.ride(0.0, self.last)
        self.assertLess(math.dist(eye, self.shown.gun.places[0]), 2.0 * GUN.size)
        place = shelling.gun_place(self.whole, 0.0, (0.0, 1.0))
        before = shell_ride.begins(self.whole, 0.0, (0.0, 1.0), place, GUN)
        self.assertLess(max(map(math.dist, before, (eye, at))), 1e-6)
        eye, _at = self.shown.ride(self.shown.calm, self.last)
        self.assertLess(math.dist(eye, self.last[0]), 0.1 * self.whole.diagonal)

    def test_it_stays_close_to_the_shell_until_that_goes_into_the_wall(self):
        for step in range(100):
            seconds = self.first + 2.0 + (self.hit - self.first - 2.02) * step / 99
            eye, at = self.shown.ride(seconds, self.last)
            shell = self.shown.shots(seconds)[0].place
            self.assertLess(math.dist(eye, shell), 0.42 * self.whole.diagonal)
            seen, looks = ([b - a for a, b in zip(eye, to)] for to in (shell, at))
            self.assertGreater(sum(a * b for a, b in zip(seen, looks)),
                               0.9 * math.hypot(*seen) * math.hypot(*looks))    # in the picture

    def test_it_brakes_softly_when_the_shell_goes_into_the_wall(self):
        """It lets the shell go ahead; before, it stopped as dead as that."""
        looks = [(at[0] - eye[0], at[2] - eye[2]) for eye, at in (
            self.shown.ride(self.hit - 0.8 + step / 120, self.last) for step in range(220))]
        yaws = [math.atan2(*look) for look in looks]
        turns = [math.remainder(b - a, math.tau) * 120 for a, b in zip(yaws, yaws[1:])]
        self.assertLess(max(abs(b - a) for a, b in zip(turns, turns[12:])), 0.03)

    def test_it_never_jumps_nor_turns_sharply_nor_goes_under_the_ground(self):
        views = [self.shown.ride(step / 60, self.last)
                 for step in range(int(60 * self.shown.calm))]
        ways = [shell_ride._unit(shell_ride._less(at, eye)) for eye, at in views]
        turns = [math.degrees(math.dist(a, b)) * 60 for a, b in zip(ways, ways[1:])]
        self.assertLess(max(turns), 55.0)
        self.assertLess(max(abs(b - a) for a, b in zip(turns, turns[1:])), 14.0)
        self.assertGreater(min(eye[1] for eye, _at in views), 0.0)

    def test_all_comes_down_when_the_camera_is_back(self):
        self.assertGreaterEqual(self.shown._barrage.hits[1],
                                self.shown._barrage.hits[0] + shell_ride.GOES_BACK - 0.2)

    def test_the_camera_waits_where_the_guns_are_drawn_and_fire(self):
        """With a deep foundation and birds in the air it stood 50 units beside them."""
        boxes = [*BOXES, Box((-6.0, -9.0, -6.0), (6.0, 0.0, 6.0)),
                 Box((20.0, 25.0, 3.0), (21.0, 26.0, 4.0))]
        split = SimpleNamespace(boxes=boxes, crowd=frozenset(), things=None, reaches=None)
        toward = 0.6, 0.8
        shown = disassembly.Disassembly(
            boxes, box_around(boxes), [(n,) for n in range(len(boxes))], frozenset({0}),
            disassembly.SHELLED, toward=toward, gun=GUN)
        with mock.patch.object(exploded_shows, "ground_in", return_value=frozenset({0})):
            stage = exploded_shows.stage_of(split)._replace(gun=GUN)
        camera = SimpleNamespace(_stage=stage.over_ground(), side=math.atan2(*toward))
        waits = film_camera.FilmCamera._beside_the_gun(camera)
        for one, other in zip(waits, shown.ride(0.0, self.last)):
            self.assertLess(math.dist(one, other), 1e-6)
        drawn = gun_crew.GunCrew.places(SimpleNamespace(gun=GUN), *stage.shelled, toward)
        for one, other in zip(drawn, shown.gun.places):
            self.assertLess(math.dist(one, other), 1e-6)

    def test_it_rides_without_a_gun_too(self):
        eye, _at = flight().ride(0.0, self.last)
        self.assertGreater(math.dist(eye, self.whole.middle), 10.0 * self.whole.diagonal)


class OtherTests(unittest.TestCase):
    def test_other_effects_have_no_gun(self):
        self.assertIsNone(flight("Blown up").gun)


if __name__ == "__main__":
    unittest.main()
