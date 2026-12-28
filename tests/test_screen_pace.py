"""Every picture of a movement stays on the screen for as long as the others."""
import random
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_viewer  # noqa: E402
import screen_pace  # noqa: E402
from screen_refresh import Refresh  # noqa: E402

FAST = Refresh(1 / 159.975, 50.0, 0.0012 - 1 / 159.975, -0.0034, -0.001)    # as screen_refresh
SLOW = Refresh(1 / 59.997, 50.0, 0.0012, 0.0039, 0.0079)                    # has them here


class Clock:
    """Time goes on a little with every look at it, and with every sleep, which ends late."""

    def __init__(self):
        self.now = 100.0

    def __call__(self):
        self.now += 1e-5
        return self.now

    def sleep(self, seconds):
        self.now += seconds + 2e-4


class Card:
    """A card that draws the pictures one after the other, each from when it is asked for."""

    def __init__(self, clock):
        self.clock, self.free, self.waited, self.asked_for = clock, 0.0, [], {}

    def ask(self, seconds):
        self.free = max(self.free, self.clock.now) + seconds

    def mark(self):
        self.asked_for[len(self.waited), self.free] = self.free
        return len(self.waited), self.free

    def reached(self, mark, seconds):
        done = self.asked_for.pop(mark)
        self.waited.append(seconds)
        self.clock.now = max(self.clock.now, done)
        return done

    def forget(self, mark):
        del self.asked_for[mark]


class Viewer:
    """Draws pictures that take some seconds, and lets them be shown."""

    def __init__(self, screen):
        self.clock, self.screen, self.awake = Clock(), screen, True
        self.card = Card(self.clock)
        self.pace = screen_pace.Pace(lambda: self.screen, lambda: self.awake,
                                     self.card, self.clock, self.clock.sleep)
        self.random = random.Random(7)

    @property
    def waited(self):
        return self.card.waited

    def draw(self, times, needs, spread=0.0, late=0.0005, card=0.0):
        """When each of the pictures was there, handed over and drawn. Python *needs* some
        seconds for one, the *card* then its own; the timer may be *late* seconds late."""
        shown, self.ages = [], []
        for _ in range(times):
            begun = self.clock.now
            self.pace.begin()
            self.clock.now += max(0.0, self.random.gauss(needs, spread))
            self.card.ask(max(0.0, self.random.gauss(card, spread)))
            self.pace.hold()
            shown.append(max(self.clock.now, self.card.free))
            self.ages.append(shown[-1] - begun)
            self.pace.end()
            self.clock.now += self.pace.wait_ms(2) / 1000 + self.random.uniform(0.0, late)
        return shown

    def a_second(self, *times, **how):
        """Pictures a second, once the pace knows the work."""
        self.draw(120, *times[1:], **how)
        shown = self.draw(*times, **how)
        return (len(shown) - 1) / (shown[-1] - shown[0])

    def stays(self, shown):
        """For how many refreshes each picture was on the screen, by when it was handed over."""
        screen = self.screen
        seen = [round((screen.after(at - screen.closes) - screen.at) / screen.step)
                for at in shown]
        return [after - before for before, after in zip(seen, seen[1:])]


