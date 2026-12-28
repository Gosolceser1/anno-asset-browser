"""The assembly effect: the pieces of a model come one after another and slam into place.

Nothing comes before what carries it is there (piece_weights), after a heavy piece there is
a longer pause, and what stands gives way a little under each blow. A look of the viewer, not
something the games do; its times and orders are made up here, the ways of the pieces in
assembly_ways.
"""
from __future__ import annotations

import math
from dataclasses import replace
from typing import Callable, NamedTuple

import assembly_ways as ways
import effect_pace
import mechanical_ways
import moved_air
import moving_ground
import piece_weights
import riders
import rust_flight
import shards
from exploded_layout import box_around
from manner import PLAIN

MIDDLE_OUT, OUTSIDE_IN = "From the middle outwards", "From the outside in"
SECONDS = 6.0           # from the first piece's start to the last one's hit, at most
FLIGHT = 1.5            # seconds a heavy piece is on its way
APART = 0.13            # seconds between two hits, where all take less than those,
QUICK, SLOW = 0.45, 2.0     # times that after the lightest and after the heaviest piece
GROUND = 0.8            # seconds in which the ground comes up, before all else
FOLLOWS = 0.1           # seconds after that until something may hit it
RUMBLES_UP, RUMBLES_DOWN = 1.2, 0.5     # seconds until the ground shakes as hard as it does,
                                        # and in which that is over
FLOOR_GAP = 0.05        # of the height: what begins so much higher is another floor,
FLOOR_HIGH = 0.2        # and so is what begins this far over the lowest of a floor
BURIED = 0.003          # of the diagonal: what does not stand out of the ground more is part of it
STANDS_OUT, DEEP_IN = 0.02, 0.04        # and a foundation that is so deep in it may, so far
STILL = ways.STILL


def _far(box, _number, scene):
    x, y, z = scene.whole.middle
    return math.dist(box.middle, (x, scene.whole.low[1], z))    # it grows from its foot


def _near_last(box, number, scene):
    return -_far(box, number, scene)


def _low(box, number, scene):
    return box.low[1], _far(box, number, scene)


def high_first(box, _number, _scene):
    return -box.high[1]


def large_first(box, _number, _scene):
    return -piece_weights.surface(box)


def _along(box, _number, scene):
    return box.middle[ways.longest_axis(scene.whole)]


def _by_chance(box, number, scene):
    """Mixed, but on the whole from the bottom to the top."""
    return (box.low[1] - scene.whole.low[1]) / scene.height + ways.chance(number, 4)


def floors(boxes, _ground=None):
    """The numbers of *boxes* in groups of what begins at about the same height."""
    order = sorted(range(len(boxes)), key=lambda number: boxes[number].low[1])
    lows = [boxes[number].low[1] for number in order]
    high = max(box.high[1] for box in boxes) - lows[0] if boxes else 0.0
    found = []
    for place, number in enumerate(order):
        if (not found or lows[place] - lows[place - 1] > FLOOR_GAP * high
                or lows[place] - boxes[found[-1][0]].low[1] > FLOOR_HIGH * high):
            found.append([])
        found[-1].append(number)
    return found


def stacks(boxes, _ground=None, held=None):
    """The numbers of *boxes* in groups of what stands on each other; *held*: their
    piece_weights.carriers, if these are known."""
    return piece_weights.stacks(piece_weights.carriers(boxes) if held is None else held)


def storeys(boxes, ground):
    """The numbers of *boxes* in groups of what is one storey, the lowest first."""
    return [own for _foot, own in piece_weights.storeys(boxes, ground)]


class Style(NamedTuple):
    """One way to put a model together, or apart: the *way* of its pieces, the *order* they
    go in (a key to sort them by), how long a heavy one is on its way, how many seconds are
    between two, how long the first one *waits*, and how many seconds are at most between the
    first and the last. *as_one*: gives the groups that move in one, as ``floors`` does, None
    for each alone; *cut*: what has moved is not drawn where it is under the ground; *rumbles*:
    how hard the ground shakes all the time, 0 to 1."""
    way: Callable
    order: Callable
    flight: float = FLIGHT
    apart: float = APART
    waits: float = 0.0
    spread: float = SECONDS
    as_one: Callable | None = None
    cut: bool = False
    rumbles: float = 0.0


