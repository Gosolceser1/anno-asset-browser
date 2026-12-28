"""The turntable of the exploded view."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import turntable


class TurntableTests(unittest.TestCase):
    def setUp(self):
        self.asked, self.later = [], []
        self.viewer = SimpleNamespace(
            yaw=0.0, drag=None, _destroyed=False, moving=False, shows=True,
            is_moving=lambda: self.viewer.moving, _viewer_visible=lambda: self.viewer.shows,
            _schedule_drag_render=lambda: self.asked.append(1),
            after=lambda _ms, call: self.later.append(call) or "id", after_cancel=self.fail)
        self.table = turntable.Turntable(self.viewer)

    def turned(self, *moments):
        for now in moments:
            self.table.before_frame(now)
        return self.viewer.yaw

    def test_it_rests_until_it_is_switched_on(self):
        self.assertEqual(self.turned(1.0, 1.05), 0.0)
        self.table.after_frame()
        self.assertEqual(self.asked, [])

    def test_it_turns_with_time_and_a_slow_frame_does_not_make_it_jump(self):
        self.table.switch()
        self.assertAlmostEqual(self.turned(1.0, 1.05), math.tau * 0.05 / turntable.ROUND_SECONDS)
        self.assertAlmostEqual(self.turned(9.0), math.tau * 0.15 / turntable.ROUND_SECONDS)

    def test_it_waits_while_one_drags_and_goes_on_from_there(self):
        self.table.switch()
        self.viewer.drag = (0, 0, 1)
        self.assertEqual(self.turned(1.0, 1.05, 1.1), 0.0)
        self.viewer.drag = None
        self.assertAlmostEqual(self.turned(1.12), math.tau * 0.02 / turntable.ROUND_SECONDS)

    def test_it_asks_for_frames_only_where_nothing_else_does(self):
        self.table.switch()
        self.asked.clear()
        self.viewer.moving = True
        self.table.after_frame()
        self.assertEqual(self.asked, [])
        self.viewer.moving = False
        self.table.after_frame()
        self.assertEqual(self.asked, [1])

    def test_a_hidden_view_is_not_drawn_until_it_shows_again(self):
        self.table.switch()
        self.asked.clear()
        self.viewer.shows = False
        self.table.after_frame()
        self.table.after_frame()
        self.assertEqual((self.asked, len(self.later)), ([], 1))
        self.viewer.shows = True
        self.later.pop()()
        self.assertEqual(self.asked, [1])


if __name__ == "__main__":
    unittest.main()