class PaceTests(unittest.TestCase):
    def test_pictures_that_take_a_little_longer_than_a_refresh_all_stay_for_two(self):
        viewer = Viewer(FAST)
        viewer.draw(screen_pace.FEW, 0.0065, 0.0005)
        shown = viewer.draw(400, 0.0065, 0.0005)
        self.assertEqual(set(viewer.stays(shown)), {2})
        for at in shown:                    # and never when Windows may just take one
            to_refresh = at - FAST.after(at - FAST.closes)
            self.assertTrue(FAST.opens <= to_refresh <= FAST.closes, to_refresh)
        self.assertGreater(len(shown) / (shown[-1] - shown[0]), 79)

    def test_quick_pictures_get_every_refresh(self):
        for screen, needs in ((FAST, 0.002), (SLOW, 0.009)):
            viewer = Viewer(screen)
            shown = viewer.draw(300, needs, 0.0002)
            self.assertEqual(set(viewer.stays(shown)), {1})

    def test_it_follows_the_work_up_soon_and_down_when_it_is_sure(self):
        viewer = Viewer(FAST)
        viewer.draw(60, 0.002)
        viewer.draw(12, 0.008)
        self.assertEqual(viewer.pace.stays, 2)
        viewer.draw(20, 0.002)
        self.assertEqual(viewer.pace.stays, 2)
        viewer.draw(60, 0.002)
        self.assertEqual(viewer.pace.stays, 1)

    def test_a_slow_picture_now_and_then_changes_nothing(self):
        viewer = Viewer(FAST)
        for _ in range(20):
            viewer.draw(20, 0.002)
            viewer.draw(1, 0.03)
        self.assertEqual(viewer.pace.stays, 1)

    def test_what_did_not_fit_is_tried_again_less_and_less_often(self):
        viewer, changes = Viewer(FAST), []
        for index in range(3000):           # quick for two refreshes, too slow for one
            viewer.draw(1, 0.003 if viewer.pace.stays == 2 else 0.006)
            if not changes or changes[-1][1] != viewer.pace.stays:
                changes.append((index, viewer.pace.stays))
        tries = [index for index, stays in changes if stays == 1]
        self.assertLess(len(tries), 9)
        self.assertGreater(tries[-1] - tries[-2], 500)

    def test_slow_pictures_are_shown_when_they_are_ready(self):
        """Two refreshes of a 60 Hz screen would be 30 pictures a second at the most."""
        viewer = Viewer(SLOW)
        shown = viewer.draw(200, 0.018, 0.0005)
        self.assertEqual(viewer.pace.stays, 1)
        self.assertGreater(len(shown) / (shown[-1] - shown[0]), 40)
        for at in shown:
            after_it = at - SLOW.after(at - SLOW.closes - 1e-4)
            self.assertTrue(SLOW.opens <= after_it <= SLOW.closes + 1e-4, after_it)

    def test_a_single_picture_does_not_wait(self):
        viewer = Viewer(SLOW)
        before = viewer.clock.now
        viewer.pace.hold()
        self.assertLess(viewer.clock.now - before, 0.001)
        self.assertEqual((viewer.waited, viewer.pace.held), ([], 0.0))

    def test_after_a_rest_the_next_picture_comes_at_once(self):
        viewer = Viewer(FAST)
        viewer.draw(30, 0.008)
        viewer.clock.now += 3.0
        self.assertEqual(viewer.pace.wait_ms(2), 2)

    def test_without_a_known_screen_or_switched_off_it_leaves_all_to_the_driver(self):
        for screen, awake, on, rests in ((None, True, True, False), (FAST, False, True, False),
                                         (FAST, True, False, False), (FAST, True, True, True)):
            viewer = Viewer(screen)
            viewer.awake, viewer.pace.on, viewer.pace.rests = awake, on, rests
            viewer.pace.begin()
            self.assertFalse(viewer.pace.hold())
            self.assertEqual((viewer.pace.wait_ms(2), viewer.waited), (None, []))
        self.assertAlmostEqual(viewer.pace.refresh_ms(), 6.251, places=3)
        self.assertIsNone(Viewer(None).pace.refresh_ms())

    def test_pictures_that_need_long_are_even_when_they_fill_their_time(self):
        for needs, step, expected in ((0.020, 1 / 160, 4), (0.028, 1 / 60, 2),
                                      (0.018, 1 / 60, 1), (0.090, 1 / 160, 1)):
            self.assertEqual(screen_pace.refreshes(needs, step), expected, needs)

    def test_the_window_may_move_to_another_screen(self):
        viewer = Viewer(FAST)
        viewer.draw(60, 0.007)
        self.assertEqual(viewer.pace.stays, 2)
        viewer.screen = SLOW
        viewer.draw(screen_pace.MANY + 2, 0.007)
        self.assertEqual(viewer.pace.stays, 1)
        self.assertEqual(set(viewer.stays(viewer.draw(100, 0.007))), {1})


class UnevenWorkTests(unittest.TestCase):
    """The Hippodrome: Python needs 28 ms for most pictures and 48 for some, the card 11."""

    @staticmethod
    def draw(viewer, times, between=0):
        """When the pictures were there; *between*: every so many the mouse asks for one more."""
        shown = []
        for index in range(times):
            shown += viewer.draw(1, 0.048 if index % 7 == 3 else 0.028, 0.002, card=0.011)
            if between and index % between == 0:
                viewer.clock.now -= max(0.0, viewer.pace.wait_ms(2) - 2) / 1000
        return shown

    def test_a_few_slow_pictures_do_not_hold_up_the_others(self):
        viewer = Viewer(FAST)
        self.draw(viewer, 200)
        shown = self.draw(viewer, 300)
        self.assertGreater((len(shown) - 1) / (shown[-1] - shown[0]), 27)

    def test_pictures_for_the_mouse_do_not_make_the_later_ones_wait(self):
        viewer = Viewer(FAST)
        viewer.draw(200, 0.036, 0.0005, card=0.011)
        self.assertGreater(viewer.pace.stays, 1)
        for _ in range(20):                 # at once, without waiting for the next one's time
            viewer.pace.begin()
            viewer.clock.now += 0.012
            viewer.card.ask(0.011)
            viewer.pace.hold()
            viewer.pace.end()
        self.assertLess(viewer.pace._shown - viewer.clock.now, 0.05)
        shown = viewer.draw(20, 0.036, 0.0005, card=0.011)
        self.assertGreater(19 / (shown[-1] - shown[0]), 22)      # seven refreshes: 22.9


