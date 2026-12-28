"""No two test windows of any chat lie on each other (tools/dev/tracing/places)."""
import itertools
import os
import sys
import threading
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools", "dev", "tracing"))

import places  # noqa: E402


class PlaceTests(unittest.TestCase):
    def setUp(self):
        """Locks of its own, so that it does not wait for a real test that runs."""
        real, own = places.Lock, f"{os.getpid()}.{self.id()}."
        for name, value in (("Lock", lambda name: real(own + name)), ("WAITS", own + "waits"),
                            ("PAUSED", "")):
            patch = mock.patch.object(places, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def beside(self, work):
        """What *work* returns on another thread, as another program would have it."""
        found = []
        thread = threading.Thread(target=lambda: found.append(work()))
        thread.start()
        thread.join(5.0)
        return found[0] if found else None

    def test_the_quarters_do_not_overlap_and_stay_on_the_screen(self):
        area = 0, 0, 3840, 2088
        parts = [places.quarter(n, area) for n in range(places.COLUMNS * places.ROWS)]
        for left, top, wide, high in parts:
            self.assertTrue(left >= 0 and top >= 0 and left + wide <= 3840 and top + high <= 2088)
        for (a, b, wide, high), (c, d, *_same) in itertools.combinations(parts, 2):
            self.assertTrue(abs(a - c) >= wide or abs(b - d) >= high)

    def test_the_first_has_the_whole_screen_until_it_makes_room(self):
        first = places.take()
        self.addCleanup(first.free)
        self.assertTrue(first.full)
        first._whole.free()                 # as when another one waits

        def another():
            second = places.take()
            told = second.full, second.number
            second.free()
            return told
        self.assertEqual(self.beside(another), (False, 1))

    def test_one_that_is_done_leaves_the_whole_screen_to_the_next(self):
        places.take().free()
        alone = places.take(alone=True)
        self.addCleanup(alone.free)
        self.assertTrue(alone.full and alone.alone)

    def test_it_is_known_that_another_one_waits(self):
        first = places.take()
        said = []
        waiting = threading.Thread(target=lambda: places.take(
            log=lambda *a, **k: said.append(a)).free())
        self.assertFalse(places._somebody_waits())
        waiting.start()
        for _look in range(100):
            if places._somebody_waits():
                break
            waiting.join(0.02)
        self.assertTrue(places._somebody_waits() and said)
        first.free()
        waiting.join(5.0)
        self.assertFalse(waiting.is_alive() or places._somebody_waits())


if __name__ == "__main__":
    unittest.main()
