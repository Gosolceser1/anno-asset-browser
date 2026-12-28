"""The wind that an effect of the exploded view puts over that of the session."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import disassembly
import effect_wind
import session_winds
import weather


class EffectWindTests(unittest.TestCase):
    def test_its_names_are_those_of_the_menu(self):
        self.assertLessEqual(set(effect_wind.STRONGER), set(disassembly.STYLES))

    def test_the_storm_rises_blows_from_the_left_and_dies(self):
        shares = [getattr(effect_wind.gale(effect_wind.STORM, at, 5.0, (0.0, 1.0)), "share", 0.0)
                  for at in (0.0, 0.7, 3.0, 5.4, 6.0)]
        self.assertEqual((shares[0], shares[2], shares[4]), (0.0, 1.0, 0.0))
        self.assertTrue(0.0 < shares[1] < 1.0 and 0.0 < shares[3] < 1.0)
        full = effect_wind.gale(effect_wind.STORM, 3.0, 5.0, (0.0, 1.0))
        self.assertEqual(full.over(((0.0, 1.0), 0.5)), ((1.0, 0.0), 3.0))
        mirrored = effect_wind.gale(effect_wind.STORM, 3.0, 5.0, (0.0, 1.0), True)
        self.assertEqual(mirrored.way, (-1.0, 0.0))

    def test_the_whirlwind_comes_from_all_sides(self):
        ways = [effect_wind.gale(effect_wind.WHIRLWIND, at / 10, 9.0, (0.0, 1.0)).way
                for at in range(20, 40)]
        for x, z in ways:
            self.assertAlmostEqual(math.hypot(x, z), 1.0)
        self.assertLess(min(x for x, _z in ways), -0.9)
        self.assertGreater(max(x for x, _z in ways), 0.9)

    def test_an_earthquake_makes_no_wind(self):
        self.assertIsNone(effect_wind.gale("Shaken down by an earthquake", 3.0, 5.0, (0, 1)))

    def test_every_session_feels_it_and_forgets_it(self):
        session = weather.Session("x", (1.0, 0.0), lambda: None, None)
        session.use(weather.Even((0.0, 1.0)))
        calm = session.wind(1.0, 0.5)
        session.gale = effect_wind.Gale((1.0, 0.0), 6.0, 1.0)
        self.assertNotEqual(session.wind(1.0, 0.5), calm)
        self.assertEqual(session.wind(1.0, None), ((1.0, 0.0), None))
        session.gale = None
        self.assertEqual(session.wind(1.0, 0.5), calm)
        gale = effect_wind.Gale((1.0, 0.0), 6.0, 1.0)
        session_winds.blow(gale)
        self.assertTrue(all(own.gale is gale for own in session_winds.WINDS.values()))
        session_winds.blow(None)
        self.assertTrue(all(own.gale is None for own in session_winds.WINDS.values()))


if __name__ == "__main__":
    unittest.main()
