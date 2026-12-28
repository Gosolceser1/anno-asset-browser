"""A building that is shaken until it comes down: by an earthquake, storey by storey, or by
gravity itself, which lifts all of it and slams it down again. For disassembly_ways.Leaving.

After films, with times and sizes made up here: the falling cities of "2012" and "San Andreas",
where the ground floors give in first and the rest comes down on them in one, and the machine in
"Man of Steel".
"""
from __future__ import annotations

import math
from typing import NamedTuple

import falling
import tumbling
from assembly_ways import (HEAVY, PULL, STILL, Pose, chance, clamped, level_axis, minus, shaking,
                           smooth)
from disassembly_ways import ASKEW, Comes, across, turned

QUAKES = 0.3            # the second at which the ground begins to shake,
FAILS = 2.5             # that at which the lowest storey gives in,
LATER = 0.5             # and how much later at the most that of another house
SWINGS = 2.25           # how often the house has swung to and fro by then: it leans most
SWAYS = 0.05            # how far its top goes,
LAGS = 0.9              # by how many radians that is behind its foot at first,
DEEPER = 7.0 / 9.0      # and how often it goes towards the camera meanwhile
CRUSHED = 0.85          # of its height: so much lower a storey is that has given in
HOLDS = 0.16            # seconds the next one holds,
SHORTER = 0.6           # and how much less each time
TILTS = 0.055           # radians by which what is above leans more with each storey
TRICKLES = 0.45         # the share of the pieces that lose dust and small stones before,
TRICKLE, DUSTY = 0.04, 5.0      # as hard as something so light hits, and how dusty that is
CRACKS = 0.5            # of its weight: how hard the lowest storey breaks
STOUT = 0.3             # what weighs more does not fall over, it is pressed into the ground
LOOSE, UP_THERE = 0.25, 0.45    # what is lighter, higher up, bare and near the edge falls off
FALLS_OFF = 0.9, 1.9            # before, in these seconds,
BESIDE = 0.1, 0.35              # so far from the house, shares of the half of its diagonal,
THROWN = 0.15                   # thrown up so fast

LIFTS = 0.5, 2.15, 3.8          # the seconds at which gravity lets go of all,
RISES = 0.95                    # how long that takes to go up,
SLAMS, SLAMMED = 0.24, 2.4      # and to come down, with this power of the time
HIGHS = 0.09, 0.32, 0.24        # how high the lightest goes each time,
LOWER = 0.6                     # and how much less what is at the top, or it leaves the picture
OPENS = 0.09                    # how far out it goes at the second time
CRACKED = 0.012, 0.05           # how far off its place it is after the first, and leans
LEANS = 0.9, 0.5                # radians it leans in the air at the second and at the third
WIDER = 1.3                     # how much further out all lie after the third,
FLATTER = 0.5                   # and how much lower;
PRESSED = 0.6                   # of its height: how deep in the ground the heaviest is then
HARD = 0.6, 0.9, 1.0            # of its weight: how hard each slam is,
RINGS = 1.4, 1.8, 2.0           # and how dusty


