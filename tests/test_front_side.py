"""Which side of a building the film camera takes for its front."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import front_side  # noqa: E402
from exploded_layout import Box  # noqa: E402

HOUSE = Box((-5, -2, -3), (5, 8, 3))
SUN = 0.8, 0.6, 0.0


def steps(yaw, wound=1):
    """A ramp that goes down into the ground on the side of that *yaw*."""
    out = math.sin(yaw), math.cos(yaw)
    places = [(out[0] * far + out[1] * aside, high, out[1] * far - out[0] * aside)
              for far, high, aside in ((3, 0.4, -1), (3, 0.4, 1), (5, -1.6, 1))]
    return places[::wound], (), 0


class FrontTests(unittest.TestCase):
    def test_the_front_is_where_the_steps_go_down(self):
        for side in range(4):
            for wound in (1, -1):
                sides = front_side.sides_of([steps(side * math.pi / 2, wound)], HOUSE, 0.0)
                yaw = front_side.yaw(sides, SUN)
                self.assertAlmostEqual(abs(math.remainder(yaw - side * math.pi / 2, math.tau)),
                                       front_side.CORNER)

    def test_without_steps_it_is_the_wide_side_in_the_sun(self):
        wall = (((-5, -2, 3), (5, -2, 3), (5, 8, 3)), (), 0)
        for sun, side in (((0.3, 0.8, 0.5), 0.0), ((0.3, 0.8, -0.5), math.pi)):
            sides = front_side.sides_of([wall], HOUSE, 0.0)
            self.assertEqual(sides.steps, (0.0, 0.0, 0.0, 0.0))
            yaw = front_side.yaw(sides, sun)
            self.assertAlmostEqual(abs(math.remainder(yaw - side, math.tau)), front_side.CORNER)
            self.assertGreater(math.sin(yaw) * sun[0], 0.0)     # towards the sun

    def test_a_sun_right_above_does_not_stop_it(self):
        sides = front_side.sides_of([], HOUSE, 0.0)
        self.assertTrue(math.isfinite(front_side.yaw(sides, (0.0, 1.0, 0.0))))


if __name__ == "__main__":
    unittest.main()
