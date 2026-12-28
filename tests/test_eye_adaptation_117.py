"""How far Anno 117 brightens a dark picture."""
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import eye_adaptation_117 as eye  # noqa: E402

NUMBERS = types.SimpleNamespace(darkest=-12.0, brightest=4.0, skip_dark=0.2, skip_bright=0.9,
                                least=1.0, speed_up=1.0, speed_down=0.8, goal=0.18)


class EyeAdaptationTests(unittest.TestCase):
    def test_dark_pictures_are_brightened_up_to_the_limit(self):
        def grey(value):
            return eye.wanted([(value,) * 3] * 100, NUMBERS, 12.0)
        self.assertEqual(grey(1.0), 1.0)
        self.assertEqual(grey(0.001), 12.0)
        self.assertAlmostEqual(grey(0.06), 3.0, delta=0.3)
        self.assertEqual(eye.wanted([], NUMBERS, 12.0), 1.0)

    def test_the_darkest_and_brightest_pixels_do_not_count(self):
        middle = [(0.06,) * 3] * 70
        self.assertEqual(eye.wanted(middle, NUMBERS, 12.0),
                         eye.wanted([(0.0,) * 3] * 20 + middle + [(9.0,) * 3] * 10,
                                    NUMBERS, 12.0))

    def test_it_moves_towards_the_goal_over_time(self):
        first = eye.step(1.0, 12.0, 0.1, NUMBERS)
        self.assertTrue(1.0 < first < eye.step(first, 12.0, 0.1, NUMBERS) < 12.0)
        self.assertAlmostEqual(eye.step(3.0, 3.0, 1.0, NUMBERS), 3.0)

    def test_the_limit_is_the_games(self):
        self.assertEqual(eye.limit("<EyeAdaptionMaxExposure>12</EyeAdaptionMaxExposure>"), 12.0)
        self.assertIsNone(eye.limit(""))

    def test_numbers_of_the_installed_game(self):
        numbers = eye.constants()
        if numbers is None:
            self.skipTest("Anno 117 is not installed")
        for name, value in vars(NUMBERS).items():
            self.assertAlmostEqual(getattr(numbers, name), value, 5, name)


if __name__ == "__main__":
    unittest.main()
