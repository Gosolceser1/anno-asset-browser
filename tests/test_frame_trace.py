"""The diagnostic that names the code that makes frames slow."""
import gc
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import frame_trace  # noqa: E402


def slow_part():
    until = time.perf_counter() + 0.03
    while time.perf_counter() < until:
        pass


class FrameTraceTests(unittest.TestCase):
    def test_it_names_the_slow_function_and_keeps_the_frame(self):
        trace = frame_trace.FrameTrace()
        trace.start()
        self.assertEqual(trace.frame(lambda: slow_part() or 7), 7)
        for _ in range(3):
            trace.frame(lambda: None)
        with tempfile.TemporaryDirectory() as folder:
            text = Path(trace.save(folder)).read_text(encoding="utf-8")
        self.assertIn("4 frames watched, 1 slower", text)
        self.assertIn("slow_part  test_frame_trace.py:", trace.summary() + text)
        self.assertEqual(trace.slow.frames, 1)
        self.assertNotIn(trace._cleans, gc.callbacks)

    def test_off_it_only_draws(self):
        trace = frame_trace.FrameTrace()
        self.assertEqual(trace.frame(lambda: 5), 5)
        self.assertEqual((trace.took, trace.summary()), ([], "No frames were drawn"))

    def test_a_frame_that_fails_still_fails(self):
        trace = frame_trace.FrameTrace()
        trace.start()
        with self.assertRaises(ZeroDivisionError):
            trace.frame(lambda: 1 // 0)
        trace.stop()


if __name__ == "__main__":
    unittest.main()
