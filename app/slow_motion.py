"""The time of an effect of the exploded view: it runs as always, brakes, nearly stands still for
a while, runs faster, as films do it. Which effect does what, and when: effect_pace.

A look of the viewer, not something the games do. All times are seconds.
"""
from __future__ import annotations

from bisect import bisect_right
from typing import NamedTuple

HOLDS = 0.35            # so fast time runs after a blow, for all to feel it: it never stands
BRAKES, STARTS = 0.09, 0.28     # seconds in which it gets so slow, and as fast as before


class Knot(NamedTuple):
    """When so many seconds of the show have *played*, it runs *pace* times as fast."""
    played: float
    pace: float


def slow(at, pace, lasts, brakes=0.2, starts=0.14):
    """The Knots of a slow motion: when *at* seconds have played time has braked, for so many
    real seconds, to *pace*; it *lasts* so for so many, and needs *starts* to run as always."""
    ends = at + lasts * pace
    half = 0.5 * (1.0 + pace)
    return [Knot(at - brakes * half, 1.0), Knot(at, pace), Knot(ends, pace),
            Knot(ends + starts * half, 1.0)]


def stop(at, lasts):
    """The Knots of a blow at that second of the show: it comes at full speed, then time brakes
    softly, for as long as that *lasts*, and goes on softly. Who walks and what burns brakes with
    it, and would seem to hang if time stood."""
    half = 0.5 * (1.0 + HOLDS)
    holds = at + BRAKES * half
    ends = holds + lasts * HOLDS
    return [Knot(at, 1.0), Knot(holds, HOLDS), Knot(ends, HOLDS), Knot(ends + STARTS * half, 1.0)]


def _area(share):
    """What is under the curve 3 x^2 - 2 x^3 from 0 to *share*, which is 0 to 1."""
    return share ** 3 * (1.0 - 0.5 * share)


class Clock:
    """Runs from one of the *knots* to the next, evenly before and after them. *hangs*: the
    camera moves only while time nearly stands still, else it goes on as always. The whole show
    takes *longer* by so many times, with the slow motion in it."""

    def __init__(self, knots=(), hangs=False, longer=1.0):
        self._knots, self._hangs, self.longer = [], hangs, longer
        late = 0.0      # one that comes too early waits for the one before, and so do the next ones
        for played, pace in knots:
            before = self._knots[-1].played if self._knots else 0.0
            late = max(late, before - played)
            self._knots.append(Knot(played + late, pace))
        # From one to the next time runs, on average, as fast as between their two paces.
        self._real = [knot.played / knot.pace for knot in self._knots[:1]]
        for one, two in zip(self._knots, self._knots[1:]):
            self._real.append(self._real[-1] + 2.0 * (two.played - one.played) / (
                one.pace + two.pace))
        self._plays = [knot.played for knot in self._knots]

    def _between(self, seconds):
        """``(a Knot, the next one, 0 to 1: how far it is, the real seconds it takes)``."""
        number = bisect_right(self._real, seconds) - 1
        takes = self._real[number + 1] - self._real[number]
        return (self._knots[number], self._knots[number + 1],
                (seconds - self._real[number]) / takes, takes)

    @property
    def knots(self):
        return tuple(self._knots)

    def runs(self, seconds):
        """How fast the show runs then, 1 for as always; that it takes longer is not in it."""
        seconds /= self.longer
        if not self._knots:
            return 1.0
        if seconds < self._real[0]:
            return self._knots[0].pace
        if seconds >= self._real[-1]:
            return self._knots[-1].pace
        one, two, share, _takes = self._between(seconds)
        return one.pace + (two.pace - one.pace) * share * share * (3.0 - 2.0 * share)

    def played(self, seconds):
        """How many seconds of the show have played after so many real ones."""
        seconds /= self.longer
        if not self._knots:
            return seconds
        if seconds < self._real[0]:
            return seconds * self._knots[0].pace
        if seconds >= self._real[-1]:
            return self._plays[-1] + (seconds - self._real[-1]) * self._knots[-1].pace
        one, two, share, takes = self._between(seconds)
        return one.played + takes * (one.pace * share + (two.pace - one.pace) * _area(share))

    def shown(self, played):
        """The other way round: after how many real seconds so much of the show has played."""
        if not self._knots:
            return played * self.longer
        if played <= self._plays[0]:
            return self.longer * played / self._knots[0].pace
        if played >= self._plays[-1]:
            return self.longer * (
                self._real[-1] + (played - self._plays[-1]) / self._knots[-1].pace)
        number = bisect_right(self._plays, played) - 1
        low, high = self._real[number], self._real[number + 1]
        for _half in range(50):
            middle = 0.5 * (low + high)
            low, high = ((middle, high) if self.played(middle * self.longer) < played
                         else (low, middle))
        return high * self.longer

    @property
    def stands(self):
        """The second in the middle of when it runs the slowest."""
        slowest = min(knot.pace for knot in self._knots) if self._knots else 1.0
        found = [real for knot, real in zip(self._knots, self._real) if knot.pace == slowest]
        return 0.5 * (found[0] + found[-1]) * self.longer if found else 0.0

    def told(self, seconds, ends):
        """The share of a show that *ends* then which is over, for a camera that goes along with
        it."""
        if self._hangs:
            hung, whole = (at / self.longer - self.played(at) for at in (seconds, ends))
            return hung / whole
        return min(1.0, seconds / max(ends, 1e-9))


AS_ALWAYS = Clock()
