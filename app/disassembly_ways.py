"""The ways a piece can leave its place when a building is taken apart: blown up, felled,
torn off, swallowed or carried away. Like assembly_ways, the other way round, and as heavy:
what is light goes first and far, what is heavy shakes, gives in late and slams down, and
what has come down lies on its broad side.

Looks of the viewer, not something the games do; all sizes, times and curves are made up
here. Lengths are shares of the Scene's size, times are seconds since the show began.
"""
from __future__ import annotations

import math

import falling
import tumbling
from assembly_ways import (APPEARS, AXES, DEEP, HEAVY, HOME, JERKS, PULL, STILL, UPRIGHT, Pose,
                           body, by_weight, chance, clamped, fall_time, hinge, jerk_ends, jerks,
                           level_axis, minus, shaking, smooth, thrown, whirled)

PILES = 0.16            # how high the heap is where a house stood, for what was highest up
HEAPED = 1.3            # of the house's own half diagonal: how wide it is
CRUSHED = 0.35          # of its height: how deep the heaviest is pressed into the ground there
ASKEW = 0.7             # radians at the most by which what fell lies askew
LATER = 0.6             # of its weight: how hard what fell over hits when it breaks up

BLAST_OUT = 0.6         # how far out the lightest piece would be blown,
BLAST_UP = 0.95         # and up at how many lengths a second
SWELLS = 0.012          # how far the building swells before,
RIPPLES = 0.022         # and how far each piece is pushed out by the wave that runs through it:
RIPPLED = 0.15          # for so many seconds,
RIPPLING = 0.24         # and so much later the furthest one
BANG = 0.75             # of its weight: how hard a piece is thrown off
ROLLS = 0.12            # what is lighter turns over once more

SPILLS = 0.2            # how far the outer walls fall outwards in a collapse
FELLED = 3.1            # how suddenly a building tips over: a slow start, a fast end
LEANS = 0.6             # so far over, of a quarter turn, its pieces come off each other
BREAKS_AT = 0.35        # of its height: above that it breaks in the middle as it falls,
WHIPS = 0.45            # and so much the top stays behind, and is the faster in the end
SLIPS = 0.42            # of its height: how far its foot slips back
TIPS = 0.7              # of its depth: what is lower does not tip over, it collapses
BREAKS = 0.05           # how far its pieces roll on when it breaks up,
REBOUNDS = 0.16         # and how fast they are thrown up again: lengths a second
SKY = 1.1               # how high up a piece is lifted
SLACK = 0.22            # of that time the rope is drawn tight,
JERK = 1.5              # and so much further it jumps when it comes loose, then hangs back
STORM = 1.5             # how far the storm blows what it can carry,
STORM_LIFTS = 0.4       # how high,
STORM_TURNS = 8.0       # and by how many radians it turns
CARRIES = 0.27          # what weighs more it only pushes over
STORM_PUSHES = 0.36     # and how far that comes,
STORM_THROWS = 0.12     # thrown up at so many lengths a second
BENDS = 0.02            # how far the building bends in its gusts
FLOATS = 0.45           # how high the lightest piece floats without its weight,
FLOATS_OUT = 0.2        # how far out,
FLOATS_TURN = 1.5       # and how many radians it turns
CRASH = 3.7             # the second at which all have their weight again
HOLE_TURNS = 1.6        # how often a piece goes round the black hole
HOLE = 0.6              # how hard the hole shuts
SINKING = 0.15          # radians by which a building tilts while the ground swallows it,
SINKS_HARD = 0.6        # and of its weight, how hard each jerk of that stops
STRUCK = 0.06           # how large the place is where a shell hits a piece,
ALONG = 1.4             # and how much more it goes the shell's way than out of the building
GONE = 0.65             # of its flight: from then on what flies away fades,
HOLDS = 0.15            # seconds in which a piece breaks loose from the ground, or is on it again
CAUGHT = 0.9            # and from then on what is about to be in the black hole


def _leaves(share, gone=GONE):
    """The share of a piece that is not drawn at *share* of its flight out of sight."""
    return clamped((share - gone) / (1.0 - gone))


