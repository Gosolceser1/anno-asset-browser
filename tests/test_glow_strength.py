"""The glow strengths of both games follow their own exe's rule."""
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import glow_strength

GLOBALS = "<GlowFactor>10</>\n<NightGlowFactor>0.1</>\n"


def shader(game, glow, night, text=GLOBALS, power=2.0):  # a test power, not the games'
    with mock.patch.object(glow_strength, "power", return_value=power), \
            mock.patch.object(glow_strength.debug_tools, "log") as log:
        return glow_strength.for_shader(game, glow, night, lambda _path: text), log


class GlowStrengthTests(unittest.TestCase):
    def test_117_raises_then_uses_the_globals_factors(self):
        (glow, night), _log = shader("117", 3.0, 4.0)
        self.assertAlmostEqual(glow, 90.0)
        self.assertAlmostEqual(night, 1.6)

    def test_1800_only_raises(self):
        self.assertEqual(shader("1800", 3.0, 4.0)[0], (9.0, 16.0))

    def test_missing_number_is_reported_and_does_not_glow(self):
        for game, night, text, power in (("1800", None, "", 2.0), ("117", 4.0, "<GlowFactor>10</>", 2.0)):
            with self.subTest(game=game):
                (glow, night_glow), log = shader(game, 3.0, night, text, power)
                self.assertGreater(glow, 0.0)
                self.assertEqual(night_glow, 0.0)
                self.assertEqual(log.call_args.kwargs["code"], "NF-LIGHTING")
        self.assertEqual(shader("117", 3.0, 4.0, power=None)[0], (0.0, 0.0))

    def test_installed_exes_hold_the_power(self):
        for game in ("117", "1800"):
            with self.subTest(game=game):
                if not glow_strength.engine_runtime.installed_root(game):
                    self.skipTest(f"Anno {game} is not installed")
                self.assertGreater(glow_strength.power(game), 1.0)


if __name__ == "__main__":
    unittest.main()
