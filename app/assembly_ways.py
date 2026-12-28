"""The ways a piece can come to its place in the assembly: each is a function of the time
that gives how far the piece is off its place and how far it is turned.

Houses are heavy. All things fall alike, and slowly, as what is large does. What is carried
is brought over its place first and then let go. It stops dead where it hits, only what is
light hops, and the heavier a piece is, the longer it takes to get going.

Looks of the viewer, not something the games do; all sizes, times and curves are made up
here. Lengths are shares of the Scene's size, times are seconds since the show began.
"""
from __future__ import annotations

import math
from dataclasses import dataclass
from typing import NamedTuple

import falling
import tumbling
from manner import PLAIN

STILL = (0.0, 0.0, 0.0)
UPRIGHT = falling.UPRIGHT
DOWN = (0.0, -1.0, 0.0)
GOLDEN = 0.618034       # spreads the numbers evenly
APPEARS = 0.4           # seconds until all of a piece is there

PULL = 0.95             # how fast all things fall: lengths a second, each second
HANGS = 0.09            # how high over its place what is carried is let go,
DROPS = math.sqrt(2.0 * HANGS / PULL)       # and the seconds it falls from there
HOPS = 0.022            # how high the lightest piece hops once it has hit;
STIFF = 0.25            # what weighs more than this does not hop at all
LIGHT = 0.7             # of the time of a heavy piece: that of the lightest that is carried
HEAVY = 0.5             # from this weight on it takes all of it
SHAKES = 0.0015         # how far something shakes that is about to give in,
SHAKEN = 0.6            # and for how many seconds before,
BEATS = 52.0            # in radians a second: what is heavy does not buzz

FAR = 0.5               # how far from outside a piece is swung in,
RISES = 0.3             # and how much higher than its place it comes from
SINKS = 0.06            # from how far below the ground comes up,
ROPE = 0.35             # how long the rope is that something hangs from,
BEATS_OF_ROPE = 2.6     # and how many radians a second it swings
SETTLES, DUSTY = 0.5, 0.2       # of its weight: how hard it stops, and how little dust it raises
HIGH = 0.7              # from how high up a piece falls from the sky
TUMBLES = 2.6           # radians the lightest turns meanwhile
TUMBLES_LESS = 2.4      # how much less the heavy ones,
FLAT_FROM = 0.85        # of the way: from then on it does not turn any more
LEAST_HIGH = 0.35       # what the height of a flat model counts as
DEEP = 0.02             # what is pushed out of the ground starts this far under it
JERKS = 6               # so many as that needs for the highest building,
PUSHES = 0.6            # and how much of each it moves; then it rests
JERKY = 1.7             # the power of the time by which it does: a slow start, a hard stop
JERKED = 0.45           # of its weight: how hard it stops between two of them
AXES = (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)     # the unit ways (x, z) along them
WAVE_LOW, WAVE_HIGH = 0.08, 0.2         # where the wave takes a piece up, and how high
WAVE_LEANS = 1.0        # how many radians it tips it over
WHIRL_WIDE = 0.55       # how much further out the whirlwind is than the place of a piece,
WHIRL_HIGH = 0.4        # how much higher,
WHIRL_TURNS = 0.9      # and how often it goes round
ORBIT_WIDE = 0.42       # the radius of the ring the pieces circle in,
ORBIT_HIGH = 0.15       # its height over the middle, a share of the model's own height,
ORBIT_SPEED = 0.8       # radians a second,
ORBIT_SWAYS = 0.04      # and how far it is from being flat
CLOUD_WIDE = 0.5        # the radius of the cloud that waits for the magnet,
CLOUD_HIGH = 0.75       # and its height, a share of the model's own
CLOUD_LEANS = 1.3       # radians its pieces are tipped over at the most
CLOUD_SWAYS = 0.02      # how far they drift up and down,
CLOUD_ROCKS = 0.22      # how many radians they rock meanwhile,
CLOUD_BEATS = 1.7, 0.9  # and how fast; how much slower what weighs as much as the building
PULLED = 3.2            # the power of the time by which the magnet draws: the nearer, the harder
MASS = 3.0              # how much less far a blast throws the heavy ones
UNBLAST_OUT = 0.62      # how far out the lightest hangs before the blast runs backwards,
UNBLAST_UP = 0.6        # how high over its place, but what is at the top stays in the picture,
UNBLAST_LEANS = 2.2     # by how many radians it is turned,
UNBLASTS = 3.4          # and the power of the time by which all come in: they creep at first
RUIN_WIDE = (0.2, 0.48)     # the nearest and the furthest piece of the ruin
BEHIND = 0.3            # what weighs more waits behind the place, or it would hide the rest,
BESIDE = 1.2            # at most so many radians to either side
NEARER = 0.45           # how much less far out things are towards the camera
LEANS_FAR = 1.6         # what goes with a piece and is so much longer says how that lies
HAULED = 0.6            # of its way: until then what has to go up is as high as its place