class Leaving:
    """How one assembly.Mover goes, from the second *starts* on; until then it shakes.
    ``ends``: when it lies still or is gone; ``strikes``: see assembly_ways.Way; ``stays``:
    it lies there in the end; ``bursts``: it raises dust where it breaks loose; ``shatters``: it
    goes to pieces as it sets off, not only where it lands (shards)."""
    axis = None
    shatters = False
    stays = False
    bursts = True

    def __init__(self, mover, scene, starts, lasts):
        self.box, self.number, self.weight = mover.reach, mover.number, mover.weight
        self.scene = scene
        self.starts, self.lasts, self.ends, self.strikes = starts, lasts, starts + lasts, ()
        axis = self.axis or self._own_axis()
        self.spin = axis and tumbling.Spin(axis, self.box.middle, 1.0)

    @classmethod
    def takes(cls, seconds, weight):
        """How long a piece of that weight needs in a style that says *seconds*."""
        return by_weight(seconds, weight)

    def _own_axis(self):
        return None

    def share(self, seconds):
        return clamped((seconds - self.starts) / self.lasts)

    def at(self, seconds):
        """The Pose *seconds* after the show began."""
        if seconds <= self.starts:
            return self.before(seconds)
        return self.goes(seconds)

    def before(self, seconds):
        """The Pose while it is still in its place."""
        shaken = shaking(self.number, seconds - self.starts, self.scene.size)
        return Pose(shaken, 0.0, 0.0) if any(shaken) else HOME

    def goes(self, seconds):
        """The Pose once it has left."""
        raise NotImplementedError

    def held(self, seconds):
        """0 to 1: how much it goes with the ground, on which it stands or lies."""
        if seconds <= self.starts:
            return 1.0
        lies = clamped((seconds - self.strikes[-1].at) / HOLDS + 1.0) if self.stays else 0.0
        return max(1.0 - clamped((seconds - self.starts) / HOLDS), lies)

    @property
    def high(self):
        """0 to 1: how high up it was."""
        return clamped((self.box.middle[1] - self.scene.ground) / self.scene.height)

    def _landing(self, at, hard, way, turn, dusty=1.0):
        """The falling.Landing on the ground, off its place by *way* and with that *turn*."""
        x, _y, z = (a + b for a, b in zip(self.box.middle, way))
        wide, _high, deep = falling.halves(self.box, turn)
        return falling.Landing(at, hard * self.weight, (x, self.scene.ground, z), (wide, deep),
                               dusty)


