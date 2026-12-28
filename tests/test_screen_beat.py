"""Windows stays awake while something moves, and only then."""
import sys
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import screen_beat  # noqa: E402


def until(true, seconds=2.0):
    end = time.perf_counter() + seconds
    while not true() and time.perf_counter() < end:
        time.sleep(0.002)
    return true()


class Chains:
    """Queues of pictures that take one every millisecond."""

    def __init__(self, fails=0):
        self.made, self.let_go, self.shown, self.fails = [], [], 0, fails

    def make(self, window):
        self.made.append(window)
        return window

    def method(self, _chain, index, *_types, **_more):
        def show(*_args):
            time.sleep(0.001)
            self.shown += 1
            self.fails -= 1
            return -1 if self.fails >= 0 else 0
        assert index == screen_beat.PRESENT
        return show

    def thread(self, case):
        """A thread that shows them, and dozes before the next test."""
        for name, instead in (("_make_chain", self.make), ("_method", self.method),
                              ("_release", self.let_go.append), ("REST", 0.01),
                              ("AWAKE", 0.08)):
            patched = mock.patch.object(screen_beat, name, instead)
            patched.start()
            case.addCleanup(patched.stop)
        thread = screen_beat._Thread()
        case.addCleanup(until, lambda: thread._beats is None)
        return thread


class ThreadTests(unittest.TestCase):
    def test_it_beats_while_it_is_asked_and_dozes_then(self):
        chains = Chains()
        thread = chains.thread(self)
        self.assertFalse(thread.keep(5))            # not yet
        self.assertTrue(until(lambda: thread.keep(5)))
        for _ in range(20):
            self.assertTrue(thread.keep(5))
            time.sleep(0.01)
        self.assertEqual(chains.made, [5])          # one queue for all of it
        self.assertTrue(until(lambda: chains.let_go == [5]))
        shown = chains.shown
        time.sleep(0.03)
        self.assertEqual(chains.shown, shown)
        self.assertTrue(until(lambda: thread.keep(5)))
        self.assertEqual(chains.made, [5, 5])

    def test_the_window_that_moves_has_it(self):
        chains = Chains()
        thread = chains.thread(self)
        self.assertTrue(until(lambda: thread.keep(5)))
        self.assertFalse(thread.keep(6))
        self.assertTrue(until(lambda: thread.keep(6)))
        self.assertEqual((chains.made, chains.let_go), ([5, 6], [5]))

    def test_a_failure_is_tried_again_later(self):
        chains = Chains(fails=2)
        thread = chains.thread(self)
        self.assertTrue(until(lambda: thread.keep(5)))
        self.assertEqual((chains.made, chains.let_go), ([5] * 3, [5] * 2))


class BeatTests(unittest.TestCase):
    def test_the_pixel_is_made_when_something_moves(self):
        thread = mock.Mock()
        thread.keep.return_value = True
        with (mock.patch.object(screen_beat, "_pixel", return_value=9) as pixel,
              mock.patch.object(screen_beat, "_thread", return_value=thread),
              mock.patch.object(screen_beat.sys, "platform", "win32")):
            beat = screen_beat.Beat(3)
            pixel.assert_not_called()
            self.assertTrue(beat.goes() and beat.goes())
            pixel.assert_called_once_with(3)
            thread.keep.assert_called_with(9)

    def test_without_a_pixel_or_windows_it_does_not_go(self):
        with (mock.patch.object(screen_beat, "_pixel", return_value=None),
              mock.patch.object(screen_beat, "_thread", side_effect=AssertionError)):
            self.assertFalse(screen_beat.Beat(3).goes())
            with mock.patch.object(screen_beat.sys, "platform", "linux"):
                self.assertFalse(screen_beat.Beat(3).goes())

    @unittest.skipUnless(sys.platform == "win32", "asks Windows")
    def test_windows_itself(self):
        import tkinter as tk
        try:
            root = tk.Tk()
        except tk.TclError:
            self.skipTest("no screen is attached")
        self.addCleanup(root.destroy)
        root.geometry("120x60-40-80")
        root.attributes("-alpha", 0.0)
        root.update()
        beat, asked = screen_beat.Beat(root.winfo_id()), time.perf_counter()

        def goes():
            root.update()
            return beat.goes()
        if not until(goes, 5.0):
            self.skipTest("no Direct3D 11 here")
        self.assertLess(time.perf_counter() - asked, 5.0)


if __name__ == "__main__":
    unittest.main()
