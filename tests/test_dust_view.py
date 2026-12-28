"""Dust between the camera and what breaks is thinner (floor_dust.Dust._clear_view)."""
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import billows  # noqa: E402
import floor_dust  # noqa: E402
import gl_viewer  # noqa: E402
from exploded_layout import Box  # noqa: E402

HOUSE = Box((-5.0, 0.0, -5.0), (5.0, 8.0, 5.0))


def thick(yaw, place):
    explosion = SimpleNamespace(split=SimpleNamespace(boxes=[HOUSE]), flight=None)
    dust = SimpleNamespace(viewer=SimpleNamespace(yaw=yaw))
    return floor_dust.FloorDust._clear_view(dust, place, 1.0, explosion)


class ViewTests(unittest.TestCase):
    def test_it_is_thinner_on_the_side_where_the_camera_really_is(self):
        for yaw in (0.0, 0.7, 2.1, 4.0):
            view = gl_viewer._mat_mul(gl_viewer._translate(0.0, 0.0, -30.0), gl_viewer._rot_y(yaw))
            near, far = view[2] * 6.0, view[10] * 6.0       # six before the middle, seen from there
            self.assertLess(thick(yaw, (near, 7.0, far)), 0.5)
            self.assertEqual(thick(yaw, (-near, 7.0, -far)), 1.0)

    def test_most_dust_at_the_ground_stays(self):
        self.assertGreater(thick(0.0, (0.0, 0.5, 7.0)), 0.75)

    def test_no_cloud_of_the_wave_is_higher_than_a_long_low_house(self):
        like = billows.Course(3.0, (0.0, 1.0), (0.0, 0.6), (0.5, 1.0), (1.0, 1.0))
        for kind in (billows.ROLLS, billows.HANGS):
            found = billows.raised(kind, like, (0.0,) * 3, (15.0, 6.0), 1.0, 60.0, 0.0,
                                   random.Random(2), mound=6.0)
            self.assertLessEqual(max(one.size for one in found),
                                 billows.FLAT * 6.0 * billows.UNEVEN[1])


if __name__ == "__main__":
    unittest.main()
