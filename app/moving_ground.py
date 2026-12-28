"""How the ground of a model takes part in the effects of the Show menu, all of it in one, as
heavy as it is: it gives way where something heavy hits it, it heaves in an earthquake, and
what carries a building off takes it last of all. It moves little and calmly: the whole picture
moves with it, and it must not tremble (user: "too much shake on the destructions").

What stands or lies on it goes with it (``Ground.carries``). A look of the viewer, not
something the games do. Lengths are shares of the Scene's size, times are seconds.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import tumbling

STILL = (0.0, 0.0, 0.0)
UPRIGHT = (0.0, 1.0, 0.0)
FELT, MOST_FELT = 0.04, 2       # what hits less hard is not felt, and so many hits are at the most
GIVES = 0.0065          # how far down the whole building knocks it,
TIPS = 0.008            # and how far its edge goes down when that hits there
BEATS = 1.5             # a second: how it swings after that,
SETTLES, OVER = 0.24, 1.3       # until about a third of that is left, and until all is over
TOGETHER = 1.5          # as hard as so many times the whole building, at the most
HEAVES = 0.006, 0.01    # how far an earthquake moves it up and down, and its edges
QUAKING = (0.42, 0.61), (0.53, 0.35), (0.31, 0.47)      # beats a second: up, and tipped two ways
GROWS, CALMS = 2.4, 0.7         # seconds until it is as hard as it gets, and until it is over
GUSTS = 0.007           # how far its edge goes up where the storm comes from
FLOATS, LEANS = 0.05, 0.03      # how high it floats without its weight, and an edge over that
HAULS = 0.025, 0.06, 0.05        # how high gravity lifts it each time,
TILTED = 0.5            # and its edge, a share of that
SAGS = 0.03             # how far it sinks with the building that it swallows
LAST = 0.25             # seconds the ground is alone, then it goes too,
GOES = 1.7              # and needs so long
FADES = 0.6             # of that: from then on it fades
UP, TURNS = 0.9, 0.75   # how high it is carried, and how often it goes round then


class Pose(NamedTuple):
    """How far the ground is off its place, the radians it is turned about the Spin, and the
    share of it that is not drawn."""
    way: tuple
    spin: object
    angle: float
    faded: float = 0.0

    def carries(self, pose, middle, held=1.0):
        """The assembly_ways.Pose *pose* of a piece with that *middle* that goes with the ground,
        by a share *held*, too. What is turned itself or half loose is not tipped as well: that
        is hardly to be seen."""
        if self is HOME:
            return pose
        x, y, z = pose.way
        a, b, c = self.way
        if self.spin and pose.angle == 0.0 and held == 1.0:
            return pose._replace(way=(x + a, y + b, z + c), angle=self.angle, spin=self.spin)
        if self.spin:
            d, e, f = tumbling.shift(self.spin, self.angle, (
                middle[0] + x, middle[1] + y, middle[2] + z))
            a, b, c = a + d, b + e, c + f
        return pose._replace(way=(x + a * held, y + b * held, z + c * held))


HOME = Pose(STILL, None, 0.0)


class Hit(NamedTuple):
    """Something hits it: when, how hard, and the way (x, z) from its middle."""
    at: float
    hard: float
    x: float
    z: float


def smooth(share):
    share = min(1.0, max(0.0, share))
    return share * share * (3.0 - 2.0 * share)


class Ground:
    """The ground of the assembly_ways.Scene *scene*, hit by the falling.Landings *strikes*. The
    other movements are added by the subclasses in ``moved``."""
    LEAVES = 0.0        # seconds it needs to go, once all else is gone

    def __init__(self, scene, strikes, ends):
        x, _y, z = scene.whole.middle
        self.scene, self.ends = scene, ends
        self.pivot = x, scene.ground, z
        self.half = 0.5 * math.hypot(*(
            scene.whole.high[axis] - scene.whole.low[axis] for axis in (0, 2))) or 1.0
        hardest = sorted((hit for hit in strikes if hit.hard > FELT),
                         key=lambda hit: -hit.hard)[:MOST_FELT]
        self._hits = sorted(Hit(hit.at, hit.hard, (hit.place[0] - x) / self.half,
                                (hit.place[2] - z) / self.half) for hit in hardest)

    @property
    def over(self):
        """The second from which on it lies still again, whatever has hit it."""
        return self._hits[-1].at + OVER if self._hits else 0.0

    def at(self, seconds, knocked=True):
        """Its Pose then; *knocked*: whether it gives way to what has hit it."""
        up, tips_x, tips_z = self._knocked(seconds) if knocked else STILL
        a, b, c = self.moved(seconds)
        return self._pose(up + a, tips_x + b, tips_z + c)

    def moved(self, _seconds):
        """``(how far up it is, how far its edge goes up towards x, and towards z)``."""
        return STILL

    def _pose(self, up, tips_x, tips_z):
        size = self.scene.size
        tips = math.hypot(tips_x, tips_z)
        if abs(up) < 1e-5 and tips < 1e-5:
            return HOME
        # Turned about (z, 0, -x) by a positive angle the edge at (x, z) goes down.
        spin = tumbling.Spin((tips_z / tips, 0.0, -tips_x / tips), self.pivot, 1.0) if (
            tips > 1e-6) else None
        return Pose((0.0, up * size, 0.0), spin, -tips * size / self.half if spin else 0.0)

    def _knocked(self, seconds):
        """The same for what has hit it: down there at once, and back with a swing."""
        up = tips_x = tips_z = felt = 0.0
        for hit in self._hits:
            gone = seconds - hit.at
            if gone <= 0.0:
                break
            if gone < OVER:
                hard = min(hit.hard, max(0.0, TOGETHER - felt))
                felt += hard
                swings = hard * math.exp(-gone / SETTLES) * (1.0 - gone / OVER) * math.sin(
                    math.tau * BEATS * gone)
                up -= GIVES * swings
                tips_x -= TIPS * swings * hit.x
                tips_z -= TIPS * swings * hit.z
        return up, tips_x, tips_z


class Quaking(Ground):
    """It heaves and rocks all the time, harder and harder, until the building is down."""

    def __init__(self, scene, strikes, ends, begins=0.3):
        super().__init__(scene, strikes, ends)
        self._begins = begins

    def moved(self, seconds):
        hard = smooth((seconds - self._begins) / GROWS) * smooth(
            (self.ends + CALMS - seconds) / CALMS)
        if not hard:
            return STILL
        gone = math.tau * (seconds - self._begins)
        ways = [0.5 * (math.sin(a * gone) + math.sin(b * gone + number))
                for number, (a, b) in enumerate(QUAKING)]
        return tuple(hard * far * way for far, way in zip(
            (HEAVES[0], HEAVES[1], HEAVES[1]), ways))


class Stormy(Ground):
    """The storm gets under its edge in gusts."""

    def moved(self, seconds):
        hard = smooth(seconds / 2.5) * smooth((self.ends - seconds) / CALMS)
        far = GUSTS * hard * (0.5 + 0.5 * math.sin(4.2 * seconds))
        x, z = -self.scene.toward[1], self.scene.toward[0]
        return 0.3 * far, x * far, z * far


class Weightless(Ground):
    """Without its weight it floats up a little and leans, until all crashes down."""

    def __init__(self, scene, strikes, ends, begins, crash, falls):
        super().__init__(scene, strikes, ends)
        self._begins, self._crash, self._falls = begins, crash, falls

    def moved(self, seconds):
        if seconds <= self._crash:
            share = smooth((seconds - self._begins) / (self._crash - self._begins))
        else:
            share = max(0.0, 1.0 - ((seconds - self._crash) / self._falls) ** 2)
        x, z = self.scene.toward[1], -self.scene.toward[0]
        return FLOATS * share, LEANS * share * x, LEANS * share * z


class Sagging(Ground):
    """It sinks with the building that it swallows, by the same jerks, and stays so."""

    def __init__(self, scene, strikes, ends, sunk):
        super().__init__(scene, strikes, ends)
        self._sunk = sunk

    def moved(self, seconds):
        return -SAGS * self._sunk(seconds), 0.0, 0.0


class TakenLast(Ground):
    """Once all that stood on it is gone it breaks loose, slowly first, and is taken as well."""
    LEAVES = LAST + GOES

    def share(self, seconds):
        return min(1.0, max(0.0, (seconds - self.ends - LAST) / GOES))

    def at(self, seconds, knocked=True):
        share = self.share(seconds)
        if not share:
            return super().at(seconds, knocked)
        up, turned = self.goes(share)
        return Pose((0.0, up * self.scene.size, 0.0), tumbling.Spin(UPRIGHT, self.pivot, 1.0),
                    math.tau * turned, min(1.0, max(0.0, (share - FADES) / (1.0 - FADES))))

    def goes(self, share):
        """``(how high up it is, how often it has gone round)`` at that *share* of its way."""
        raise NotImplementedError


class Whirled(TakenLast):
    def goes(self, share):
        return UP * share ** 2.6, -TURNS * share ** 2.2


class Lifted(TakenLast):
    def goes(self, share):
        return UP * share ** 2.6, 0.0


class Sucked(TakenLast):
    """Up to the hole over its middle, faster and faster round."""

    def goes(self, share):
        scene = self.scene
        return (scene.whole.middle[1] - scene.ground) / scene.size * share ** 2.6, (
            -TURNS * share ** 2.4)


class Hauled(Ground):
    """Gravity lifts it with the building and slams it back: at each second in *lifts* it goes
    up, *rises* seconds long, and down in *slams*, faster and faster (the power *hammers*)."""

    def __init__(self, scene, strikes, ends, lifts, rises, slams, hammers):
        super().__init__(scene, strikes, ends)
        self._lifts, self._rises, self._slams, self._hammers = lifts, rises, slams, hammers

    def moved(self, seconds):
        for number, begins in enumerate(self._lifts):
            gone = seconds - begins
            if 0.0 < gone < self._rises + self._slams:
                share = smooth(gone / self._rises) if gone < self._rises else (
                    1.0 - ((gone - self._rises) / self._slams) ** self._hammers)
                side = 1.0 if number % 2 else -1.0
                x, z = self.scene.toward[1] * side, -self.scene.toward[0] * side
                most = HAULS[min(number, len(HAULS) - 1)]
                return most * share, TILTED * most * share * x, TILTED * most * share * z
        return STILL
