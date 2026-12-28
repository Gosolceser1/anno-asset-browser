"""What an effect of the Show menu does to somebody who stands on the ground: a blast throws
people off, a storm sweeps them away, an earthquake makes them stumble.

One asks ``push(place, seconds)``, or once for a picture ``now(seconds)``, which gives None when
nobody is moved then, or else what gives the same for a place alone. That is ``(the way, the
tumbling.Spin, the angle, the share that is not drawn)``, or None for somebody who stands
still. The movement of the ground itself is not in it (moving_ground). A look of the viewer, not
something the games do. Lengths are shares of the Scene's size, times are seconds.
"""
from __future__ import annotations

import math

import tumbling

UPRIGHT = (0.0, 1.0, 0.0)
PULL = 0.95             # as all things fall, see assembly_ways
FALLEN = 0.5 * math.pi  # who has fallen lies flat
SPREADS = 1.6           # lengths a second: how fast the wave of a blast is
BLOWN, BLOWN_UP = 0.42, 0.42    # how far it throws the nearest, and up how fast
SHOVED, SHOVED_UP = 0.12, 0.16  # the same for the wind of something that crashes down
FELT = 0.75             # so far away nobody is thrown any more
STUMBLES = 0.012        # how far somebody stumbles in an earthquake,
STAGGERS = 0.3          # and how far that leans them over
SWEEPS = 1.4            # how far the storm carries them,
SWEPT = 1.7             # in so many seconds,
SPREAD_OUT = 1.6        # and one after another within so many
LIFTS = 0.45            # how high they float without their weight, the lightest of all,
HAULS = 0.1, 0.3, 0.22  # and how high gravity lifts them each time
ROUNDS = 1.4            # how often they go round
SLIDES = 0.6            # so far around the house that is swallowed they slide to it,
SLIDING = 1.8           # in so many seconds,
SINKS = 0.06            # and sink so deep
GONE = 0.8              # of the way: from then on they fade


def smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


def _by_chance(x, z):
    """0 to 1, the same each time for that place."""
    return (x * 12.9898 + z * 78.233) % 1.0


class Sweep:
    """Nobody is moved. *begins*: the second at which it does something; *ends*: that from
    which on nobody moves any more; what lies there lies there still."""

    def __init__(self, scene, begins, ends=math.inf):
        self.scene, self.begins, self.ends = scene, begins, ends
        self._middle = scene.whole.middle[0], scene.whole.middle[2]

    def now(self, seconds):
        """See above."""
        return None

    def _out(self, place):
        """``(how far *place* is from the middle, the unit way (x, z) from there)``."""
        x, z = place[0] - self._middle[0], place[2] - self._middle[1]
        far = math.hypot(x, z)
        return (far, x / far, z / far) if far > 1e-6 else (0.0, 1.0, 0.0)


class Throws(Sweep):
    """A wave from the middle throws them out and over; they fall and stay lying."""

    def __init__(self, scene, begins, far=BLOWN, up=BLOWN_UP, middle=None):
        super().__init__(scene, begins)
        self._far, self._up = far * scene.size, up * scene.size
        self._reach, self._pull = FELT * scene.size, PULL * scene.size
        self._speed = SPREADS * scene.size
        self._middle = middle or self._middle

    def now(self, seconds):
        gone = seconds - self.begins
        if gone <= 0.0:
            return None

        def thrown(place):
            far, x, z = self._out(place)
            flies, near = gone - far / self._speed, 1.0 - far / self._reach
            if flies <= 0.0 or near <= 0.0:
                return None
            hard = math.sqrt(near) * (0.75 + 0.5 * _by_chance(place[0], place[2]))
            up = self._up * hard
            lasts = 2.0 * up / self._pull
            share = min(1.0, flies / lasts)
            high = (up - 0.5 * self._pull * flies) * flies if share < 1.0 else 0.0
            way = self._far * hard * near * share
            return ((x * way, high, z * way), tumbling.Spin((z, 0.0, -x), place, 1.0),
                    FALLEN * smooth(share * 1.3), 0.0)
        return thrown


class Stumbles(Sweep):
    """The ground goes from under their feet: they stagger to and fro, more and more."""

    def now(self, seconds):
        hard = smooth((seconds - self.begins) / 2.4) * smooth((self.ends - seconds) / 0.7)
        if not hard:
            return None
        far, beat = STUMBLES * self.scene.size * hard, math.tau * 0.9 * (seconds - self.begins)

        def staggers(place):
            chance = _by_chance(place[0], place[2])
            own = beat * (0.8 + 0.4 * chance) + math.tau * chance
            aside, deep = math.sin(own), math.cos(0.7 * own)
            return ((far * aside, 0.0, far * deep), tumbling.Spin((deep, 0.0, -aside), place, 1.0),
                    STAGGERS * hard * math.sin(1.3 * own), 0.0)
        return staggers


