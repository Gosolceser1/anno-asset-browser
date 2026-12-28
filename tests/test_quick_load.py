"""app/quick_load.py: the search for unused objects rests while objects open."""
import gc
import os
import sys
import unittest
import weakref
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import quick_load  # noqa: E402


class UndisturbedTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(gc.isenabled())
        self.addCleanup(gc.enable)

    def test_it_rests_until_the_last_opening_ends(self):
        first, second = quick_load.undisturbed(), quick_load.undisturbed()
        first.__enter__()
        second.__enter__()
        first.__exit__(None, None, None)
        self.assertFalse(gc.isenabled())
        second.__exit__(None, None, None)
        self.assertTrue(gc.isenabled())

    def test_it_goes_on_after_an_error(self):
        with self.assertRaises(ValueError):
            with quick_load.undisturbed():
                raise ValueError
        self.assertTrue(gc.isenabled())

    def test_one_that_was_off_stays_off(self):
        gc.disable()
        with quick_load.undisturbed():
            pass
        self.assertFalse(gc.isenabled())


class RestTests(unittest.TestCase):
    def test_it_rests_while_something_moves_but_not_for_ever(self):
        self.addCleanup(gc.enable)
        rest = quick_load.Rest()
        with mock.patch.object(quick_load.time, "monotonic") as now:
            now.return_value = 0.0
            rest.follow(True)
            self.assertFalse(gc.isenabled())
            rest.follow(False)
            self.assertTrue(gc.isenabled())
            rest.follow(True)
            now.return_value = quick_load.LONGEST_REST - 1.0
            rest.follow(True)
            self.assertFalse(gc.isenabled())
            now.return_value = quick_load.LONGEST_REST
            rest.follow(True)
            self.assertTrue(gc.isenabled())
            rest.follow(True)
            self.assertTrue(gc.isenabled())


class SettleTests(unittest.TestCase):
    def test_what_has_settled_is_set_aside_until_the_view_closes(self):
        self.addCleanup(gc.unfreeze)
        gc.unfreeze()
        rest = quick_load.Rest()
        rest.follow(True)
        self.assertEqual(gc.get_freeze_count(), 0)
        rest.follow(False)
        self.assertGreater(gc.get_freeze_count(), 0)
        self.assertTrue(gc.isenabled())
        rest.close()
        self.assertEqual(gc.get_freeze_count(), 0)

    def test_closing_while_pieces_fly_starts_the_search_again(self):
        self.addCleanup(gc.unfreeze)
        rest = quick_load.Rest()
        rest.follow(True)
        rest.close()
        self.assertTrue(gc.isenabled())


class BeforeViewTests(unittest.TestCase):
    def test_what_is_here_is_set_aside_unless_an_older_view_is(self):
        class View:
            def __init__(self):
                self.itself = self      # only the search finds it

        self.addCleanup(gc.unfreeze)
        gc.unfreeze()
        view = View()
        quick_load.view_built(view)
        quick_load.before_view()
        self.assertEqual(gc.get_freeze_count(), 0)
        del view
        quick_load.before_view()
        self.assertGreater(gc.get_freeze_count(), 0)

    def test_the_rest_is_set_aside_once_the_view_is_in_the_picture_and_the_old_one_closed(self):
        class View:
            def __init__(self, frames=0, there=True):
                self.itself, self.there = self, there
                self._destroyed = self._gl_failed = False
                self._gpu_stats = {"frames": frames}

            def winfo_exists(self):
                return self.there

        self.addCleanup(gc.unfreeze)
        gc.unfreeze()
        view, old, waiting = View(), View(1), []
        quick_load.once_shown(lambda _ms, look: waiting.append(look), view, old)
        waiting.pop()()                         # nothing drawn yet
        view._gpu_stats["frames"] = 1
        waiting.pop()()                         # the old one is still there
        self.assertEqual(gc.get_freeze_count(), 0)
        old.there, gone = False, weakref.ref(old)
        del old
        waiting.pop()()
        self.assertEqual(waiting, [])
        self.assertIsNone(gone())
        self.assertGreater(gc.get_freeze_count(), 0)

    def test_after_a_long_search_what_it_left_is_not_walked_again(self):
        class View:
            pass

        self.addCleanup(gc.unfreeze)
        gc.unfreeze()
        view = View()
        with mock.patch.object(quick_load, "_views", weakref.WeakSet([view])), \
                mock.patch.object(quick_load.time, "perf_counter") as now:
            for seconds, aside in ((quick_load.LONG_SEARCH / 2, False),
                                   (quick_load.LONG_SEARCH * 2, True)):
                now.return_value = 5.0
                quick_load._searched("start", {})
                now.return_value += seconds
                quick_load._searched("stop", {})
                self.assertEqual(gc.get_freeze_count() > 0, aside)


if __name__ == "__main__":
    unittest.main()
