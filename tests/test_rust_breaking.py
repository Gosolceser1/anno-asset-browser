"""The Rust library of the Show effects gives what the Python code beside it gives."""
import math
import os
import random
import sys
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import rigid_bodies  # noqa: E402
import rust_breaking  # noqa: E402
import test_collisions  # noqa: E402
import tumbling  # noqa: E402


def thrown_about(hits):
    """A Film in which every body goes anywhere, and its quaternion changes its sign at times."""
    chance, data = random.Random(7), array("f")
    for _frame in range(math.ceil(hits.seconds * rigid_bodies.FRAMES) + 1):
        for _body in hits.bodies:
            turn = [chance.gauss(0.0, 1.0) for _axis in range(4)]
            long = math.hypot(*turn)
            data.extend((*(chance.uniform(-2.0, 2.0) for _axis in range(3)), 0.0,
                         *(value / long for value in turn)))
    return rigid_bodies.Film(data, len(hits.bodies))


@unittest.skipIf(rust_breaking._library() is None, "the library is not there")
class RustBreakingTests(unittest.TestCase):
    def same(self, name):
        _flight, _broken, hits = test_collisions.CollisionTests().make(name)
        hits.ready(thrown_about(hits))
        spin = tumbling.Spin((0.6, 0.0, 0.8), (1.0, 2.0, -3.0), 1.0)
        looked = 0
        for number, at in hits.falls.items():
            for seconds in (at + 1e-6, at + 0.05, at + 0.19, at + 0.2, at + 1.234, 99.0):
                for turn in (None, (spin, 0.7), (spin, -2.9)):
                    own = number, seconds, (0.5, -1.0, 2.0), turn
                    rust, python = hits.poses(*own), hits._poses(*own)
                    self.assertEqual(len(rust), len(python))
                    for a, b in zip(rust, python):
                        self.assertEqual(a[2], b[2])
                        for one, other in zip((*a[0], *a[1]), (*b[0], *b[1])):
                            self.assertAlmostEqual(one, other, delta=1e-11)
                        looked += 1
        self.assertGreater(looked, 100)

    def test_the_chunks_are_where_python_has_them(self):
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree"):
            self.same(name)

    def test_without_the_library_python_does_it(self):
        _flight, _broken, hits = test_collisions.CollisionTests().make()
        hits.ready(thrown_about(hits))
        number, at = next(iter(hits.falls.items()))
        with mock.patch.object(rust_breaking, "_library", return_value=None):
            self.assertEqual(hits.poses(number, at + 1.0, (0, 0, 0), None),
                             hits._poses(number, at + 1.0, (0, 0, 0), None))

    def test_a_body_that_is_not_there_is_refused(self):
        homes = rust_breaking.Homes([(0.0, 0.0, 0.0)])
        film = rigid_bodies.Film(array("f", bytes(32)), 1)
        leaves = 0.0, 0.2, 1.0, (0.0,) * 3, (0.0,) * 3, None
        self.assertIsNone(rust_breaking.poses(film, 60, 1, homes, 1.0, leaves))
        self.assertIsNotNone(rust_breaking.poses(film, 60, 0, homes, 1.0, leaves))


if __name__ == "__main__":
    unittest.main()