STYLES = {
    MIDDLE_OUT: Style(ways.FlyIn, _far),
    OUTSIDE_IN: Style(ways.FlyIn, _near_last),
    "Floor by floor from the sky": Style(ways.Drop, _low, apart=0.42, as_one=floors),
    "Raining down, tumbling": Style(ways.Rain, _by_chance),
    "Growing out of the ground": Style(ways.Grow, large_first, 4.4, 0.35, as_one=stacks,
                                       cut=True),
    "Wave from one end to the other": Style(ways.Wave, _along, apart=0.1),
    "Whirlwind": Style(ways.Whirl, _low, 2.6),
    "Orbit, docking one by one": Style(ways.Orbit, _low, 1.8, waits=1.4),
    "Magnet, floating pieces snap in": Style(ways.Magnet, _far, 0.9, waits=0.8),
    "Rebuilt from its ruin": Style(ways.Rebuild, _low, 1.9, 0.11, waits=0.6, cut=True),
    "Folding up like a pop-up card": Style(mechanical_ways.Fold, _low, 1.7, 0.16),
    "Clockwork, screwed out of the ground": Style(mechanical_ways.Clockwork, _low, 5.0, 0.0,
                                                  as_one=storeys, cut=True, rumbles=0.35),
    "Explosion running backwards": Style(ways.Unblast, _low, 2.7, 0.06, spread=3.4),
}
ORDERS = tuple(STYLES)


class Mover(NamedTuple):
    """What moves in one: its *pieces*, the *number* of the largest of them, its *weight*, the
    *box* around them, and its *reach*, the box around all that goes with them: a beam that
    leans on a small piece can be as high as the house."""
    pieces: tuple
    number: int
    weight: float
    box: object
    reach: object


class Storey(NamedTuple):
    """One storey of what stands in one: how high its *foot* is, and all of it as one *mover*."""
    foot: float
    mover: Mover


def leader(boxes, pieces):
    """The number of the largest of *pieces*."""
    return max(pieces, key=lambda piece: boxes[piece].diagonal)


def _is_foundation(box, level, size):
    """Whether it stands deep in the ground at *level* and hardly out of it: it neither falls
    from the sky nor does a blast throw it up through the paving."""
    return box.high[1] <= level + STANDS_OUT * size and box.low[1] < level - DEEP_IN * size


def scene_of(boxes, whole, ground, size=None, toward=(0.0, 1.0), manner=PLAIN):
    """``(the assembly_ways.Scene of the model in *whole*, the numbers of all that is its
    ground)``: *ground*, and what lies in it like the foundation of a house. *size*: None for
    the diagonal of the model; *toward*: the way to the camera; *manner*: the
    manner.Manner of the game."""
    level = boxes[leader(boxes, ground)].high[1] if ground else whole.low[1]
    if ground:
        top = level + BURIED * whole.diagonal
        ground = ground.union(
            piece for piece, box in enumerate(boxes)
            if box.high[1] < top or _is_foundation(box, level, whole.diagonal))
    stands = [box for piece, box in enumerate(boxes) if piece not in ground]
    around = box_around(stands) if stands else whole
    return ways.Scene(whole, level, max(size or whole.diagonal, 1e-6), around, around,
                      toward, manner=manner), ground


def movers(boxes, reaches, together, scene):
    """The Movers of the groups of pieces *together*; *reaches*: of the pieces, None where that
    is their *boxes*."""
    around = [box_around(boxes[piece] for piece in own) for own in together]
    return [Mover(tuple(own), leader(boxes, own), piece_weights.weight(box, scene.stands), box,
                  box_around(reaches[piece] for piece in own) if reaches else box)
            for own, box in zip(together, around)]


def joined(found, groups, scene):
    """The Movers *found* in *groups* of their numbers, each of which moves in one."""
    together = []
    for group in groups:
        own = [found[number] for number in group]
        box = box_around(mover.box for mover in own)
        together.append(Mover(
            tuple(piece for mover in own for piece in mover.pieces),
            max(own, key=lambda mover: mover.box.diagonal).number,
            piece_weights.weight(box, scene.stands), box,
            box_around(mover.reach for mover in own)))
    return together


def in_one(found, as_one, scene):
    """The Movers *found* joined as *as_one* says, see Style."""
    return joined(found, as_one([mover.box for mover in found], scene.ground), scene)


def storeys_of(found, scene):
    """The Storeys of the Movers *found*, the lowest first."""
    own = piece_weights.storeys([mover.box for mover in found], scene.ground)
    return tuple(map(Storey, (foot for foot, _numbers in own),
                     joined(found, [numbers for _foot, numbers in own], scene)))