class AheadTests(unittest.TestCase):
    """Python begins the next picture while the card draws this one, where that helps."""

    def test_work_that_is_too_long_one_after_the_other_goes_side_by_side(self):
        for screen, python, card, before, now in (
                (FAST, 0.008, 0.009, 53, 79), (FAST, 0.014, 0.016, 32, 52),
                (SLOW, 0.012, 0.014, 40, 59), (SLOW, 0.022, 0.025, 20, 29)):
            viewer = Viewer(screen)
            self.assertGreater(viewer.a_second(300, python, card=card), now)
            self.assertTrue(viewer.pace.ahead)
            with mock.patch.object(screen_pace.Pace, "_helps", lambda *_: False):
                alone = Viewer(screen)
                self.assertLess(alone.a_second(300, python, card=card), before + 2)
            self.assertFalse(alone.pace.ahead)

    def test_it_is_never_more_than_one_picture_ahead(self):
        viewer = Viewer(FAST)
        viewer.draw(120, 0.004, card=0.022)
        viewer.draw(100, 0.004, card=0.022)
        self.assertTrue(viewer.pace.ahead)
        self.assertLess(max(viewer.ages), 2 * 0.022 + 0.004 + 0.003)
        self.assertLessEqual(len(viewer.card.asked_for), 1)

    def test_the_pictures_stay_even(self):
        viewer = Viewer(FAST)
        viewer.draw(120, 0.008, 0.0002, card=0.009)
        stays = viewer.stays(viewer.draw(300, 0.008, 0.0002, card=0.009))
        self.assertGreater(stays.count(2), 0.95 * len(stays))

    def test_quick_work_is_done_one_after_the_other(self):
        """A picture is newer then, and there are no more to be had."""
        viewer = Viewer(FAST)
        viewer.draw(200, 0.001, card=0.002)
        self.assertFalse(viewer.pace.ahead)
        viewer.draw(200, 0.008, card=0.009)
        self.assertTrue(viewer.pace.ahead)
        viewer.draw(300, 0.001, card=0.002)
        self.assertFalse(viewer.pace.ahead)
        self.assertEqual(viewer.pace.stays, 1)

    def test_python_alone_or_the_card_alone_gains_nothing(self):
        for python, card in ((0.02, 0.0002), (0.0003, 0.02)):
            viewer = Viewer(FAST)
            viewer.draw(300, python, card=card)
            self.assertFalse(viewer.pace.ahead, (python, card))

    def test_after_a_rest_nothing_is_waited_for(self):
        viewer = Viewer(FAST)
        viewer.draw(200, 0.014, card=0.016)
        self.assertEqual(len(viewer.card.asked_for), 1)
        viewer.pace.hold()              # a single picture
        self.assertEqual(len(viewer.card.asked_for), 0)


class SwapTests(unittest.TestCase):
    """The window hands its pictures over at that pace."""

    def setUp(self):
        self.gl = gl_viewer._GL.__new__(gl_viewer._GL)
        self.gl.hdc, self.gl._gdi, self.gl._interval = 7, mock.Mock(), None
        self.gl.wglSwapIntervalEXT, self.gl.pace = mock.Mock(), mock.Mock(on=True)

    def swap(self, *in_step):
        self.gl.pace.hold.side_effect = in_step
        for _ in in_step:
            self.gl.swap()
        self.assertEqual(self.gl._gdi.SwapBuffers.call_count, len(in_step))

    def test_the_driver_waits_for_the_screen_when_the_pace_does_not(self):
        self.swap(True, True, False, False, True)
        self.assertEqual(self.gl.wglSwapIntervalEXT.call_args_list,
                         [mock.call(0), mock.call(1), mock.call(0)])

    def test_switched_off_nobody_waits(self):
        self.gl.v_sync(False)
        self.assertIs(self.gl.pace.on, False)
        self.swap(False, False)
        self.gl.wglSwapIntervalEXT.assert_called_once_with(0)

    def test_a_driver_without_the_switch_shows_them_all_the_same(self):
        del self.gl.wglSwapIntervalEXT
        self.swap(True, False)


if __name__ == "__main__":
    unittest.main()