class Comes(Leaving):
    """What comes down again and lies there, pressed into the ground by that share of its
    height if it is heavy."""
    stays = True
    pressed = 0.0

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self.box, self._how = body(mover), None
        self._shape = falling.over_ground(self.box, scene.ground)
        if self.spin:
            self.spin = tumbling.Spin(self.spin.axis, self.box.middle, 1.0)

    def _heaped(self, x, z):
        """How high over the ground it lies at the point (x, z): what was high up lies on top."""
        scene, stands = self.scene, self.scene.stack
        aside = math.hypot(x - stands.middle[0], z - stands.middle[2]) / max(
            HEAPED * scene.wide, 1e-6)
        return PILES * min(scene.size, 1.5 * scene.height) * self.high * max(0.0, 1.0 - aside)

    def _falls(self, begins, way, turn, where, out, up=0.0, over=0, hard=1.0):
        """It falls from the second *begins* on, off its place by *way* and with the
        quaternion *turn*, thrown *up* so fast, to the point (x, z) *where*; it tips over
        towards *out*."""
        self._how = begins, way, turn, where, out, up, over, hard
        self._comes_to_lie(math.inf)

    def settles(self, heap):
        """It comes to lie on the heaps.Heap, as high as before or lower, and is part of it."""
        if self._how is None:
            return
        (x, z), half = self._how[3], self.strikes[-1].half
        level = heap.holds((x, z), half)
        if level < self._lies_on:
            self.strikes = self.strikes[:-1]
            self._comes_to_lie(level)
        heap.lies((x, z), half, self._lies_on + 2.0 * self._half)

    def _comes_to_lie(self, level):
        """``_falls``, but on nothing that is higher than *level*."""
        begins, way, turn, where, out, up, over, hard = self._how
        scene = self.scene
        rests, half = falling.rest(self._shape, turn, out,
                                   ASKEW * (2.0 * chance(self.number, 6) - 1.0))
        x, z = where
        self._half = half * (1.0 - 2.0 * self.pressed * min(1.0, self.weight / HEAVY))
        self._lies_on = min(level, scene.ground + self._heaped(x, z))
        axis, angle = tumbling.axis_angle(rests)
        middle, spin = self._shape.middle, tumbling.Spin(axis, self.box.middle, 1.0)
        end = minus((x, self._lies_on + self._half, z), [a + b for a, b in zip(
            middle, tumbling.shift(spin, angle, middle))])
        self._begins = begins
        self._fall = falling.Fall(way, turn, end, rests, PULL * scene.size, up, over)
        self.falls_at, self.ends = begins, begins + self._fall.ends
        self.lets_go = begins       # from when on collisions says where it is
        self.top = begins + self._fall.top      # when it is the highest
        hits, _turn = self._fall.at(self._fall.lasts)
        self.strikes += self._landing(begins + self._fall.lasts, hard, hits, rests),

    def _spills(self, way, x, z):
        """The point (x, z) on the ground where it lies that is off its place by *way* when
        what carries it is gone; the unit way out is (*x*, *z*)."""
        far = SPILLS * self.scene.size * (1.0 - 0.7 * self.high) * (1.0 - self.weight) * (
            0.3 + 0.7 * chance(self.number, 2))
        middle = self.box.middle
        return middle[0] + way[0] + x * far, middle[2] + way[2] + z * far

    def goes(self, seconds):
        way, turn = self._fall.at(seconds - self._begins)
        return turned(way, turn, self.box)


def turned(way, turn, box):
    """The Pose of what is off its place by *way* and has the quaternion *turn*."""
    axis, angle = tumbling.axis_angle(turn)
    return Pose(way, angle, 0.0, tumbling.Spin(axis, box.middle, 1.0) if angle else None)


class Blast(Comes):
    """Blown up: a wave runs through the building and it swells, then all of it flies, the
    light pieces high and far and over and over, the heavy ones hardly, and slams down."""
    bursts = False              # it does, as hard as it is thrown off
    shatters = True

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        number, (aside, _angle) = self.number, scene.aside(self.box)
        x, z = scene.out(self.box, number)
        turn = 1.0 * (chance(number, 3) - 0.5)
        x, z = x * math.cos(turn) - z * math.sin(turn), x * math.sin(turn) + z * math.cos(turn)
        if scene.struck is not None:        # half the way that the shell came, half out
            x, z = x + ALONG * scene.struck.way[0], z + ALONG * scene.struck.way[2]
            long = math.hypot(x, z) or 1.0
            x, z = x / long, z / long
        light = thrown(self.weight)
        out, up, over = (BLAST_OUT * light * (0.7 + 0.6 * chance(number, 2)),
                         BLAST_UP * light * (0.8 + 0.4 * chance(number, 5)),
                         int(self.weight < ROLLS))
        shown = scene.manner.throw(light * light)
        if shown is not None:               # as the game itself throws its debris
            up = light * shown.up
            flies = 2.0 * up / PULL + fall_time(max(0.0, self.box.low[1] - scene.ground)
                                                / scene.size)
            out, over = light * shown.out * flies, round(shown.spin * flies / math.tau)
        far = 0.7 * aside + out * scene.size
        far *= scene.room_towards(math.atan2(z, x))
        middle = scene.whole.middle
        self._out = x, z
        # The wave comes from the foot of the building.
        near = math.dist(self.box.middle, (middle[0], scene.ground, middle[2])) / scene.size
        self._waves = RIPPLED + RIPPLING * (1.0 - clamped(near))
        self.strikes = falling.landing(self.box, starts, BANG * self.weight, scene.ground),
        if scene.struck is not None and scene.struck.place is not None:
            wide = 0.5 * STRUCK * scene.size        # it breaks where the shot goes in
            self.strikes = falling.Landing(starts, scene.struck.hard, scene.struck.place,
                                           (wide, wide), 1.0, scene.struck.way),
        self._falls(starts, self._swollen(1.0), falling.UNTURNED,
                    (middle[0] + x * far, middle[2] + z * far), (x, z),
                    up * scene.size, over)

    def _swollen(self, share):
        far = SWELLS * self.scene.size * share * share
        return self._out[0] * far, 0.5 * far, self._out[1] * far

    def before(self, seconds):
        pose, gone = super().before(seconds), seconds - self.starts
        swells = self._swollen(clamped(1.0 + gone / 0.35))
        waves = RIPPLES * self.scene.size * math.sin(
            math.pi * clamped((gone + self._waves) / RIPPLED)) ** 2
        return pose._replace(way=tuple(a + b + c * waves for a, b, c in zip(
            pose.way, swells, (self._out[0], 0.3, self._out[1]))))


