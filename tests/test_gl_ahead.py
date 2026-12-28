"""The materials of the hologram are recorded a few at a time (gl_ahead)."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_ahead  # noqa: E402


class AheadTests(unittest.TestCase):
    def setUp(self):
        self.states = SimpleNamespace(recorded={})
        self.seconds, self.applied = 0.0, []

    def frame(self, count=5, each=gl_ahead.SECONDS / 2):
        """The numbers that one frame does when a block takes *each* seconds."""
        self.applied = []

        def apply(number):
            self.applied.append(number)
            self.seconds += each

        self.ahead.go_on(self.states, count, apply, lambda: self.seconds)
        return self.applied

    def test_each_block_twice_in_order_and_then_nothing(self):
        self.ahead = gl_ahead.Ahead()
        done = [self.frame() for _ in range(6)]
        self.assertEqual(done, [[0, 1], [2, 3], [4, 0], [1, 2], [3, 4], []])

    def test_a_slow_block_does_not_stop_it(self):
        self.ahead = gl_ahead.Ahead()
        self.assertEqual([self.frame(2, 1.0) for _ in range(5)], [[0], [1], [0], [1], []])

    def test_it_begins_again_when_the_settings_were_forgotten(self):
        self.ahead = gl_ahead.Ahead()
        self.frame(1, 0.0)
        self.assertEqual(self.frame(1, 0.0), [])
        self.states.recorded = {}
        self.assertEqual(self.frame(1, 0.0), [0, 0])

    def test_nothing_to_draw(self):
        self.ahead = gl_ahead.Ahead()
        self.assertEqual(self.frame(0), [])


if __name__ == "__main__":
    unittest.main()
