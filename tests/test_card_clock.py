"""When the graphics card came to a point in its work, told by its own clock."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import card_clock  # noqa: E402

APART = 1000.0          # seconds the card's clock is behind Python's here


class Card:
    """Its clock runs beside Python's; it is done with everything *behind* seconds late."""

    def __init__(self, behind):
        self.now, self.behind, self.stamps, self.fences = 5000.0, behind, {}, {}
        self.signals = True

    def clock(self):
        self.now += 1e-6
        return self.now

    def glGenQueries(self, _count, into):
        into._obj.value = len(self.stamps) + 1
        self.stamps[into._obj.value] = None

    def glQueryCounter(self, stamp, _what):
        self.stamps[stamp] = self.now + self.behind

    def glFenceSync(self, _what, _flags):
        self.fences[len(self.fences) + 1] = self.now + self.behind
        return len(self.fences)

    def glClientWaitSync(self, fence, _flags, nanoseconds):
        done = self.fences[fence]
        if not self.signals or done > self.now + nanoseconds * 1e-9:
            self.now += nanoseconds * 1e-9
            return 0x911B       # GL_TIMEOUT_EXPIRED
        if done <= self.now:
            return card_clock.GL_ALREADY_SIGNALED
        self.now = done
        return card_clock.GL_CONDITION_SATISFIED

    def glGetQueryObjectui64v(self, stamp, _what, into):
        into._obj.value = int((self.stamps[stamp] - APART) * 1e9)

    def glGetInteger64v(self, _what, into):
        into._obj.value = int((self.now - APART) * 1e9)

    def glDeleteSync(self, fence):
        self.fences[fence] = None


class CardClockTests(unittest.TestCase):
    def test_it_waits_until_the_card_is_there_and_tells_when(self):
        card = Card(0.020)
        clock = card_clock.CardClock(card, card.clock)
        asked = card.now
        ready = clock.reached(clock.mark(), 0.1)
        self.assertAlmostEqual(ready, asked + 0.020, places=4)
        self.assertGreaterEqual(card.now, ready)

    def test_asked_later_it_still_tells_when_the_card_was_done(self):
        card = Card(0.003)
        clock = card_clock.CardClock(card, card.clock)
        asked, mark = card.now, clock.mark()
        card.now += 0.5
        self.assertAlmostEqual(clock.reached(mark, 0.1), asked + 0.003, places=4)
        self.assertLess(card.now - asked, 0.51)         # nothing was waited for

    def test_a_card_that_does_not_answer_is_not_waited_for_longer(self):
        card = Card(0.0)
        card.signals = False
        clock = card_clock.CardClock(card, card.clock)
        asked = card.now
        self.assertAlmostEqual(clock.reached(clock.mark(), 0.1), asked + 0.1, places=4)

    def test_without_the_cards_clock_the_end_of_the_wait_counts(self):
        card = Card(0.020)
        card.glQueryCounter = None
        clock = card_clock.CardClock(card, card.clock)
        asked = card.now
        self.assertAlmostEqual(clock.reached(clock.mark(), 0.1), asked + 0.020, places=4)
        self.assertEqual(card.stamps, {})

    def test_the_stamps_are_used_again(self):
        card = Card(0.001)
        clock = card_clock.CardClock(card, card.clock)
        for index in range(20):
            mark = clock.mark()
            clock.forget(mark) if index % 3 else clock.reached(mark, 0.1)
        self.assertEqual(len(card.stamps), 1)
        self.assertEqual(set(card.fences.values()), {None})


if __name__ == "__main__":
    unittest.main()