class Struck(Blast):
    """Shelled: it stands still until a shell meets it or what carries it, and flies the way that
    the shell came, at once."""

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        if scene.struck.place is None:
            self.strikes = self.strikes[1:]

    def _swollen(self, _share):
        return STILL

    def before(self, _seconds):
        return HOME


class Collapse(Comes):
    """What carried it is gone: it drops as a stone does and lies on the heap, the walls
    flat and outwards."""
    bursts = False              # the dust would hang in the air over the heap
    pressed = CRUSHED

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        x, z = scene.out(self.box, self.number)
        self._falls(starts, STILL, falling.UNTURNED, self._spills(STILL, x, z), (x, z))


class Felled(Comes):
    """What stands in one tips over like a tree, slowly first. It breaks in the middle: what is
    above stays behind and whips down. It slams along its whole length and breaks up."""

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        middle, house, self._to = self.box.middle, scene.stack, _falls_to(scene.toward)
        high = max(house.high[1] - scene.ground, 1e-6)
        self.lasts = lasts * math.sqrt(min(1.0, high / scene.height))       # as pendulums do
        self._foot = hinge(house, scene.ground, self._to)
        self.spin = tumbling.Spin(self._foot.axis, middle, 1.0)
        self.bursts = self.box.low[1] <= scene.ground       # it breaks off its foundation
        self._slips = SLIPS * high
        lies, up = self._tipped(1.0), clamped((middle[1] - scene.ground) / high)
        down = tumbling.about(self._foot.axis, 0.5 * math.pi)
        self.strikes = self._landing(starts + self.lasts, 0.4 + 0.6 * up, lies, down),
        self._lags = 1.0 + WHIPS * smooth((up - BREAKS_AT) / (1.0 - BREAKS_AT))
        side = [middle[0] - house.middle[0], middle[2] - house.middle[2]]
        side[0 if self._to[0] else 1] = 0.0
        long = math.hypot(*side)
        side = tuple(value / long for value in side) if long > 0.02 * scene.size else (0.0, 0.0)
        on, rolls = BREAKS * scene.size * up, BREAKS * scene.size * (
            0.3 + chance(self.number, 2))
        there = [at + off + a * on + b * rolls for at, off, a, b in zip(
            (middle[0], middle[2]), (lies[0], lies[2]), self._to, side)]
        self._falls(starts + self.lasts, lies, down, there,
                    tuple(a + 2.0 * b for a, b in zip(self._to, side)),
                    REBOUNDS * scene.size * up * (1.2 - self.weight), hard=LATER)
        # It hits the ground with all its speed, and breaks there.
        self.lets_go = starts + self.lasts * math.acosh(
            1.0 + LEANS * (math.cosh(FELLED) - 1.0)) / FELLED

    def _tipped(self, share):
        """How far off its place it is when the building is down by that *share*."""
        x, y, z = tumbling.shift(self._foot, 0.5 * math.pi * share, self.box.middle)
        return x - self._to[0] * self._slips * share, y, z - self._to[1] * self._slips * share

    def goes(self, seconds):
        share = self.share(seconds)
        if share >= 1.0:
            return super().goes(seconds)
        fallen = ((math.cosh(FELLED * share) - 1.0) / (math.cosh(FELLED) - 1.0)) ** self._lags
        return Pose(self._tipped(fallen), 0.5 * math.pi * fallen, 0.0)


