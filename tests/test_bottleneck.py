"""The bottleneck finder: late pictures, what is left out for a moment, the true card time."""
import sys
import time
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import bottleneck  # noqa: E402
import frame_passes  # noqa: E402
import hitches  # noqa: E402
import thread_watch  # noqa: E402
import what_if  # noqa: E402


def pictures(*seconds, waits=None):
    """One after the other, each so many *seconds* long."""
    found, now = [], 100.0
    for number, took in enumerate(seconds):
        found.append(hitches.Picture(now, now + took, (waits or {}).get(number, 0.001)))
        now += took
    return found


class HitchTests(unittest.TestCase):
    def test_even_pictures_have_none(self):
        self.assertEqual(hitches.find(pictures(*[0.02, 0.022] * 20)), [])

    def test_a_slow_model_is_no_hitch(self):
        self.assertEqual(hitches.find(pictures(*[0.09] * 20)), [])

    def test_the_wait_that_made_one_late_is_named(self):
        found = hitches.find(pictures(*[0.02] * 10, 0.08, *[0.02] * 5, waits={10: 0.06}))
        self.assertEqual(len(found), 1)
        self.assertIn("waiting for the graphics card", found[0].causes[0][1])
        self.assertAlmostEqual(found[0].took, 0.08)

    def test_memory_cleaning_is_named(self):
        late = pictures(*[0.02] * 10, 0.08)
        found = hitches.find(late, [(late[10].began + 0.01, late[10].began + 0.06)])
        self.assertEqual(found[0].causes[0][1], "Python cleaned its memory")
        self.assertIn("80 ms instead of 20", next(hitches.lines(found, 100.0)))


class WatchTests(unittest.TestCase):
    def test_a_function_counts_with_what_it_calls(self):
        outer, inner = (compile(name, name, "eval") for name in ("outer", "inner"))
        watch = thread_watch.ThreadWatch()
        looks = [thread_watch.Look(float(at), {watch.main: stack}) for at, stack in enumerate(
            [(inner, outer), (inner, outer), (outer,), (outer,)])]
        self.assertEqual(watch.places(looks), {outer: 1.0, inner: 0.5})


class LeftOutTests(unittest.TestCase):
    def test_everything_is_put_back(self):
        class Owner:
            def draw(self):
                return 7
        owner = Owner()
        back = what_if._all(owner, ("draw",))()
        self.assertIsNone(owner.draw())
        back()
        self.assertEqual((owner.draw(), owner.__dict__), (7, {}))
        owner.size = 3
        what_if._put(owner, "size", 5)()
        self.assertEqual(owner.size, 3)

    def test_the_numbers_are_the_middle_ones(self):
        one = bottleneck.Measured("x")
        one.gaps, one.python = [0.02, 0.5, 0.02], [0.01, 0.4, 0.01]
        self.assertEqual(one.numbers(), (50.0, 0.01, None))


class UnevenTests(unittest.TestCase):
    def test_a_movement_that_goes_on_with_the_screen_is_even(self):
        even = [hitches.Picture(0, 0, 0, 5.0 + 0.01 * at, 2.0 + 0.01 * at) for at in range(9)]
        self.assertLess(max(hitches.unevenness(even)), 1e-9)

    def test_a_picture_that_stays_longer_than_its_movement_is_a_jerk(self):
        found = hitches.unevenness([hitches.Picture(0, 0, 0, shown, moment) for shown, moment in (
            (5.00, 2.00), (5.01, 2.01), (5.03, 2.02), (5.04, 0.0))])    # then it begins again
        self.assertEqual([round(one, 6) for one in found], [0.0, 0.01])


class SlowerTests(unittest.TestCase):
    def worth(self, usual, slower):
        finder = bottleneck.Finder(None, "", None)
        finder.results, finder.slower = [bottleneck.Measured("")], bottleneck.Measured("")
        finder.results[0].gaps, finder.slower.gaps = usual, slower
        return finder._worth()

    def test_later_pictures_tell_that_python_holds_them_up(self):
        self.assertAlmostEqual(self.worth([0.010], [0.012]), 1.0)
        self.assertAlmostEqual(self.worth([0.010], [0.0095]), 0.0)
        self.assertIsNone(self.worth([0.010], []))

    def test_it_works_longer_and_then_as_before(self):
        class Viewer:
            def _render_gpu_frame(self):
                return "drawn"
        viewer = Viewer()
        back, began = what_if.slower(viewer, 0.003).out(), time.perf_counter()
        self.assertEqual(viewer._render_gpu_frame(), "drawn")
        self.assertGreaterEqual(time.perf_counter() - began, 0.003)
        back()
        self.assertEqual(viewer.__dict__, {})


class CardFrameTests(unittest.TestCase):
    def passes(self, over, told):
        passes = frame_passes.Passes()
        passes._busy = types.SimpleNamespace(took=lambda _seconds: None)
        return passes, [frame_passes.Empty("a", "b", told)], {"a": 0, "b": over}

    def test_a_card_that_ran_dry_is_not_counted_and_gets_more_to_do(self):
        passes, empty, at = self.passes(30_000_000, 45_000_000)
        self.assertFalse(passes._was_busy(empty, at))
        self.assertAlmostEqual(passes._fills, 0.045 * frame_passes.SPARE)

    def test_a_busy_card_counts(self):
        passes, empty, at = self.passes(30_000_000, 20_000_000)
        self.assertTrue(passes._was_busy(empty, at))
        self.assertEqual(passes._fills, frame_passes.AT_FIRST)


if __name__ == "__main__":
    unittest.main()
