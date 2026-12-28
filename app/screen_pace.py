"""How often the viewer draws while something moves, and when it hands a picture over.

Every picture stays on the screen for the same number of refreshes. Without that a picture
that takes a little longer than one refresh stays for two and the next for one, by turns, and
a model that turns seems to tear: on a screen with 160 refreshes a second nearly every second
picture did. So all pictures stay as long as the slower ones need, and each is handed over
while Windows waits for it (screen_refresh); screen_beat keeps Windows in step meanwhile.

Python and the graphics card work one after the other as long as a picture is soon enough
done that way: then it is newest when it is shown. Where that takes too long they work side
by side: Python begins the next picture while the card draws this one, and waits only for the
one before. So it is never more than one picture ahead, or the mouse would be answered late.
"""
from __future__ import annotations

import collections
import functools
import math
import sys
import time
from typing import NamedTuple

LONGEST_MS = 8.0        # also on a slow screen: a picture is then never old when it is shown
SHORTEST_MS = 4.0       # Python needs about this for the smallest things
_VREFRESH = 116         # GetDeviceCaps: pictures a second, 0 or 1 for "the usual"

BETWEEN = 0.002         # seconds between two pictures for the mouse, the keys and a late timer
FAST_ENOUGH = 0.021     # seconds: up to that all pictures stay as long as the slower ones need
SLOW = 0.051            # up to that too, when they need most of it; then each as it is ready
FILLED = 0.75           # "most of it"
FEW, MANY = 8, 48       # pictures after which all may stay longer, and shorter
MOST = 16 * MANY        # the same, when shorter turned out too short again and again
LATE = 0.12             # share of the pictures that may be late before all stay longer
SURE = 0.03             # share that may be late when they shall stay shorter
AIR = 0.08              # of a refresh: with this to spare the shorter time must fit
WORTH = 0.9             # side by side when a picture then takes at most this share of the time
COPYING = 0.0005        # seconds the card needs beside a picture, to put it into the window
MIDDLE = 0.5            # as LATE: half of the pictures take longer
CARD_WAITS = 0.1        # seconds: the longest wait for the graphics card
WATCHED = 0.0007        # seconds before a moment: too short to sleep exactly


@functools.cache
def frame_ms():
    """Milliseconds from one frame to the next on the main screen."""
    rate = _refresh_rate()
    return min(LONGEST_MS, max(SHORTEST_MS, 1000.0 / rate)) if rate > 1 else LONGEST_MS


def _refresh_rate():
    if sys.platform != "win32":
        return 0
    import ctypes
    user, gdi = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32")
    user.GetDC.restype = ctypes.c_void_p
    user.ReleaseDC.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    gdi.GetDeviceCaps.argtypes = [ctypes.c_void_p, ctypes.c_int]
    screen = user.GetDC(None)
    if not screen:
        return 0
    try:
        return gdi.GetDeviceCaps(screen, _VREFRESH)
    finally:
        user.ReleaseDC(None, screen)


def refreshes(needed, step):
    """For how many refreshes of *step* seconds pictures stay that need *needed* seconds."""
    needed += BETWEEN
    stays = math.ceil(needed / step)
    seconds = stays * step
    return stays if (seconds <= FAST_ENOUGH
                     or seconds <= SLOW and needed >= FILLED * seconds) else 1


def lasts(needed, step):
    """Seconds from one such picture to the next."""
    return max(refreshes(needed, step) * step, needed + BETWEEN)


class Work(NamedTuple):
    """What one picture took, in seconds."""
    python: float       # until all of it was asked for
    card: float         # from then on, or from when the card was free for it, until it was drawn

    def needs(self, ahead):
        """Seconds until the next one can follow; *ahead*: when both work side by side."""
        if ahead:
            return max(self.python, self.card + COPYING - BETWEEN)
        return self.python + self.card


class _Asked(NamedTuple):
    """A picture that the card may still draw."""
    mark: tuple         # card_clock: behind all of it
    python: float       # seconds until all of it was asked for
    free: float         # when the card was free for it