class Pose(NamedTuple):
    """Where a piece is: its way off its place, the radians it is turned, the share of it
    that is not drawn, and the tumbling.Spin it turns about, None for that of its Way."""
    way: tuple
    angle: float
    faded: float
    spin: object = None


HOME = Pose(STILL, 0.0, 0.0)


@dataclass(frozen=True)
class Scene:
    """The model that is put together: its box, how high the ground is, the *size* by which
    the ways are long (its diagonal, less when the camera is nearer), the box of what
    *stands* on the ground, and that of the *stack* the piece is in; *toward*: the unit level
    way (x, z) to the camera; *storeys*: the assembly.Storeys of that stack, or of all, the
    lowest first; *bare*: whether nothing stands on the piece; *struck*: the shelling.Strike that
    it gets, None in all other effects; *manner*: the manner.Manner of the game."""
    whole: object
    ground: float
    size: float
    stands: object
    stack: object = None
    toward: tuple = (0.0, 1.0)
    storeys: tuple = ()
    bare: bool = False
    struck: object = None
    manner: object = PLAIN

    @property
    def height(self):
        """Of the model; a flat one counts as somewhat high, or all would lie in one plane."""
        return max(self.whole.high[1] - self.whole.low[1], LEAST_HIGH * self.size)

    @property
    def wide(self):
        """Half the diagonal of the ground the stack stands on."""
        return 0.5 * math.hypot(*(self.stack.high[axis] - self.stack.low[axis] for axis in (0, 2)))

    def aside(self, box):
        """(how far the middle of *box* is from the model's upright axis, at what angle)."""
        x, z = (box.middle[axis] - self.whole.middle[axis] for axis in (0, 2))
        return math.hypot(x, z), math.atan2(z, x)

    def out(self, box, number):
        """The unit way (x, z) out of the middle of the model to *box*, by chance from there."""
        aside, angle = self.aside(box)
        if aside < 0.05 * self.size:
            angle = math.tau * chance(number, 2)
        return math.cos(angle), math.sin(angle)

    def room_towards(self, angle):
        """The share of a way out at that *angle* that stays in the picture: the camera is near."""
        near = math.cos(angle) * self.toward[0] + math.sin(angle) * self.toward[1]
        # Bent softly at the side: what goes round would be kicked there.
        return 1.0 - NEARER * 0.5 * (near + math.sqrt(near * near + 0.1))

    def waiting(self, number, weight):
        """The angle at which the piece *number* waits for its turn."""
        if weight <= BEHIND:
            return math.tau * chance(number)
        return (math.atan2(-self.toward[1], -self.toward[0])
                + BESIDE * (2.0 * chance(number) - 1.0))

    def around(self, radius, angle, height):
        """The point at *radius* and *angle* about that axis."""
        return (self.whole.middle[0] + radius * math.cos(angle), height,
                self.whole.middle[2] + radius * math.sin(angle))


def chance(number, salt=1):
    """0 to 1, the same each time for the piece *number*."""
    return (number + 1) * (GOLDEN * salt + 0.137 * salt * salt) % 1.0


def clamped(share):
    return min(1.0, max(0.0, share))


def smooth(share):
    share = clamped(share)
    return share * share * (3.0 - 2.0 * share)


def level_axis(number):
    angle = math.tau * chance(number, 2)
    return math.cos(angle), 0.0, math.sin(angle)