def rumbling(style, seconds, ends):
    """How hard the ground shakes in a *style*'s show whose pieces lie still when it *ends*."""
    return style.rumbles * min(ways.smooth(seconds / RUMBLES_UP),
                               ways.smooth((ends - seconds) / RUMBLES_DOWN))


def in_turn(found, order, style):
    """The Mover's number -> the seconds after the first that it is its turn, in the *order*:
    after a heavy one the next one waits longer."""
    heaviest = max((mover.weight for mover in found), default=0.0) or 1.0
    pauses = [style.apart * (QUICK + (SLOW - QUICK) * found[number].weight / heaviest)
              for number in order]
    room = max(0.0, style.spread - style.flight)
    squeezed = min(1.0, room / max(sum(pauses[:-1]), 1e-6))
    turns, at = {}, 0.0
    for number, pause in zip(order, pauses):
        turns[number] = at
        at += pause * squeezed
    return turns


class Assembly:
    """Where each piece is while the model is put together. *boxes*: of the pieces at
    their places; *together*: the numbers of those that fly as one; *ground*: of those
    that are the ground, which is there first; *people*: of those that are people, who go
    with what they stand on (riders); *order*: one of STYLES; *size* and *toward*: see
    ``scene_of``; *reaches*: see ``movers``; *manner*: the manner.Manner of the game."""

    def __init__(self, boxes, whole, together, ground, order=MIDDLE_OUT,
                 people=frozenset(), size=None, toward=(0.0, 1.0), reaches=None, manner=PLAIN):
        style = STYLES[order]
        style = self._style = style._replace(apart=style.apart * manner.unhurried,
                                             spread=style.spread * manner.unhurried)
        scene, ground = scene_of(boxes, whole, ground, size, toward, manner)
        grounds = [piece for own in together if ground.issuperset(own) for piece in own]
        found = movers(boxes, reaches, [
            own for own in together
            if not ground.issuperset(own) and not people.issuperset(own)], scene)
        if style.as_one is not None:
            scene = replace(scene, storeys=storeys_of(found, scene))
            found = in_one(found, style.as_one, scene)
        self.together = [mover.pieces for mover in found]
        self._ways, self._middles = {}, [box.middle[1] for box in boxes]
        self._comers, self._held = [], []
        if grounds:
            self.together.append(tuple(grounds))
            mover, = movers(boxes, reaches, [grounds], scene)
            self._ways.update(dict.fromkeys(grounds, ways.GroundRises(mover, scene, 0.0, GROUND)))
        blows = self._add(found, style, scene, bool(grounds))
        if grounds:
            self._comers.append((mover, self._ways[grounds[0]]))
        self._gives = piece_weights.GivesWay(blows, scene.ground, scene.size, {
            piece: ways.lightness(mover.weight) for mover in found for piece in mover.pieces})
        self.scene, self.floor = scene, scene.ground if style.cut else None
        self._cut_from = GROUND if grounds else 0.0
        self._clock = effect_pace.clock_of(
            order, [self._ways[mover.number] for mover in found], whole.diagonal)
        self._blows, self._wide = moved_air.of(self._ways), whole.diagonal
        ends = still = max((max(way.ends, way.hits + piece_weights.SETTLED)
                            for way in self._ways.values()), default=0.0)
        self.uncut, self._middle_of = ground, [box.middle for box in boxes]
        self._ground = moving_ground.Ground(scene, [
            hit for mover in found for hit in self._ways[mover.number].strikes], still)
        if ground:
            ends = max(ends, self._ground.over)
        self.riders = riders.carriers(boxes, people - ground, scene.size)
        self._rust = rust_flight.flight_of(
            rust_flight.told_together, scene, self._comers, self._held, boxes, ground, self.riders,
            self._ground)
        self.calm = self._still = self._clock.shown(still)
        self.seconds = self._clock.shown(ends)
        if self._rust is not None:      # it never runs back
            self._rust.runs(self._clock, ends, self.seconds, 1.0, self.seconds)
            self._rust.feels(self._blows, self._wide)

    def _add(self, found, style, scene, on_ground):
        """The Ways of the Movers *found*; the piece_weights.Blows they give."""
        held = piece_weights.carriers([mover.box for mover in found])
        order = piece_weights.in_order(held, [
            style.order(mover.box, mover.number, scene) for mover in found])
        turns = in_turn(found, order, style)
        lasts = [style.way.takes(style.flight, mover.weight) for mover in found]
        # Turns are those of the hits: a heavy piece sets off sooner for its longer way.
        ground = (GROUND if style.cut else GROUND + FOLLOWS - min(lasts, default=0.0)) * on_ground
        late = max((max(style.waits, ground) + lasts[number] - turns[number]
                    for number in order), default=0.0)
        blows, under = [], piece_weights.all_under(held)
        for number in order:
            mover = found[number]
            way = style.way(mover, scene, late + turns[number] - lasts[number], lasts[number])
            self._ways.update(dict.fromkeys(mover.pieces, way))
            self._comers.append((mover, way))
            blows.append(piece_weights.Blow(
                way.hits, mover.weight, way.along, mover.box.low[1], frozenset(mover.pieces),
                frozenset(piece for own in under[number] for piece in found[own].pieces)))
        place = {number: at for at, number in enumerate(order)}
        self._held = [[place[other] for other in held[number]] for number in order]
        return blows

    def starts(self, piece):
        """When *piece* sets off."""
        return self._clock.shown(self._ways[piece].starts)

    def hits(self, piece):
        """When *piece*, which flies, is in its place."""
        return self._clock.shown(self._ways[piece].hits)

    def landings(self, piece, before, now):
        """The falling.Landings of *piece* after the second *before* and up to *now*."""
        return landings(self._ways.get(piece), *map(self._clock.played, (before, now)))

    def moment(self, seconds):
        """The second of the show that is seen then, slow or fast."""
        return self._clock.played(seconds)

    def breaks(self, piece):
        """The shards.Break of *piece*, None when it comes in one."""
        way = self._ways.get(piece)
        return shards.Break(closed=way.hits) if way is not None and way.chunks else None

    def air(self, seconds):
        """The moved_air.Air at that second: what comes down hard pushes it away."""
        return moved_air.Air.at(self._blows, self._clock.played(seconds), self._wide)

    def bursts(self, _piece):
        """See disassembly.Disassembly.bursts: what comes has nothing to break loose from."""
        return False

    def rumbles(self, seconds):
        """How hard the ground shakes all the time, 0 to 1."""
        return rumbling(self._style, seconds, self._still)

    @property
    def longer(self):
        """How many times as long it all takes as in a house: see effect_pace.longer."""
        return self._clock.longer

    def runs(self, seconds):
        """How fast time runs then for all that flies, 1 for as always."""
        return self._clock.runs(seconds)

    def told(self, seconds):
        """The share of the show that is over for the film camera, which may go home from the
        second ``calm`` on; see slow_motion.Clock.told."""
        return self._clock.told(seconds, self._still)

    def cut_at(self, seconds):
        """The height under which nothing is drawn that has moved, None for no such."""
        return self.floor if self._clock.played(seconds) > self._cut_from else None

    def at(self, seconds):
        """(the way of each piece from its place, the share of it that is not drawn, the
        piece -> (its tumbling.Spin, the angle) of those that are turned)."""
        if seconds >= self.seconds:
            return [STILL] * len(self._middles), [0.0] * len(self._middles), {}
        offsets, faded, turns = [], [], {}
        if self._rust is not None and (found := self._rust.at(seconds)) is not None:
            return found
        seconds = self._clock.played(seconds)
        blows = self._gives.now(seconds)
        ground = self._ground.at(seconds) if self.uncut else moving_ground.HOME
        for piece, middle in enumerate(self._middles):
            way = self._ways.get(piece)
            if way is None:             # somebody
                offsets.append(STILL)
                faded.append(0.0)
                continue
            pose = way.at(seconds)
            if ground is not moving_ground.HOME and seconds >= way.hits:
                pose = ground.carries(pose, self._middle_of[piece])
            moved = pose.way
            if blows and seconds >= way.hits:
                moved = tuple(a + b for a, b in zip(moved, self._gives.moved(
                    piece, middle, blows)))
            offsets.append(moved if any(moved) else STILL)
            faded.append(pose.faded)
            if pose.angle and (pose.spin or way.spin):
                turns[piece] = pose.spin or way.spin, pose.angle
        riders.take_along(self.riders, offsets, faded, turns)
        return offsets, faded, turns


def landings(way, before, now):
    """See Assembly.landings, of one *way*, None for what never moves."""
    return [strike for strike in way.strikes if before < strike.at <= now] if way else []