class Pace:
    """The pictures of one window. *refresh*() gives its screen_refresh.Refresh, or None;
    *awake*() keeps Windows in step for it, False as long as that is not so; *card* is the
    card_clock.CardClock."""

    def __init__(self, refresh, awake, card, clock=time.perf_counter, sleep=time.sleep):
        self._refresh, self._awake, self._card = refresh, awake, card
        self._clock, self._sleep = clock, sleep
        self.on = True
        self.rests = False          # while the frames are measured (frame_trace)
        self.stays = 1              # refreshes that each picture stays
        self.ahead = False          # Python and the card work side by side
        self.held = 0.0             # seconds Python waited with the last picture
        self._in_step = False
        self._step = None           # of the screen that was learned from
        self._works = collections.deque(maxlen=MANY)    # the Work of the last pictures
        self._since, self._sure = 0, MANY   # pictures since a change; so many before a shorter one
        self._tried = False         # the last change was to a shorter one
        self._begun = None          # when the work on the picture began that is not shown yet
        self._shown = None          # the refresh that the last picture was handed over for
        self._drawn = 0.0           # when the card is done with that one
        self._before = None         # the last picture (_Asked), when the card may be at it

    def begin(self):
        """The work on a picture of a movement begins."""
        self._begun = self._clock()

    def end(self):
        """It is over, also when nothing was drawn."""
        self._begun = None

    @property
    def shown(self):
        """The refresh that the last picture was handed over for; None for one shown at once."""
        return self._shown

    def refresh_ms(self):
        """Milliseconds from refresh to refresh of the screen the window is on, or None."""
        screen = self._refresh()
        return None if screen is None else screen.step * 1000.0

    def wait_ms(self, shortest):
        """Milliseconds until the next picture is begun, *shortest* at least, so that it is
        ready when Windows waits for it; None when that is not known."""
        screen = self._refresh() if self._in_step else None
        if screen is None:
            return None
        now = self._clock()
        if (self._shown is None or not self._works
                or now - self._shown > FAST_ENOUGH + self.stays * screen.step):
            return shortest         # nothing moved lately
        # When a longer time was just chosen, it would be waited for twice.
        waits = min(self._begins(screen) - now, self.stays * screen.step)
        return max(shortest, math.floor(waits * 1000.0))

    def _begins(self, screen):
        """When to begin the next picture."""
        shown = self._next(screen)
        if not self.ahead:
            return shown + screen.wants - self._needs(SURE, False)
        if self._needs(LATE, True) + BETWEEN > self.stays * screen.step:
            # Each as it is ready: asked for when the card is free, or it would only grow old.
            return self._drawn - self._usual(SURE, _python)
        # Nobody holds it any more when it is drawn: so it comes in the middle of its time.
        return shown + (screen.opens + screen.closes) / 2.0 - self._needs(MIDDLE, False)

    def hold(self):
        """All of the picture is asked for: wait until it can be handed over. False when it has
        no moment of its own: then the driver may wait for the screen by itself."""
        begun, self._begun, self.held = self._begun, None, 0.0
        self._in_step = (begun is not None and self.on and not self.rests and self._awake())
        screen = self._refresh() if self._in_step else None
        if screen is None:          # a single picture is shown at once
            self._forget()
            self._shown = None
            return False
        asked, mark = self._clock(), self._card.mark()
        free = max(asked, self._finish_before(screen.step))
        if self.ahead:
            self._before = _Asked(mark, asked - begun, free)
            self._drawn = free + (self._usual(MIDDLE, _card) if self._works else 0.0)
        else:
            self._card.reached(mark, CARD_WAITS)
            self._drawn = self._clock()
            self._learn(Work(asked - begun, self._drawn - asked), screen.step)
        first = screen.after(self._drawn - screen.closes)
        planned = first if self._shown is None else max(first, self._next(screen))
        if self.ahead and planned - first > 0.5 * self.stays * screen.step:
            # The mouse asked for one in between. Nobody holds it, so it is seen when it is
            # drawn, and the next one is not to wait for the time that was planned.
            planned = first
        self._shown = planned
        waits = asked if self.ahead else self._drawn
        if not self.ahead:
            self._until(self._shown + screen.opens)
        self.held = self._clock() - waits
        return True

    def _finish_before(self, step):
        """Wait until the card has drawn the picture before this one: when that was."""
        before, self._before = self._before, None
        if before is None:
            return 0.0
        ready = self._card.reached(before.mark, CARD_WAITS)
        self._learn(Work(before.python, ready - before.free), step)
        return ready

    def _forget(self):
        if self._before is not None:
            self._card.forget(self._before.mark)
            self._before = None

    def _next(self, screen):
        """The refresh for the next picture, when the last one has stayed long enough."""
        return screen.after(self._shown + (self.stays - 0.5) * screen.step)

    def _until(self, moment):
        left = moment - self._clock()
        if left > WATCHED:
            self._sleep(left - WATCHED)
        while self._clock() < moment:
            pass

    def _usual(self, late, what):
        """Seconds of *what*(work) that were enough for the last pictures but for a share of
        *late*."""
        found = sorted(map(what, self._works))
        return found[int((1.0 - late) * (len(found) - 1))]

    def _needs(self, late, ahead):
        return self._usual(late, lambda work: work.needs(ahead))

    def _learn(self, work, step):
        """Fit how long the pictures stay, and who waits for whom, to one more of them."""
        if step != self._step:      # the window is on another screen now
            self._step = step
            self._change(1, self.ahead)
        self._works.append(work)
        self._since += 1
        if len(self._works) < FEW:
            return
        longer = self._fitting(LATE, step)
        if self._helps(step):
            self._change(refreshes(self._needs(LATE, True), step), True, tried=True)
        elif longer > self.stays:
            # Shorter was tried and soon too short: not again so soon.
            too_short = self._tried and self._since < 2 * MANY
            self._sure = min(MOST, 2 * self._sure) if too_short else MANY
            self._change(longer, self.ahead)
        elif self._since >= self._sure:
            air = AIR * step
            shorter = self._fitting(SURE, step, air)
            if shorter < self.stays:
                self._change(shorter, self.ahead, tried=True)
            elif self.ahead and (lasts(self._needs(SURE, False) + air, step)
                                 <= lasts(self._needs(LATE, True), step)):
                self._change(self.stays, False)     # as many without being ahead

    def _fitting(self, late, step, air=0.0):
        """How many refreshes the pictures stay for all but a share of *late* to fit. When that
        is long and most of them need much less, each comes as it is ready: a few slow ones
        would cost every other a wait that can be seen."""
        stays = refreshes(self._needs(late, self.ahead) + air, step)
        seconds = stays * step
        usual = self._needs(MIDDLE, self.ahead) + BETWEEN
        return 1 if seconds > FAST_ENOUGH and usual < FILLED * seconds else stays

    def _helps(self, step):
        """Whether more pictures come when Python goes ahead of the card. That the card takes no
        longer beside Python than after it is a hope: when it was wrong, not again so soon."""
        return (not self.ahead and self._since >= (FEW if self._sure == MANY else self._sure)
                and lasts(self._needs(LATE, True), step)
                < WORTH * lasts(self._needs(LATE, False), step))

    def _change(self, stays, ahead, tried=False):
        self._tried, self.stays, self.ahead, self._since = tried, stays, ahead, 0
        self._works.clear()


def _python(work):
    return work.python


def _card(work):
    return work.card