def minus(point, other):
    return tuple(a - b for a, b in zip(point, other))


def fall_time(high):
    """The seconds something needs to fall so many lengths."""
    return math.sqrt(2.0 * high / PULL)


def by_weight(seconds, weight):
    """How long something that carries pieces needs for one of *weight*."""
    return seconds * (LIGHT + (1.0 - LIGHT) * min(1.0, weight / HEAVY))


def thrown(weight):
    """How far a blast throws what is so heavy, 1 for what weighs nothing."""
    return 1.0 / (1.0 + MASS * weight)


def body(mover):
    """The box of *mover* that says how it lies on the ground: its own. Thin poles that go with
    it do not hold up a storey, they are pushed into the ground; but a beam that is much longer
    than what it leans on lies there itself."""
    leans = mover.reach.diagonal > LEANS_FAR * mover.box.diagonal
    return mover.reach if leans else mover.box


def hinge(box, height, to):
    """The tumbling.Spin about the edge of *box* on its side *to*, one of AXES, at that
    *height*: turned by a quarter it lies out there."""
    ahead = 0 if to[0] else 2
    foot = [box.middle[0], height, box.middle[2]]
    foot[ahead] = (box.high if sum(to) > 0.0 else box.low)[ahead]
    return tumbling.Spin((to[1], 0.0, -to[0]), tuple(foot), 1.0)


def lightness(weight):
    """0 to 1: how much of a hop or a rattle something so heavy still does."""
    return clamped(1.0 - weight / STIFF)


def shaking(number, gone, size):
    """The way something shakes that gives in at 0 of *gone*, more and more until shortly before
    then; it is still when it goes, or its first move would be a kick."""
    if not -SHAKEN < gone < 0.0:
        return STILL
    grown = 1.0 + gone / SHAKEN
    far = SHAKES * size * smooth(grown / 0.75) * smooth((1.0 - grown) / 0.25)
    beat = BEATS * gone + math.tau * chance(number, 6)
    return far * math.sin(beat), 0.5 * far * math.sin(1.7 * beat), far * math.cos(1.3 * beat)


def jerks(share, count):
    """0 to 1 for a *share* of the time in which something is moved by so many jerks: each
    gets going slowly and stops hard; between two it rests."""
    done, within = divmod(clamped(share) * (count - 1 + PUSHES), 1.0)
    return min(1.0, (done + min(1.0, within / PUSHES) ** JERKY) / count)


def jerk_ends(count):
    """The shares of that time at which it stops."""
    return [(number + PUSHES) / (count - 1 + PUSHES) for number in range(count)]


class Way:
    """How one assembly.Mover comes: it ``hits`` its place *lasts* seconds after it *starts*.
    ``spin`` is what it turns about, None when it never does, ``along`` the unit way it comes
    in the end; ``strikes``: the falling.Landings, each time it hits something; ``chunks``:
    it comes in several, which close up as it arrives (shards)."""
    axis = None
    chunks = True
    along = DOWN

    def __init__(self, mover, scene, starts, lasts):
        self.box, self.number, self.weight = mover.box, mover.number, mover.weight
        self.scene = scene
        self.starts, self.lasts, self.hits = starts, lasts, starts + lasts
        self._light = lightness(self.weight)
        self._hops = 2.0 * fall_time(HOPS * scene.manner.hops * self._light)
        self.ends = self.hits + self._hops
        self.strikes = falling.landing(self.box, self.hits, self.weight, scene.ground),
        axis = self.axis or self._own_axis()
        self.spin = axis and tumbling.Spin(axis, self.box.middle, 1.0)

    @classmethod
    def takes(cls, seconds, _weight):
        """How long a piece of that weight is on its way in a style that says *seconds*."""
        return seconds

    def _own_axis(self):
        return None

    def share(self, seconds):
        return clamped((seconds - self.starts) / self.lasts)

    def faded(self, seconds):
        return 1.0 - clamped((seconds - self.starts) / APPEARS)

    def at(self, seconds):
        """The Pose *seconds* after the show began."""
        gone = seconds - self.hits
        if gone < 0.0:
            return self.comes(seconds)
        if gone >= self._hops:
            return HOME
        share = gone / self._hops
        return self.hops(self._light * 4.0 * share * (1.0 - share))

    def hops(self, share):
        """The Pose at that *share* of the highest hop."""
        return Pose((0.0, HOPS * self.scene.manner.hops * self.scene.size * share, 0.0), 0.0, 0.0)

    def comes(self, seconds):
        """The Pose before it hits."""
        raise NotImplementedError