def felled(mover, scene, starts, lasts):
    """Felled, or Collapse for what is too low to tip over."""
    house, to = scene.stack, _falls_to(scene.toward)
    ahead = 0 if to[0] else 2
    tips = house.high[1] - scene.ground > TIPS * (house.high[ahead] - house.low[ahead])
    return (Felled if tips else Collapse)(mover, scene, starts, lasts)


felled.takes = lambda seconds, _weight: seconds


def _falls_to(toward):
    """The unit way (x, z) along an axis that goes most to the side and not to the camera:
    there one sees it best, and it stays in the picture."""
    across = -toward[1], toward[0]
    return max((way for way in AXES if way[0] * toward[0] + way[1] * toward[1] <= 1e-9),
               key=lambda way: abs(way[0] * across[0] + way[1] * across[1]))


class Lifted(Leaving):
    """The rope is drawn tight, it comes loose with a jerk, then it goes up into the sky,
    slowly at first."""

    def goes(self, seconds):
        share, scene = self.share(seconds), self.scene
        tight = smooth(share / SLACK) + JERK * math.sin(
            math.pi * smooth((share / SLACK - 0.5) / 0.7)) ** 2
        going = max(0.0, share - SLACK) / (1.0 - SLACK)
        sways = 0.012 * scene.size * going * math.sin(4.0 * going + math.tau * chance(self.number))
        return Pose((sways, (0.008 * tight + SKY * going ** 2.4) * scene.size, 0.0), 0.0,
                    _leaves(share))


def _gust(seconds):
    """0 to 1: how hard the storm blows then, in gusts that get stronger."""
    return smooth(seconds / 2.5) * (0.65 + 0.35 * math.sin(4.2 * seconds))


class _Blown(Leaving):
    """What stands in the storm: the building bends in its gusts, the more the higher."""

    def before(self, seconds):
        return Pose(self._bent(seconds), 0.0, 0.0) if seconds > 0.0 else HOME

    def _bent(self, seconds):
        x, z = across(self.scene.toward)
        far = BENDS * self.scene.size * self.high ** 1.5 * _gust(seconds)
        return tuple(a + b for a, b in zip((x * far, 0.0, z * far), shaking(
            self.number, seconds - self.starts, self.scene.size)))


class Carried(_Blown):
    """Light enough for the storm: it tears it off and carries it away."""

    def _own_axis(self):
        x, _y, z = level_axis(self.number)
        return tuple(value / math.hypot(x, 0.6, z) for value in (x, 0.6, z))

    def goes(self, seconds):
        share, scene = self.share(seconds), self.scene
        away = STORM * scene.size * share * share
        x, z = across(scene.toward)
        aside = 0.3 * away * (chance(self.number, 2) - 0.5)
        light = 1.0 - self.weight / CARRIES
        up = STORM_LIFTS * scene.size * share * share * (0.2 + 0.8 * light) * (
            0.4 + chance(self.number, 3))
        bent = self._bent(self.starts)
        way = (x * away + z * aside + bent[0], up, z * away - x * aside + bent[2])
        turns = STORM_TURNS * share ** 1.6 * (0.3 + light) * (0.4 + chance(self.number, 5))
        return Pose(way, turns, _leaves(share))


class PushedOver(Comes, _Blown):
    """Too heavy for the storm: it is pushed off, crashes down beside the house and lies."""

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        (x, z), middle = across(scene.toward), self.box.middle
        far = STORM_PUSHES * scene.size * (0.7 + 0.5 * chance(self.number, 2)) * (
            1.2 - self.weight)
        self._falls(starts, self._bent(starts), falling.UNTURNED,
                    (middle[0] + x * far, middle[2] + z * far), (x, z),
                    STORM_THROWS * scene.size)