class Shaken(Comes):
    """An earthquake: the house sways, more and more, and what is loose falls off its top. Then the
    lowest storey gives in: its walls fall outwards, all that is above drops in one and slams
    down, and the next one gives in, until all of it is a heap. What is under the ground is not
    drawn (Style.cut)."""
    bursts = False              # the dust would hang in the air over the heap

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self._plan(mover, scene)
        when = chance(self.number, 8)
        if chance(self.number, 9) < TRICKLES:       # dust and small stones come off before
            self.strikes = falling.landing(
                self.box, QUAKES + (self.fails - QUAKES) * (0.15 + 0.8 * when), TRICKLE,
                scene.ground, DUSTY), *self.strikes

    def _plan(self, mover, scene):
        """When it gives in, how it stands until then and how it falls."""
        storeys, house = scene.storeys, scene.stack
        own = next(number for number, storey in enumerate(storeys)
                   if mover.number in storey.mover.pieces)
        self._across = x, z = across(scene.toward)
        self._leaning = tumbling.Spin(
            (z, 0.0, -x), (house.middle[0], scene.ground, house.middle[2]), 1.0)
        self.spin = tumbling.Spin(self._leaning.axis, self.box.middle, 1.0)
        self.fails = at = FAILS + LATER * chance(storeys[0].mover.number)
        self._drops, down = [], 0.0     # (from which second, from how far down, how far)
        x, z = scene.out(self.box, self.number)
        if own and self.weight < LOOSE and self.high > UP_THERE and scene.bare:
            far = self._to_the_edge(x, z)
            if far < self.box.low[1] - scene.ground:
                self._falls_off(far, x, z)
                return
        for number in range(own):
            hits, down = self._gives_in(number, at, down)
            at = hits + HOLDS * SHORTER ** number
        self.starts = at
        way, leans = self._stands(at)
        turn = tumbling.about(self._leaning.axis, leans)
        self.strikes = (self._landing(hits, 1.0, way, turn) if own
                        else self._landing(at, CRACKS, way, turn)),
        if self.weight > STOUT and own + 1 < len(storeys):
            self.starts, (self.ends, _down) = math.inf, self._gives_in(own, at, down)
            return
        self._falls(at, way, turn, self._spills(way, x, z), (x, z))

    def _gives_in(self, number, at, down):
        """The storey *number* does, at that second and from so far *down*: ``(when what is above
        hits, how far down it is then)``."""
        storeys = self.scene.storeys
        far = CRUSHED * (storeys[number + 1].foot - storeys[number].foot)
        self._drops.append((at, down, far))
        return at + math.sqrt(2.0 * far / (PULL * self.scene.size)), down + far

    def _to_the_edge(self, x, z):
        """How far it is from there to the edge of the house, on the unit way (*x*, *z*)."""
        house, middle = self.scene.stack, self.box.middle
        return min(((house.high if way > 0.0 else house.low)[axis] - middle[axis]) / way
                   for axis, way in ((0, x), (2, z)) if abs(way) > 1e-6)

    def _falls_off(self, far, x, z):
        """The swaying throws it off, on the unit way (*x*, *z*); the edge is so *far* away."""
        scene, middle = self.scene, self.box.middle
        self.starts = FALLS_OFF[0] + (FALLS_OFF[1] - FALLS_OFF[0]) * chance(self.number, 4)
        far += (scene.wide * (BESIDE[0] + BESIDE[1] * chance(self.number, 2))
                * scene.room_towards(math.atan2(z, x)))
        way, _leans = self._stands(self.starts)
        self._falls(self.starts, way, falling.UNTURNED, (middle[0] + x * far, middle[2] + z * far),
                    (x, z), THROWN * scene.size)

    def _sways(self, seconds):
        """How far the house has swung there; when it gives in it stays as it leans."""
        share = clamped((seconds - QUAKES) / (self.fails - QUAKES))
        far = SWAYS * self.scene.size * self.high ** 1.3 * share ** 1.5
        beat = math.tau * SWINGS * share - LAGS * self.high * (1.0 - share)
        aside, deep = far * math.sin(beat), 0.35 * far * math.sin(DEEPER * beat)
        x, z = self._across
        return x * aside - z * deep, 0.1 * far * math.sin(5.0 * beat), z * aside + x * deep

    def _stands(self, seconds):
        """``(its way, the radians it leans)`` while it has not fallen over."""
        down = leans = 0.0
        for number, (at, before, far) in enumerate(self._drops):
            if seconds >= at:
                share = min(1.0, 0.5 * PULL * self.scene.size * (seconds - at) ** 2 / far)
                down, leans = before + far * share, TILTS * (number + share)
        x, y, z = tumbling.shift(self._leaning, leans, self.box.middle)
        a, b, c = self._sways(seconds)
        return (x + a, y + b - down, z + c), leans

    def before(self, seconds):
        way, leans = self._stands(seconds)
        return Pose(way, leans, 0.0)


class _Move(NamedTuple):
    """From one way off its place to another in so many seconds, with a falling.Turning."""
    begins: float
    lasts: float
    start: tuple
    end: tuple
    turning: falling.Turning
    slams: bool

    def at(self, seconds):
        """``(the way, the quaternion)``: up slowly first and last, down like a hammer."""
        share = clamped((seconds - self.begins) / self.lasts)
        share = share ** SLAMMED if self.slams else smooth(share)
        return (tuple(a + (b - a) * share for a, b in zip(self.start, self.end)),
                self.turning.at(share))


