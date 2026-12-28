"""When a screen shows its next picture, and when Windows wants it."""
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import screen_refresh  # noqa: E402

STEP, HIGH, LINES = 1 / 160, 2160, 2332


class Calls:
    """What Windows says: three screens, it goes by the pace of the fastest."""

    rate = {"main": (160.0, HIGH, LINES), "second": (60.0, 2160, 2222),
            "twin": (159.94, HIGH, LINES)}
    line = 5.0

    def __init__(self, on, **other):
        self.on = on
        self.__dict__.update(other)

    def screen_of(self, _window):
        return self.on

    def rates(self, _when):
        return self.rate

    def last_refresh(self, *_screen):
        return self.line


def _of(calls):
    with mock.patch.object(screen_refresh, "_calls", return_value=calls):
        return screen_refresh._of(1)


class RefreshTests(unittest.TestCase):
    def test_the_next_refresh(self):
        screen = screen_refresh.Refresh(0.01, 5.0, 0.0, 0.0, 0.0)
        for moment, expected in ((5.0, 5.0), (5.001, 5.01), (4.991, 5.0), (4.989, 4.99),
                                 (9.9951, 10.0)):
            self.assertAlmostEqual(screen.after(moment), expected)

    def test_on_the_fast_screen_it_is_between_two_refreshes(self):
        for name, rate in (("main", 160.0), ("twin", 159.94)):
            screen = _of(Calls(name))
            self.assertEqual((screen.step, screen.at), (1 / rate, 5.0))
            self.assertTrue(-STEP < screen.opens < screen.wants < screen.closes < 0.0, screen)

    def test_on_a_slower_one_it_is_in_the_first_half(self):
        screen = _of(Calls("second"))
        self.assertTrue(0.0 < screen.opens < screen.wants < screen.closes < 0.5 / 60, screen)
        self.assertEqual(screen.at, 5.0)

    def test_what_windows_does_not_say_is_none(self):
        self.assertIsNone(_of(Calls("third")))
        self.assertIsNone(_of(Calls("main", line=None)))
        with mock.patch.object(screen_refresh, "_of", side_effect=OSError):
            self.assertIsNone(screen_refresh.of(1))

    @unittest.skipUnless(sys.platform == "win32", "asks Windows")
    def test_windows_itself(self):
        screen = screen_refresh.of(None)        # no window: the screen it would come up on
        if screen is None:
            self.skipTest("no screen is attached")
        self.assertTrue(1 / 1000 < screen.step < 1 / 20, screen)
        now = time.perf_counter()
        self.assertTrue(0.0 <= screen.after(now) - now < screen.step + 1e-6)


class LineTests(unittest.TestCase):
    """The last refresh, from the line that the screen draws now: they are at 100.0 + STEP * n."""

    def setUp(self):
        self.now, self.takes, self.failed, self.opened = 100.0, 2e-5, 0, []
        self.calls = screen_refresh._Calls.__new__(screen_refresh._Calls)
        self.calls._lines = {}
        self.calls._open = lambda name: self.opened.append(name) or screen_refresh._Line()
        self.calls._gdi = SimpleNamespace(D3DKMTGetScanLine=self.answer)
        clock = mock.patch.object(screen_refresh.time, "perf_counter", lambda: self.now)
        clock.start()
        self.addCleanup(clock.stop)

    def answer(self, line):
        """The line at the end of the time it takes."""
        self.now += self.takes
        since = (self.now - 100.0) / STEP % 1.0
        line._obj.line = int(HIGH + since * LINES) % LINES
        line._obj.blank = line._obj.line >= HIGH
        return self.failed

    def ask(self, refreshes_on):
        """By how many seconds the answer is wrong, asked so many refreshes later."""
        self.now += refreshes_on * STEP
        at = self.calls.last_refresh("main", STEP, HIGH, LINES)
        return None if at is None else abs((at - 100.0) / STEP - round((at - 100.0) / STEP)) * STEP

    def test_it_is_right_wherever_the_screen_is(self):
        for later in (0.2, 0.3, 0.45, 0.8, 0.6, 1.9):
            self.assertLess(self.ask(later), 2e-5)
        self.assertEqual(self.opened, ["main"])

    def test_an_answer_that_took_long_does_not_count(self):
        self.assertLess(self.ask(0.3), 2e-5)
        self.takes = 0.003
        self.assertLess(self.ask(2.0), 2e-5)
        self.now += screen_refresh.RECENT       # better than one of so long ago
        self.assertLess(self.ask(0.0), 0.002)

    def test_between_two_pictures_the_answer_before_does(self):
        self.assertIsNone(self.ask(0.02))
        self.assertLess(self.ask(0.4), 2e-5)
        self.now = 101.0
        self.assertLess(self.ask(0.02), 2e-5)

    def test_a_screen_that_went_away_is_looked_for_again(self):
        self.failed = 1
        self.assertIsNone(self.ask(0.3))
        self.failed = 0
        self.assertLess(self.ask(0.3), 2e-5)
        self.assertEqual(self.opened, ["main", "main"])


if __name__ == "__main__":
    unittest.main()