class Carries(Sweep):
    """One after another is taken for good, each within *lasts* seconds. ``goes`` says how."""

    def __init__(self, scene, begins, lasts=SWEPT):
        super().__init__(scene, begins)
        self._lasts = lasts

    def now(self, seconds):
        gone = seconds - self.begins
        if gone <= 0.0:
            return None

        def taken(place):
            chance = _by_chance(place[0], place[2])
            share = (gone - SPREAD_OUT * chance) / self._lasts
            if share <= 0.0:
                return None
            share = min(1.0, share)
            way, spin, angle = self.goes(place, share, chance)
            return way, spin, angle, max(0.0, (share - GONE) / (1.0 - GONE))
        return taken

    def goes(self, place, share, chance):
        raise NotImplementedError


class Swept(Carries):
    """By the storm, over and over, from the left to the right of the picture."""

    def goes(self, place, share, chance):
        x, z = self.scene.toward[1], -self.scene.toward[0]
        far = SWEEPS * self.scene.size * share * share
        high = 0.25 * self.scene.size * share ** 1.5 * (0.3 + chance)
        return ((x * far, high, z * far), tumbling.Spin((z, 0.0, -x), place, 1.0),
                9.0 * share ** 1.5 * (0.5 + chance))


class Whirled(Carries):
    """Round and round, up and out."""

    def goes(self, place, share, chance):
        turned = math.tau * ROUNDS * share ** 2
        way = self._round(place, turned, 1.0 + 0.8 * share * share)
        high = 0.9 * self.scene.size * share ** 2 * (0.6 + 0.4 * chance)
        return (way[0], high, way[1]), tumbling.Spin(UPRIGHT, place, 1.0), -2.0 * turned

    def _round(self, place, turned, wider):
        x, z = place[0] - self._middle[0], place[2] - self._middle[1]
        cos, sin = wider * math.cos(turned), wider * math.sin(turned)
        return x * cos - z * sin - x, x * sin + z * cos - z


class Sucked(Whirled):
    """Round and round, closer and up, into the hole."""

    def goes(self, place, share, chance):
        pulled = share ** 2.4
        way = self._round(place, math.tau * ROUNDS * share ** 3, 1.0 - pulled)
        high = (self.scene.whole.middle[1] - place[1]) * pulled
        return (way[0], high, way[1]), tumbling.Spin(UPRIGHT, place, 1.0), 12.0 * share ** 3


class Slides(Sweep):
    """The ground gives in: who stands near slides to the middle and sinks, the nearest first."""

    def now(self, seconds):
        gone = seconds - self.begins
        if gone <= 0.0:
            return None
        reach = SLIDES * self.scene.size
        depth = SINKS * self.scene.size

        def slides(place):
            far, x, z = self._out(place)
            share = smooth((gone - SLIDING * far / reach) / SLIDING) if far < reach else 0.0
            if not share:
                return None
            way = -far * 0.8 * share
            return ((x * way, -depth * share ** 3, z * way),
                    tumbling.Spin((-z, 0.0, x), place, 1.0), 0.6 * share,
                    max(0.0, (share - GONE) / (1.0 - GONE)))
        return slides


class Lifted(Sweep):
    """They have no weight: each floats up and turns, and falls down again at *crash*."""

    def __init__(self, scene, begins, crash, high=LIFTS):
        super().__init__(scene, begins)
        self._crash, self._high = crash, high * scene.size

    def now(self, seconds):
        if seconds <= self.begins:
            return None
        share = smooth((seconds - self.begins) / (self._crash - self.begins))
        fallen = 0.5 * PULL * self.scene.size * max(0.0, seconds - self._crash) ** 2

        def floats(place):
            chance = _by_chance(place[0], place[2])
            most = self._high * (0.35 + 0.65 * chance)
            high = max(0.0, most * share - fallen)
            down = min(1.0, fallen / most)
            around = math.tau * chance
            # In the air it turns slowly, and it comes down flat.
            angle = 1.1 * share * (1.0 - down) + FALLEN * down
            spin = tumbling.Spin((math.cos(around), 0.0, math.sin(around)), place, 1.0)
            return (0.0, high, 0.0), spin, angle, 0.0
        return floats


class Slammed(Sweep):
    """Gravity lifts them at each second in *lifts*, *rises* seconds long, and slams them down
    in *slams*, with the power *hammers*; from the second time on they lie."""

    def __init__(self, scene, lifts, rises, slams, hammers):
        super().__init__(scene, lifts[0])
        self._lifts, self._rises, self._slams, self._hammers = lifts, rises, slams, hammers

    def now(self, seconds):
        if seconds <= self.begins:
            return None
        number = max(n for n, begins in enumerate(self._lifts) if seconds > begins)
        gone = seconds - self._lifts[number]
        up = smooth(gone / self._rises) if gone < self._rises else 1.0 - min(
            1.0, (gone - self._rises) / self._slams) ** self._hammers
        most = HAULS[min(number, len(HAULS) - 1)] * self.scene.size * up
        leans = FALLEN * (smooth(gone / self._rises) if number == 1 else float(number > 1))
        if not most and not leans:
            return None

        def lifted(place):
            chance = _by_chance(place[0], place[2])
            around = math.tau * chance
            spin = tumbling.Spin((math.cos(around), 0.0, math.sin(around)), place, 1.0)
            return (0.0, most * (0.6 + 0.4 * chance), 0.0), spin, leans + 0.5 * up, 0.0
        return lifted
