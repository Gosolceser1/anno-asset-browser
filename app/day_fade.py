"""How parts of the day and of the night come and go (DAYNIGHT_TRANSFORM).

PROVEN in each game on its own, with the same result: Anno1800.exe 0x141c9c400
(analysed), Anno117.exe 0x1423266f0 (analysed), called by 0x1423265c0. A part's
share moves to 1 while its TimeSlice shows and to 0 while it does not, by the
frame's seconds / FadeTime, and multiplies the alpha of all it carries. It
switches at once when FadeTime is 0 or the part was not updated the frame
before, so nothing fades in when an asset is opened.

The games update every frame. The viewer draws when something changes, so here
a fade starts with the first frame that finds the time of day changed.
"""
from __future__ import annotations

import time

# Seconds the viewer goes on drawing after a fade, so that its end is seen.
_LAST_FRAMES = 0.5
_drawn_until = 0.0


def clock():
    return time.monotonic()


def busy():
    """Whether a fade runs, or has just ended: the picture is not final yet."""
    return clock() < _drawn_until


class DayRun:
    """The share of one part, 0 to 1; *seconds* is its FadeTime."""

    def __init__(self, seconds):
        self.seconds = seconds or 0.0
        self.share = None
        self.target = self.last = 0.0

    def step(self, shown):
        """The share now; *shown*: the time of day is one of the part's."""
        global _drawn_until
        now, target = clock(), 1.0 if shown else 0.0
        if self.share is None or self.seconds <= 0.0:
            self.share = target
        elif target == self.target:
            move = (now - self.last) / self.seconds
            self.share = (min(target, self.share + move) if shown
                          else max(target, self.share - move))
        self.target, self.last = target, now
        if self.share != target:
            _drawn_until = max(_drawn_until, now + _LAST_FRAMES
                               + abs(target - self.share) * self.seconds)
        return self.share
