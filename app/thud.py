"""The bump of the picture when something heavy lands: it gives way like on a spring, softly and
without a jerk, comes back and settles.

Each game its own way. Anno 117 shakes its camera itself: how long, and how many times a second
it swings, are those of its own shakes (camera_shakes_117). Anno 1800 never does; there the
picture only sinks once, softly, and comes back. How far it moves is the viewer's own."""
from __future__ import annotations

import math

import camera_shakes_117

SINKS, SINKING = 0.14, 0.4      # Anno 1800: seconds until about a third of it is left, and
#                                 swings a second, so few that it is back before the first ends
GONE = 0.05             # of it is left when the time is over that the shake of Anno 117 lasts
LONGER = 0.6            # how much longer for each time it is harder than the whole building
SLOWER = 0.45           # as a share: so many fewer swings the whole building has
HIGH = {"1800": 0.005, "117": 0.0045}   # of the picture's height, for the whole building
LEAST = 0.3             # pixels: less than that is over
MOST = 2.2              # times as high as that: many heavy things in the same moment
SOFTER = 0.35           # of all that while a building is taken apart: there the ground itself
#                         gives way at each hit (moving_ground), and both were too much (user)
RUMBLES = 0.0022        # of that height, up and down while the ground shakes all the time,
RUMBLING = 7.3, 4.6     # with these two beats a second in Anno 1800, in Anno 117 with that of its
SECOND = 0.63           # tremor and this share of it


class Thud:
    """Moves the picture of *viewer* a little up and down, and leaves it where it was."""

    def __init__(self, viewer):
        self.viewer = viewer
        self._hard, self._since = 0.0, 0.0
        self._rumbles, self._clock = 0.0, 0.0
        self._at, self._speed = 0.0, 0.0        # of the spring, in heights of the whole building's
        self._moved = 0.0
        self.game = None        # "117" or "1800"; nothing shakes before it is known

    def hit(self, weight):
        """Something of *weight* lands, 0 to 1 of the whole building."""
        self._shake(math.sqrt(max(0.0, weight)), max(1.0, self._left))

    def slam(self, hard, moves=False):
        """Something is slammed down, so many times as *hard* as the whole building closes;
        *moves*: the ground itself moves too, so the picture feels the hardest one alone and not
        the sum of all."""
        if not moves:
            self._shake(hard, MOST)
        elif hard * SOFTER > self._left:
            self._push(min(MOST, hard) * SOFTER)

    def rumble(self, hard, moves=False):
        """From now on the ground shakes all the time, 0 to 1."""
        self._rumbles = hard * SOFTER if moves else hard

    def _shake(self, hard, most):
        self._push(min(most, self._left + hard))

    def _push(self, hard):
        """From now on it shakes so *hard*: the spring gets the speed for what is new of that."""
        new, self._hard, self._since = hard - self._left, hard, 0.0
        beat, fades = self._spring
        first = math.atan2(beat, fades) / beat          # until it is furthest from its place
        self._speed += new * beat / (math.exp(-fades * first) * math.sin(beat * first))

    @property
    def _spring(self):
        """(radians a second that it swings, how fast that fades)."""
        hit = camera_shakes_117.SHAKES.get("hit")
        swings = SINKING if self.game != camera_shakes_117.GAME or hit is None else (
            hit.swings * (1.0 - SLOWER * min(1.0, self._hard)))
        return math.tau * swings, 1.0 / self._settles

    @property
    def _settles(self):
        hit = camera_shakes_117.SHAKES.get("hit")
        settles = SINKS if self.game != camera_shakes_117.GAME or hit is None else (
            hit.lasts / -math.log(GONE))
        return settles * (1.0 + LONGER * max(0.0, self._hard - 1.0))

    @property
    def _high(self):
        """0 too for Anno 117 without its own shakes: then the picture stays where it is."""
        if self.game == camera_shakes_117.GAME and "hit" not in camera_shakes_117.SHAKES:
            return 0.0
        return HIGH.get(self.game, 0.0)

    @property
    def _beats(self):
        """The beats a second of the ground that shakes all the time, none if not known."""
        if self.game != camera_shakes_117.GAME:
            return RUMBLING if self.game in HIGH else ()
        tremor = camera_shakes_117.SHAKES.get("tremor")
        return (tremor.swings, SECOND * tremor.swings) if tremor else ()

    @property
    def _left(self):
        """How hard it still shakes."""
        return self._hard * math.exp(-self._since / self._settles)

    def step(self, seconds):
        """Go on by *seconds*; True while the picture moves."""
        high = self._high * self.viewer.canvas.winfo_height()
        self._since += seconds
        beat, fades = self._spring
        swings = (self._speed + fades * self._at) / beat
        turn, left = beat * seconds, math.exp(-fades * seconds)
        at = left * (self._at * math.cos(turn) + swings * math.sin(turn))
        self._speed = left * beat * (swings * math.cos(turn) - self._at * math.sin(turn)) - (
            fades * at)
        self._at = at
        if high * (abs(at) + abs(self._speed) / beat) < LEAST and seconds:
            self._at = self._speed = self._hard = 0.0
        now = high * self._at
        self._clock += seconds
        now += RUMBLES * self.viewer.canvas.winfo_height() * self._rumbles * sum(
            math.sin(math.tau * beat * self._clock) for beat in self._beats)
        self.viewer.pan[1] += now - self._moved
        self._moved = now
        return bool(self._hard or self._rumbles)