class Slammed(Comes):
    """Gravity lets go of the building and slams it down, three times: at first it only
    cracks, then it breaks up, then what lies there is pressed into the ground, where it is not
    drawn (Style.cut)."""

    def __init__(self, mover, scene, starts, lasts):
        super().__init__(mover, scene, starts, lasts)
        self.starts, self._moves = LIFTS[0], []
        self.up_at = [begins + RISES for begins in LIFTS]       # all of it is the highest
        x, z = scene.out(self.box, self.number)
        light, size = 1.1 - self.weight, scene.size
        out = size * light * (0.4 + 0.6 * chance(self.number, 2))
        lean = light * (2.0 * chance(self.number, 5) - 1.0)
        first, second = level_axis(self.number), level_axis(self.number + 1)
        askew = ASKEW * (2.0 * chance(self.number, 6) - 1.0)
        middle = self.box.middle
        # The higher it is, the further it goes up at first: all the seams open.
        self._slams(0, (0.0, HIGHS[0] * size * light * (0.3 + self.high), 0.0),
                    tumbling.about(first, CRACKED[1] * lean),
                    (x * CRACKED[0] * out, 0.0, z * CRACKED[0] * out),
                    tumbling.about(second, CRACKED[1] * lean))
        there = self._spills(STILL, x, z)
        leans = tumbling.about(first, LEANS[0] * lean)
        rests, half = falling.rest(self._shape, leans, (x, z), askew)
        up = HIGHS[1] * size * light * (0.5 + 0.5 * chance(self.number, 3)) * (
            1.0 - LOWER * self.high)
        self._slams(1, (x * OPENS * out, up, z * OPENS * out), leans,
                    self._lies(there, half, 1.0, rests), rests)
        x_y_z, wide = self._moves[-1].end, scene.stack.middle
        leans = tumbling.then(rests, tumbling.about(second, LEANS[1] * lean))
        rests, half = falling.rest(self._shape, leans, (x, z), 0.5 * askew)
        there = [at + (to - at) * WIDER for at, to in zip(
            (wide[0], wide[2]), (middle[0] + x_y_z[0], middle[2] + x_y_z[2]))]
        half *= 1.0 - 2.0 * PRESSED * min(1.0, self.weight / HEAVY)
        up = HIGHS[2] * size * light * (0.5 + 0.5 * chance(self.number, 4))
        self._slams(2, (x_y_z[0], x_y_z[1] + up, x_y_z[2]), leans,
                    self._lies(there, half, FLATTER, rests), rests)
        self.ends = self.strikes[-1].at

    def _lies(self, there, half, share, rests):
        """The way off its place of what lies at the point (x, z) *there*, with its middle
        *half* over what is under it, in a heap of that *share* of its height; it *rests* so."""
        x, z = there
        middle, (axis, angle) = self._shape.middle, tumbling.axis_angle(rests)
        turned_to = tumbling.shift(tumbling.Spin(axis, self.box.middle, 1.0), angle, middle)
        return minus((x, self.scene.ground + half + share * self._heaped(x, z), z),
                     [a + b for a, b in zip(middle, turned_to)])

    def _slams(self, number, up, leans, down, rests):
        """It goes to *up* and *leans* so, then it is slammed to *down*, where it *rests*."""
        begins = LIFTS[number]
        was, turn = (self._moves[-1].end, self._rests) if self._moves else (
            STILL, falling.UNTURNED)
        slams = SLAMS * (0.85 + 0.3 * chance(self.number, 7))
        self._moves += [
            _Move(begins, RISES, was, up, falling.Turning(turn, leans), False),
            _Move(begins + RISES, slams, up, down, falling.Turning(leans, rests), True)]
        self._rests = rests
        at, hard = begins + RISES + slams, HARD[number] * self.weight
        self.strikes += (self._landing(at, HARD[number], down, rests, RINGS[number]) if number
                         else falling.landing(self.box, at, hard, self.scene.ground, RINGS[0])),

    def goes(self, seconds):
        now = next(move for move in reversed(self._moves) if seconds >= move.begins)
        way, turn = now.at(seconds)
        coming = next((begins for begins in LIFTS if begins > seconds), seconds)
        shaken = shaking(self.number, seconds - coming, self.scene.size)
        return turned(tuple(a + b for a, b in zip(way, shaken)), turn, self.box)
