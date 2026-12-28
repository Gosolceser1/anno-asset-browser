"""The wind of a game session as both games keep it: one heading that turns now
and then, a strength, and the way the wind has blown so far.

Read in each exe on its own; ``weather_1800`` and ``weather_117`` hold the
addresses, the numbers and what differs (how long the wind waits, its gust and
its limits). In both:

* a session draws its first heading between 0 and a full turn;
* a turn goes by a random angle to either side, evenly over a fixed time and the
  shorter way round;
* ``cAccumulatedWind`` grows each frame by direction x strength x seconds, so
  what it moves never jumps when the wind changes.

A session of the app stands for one of the game: each run draws one heading per
game and keeps it for all views, whose clocks stand for the session's.
"""
from __future__ import annotations

import math
import random

import debug_tools
import moved_air

STEP = 1.0      # seconds; how finely ``travelled`` adds up. Not a game value.
_random = random.SystemRandom()


class Even:
    """A wind that never changes: without the exe's numbers, and for tests."""

    def __init__(self, direction):
        self._direction = direction

    def at(self, _seconds, strength):
        return self._direction, strength

    def travelled(self, seconds, strength):
        return tuple(seconds * strength * along for along in self._direction)


class Weather:
    """A turning wind. A game's own class gives ``_wait`` and ``_strength``."""

    def __init__(self, circle, blend=0, most=0.0, source=_random):
        """*blend*: the milliseconds a turn takes; *most*: its largest angle."""
        self._circle, self._blend, self._most = circle, blend, most
        self._source = source
        self._turns = []        # (start, end, heading before, change) in milliseconds
        self._first = source.uniform(0.0, circle)
        self._next = self._after(0, first=True)
        self._ways = {}         # strength -> [the way after each whole STEP]

    def _wait(self, first):
        """Milliseconds until the next turn, None when there is none."""
        raise NotImplementedError

    def _strength(self, seconds, ambient):
        """The strength in light of the ambient document's <WindStrength>."""
        raise NotImplementedError

    def _after(self, now, first=False):
        wait = self._wait(first)
        return now + wait if wait is not None and wait > 0 else None

    def heading(self, seconds):
        """The angle the wind blows to, from +x toward +z, in radians."""
        now = max(seconds, 0.0) * 1000.0
        while self._next is not None and self._next <= now:
            start = self._next
            before = self._heading_at(start)
            change = self._shorter(self._source.uniform(-self._most, self._most))
            self._turns.append((start, start + self._blend, before, change))
            self._next = self._after(start)
        return self._heading_at(now)

    def _heading_at(self, now):
        for start, end, before, change in reversed(self._turns):
            if start <= now:
                share = min((now - start) / (end - start), 1.0) if end > start else 1.0
                return (before + change * share) % self._circle
        return self._first

    def _shorter(self, change):
        change %= self._circle
        return change if change < self._circle / 2 else change - self._circle

    def at(self, seconds, strength):
        """``((x, z) direction, strength)`` in light of <WindStrength> *strength*."""
        angle = self.heading(seconds)
        return (math.cos(angle), math.sin(angle)), self._strength(seconds, strength)

    def travelled(self, seconds, strength):
        """Direction x strength, added up over the time since second 0."""
        ways = self._ways.setdefault(strength, [(0.0, 0.0)])
        whole = int(max(seconds, 0.0) / STEP)
        while len(ways) <= whole:
            ways.append(self._further(ways[-1], (len(ways) - 1) * STEP, STEP, strength))
        return self._further(ways[whole], whole * STEP, max(seconds, 0.0) - whole * STEP, strength)

    def _further(self, way, start, span, strength):
        (x, z), blows = self.at(start + span / 2, strength)
        return way[0] + x * blows * span, way[1] + z * blows * span


class Session:
    """What this run of the app knows of one game's wind."""

    def __init__(self, game, constructed, load_numbers, make):
        """*make(numbers, turning)*: the Weather; *constructed*: the direction the
        game's constructor sets."""
        self.game, self.constructed = game, constructed
        self._load_numbers, self._make = load_numbers, make
        self.turning = None
        self.weather = None
        self.gale = None            # effect_wind.Gale: what the viewer blows over it, or None
        self.air = moved_air.STILL  # and the moved_air.Air of its blasts, in the view's space

    def learn(self, turning, source):
        """Take the *turning* numbers read from *source*; None: not found."""
        if turning is None:
            self._missing(source, "the wind keeps its first heading")
        elif turning != self.turning:
            self.turning, self.weather = turning, None

    def use(self, weather):
        """Blow *weather* from now on; None: draw a new one when next asked."""
        self.weather = weather

    def current(self):
        if self.weather is None:
            numbers = self._load_numbers()
            if numbers is None:
                self._missing("wind constants of the exe", "the wind stays even")
                self.weather = Even(self.constructed)
            else:
                self.weather = self._make(numbers, self.turning)
                debug_tools.log(
                    "lighting", f"Anno {self.game} wind drawn", turning=self.turning,
                    heading_degrees=round(math.degrees(self.weather.heading(0.0)), 1))
        return self.weather

    def wind(self, seconds, strength):
        """``(direction, strength)`` then; strength None (no light document) stays."""
        if strength is None:
            return self.constructed, None
        found = self.current().at(seconds, strength)
        return found if self.gale is None else self.gale.over(found)

    def way(self, seconds, strength):
        """cAccumulatedWind then; no way without a strength."""
        return (0.0, 0.0) if strength is None else self.current().travelled(seconds, strength)

    def _missing(self, what, result):
        debug_tools.log("lighting", f"Anno {self.game} {what} NOT FOUND; {result}",
                        level="WARN", code=f"NF-WIND-{self.game}")
