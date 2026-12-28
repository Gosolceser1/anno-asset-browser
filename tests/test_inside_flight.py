"""The flight of the film camera into a building that is open from above."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import inside_flight  # noqa: E402


def room(long=20.0, wide=8.0, high=6.0, axis=(1.0, 0.0), wall=1.5):
    """Stands around a floor, and along its middle a *wall*."""
    def top(x, z):
        along, aside = abs(x * axis[0] + z * axis[1]), abs(-x * axis[1] + z * axis[0])
        if along > long + 4.0 or aside > wide + 4.0:
            return -math.inf
        rises = max((along - long) / 4.0, (aside - wide) / 4.0)
        if rises > 0.0:
            return high * rises
        return wall if aside < 0.8 and along < 0.8 * long else 0.0
    return SimpleNamespace(middle=(0.0, 0.0), axis=axis, floor_long=long, floor_wide=wide,
                           rim_long=long + 4.0, rim_wide=wide + 4.0, floor=0.0, rim=high, top=top,
                           lane=0.5 * wide)


class InsideTests(unittest.TestCase):
    ROOMS = room(), room(7.0, 6.0, 8.0, wall=0.0), room(axis=(0.6, 0.8)), room(40.0, 7.0, 5.0)

    def ways(self):
        for own in self.ROOMS:
            for yaw in (0.3, 1.4, -2.0):
                goes_in = inside_flight.entry(own, yaw)
                far = 2.2 * own.rim_long
                first, last = ((far * math.sin(at), 0.6 * far, far * math.cos(at))
                               for at in (goes_in, yaw))
                yield own, inside_flight.Inside(own, first, last), first, last

    def test_it_goes_down_to_the_floor_and_through_nothing(self):
        for own, inside, first, last in self.ways():
            eyes = [inside.at(step / 400)[0] for step in range(401)]
            for a, b in ((eyes[0], first), (eyes[-1], last)):
                self.assertLess(math.dist(a, b), 1e-6)
            for x, y, z in eyes:
                self.assertGreater(y, own.top(x, z) + 0.01 * own.rim, (x, y, z))
            self.assertLess(min(y for _x, y, _z in eyes), 0.45 * own.rim)

    def test_it_moves_and_turns_calmly_and_looks_back_at_the_end(self):
        for own, inside, _first, last in self.ways():
            steps = round(inside.seconds * 60)
            views = [inside.at(step / steps) for step in range(steps + 1)]
            turns = [math.degrees(b[1] - a[1]) * 60 for a, b in zip(views, views[1:])]
            self.assertLess(max(map(abs, turns)), 45.0)
            self.assertLess(max(abs(b - a) for a, b in zip(turns, turns[6:])), 12.0)
            for eye, yaw, pitch, _far in (views[0], views[-1]):       # it sees the building
                self.assertAlmostEqual(math.remainder(yaw - math.atan2(eye[0], eye[2]),
                                                      math.tau), 0.0, 1)
                self.assertGreater(pitch, 0.0)

    def test_it_goes_in_opposite_the_front(self):
        own = room(axis=(0.0, 1.0))
        self.assertAlmostEqual(abs(inside_flight.entry(own, 0.3)), math.pi)
        self.assertAlmostEqual(inside_flight.entry(own, 3.0), 0.0)


if __name__ == "__main__":
    unittest.main()
