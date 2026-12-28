"""Where the camera stands so that an object fills the picture (framing)."""
import math
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import framing  # noqa: E402

YAW, PITCH = 0.7, 0.4
ACROSS, UP = 0.6, 0.35


def in_picture(points, outline, across=ACROSS, up=UP):
    """The extremes of *points* in the picture, 1 being the edge of its used part."""
    right, above, distance = outline.view(across, up)
    centre = outline.moved(outline.middle, right, above)
    toward = (math.sin(YAW) * math.cos(PITCH), math.sin(PITCH),
              math.cos(YAW) * math.cos(PITCH))
    seen = []
    for point in points:
        from_centre = [a - b for a, b in zip(point, centre)]
        x, y, z = (sum(a * b for a, b in zip(from_centre, axis))
                   for axis in (outline.right, outline.up, toward))
        seen.append((x / (distance - z) / across, y / (distance - z) / up))
    xs, ys = zip(*seen)
    return min(xs), max(xs), min(ys), max(ys)


class FramingTests(unittest.TestCase):
    def test_everything_is_inside_with_equal_room_on_opposite_sides(self):
        chance = random.Random(5)
        for stretch in ((1, 1, 1), (9, 1, 4), (1, 8, 1)):
            points = [tuple(chance.uniform(-side, side) for side in stretch)
                      for _ in range(500)]
            left, right, low, high = in_picture(points, framing.Outline(points, YAW, PITCH))
            self.assertAlmostEqual(max(right, high), 1.0)
            # The tighter direction touches both its edges.
            tight = (left, right) if right > high else (low, high)
            self.assertAlmostEqual(tight[0], -tight[1])
            self.assertGreaterEqual(min(left, low), -1.0 - 1e-9)

    def test_one_point_does_not_break_it(self):
        right, up, distance = framing.Outline([(1, 2, 3)], YAW, PITCH).view(ACROSS, UP)
        self.assertEqual((round(right, 9), round(up, 9), round(distance, 9)), (0, 0, 0))


if __name__ == "__main__":
    unittest.main()
