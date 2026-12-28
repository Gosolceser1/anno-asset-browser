"""The room that the card and the names take beside the open model.

It changes at once, when another card is shown or other names stand there; the
camera makes way for it in a glide. The viewer's own choice, nothing of the games.
"""
from __future__ import annotations

import time

from exploded_motion import LONGEST_STEP, Glide


class Room:
    """``(left, right)`` in pixels, following what is asked for smoothly."""

    def __init__(self):
        self._sides = None      # a Glide for each side, in shares of the width
        self._last = None

    def step(self, wanted, width, now=None):
        """Go on towards *wanted* pixels of a picture *width* wide; True while it
        moves. None: the model is closed, and the next room is taken at once."""
        if wanted is None:
            self._sides = self._last = None
            return False
        now = time.perf_counter() if now is None else now
        fresh, seconds = self._sides is None, 0.0
        if fresh:
            self._sides = Glide(), Glide()
        elif self._last is not None:
            seconds = min(LONGEST_STEP, now - self._last)
        moving = False
        for side, pixels in zip(self._sides, wanted):
            side.target = min(1.0, pixels / max(1, width))
            if fresh:
                side.shown = side.target
            moving = side.step(seconds) or moving
        self._last = now if moving else None
        return moving

    def pixels(self, width):
        """``(left, right)`` now."""
        if self._sides is None:
            return 0.0, 0.0
        return tuple(side.shown * max(1, width) for side in self._sides)