class GroundRises(Way):
    """The ground comes up from just below its place, and stops with a thud. Not in a cloud:
    it is as wide as the picture."""
    chunks = False

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self.strikes = falling.landing(self.box, self.hits, SETTLES * self.weight, scene.ground,
                                       DUSTY),

    def comes(self, seconds):
        share = self.share(seconds)
        return Pose((0.0, -SINKS * self.scene.size * (1.0 - share ** JERKY), 0.0), 0.0,
                    self.faded(seconds))


class Drop(Way):
    """Straight down from the sky."""

    @classmethod
    def takes(cls, _seconds, _weight):
        return fall_time(HIGH)

    def _up(self, seconds):
        gone = max(0.0, seconds - self.starts)
        return 0.5 * PULL * self.scene.size * (self.lasts * self.lasts - gone * gone)

    def comes(self, seconds):
        return Pose((0.0, self._up(seconds), 0.0), 0.0, self.faded(seconds))


class Rain(Drop):
    """Down from the sky, turning over and over, the heavy ones less; it lands flat."""

    def _own_axis(self):
        return level_axis(self.number)

    @property
    def _tumbles(self):
        """Radians: a whole wall hardly tips over."""
        return TUMBLES * max(0.05, 1.1 - TUMBLES_LESS * self.weight)

    def comes(self, seconds):
        share = self.share(seconds)
        return Pose((0.0, self._up(seconds), 0.0),
                    self._tumbles * (1.0 - smooth(share / FLAT_FROM)), self.faded(seconds))


class Wave(Way):
    """A wave that runs through the model takes it up, tips it over and lets it crash down."""
    UP = fall_time(WAVE_HIGH - WAVE_LOW)

    @classmethod
    def takes(cls, _seconds, _weight):
        return cls.UP + fall_time(WAVE_HIGH)

    def _own_axis(self):
        return (0.0, 0.0, 1.0) if longest_axis(self.scene.whole) == 0 else (-1.0, 0.0, 0.0)

    def comes(self, seconds):
        gone = max(0.0, seconds - self.starts) - self.UP
        return Pose((0.0, (WAVE_HIGH - 0.5 * PULL * gone * gone) * self.scene.size, 0.0),
                    WAVE_LEANS * (1.1 - self.weight) * (1.0 - self.share(seconds)),
                    self.faded(seconds))


class Carried(Way):
    """Something strong brings it over its place, a heavy one slowly, and lets it go."""
    hung = False                # on a rope: it swings if things do in that game

    @classmethod
    def takes(cls, seconds, weight):
        return by_weight(seconds, weight)

    def comes(self, seconds):
        left, size = self.hits - seconds, self.scene.size
        if left <= DROPS:
            fallen = DROPS - left
            return Pose((0.0, (HANGS - 0.5 * PULL * fallen * fallen) * size, 0.0), 0.0,
                        self.faded(seconds))
        share = clamped((seconds - self.starts) / (self.lasts - DROPS))
        (x, y, z), angle = self.brought(share, seconds)
        if self.hung and self.scene.manner.swings:
            a, b = self._swings(share, seconds)
            x, z = x + a, z + b
        return Pose((x, y + HANGS * size, z), angle, self.faded(seconds))

    def _swings(self, share, seconds):
        """How far (x, z) it is off the line of its rope; it hangs still when it is let go."""
        far = (self.scene.manner.swings * ROPE * self.scene.size * (1.1 - self.weight)
               * smooth(share / 0.3) * smooth((1.0 - share) / 0.35))
        around, beat = math.tau * chance(self.number, 8), BEATS_OF_ROPE * seconds
        swung = far * math.sin(beat + math.tau * chance(self.number, 9))
        return swung * math.cos(around), swung * math.sin(around)

    def brought(self, share, seconds):
        """``(its way off the place over its own, its angle)``, nothing of both at the end."""
        raise NotImplementedError