def blown(mover, scene, starts, lasts):
    """Carried or PushedOver, as heavy as it is."""
    return (Carried if mover.weight < CARRIES else PushedOver)(mover, scene, starts, lasts)


blown.takes = by_weight


def across(toward):
    """The unit way (x, z) from the left to the right of the picture."""
    return toward[1], -toward[0]


class Floating(Comes):
    """Without its weight it comes loose, floats up and turns slowly, the light ones more. Then
    all have their weight again and crash down."""
    pressed = CRUSHED

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self.lasts = CRASH - starts
        self._falls(CRASH, self._floated(1.0), tumbling.about(self.spin.axis, self._leans),
                    self._under(), scene.out(self.box, self.number))

    def _own_axis(self):
        return level_axis(self.number)

    @property
    def _leans(self):
        return FLOATS_TURN * (1.05 - self.weight) * (2.0 * chance(self.number, 5) - 1.0)

    def _under(self):
        x, _y, z = self._floated(1.0)
        return self.box.middle[0] + x, self.box.middle[2] + z

    def _floated(self, share):
        light, (x, z) = 1.1 - self.weight, self.scene.out(self.box, self.number)
        out = (FLOATS_OUT * self.scene.size * share * light * (0.4 + chance(self.number, 2))
               * self.scene.room_towards(math.atan2(z, x)))
        up = FLOATS * self.scene.size * share * light * (0.35 + chance(self.number, 3))
        return x * out, up, z * out

    def goes(self, seconds):
        if seconds >= CRASH:
            return super().goes(seconds)
        share = smooth(self.share(seconds))
        return Pose(self._floated(share), self._leans * share, 0.0)


class Sucked(Leaving):
    """Round and round, faster and closer, into a black hole in the middle, which shuts."""
    axis = UPRIGHT

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self.strikes = self._landing(self.ends, HOLE, minus(scene.whole.middle, self.box.middle),
                                     falling.UNTURNED),

    def goes(self, seconds):
        share, scene = self.share(seconds), self.scene
        radius, angle = scene.aside(self.box)
        pulled, turned_by = share ** 2.6, math.tau * HOLE_TURNS * share ** 3
        out = 0.12 * scene.size * math.sin(math.pi * share)     # flung out before it is caught
        high = self.box.middle[1]
        there = scene.around((radius + out) * (1.0 - pulled), angle + turned_by,
                             high + (scene.whole.middle[1] - high) * pulled)
        return Pose(minus(there, self.box.middle), -turned_by, _leaves(share, CAUGHT))


class Whirled(Leaving):
    """A whirlwind tears it off and carries it up, round and round."""
    axis = UPRIGHT

    def goes(self, seconds):
        share = self.share(seconds)
        way, angle = whirled(self, share ** 2.2)
        return Pose(way, angle, _leaves(share))


class Swallowed(Leaving):
    """The ground swallows the whole building by jerks, and it tilts. What is under the
    ground is not drawn (Style.cut)."""

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        high = max(0.0, self.box.high[1] - scene.ground)
        self._depth = high + (DEEP + 0.5 * SINKING) * scene.size
        self._jerks = max(2, round(JERKS * min(1.0, high / scene.height)))
        self.strikes = tuple(
            falling.landing(self.box, starts + lasts * share, SINKS_HARD * self.weight,
                            scene.ground) for share in jerk_ends(self._jerks))

    def _own_axis(self):
        return level_axis(self.number)

    def sunk(self, seconds):
        """The share of it that the ground has swallowed."""
        return jerks(self.share(seconds), self._jerks)

    def goes(self, seconds):
        sunk = self.sunk(seconds)
        return Pose((0.0, -self._depth * sunk, 0.0), SINKING * sunk,
                    clamped((seconds - self.ends) / APPEARS + 1.0) if sunk >= 1.0 else 0.0)
