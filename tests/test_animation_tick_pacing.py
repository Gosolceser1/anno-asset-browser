"""The viewer's animation ticks stay on a fixed frame grid.

A tick used to wait a full 33 ms *after* its work, so 20 ms of pose and render
ran at 16.5 fps (measured with real Tk timers). The grid is now 8 ms: 125 fps
at 2-4 ms of work with 1 ms Windows timers. Frame values below are passed in.
"""
import os
import sys
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import mesh_viewer  # noqa: E402

DELAY = mesh_viewer.MeshViewer._next_tick_delay


def _at(seconds):
    return mock.patch.object(mesh_viewer.time, "perf_counter", return_value=seconds)


class TickPacingTests(unittest.TestCase):
    def test_work_comes_out_of_the_frame(self):
        viewer = types.SimpleNamespace(_tick_started=10.000)
        with _at(10.020):  # the tick spent 20 ms
            self.assertEqual(DELAY(viewer, 33), 13)

    def test_a_late_timer_is_made_up_on_the_next_frame(self):
        viewer = types.SimpleNamespace(_tick_started=10.000)
        with _at(10.005):
            self.assertEqual(DELAY(viewer, 33), 28)   # due at 10.033
        viewer._tick_started = 10.047                  # the timer fired 14 ms late
        with _at(10.052):
            self.assertEqual(DELAY(viewer, 33), 14)   # due at 10.066, not 10.085

    def test_overrunning_work_still_yields_to_the_event_loop(self):
        viewer = types.SimpleNamespace(_tick_started=10.000)
        with _at(10.030):
            DELAY(viewer, 33)
        viewer._tick_started = 10.034
        with _at(10.090):  # 56 ms of work: past the next frame too
            self.assertEqual(DELAY(viewer, 33), mesh_viewer.MIN_TICK_GAP_MS)

    def test_a_long_pause_starts_a_new_grid(self):
        viewer = types.SimpleNamespace(_tick_started=10.000, _tick_due=10_033.0)
        with _at(25.000):  # resumed 15 s later, outside a tick
            self.assertEqual(DELAY(viewer, 33), mesh_viewer.MIN_TICK_GAP_MS)
        self.assertAlmostEqual(viewer._tick_due, 25_000.0 + mesh_viewer.MIN_TICK_GAP_MS)


if __name__ == "__main__":
    unittest.main()