class FlyIn(Carried):
    """Swung in from outside and above."""
    hung = True

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        aside, angle = scene.aside(self.box)
        level = (FAR * scene.size * scene.room_towards(angle)
                 if aside > 1e-6 * scene.size else 0.0)
        self._from = (level * math.cos(angle), (RISES if level else FAR) * scene.size,
                      level * math.sin(angle))

    def brought(self, share, _seconds):
        left = 1.0 - smooth(share)
        return tuple(value * left for value in self._from), 0.0


class Whirl(Carried):
    """Round and round the model, closer and lower each time."""
    axis = UPRIGHT

    def brought(self, share, _seconds):
        # It is caught already, but not at its fastest.
        return whirled(self, 0.5 * ((1.0 - share) ** 2 + 1.0 - smooth(share)))


def whirled(way, left):
    """``(the way, the angle)`` of the piece of *way* in a whirlwind: at home for 0 of *left*,
    as far out as it gets for 1."""
    scene, box = way.scene, way.box
    radius, angle = scene.aside(box)
    turned = math.tau * WHIRL_TURNS * left
    out = WHIRL_WIDE * scene.size * left * scene.room_towards(angle + turned)
    there = scene.around(radius + out, angle + turned,
                         box.middle[1] + WHIRL_HIGH * scene.size * left)
    # Its outer side stays outside; a turn about the upright axis runs the other way.
    return minus(there, box.middle), -turned


class Orbit(Carried):
    """All circle in a ring; one after another leaves it and docks."""
    axis = UPRIGHT

    def faded(self, seconds):
        return 1.0 - clamped(seconds / APPEARS)

    def brought(self, share, seconds):
        scene, brings = self.scene, self.lasts - DROPS
        raised, share = smooth(share / HAULED), smooth(share)
        radius, angle = scene.aside(self.box)
        # It goes round until it leaves, then on to its own place the shortest way forward.
        going = math.tau * chance(self.number) + ORBIT_SPEED * min(seconds, self.starts)
        still = (angle - going) % math.tau
        now = (going + ORBIT_SPEED * min(brings, max(0.0, seconds - self.starts)) * (1.0 - share)
               + still * share)
        high = (scene.whole.middle[1] + ORBIT_HIGH * scene.height + ORBIT_SWAYS * scene.size
                * math.sin(2.0 * now + math.tau * chance(self.number, 3)))
        rises = self.box.middle[1] - high
        wide = ORBIT_WIDE * scene.size * scene.room_towards(now)
        there = scene.around(wide + (radius - wide) * share, now,
                             high + rises * (raised if rises > 0.0 else share))
        return minus(there, self.box.middle), angle - now if share < 1.0 else 0.0


class Magnet(Way):
    """A cloud of pieces hangs around the place; one after another shakes, gives in and
    slams home, faster and faster."""
    LEANS = CLOUD_LEANS

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self._from = self._waits_at()
        self._leans = self.LEANS * (1.1 - self.weight) * (2.0 * chance(self.number, 5) - 1.0)
        self._rocks = CLOUD_ROCKS * (1.1 - self.weight)
        self._beats = CLOUD_BEATS[0] - CLOUD_BEATS[1] * self.weight
        far = math.hypot(*self._from)
        self.along = tuple(-value / far for value in self._from) if far else DOWN

    def _waits_at(self):
        """How far off its place it hangs: evenly over the upper half of a ball."""
        scene, number = self.scene, self.number
        up, angle = 0.05 + 0.9 * chance(number, 2), scene.waiting(number, self.weight)
        radius = (CLOUD_WIDE * scene.size * scene.room_towards(angle)
                  * (0.8 + 0.4 * chance(number, 3)))
        return minus(scene.around(radius * math.sqrt(1.0 - up * up), angle,
                                  scene.ground + CLOUD_HIGH * scene.height * up), self.box.middle)

    def _left(self, seconds):
        """1 until it is drawn, 0 when it is there."""
        return 1.0 - self.share(seconds) ** PULLED

    @classmethod
    def takes(cls, seconds, weight):
        return by_weight(seconds, weight)

    def _own_axis(self):
        return level_axis(self.number)

    def faded(self, seconds):
        return 1.0 - clamped(seconds / APPEARS)

    def comes(self, seconds):
        left = self._left(seconds)
        beat = self._beats * seconds + math.tau * chance(self.number, 3)
        sways = CLOUD_SWAYS * self.scene.size * math.sin(beat)
        x, y, z = self._from
        a, b, c = shaking(self.number, seconds - self.starts, 3.0 * self.scene.size)
        return Pose((x * left + a, (y + sways) * left + b, z * left + c),
                    (self._leans + self._rocks * math.cos(beat)) * left, self.faded(seconds))


