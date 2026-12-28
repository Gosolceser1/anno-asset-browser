"""Banners that flap in the blast of a Show effect (banner_flaps)."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import banner_flaps  # noqa: E402
import effect_wind  # noqa: E402
import moved_air  # noqa: E402
import plant_wind_1800  # noqa: E402


def sheet(left, right, z, bottom=0.0, top=2.0, looks=1.0):
    """(corners, positions, normals) of an upright sheet from *left* to *right*."""
    return ([0, 1, 2, 0, 2, 3],
            [(left, bottom, z), (right, bottom, z), (right, top, z), (left, top, z)],
            [(0.0, 0.0, looks)] * 4)


def together(*parts):
    corners, positions, normals = [], [], []
    for own, places, looks in parts:
        corners += [len(positions) + one for one in own]
        positions += places
        normals += looks
    return corners, positions, normals


class SheetTests(unittest.TestCase):
    def test_a_banner_on_a_wall_swings_away_from_it(self):
        for looks in (1.0, -1.0):
            found = banner_flaps.sheets(*sheet(0.0, 1.0, 5.0, looks=looks))
            self.assertEqual(set(found), {0, 1, 2, 3})
            self.assertTrue(found[0].walled)
            self.assertAlmostEqual(found[0].way[1], looks)
            self.assertEqual((found[0].share(2.0), found[0].share(0.0)), (0.0, 1.0))

    def test_both_sides_of_a_free_banner_go_the_same_way(self):
        found = banner_flaps.sheets(*together(sheet(0.0, 1.0, 5.0), sheet(0.0, 1.0, 5.0, looks=-1.0)))
        self.assertEqual(len(set(found.values())), 1)
        self.assertFalse(found[0].walled)

    def test_banners_beside_each_other_hang_on_their_own(self):
        found = banner_flaps.sheets(*together(sheet(0.0, 1.0, 5.0), sheet(3.0, 4.0, 5.0)))
        self.assertNotEqual(found[0].place, found[4].place)

    def test_what_lies_flat_or_is_thick_does_not_flap(self):
        lies = [0, 1, 2], [(0.0, 1.0, 0.0), (1.0, 1.0, 0.0), (1.0, 1.0, 1.0)], [(0.0, 1.0, 0.0)] * 3
        self.assertEqual(banner_flaps.sheets(*lies), {})
        corner = together(sheet(0.0, 2.0, 0.0), (
            [0, 1, 2], [(0.0, 0.0, 0.0), (0.0, 0.0, 2.0), (0.0, 2.0, 2.0)], [(1.0, 0.0, 0.0)] * 3))
        self.assertEqual(banner_flaps.sheets(*corner), {})


class FlapTests(unittest.TestCase):
    def test_it_calms_down_and_hangs_still(self):
        blows = [moved_air.Blow(1.0, (0.0, 0.0), 1.0)]
        self.assertEqual(banner_flaps.flaps(blows, 0.9), ())
        strong = [banner_flaps.flaps(blows, 1.0 + gone)[0].strong for gone in (0.1, 0.5, 1.5, 3.0)]
        self.assertEqual(strong, sorted(strong, reverse=True))
        self.assertLess(strong[-1], 0.02)
        self.assertEqual(banner_flaps.flaps(blows, 1.0 + banner_flaps.OVER), ())

    def test_no_blow_ends_with_a_jerk_when_there_are_many(self):
        blows = [moved_air.Blow(0.13 * number, (float(number), 0.0), 0.5 + 0.5 * (number % 3) / 2)
                 for number in range(30)]

        def strengths(seconds):
            return {flap.x: flap.strong for flap in banner_flaps.flaps(blows, seconds)}
        before = strengths(1.0)
        for step in range(1, 3000):
            now = strengths(1.0 + step * 0.001)
            self.assertLessEqual(len(now), banner_flaps.MOST)
            for place in before.keys() - now.keys():
                self.assertLess(before[place], 0.03)
            before = now

    def test_the_air_of_an_effect_brings_them_along_and_mirrors_them(self):
        air = moved_air.Air.at([moved_air.Blow(0.0, (2.0, 1.0), 1.0)], 0.2, 10.0)
        self.assertEqual(air.mirrored().flaps[0].x, -2.0)
        self.assertEqual(moved_air.STILL.flaps, ())


class ShaderTests(unittest.TestCase):
    def test_the_numbers_are_floats_and_the_names_are_known(self):
        self.assertNotIn("@FLAPS@", plant_wind_1800.GLSL)
        for name in banner_flaps.UNIFORMS:
            self.assertIn(name, plant_wind_1800.UNIFORMS)
            self.assertIn(name, plant_wind_1800.SHADOW_UNIFORMS)
        self.assertTrue(math.isfinite(banner_flaps.ANGLE))

    def test_without_an_effect_nothing_is_sent_that_moves(self):
        sent = {}

        class Gl:
            def __getattr__(self, name):
                return lambda place, *values: sent.__setitem__(place, values)
        banner_flaps.bind(Gl(), lambda name: name, (), 1.0, None)
        self.assertEqual(sent, {"u_flap_count": (0,), "u_flap_storm": (0.0, 0.0, 0.0)})
        banner_flaps.bind(Gl(), lambda name: name, (), 1.0, effect_wind.Gale((1.0, 0.0), 6.0, 0.5))
        self.assertEqual(sent["u_flap_storm"], (1.0, 0.0, 0.5))


if __name__ == "__main__":
    unittest.main()