class Unblast(Magnet):
    """A blast that runs backwards: all hang where it threw them, the light ones far out, and
    hardly move. Then all are drawn in at once, faster and faster, and slam together."""
    LEANS = UNBLAST_LEANS

    @classmethod
    def takes(cls, seconds, _weight):
        return seconds

    def _waits_at(self):
        scene, number, far = self.scene, self.number, thrown(self.weight) * self.scene.size
        x, z = scene.out(self.box, number)
        out = (UNBLAST_OUT * far * (0.5 + chance(number, 3))
               * scene.room_towards(math.atan2(z, x)))
        high = clamped((self.box.high[1] - scene.ground) / scene.height)
        return x * out, UNBLAST_UP * far * (0.1 + chance(number, 2) * (1.0 - high)), z * out

    def _left(self, seconds):
        return 1.0 - clamped(seconds / self.hits) ** UNBLASTS


class Rebuild(Carried):
    """It lies about in the ruin, on its broad side; it shakes, is hauled up and put back."""
    hung = True

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        near, far = RUIN_WIDE
        number, lying = self.number, falling.over_ground(body(mover), scene.ground)
        angle = scene.waiting(number, self.weight)
        room = scene.size * scene.room_towards(angle)
        turn, half = falling.rest(lying, falling.UNTURNED,
                                  (math.cos(angle), math.sin(angle)),
                                  2.0 * (chance(number, 5) - 0.5))
        axis, self._leans = tumbling.axis_angle(turn)
        self.spin = tumbling.Spin(axis, lying.middle, 1.0)
        there = scene.around(room * (near + (far - near) * chance(number, 2)), angle,
                             scene.ground + half)
        x, y, z = minus(there, lying.middle)
        self._from = x, y - HANGS * scene.size, z

    def faded(self, seconds):
        return 1.0 - clamped(seconds / APPEARS)

    def brought(self, share, seconds):
        level, x_y_z = 1.0 - smooth(share), self._from
        up = 1.0 - smooth(share / HAULED)
        shaken = shaking(self.number, seconds - self.starts, 2.0 * self.scene.size)
        return tuple(value * left + by for value, left, by in zip(
            x_y_z, (level, up, level), shaken)), self._leans * level


class Grow(Way):
    """The whole building is pushed up out of the ground by jerks. What is still under the
    ground is not drawn (Style.cut)."""
    chunks = False

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        high = max(0.0, mover.reach.high[1] - scene.ground)
        self._depth = high + DEEP * scene.size
        self._jerks = max(2, round(JERKS * min(1.0, high / scene.height)))
        self.strikes = tuple(
            falling.landing(self.box, starts + lasts * share,
                            self.weight * (JERKED if share < 1.0 else 1.0), scene.ground)
            for share in jerk_ends(self._jerks))
        self.ends = self.hits

    @classmethod
    def takes(cls, seconds, weight):
        return by_weight(seconds, weight)

    def comes(self, seconds):
        if seconds <= self.starts:
            return Pose((0.0, -self._depth, 0.0), 0.0, 1.0)
        return Pose((0.0, -self._depth * (1.0 - jerks(self.share(seconds), self._jerks)), 0.0),
                    0.0, 0.0)


def longest_axis(whole):
    """0 or 2: along which the model is longer on the ground."""
    return 0 if whole.high[0] - whole.low[0] >= whole.high[2] - whole.low[2] else 2
