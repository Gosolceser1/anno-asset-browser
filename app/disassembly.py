"""The effects that take a building apart. When all of it has gone or lies in ruins, it
stays so for a moment; then all of it runs back, quickly, and the building is there.

Nothing goes while something still stands on it, unless all of it comes down. A look of the
viewer, not something the games do; its times and orders are made up here, the ways of the
pieces in disassembly_ways.
"""
from __future__ import annotations

import math
from dataclasses import replace

import assembly
import disassembly_ways as ways
import effect_pace
import falling
import heaps
import moved_air
import moving_ground
import piece_weights
import riders
import rust_flight
import shaken_ways
import shell_ride
import shelling
import shards
import shots
import targets
import taking_part
import way_home
from assembly import Style
from assembly_ways import HOME, STILL, chance, smooth
from exploded_layout import box_around
from manner import PLAIN

WAITS = 0.7             # seconds until the first one goes
SPREAD = 5.5            # from the first piece's start to the last one's end, at most
RESTS = 1.5             # seconds what fell lies there, while the dust settles
UNDER = 0.1             # so far under all of it the card cuts nothing yet,
CUTS = 0.6              # seconds in which the height of the cut comes up to the ground
EMPTY = 0.7             # seconds the place is empty
HEAPS = 2.2             # of the size of the model: how wide the ground is where it can lie
RUNS_BACK = 0.42        # of the time it took all of it runs back: the building is there again,
LEAST_BACK, MOST_BACK = 1.8, 5.5        # but in so many seconds at least and at the most
SHUTS = 0.12            # seconds before the end of that it shuts


def _from_the_blast(box, _number, scene):
    return math.dist(box.middle, (scene.whole.middle[0], scene.ground, scene.whole.middle[2]))


def _low_first(box, _number, _scene):
    return box.low[1]


def _light_first(box, number, scene):
    """What is light and high up."""
    return (piece_weights.weight(box, scene.stands) + 0.3 * chance(number, 4)
            - (box.high[1] - scene.ground) / scene.height)


# Those that come down in one go need no order: a lower piece that is gone holds up nothing.
_BURSTS = 0.22         # seconds in which the blast goes from the foot to the top
_AT_ONCE = 0.15         # seconds within which all of them give in
# As in "The Matrix": all stands still in the air, and only the camera moves.
AROUND, THROUGH, FIRE = effect_pace.AROUND, effect_pace.THROUGH, effect_pace.FIRE
SHELLED = effect_pace.SHELLED
AT_ONCE, CRACKS = 0.15, 0.12    # seconds, and how hard a piece lands that breaks
STYLES = {
    "Blown up": Style(ways.Blast, _from_the_blast, 0.0, 0.01, spread=_BURSTS, cut=True),
    "Blown up in slow motion": Style(ways.Blast, _from_the_blast, 0.0, 0.01, spread=_BURSTS,
                                     cut=True),
    "Shaken down by an earthquake": Style(shaken_ways.Shaken, _low_first, 0.0, 0.0, cut=True,
                                          rumbles=1.0),
    "Lifted and slammed by gravity": Style(shaken_ways.Slammed, _low_first, 0.0, 0.0, cut=True,
                                           rumbles=0.5),
    "Collapsing into a heap": Style(ways.Collapse, _low_first, 0.0, 0.01, spread=_AT_ONCE,
                                    cut=True),
    "Felled like a tree": Style(ways.felled, _low_first, 2.7, 0.0, cut=True),
    "Torn away by a storm": Style(ways.blown, _light_first, 1.8, 0.1, 1.2, cut=True),
    "Carried off by a whirlwind": Style(ways.Whirled, _light_first, 2.6, 0.1),
    "Losing its weight, then crashing down": Style(ways.Floating, _light_first, 0.0, 0.035,
                                                   spread=1.4, cut=True),
    "Into a black hole": Style(ways.Sucked, _light_first, 2.1, 0.09),
    "Swallowed by the ground": Style(ways.Swallowed, assembly.large_first, 4.0, 0.3,
                                     as_one=assembly.stacks, cut=True),
    "Lifted off piece by piece": Style(ways.Lifted, assembly.high_first, 1.9, 0.14),
    AROUND: Style(ways.Blast, _from_the_blast, 0.0, 0.01, spread=_BURSTS, cut=True),
    THROUGH: Style(ways.Blast, _from_the_blast, 0.0, 0.01, spread=_BURSTS, cut=True),
    FIRE: Style(ways.Blast, _from_the_blast, 0.0, 0.01, 0.85, spread=_BURSTS, cut=True),
    SHELLED: Style(ways.Struck, _from_the_blast, 0.0, 0.0, cut=True),
}


def _in_stacks(found, scene, held, carried):
    """The Scene for each of the Movers *found*, with what it stands in one with as its
    ``stack`` and ``storeys``; *held*: the numbers of those that carry each, *carried*: of
    those that stand on it."""
    scenes = {}
    for own in assembly.stacks([], held=held):
        stack = [found[number] for number in own]
        there = replace(scene, stack=box_around(mover.box for mover in stack),
                        storeys=assembly.storeys_of(stack, scene))
        scenes.update((number, replace(there, bare=not carried[number])) for number in own)
    return [scenes[number] for number in range(len(found))]


def _floors_over(storeys, mover):
    """How many of the assembly.Storeys are over that of the *mover*."""
    piece = mover.pieces[0]
    return next((over for over, storey in enumerate(reversed(storeys))
                 if piece in storey.mover.pieces), 0)


def _points_of(found, points):
    """``{number: points}`` on the walls of each of the Movers *found*: those of its pieces out of
    *points* (targets.on_walls), or on its box."""
    if points is None:
        return targets.on_boxes([mover.box for mover in found])
    return {number: [point for piece in mover.pieces for point in points.get(piece, ())]
            for number, mover in enumerate(found)}


class Disassembly:
    """Where each piece is while the model is taken apart; made and asked like an
    assembly.Assembly. The *ground* moves as moving_ground says; its pieces are ``uncut``."""

    def __init__(self, boxes, whole, together, ground, name, people=frozenset(), size=None,
                 toward=(0.0, 1.0), reaches=None, manner=PLAIN, gun=None, points=None):
        style = self._style = STYLES[name]
        scene, ground = assembly.scene_of(boxes, whole, ground, size, toward, manner)
        found = assembly.movers(boxes, reaches, [
            own for own in together
            if not ground.issuperset(own) and not people.issuperset(own)], scene)
        if style.as_one is not None:
            found = assembly.in_one(found, style.as_one, scene)
        self.together, self._ways = [mover.pieces for mover in found], {}
        keys = [style.order(mover.box, mover.number, scene) for mover in found]
        held = piece_weights.carriers([mover.box for mover in found])
        carried = piece_weights.turned_over(held)
        order = (sorted(range(len(found)), key=keys.__getitem__) if style.way in _COME_DOWN
                 else piece_weights.in_order(carried, keys))
        turns = assembly.in_turn(found, order, style._replace(
            spread=min(style.spread, SPREAD)))
        starts = {number: max(WAITS, style.waits) + turn for number, turn in turns.items()}
        self._barrage = self._volley = None
        if name in (SHELLED, FIRE) and found:
            points = _points_of(found, points)
            if name == SHELLED:
                self._barrage = self._volley = shelling.Barrage(
                    [mover.box for mover in found], [mover.weight for mover in found], held,
                    scene, points, gun)
                self._ride = shell_ride.Ride(self._barrage, whole, shelling.level(
                    whole, scene.ground), toward, gun)
            else:
                self._volley = shots.Volley(scene, points, max(WAITS, style.waits),
                                            gun.angle if gun else None)
        strikes = self._volley.strikes if self._volley else {}
        starts.update((number, strike.at) for number, strike in strikes.items())
        scenes = _in_stacks(found, scene, held, carried)
        if manner.floor_by_floor and style.way is ways.Collapse:
            starts = {number: max(WAITS, style.waits) + manner.floor_by_floor * _floors_over(
                own.storeys, found[number]) for number, own in enumerate(scenes)}
        shows = [(style.way, mover, replace(own, struck=strikes.get(number)), starts[number],
                  style.way.takes(style.flight, mover.weight))
                 for number, (mover, own) in enumerate(zip(found, scenes))]
        for make, mover, *show in shows:
            self._ways.update(dict.fromkeys(mover.pieces, make(mover, *show)))
        self._settle(scene)
        self._count = len(boxes)
        self.riders = riders.carriers(boxes, people - ground, scene.size)
        self._people = {person for person in people - ground if person < len(boxes)}
        self.scene, self._cuts = scene, scene.ground if style.cut else None
        self._under_all = whole.low[1] - UNDER * scene.size
        flying = list(dict.fromkeys(self._ways.values()))
        self._cut_from = min((way.starts for way in flying), default=0.0)
        self._blows, self._wide = moved_air.of(self._ways), whole.diagonal
        heaviest = max(found, key=lambda mover: mover.weight, default=None)
        self._home, self._lay = way_home.WayHome(self._ways, boxes), None
        ends = max((way.ends for way in flying), default=WAITS)
        self.uncut, self._middles = ground, [box.middle for box in boxes]
        self._ground, self._sweeps = taking_part.of(name, scene, flying, ends)
        self._order = {mover.number: number for number, mover in enumerate(found)}
        self._rust = rust_flight.flight_of(
            rust_flight.told_apart, scene, shows, boxes, ground, self.riders, self._ground,
            found.index(heaviest) if heaviest else None)
        ends += self._ground.LEAVES if ground else 0.0
        # The rest at the end is not shown again when it runs back.
        self._last = ends + moving_ground.CALMS
        self._clock = effect_pace.clock_of(name, flying, whole.diagonal)
        ends = self._still = self._clock.shown(ends)
        falls = any(way.stays for way in flying)
        self.calm = ends + (RESTS if falls else 0.0)
        self._returns = ends + (RESTS if falls else EMPTY)
        self._back = min(MOST_BACK, max(LEAST_BACK, RUNS_BACK * self._returns))
        self.seconds = self._returns + self._back
        self._tell_times()
        self._tell_feels()
        self._shuts = heaviest and (heaviest.pieces, falling.landing(
            heaviest.box, self.seconds - SHUTS, heaviest.weight, scene.ground))

    def _settle(self, scene):
        """What comes down lies on what came down before it, not in the air."""
        middle = scene.whole.middle
        heap = heaps.Heap((middle[0], middle[2]), HEAPS * scene.size, scene.ground)
        for way in sorted((way for way in dict.fromkeys(self._ways.values()) if way.stays),
                          key=lambda way: way.ends):
            way.settles(heap)

    def cut_at(self, seconds):
        """See assembly.Assembly.cut_at. What stands in the ground is there until the first
        piece goes: until then the height is under all of it, for None would make the card
        change its shaders in the middle of a blast. A foundation is not gone at once."""
        if self._cuts is None or seconds >= self.seconds:
            return None
        share = smooth((self.moment(seconds) - self._cut_from) / CUTS) * (
            1.0 - self.returned(seconds))
        return self._cuts - (self._cuts - self._under_all) * (1.0 - share)

    def at(self, seconds):
        """Like assembly.Assembly.at."""
        if not 0.0 < seconds < self.seconds:
            return [STILL] * self._count, [0.0] * self._count, {}
        gone = self.gone_home(seconds)
        if self._rust is not None:
            found = self._rust.at(seconds)
            if found is not None:
                return found
        if gone:
            offsets, faded, turns = self._going_home(gone)
        else:
            offsets, faded, turns = self._apart(self._clock.played(seconds))
        riders.take_along(self.riders, offsets, faded, turns)
        return offsets, faded, turns

    def _going_home(self, gone):
        """The same for the way back, from where all of it lay in the end."""
        if self._lay is None:
            self._lay = self._apart(self._last)
        offsets, faded, turns = self._lay
        shares = [self._home.share(piece, gone) for piece in range(self._count)]
        return ([way_home.way_of(*own) if own[0] != STILL else STILL
                 for own in zip(offsets, shares)],
                [way_home.faded_of(*own) if own[0] else 0.0 for own in zip(faded, shares)],
                {piece: (spin, way_home.angle_of(angle, shares[piece]))
                 for piece, (spin, angle) in turns.items() if shares[piece] < 1.0})

    def _apart(self, then):
        """The same at that second of the show, without who stands on the pieces."""
        offsets, faded, turns = [], [], {}
        moved = self._ground.at(then) if self.uncut else moving_ground.HOME
        for piece in range(self._count):
            way, pose = self._ways.get(piece), HOME
            if way is not None:
                pose = way.at(then)
                if moved is not moving_ground.HOME and (held := way.held(then)):
                    pose = moved.carries(pose, self._middles[piece], held)
            elif piece in self.uncut and moved is not moving_ground.HOME:
                pose = moved.carries(pose, self._middles[piece])._replace(faded=moved.faded)
            offsets.append(pose.way if any(pose.way) else STILL)
            faded.append(pose.faded)
            if pose.angle:
                turns[piece] = pose.spin or way.spin, pose.angle
        return offsets, faded, turns

    def on_the_ground(self):
        """{somebody who is a piece alone and stands on the ground: that piece of it, or None}."""
        return {person: self.riders.get(person) for person in self._people
                if person not in self.riders or self.riders[person] in self.uncut}

    def push(self, place, seconds):
        """See swept_away: what is done to somebody who stands on the ground at *place*."""
        pushed = self.pushes(seconds)
        return pushed and pushed(place)

    def pushes(self, seconds):
        """``push`` for all places at that second, None when nobody is moved then."""
        push, share = self._sweeps.now(self.moment(seconds)), self.returned(seconds)
        if push is None or not share:
            return push

        def goes_back(place):
            pushed = push(place)
            if pushed is None:
                return None
            way, spin, angle, faded = pushed
            return (way_home.way_of(way, share), spin, way_home.angle_of(angle, share),
                    way_home.faded_of(faded, share))
        return goes_back

    def moment(self, seconds):
        """Which second of the show is played then; on the way back it stays the last one."""
        return self._last if seconds >= self._returns else self._clock.played(seconds)

    def gone_home(self, seconds):
        """The share of the way back that is over, 0 before it (way_home.WayHome)."""
        return min(1.0, max(0.0, (seconds - self._returns) / self._back))

    def home(self, piece, seconds):
        """How far *piece* is on its way back, 0 to 1: it lies where it fell, or is home."""
        gone = self.gone_home(seconds)
        return self._home.share(piece, gone) if gone else 0.0

    def returned(self, seconds):
        """The same for the ground and all that stands on it."""
        return self._home.ground(self.gone_home(seconds))

    def breaks(self, piece):
        """The shards.Break of *piece*, None when it stays whole."""
        way = self._ways.get(piece)
        if way is None:
            return None
        lands = next((hit for hit in way.strikes if hit.way is None
                      and hit.at > way.starts + AT_ONCE and hit.hard > CRACKS), None)
        opens = way.starts if way.shatters else None
        if way.stays and lands is not None:
            return shards.Break(opens, lands.at, lands.hard, lands.place[1])
        return shards.Break(opens) if opens is not None else None

    def moves(self, piece):
        """Whether *piece* goes anywhere by itself: not the ground, nobody who stands on it."""
        return piece in self._ways

    def falls(self, piece):
        """From which second of the show on *piece* falls freely, None when it never does."""
        return getattr(self._ways.get(piece), "lets_go", None)

    def shatters(self, piece):
        return self._ways[piece].shatters

    def weight(self, piece):
        return self._ways[piece].weight

    def pose(self, piece, seconds):
        """The Pose of *piece* alone at that second of the show, with the Spin it is about."""
        way = self._ways[piece]
        pose = way.at(seconds)
        return pose._replace(spin=pose.spin or way.spin)

    @property
    def lasts(self):
        """The second of the show from which on it runs back."""
        return self._last

    def _tell_feels(self):
        if self._rust is not None:
            self._rust.feels(self._blows, self._wide, self._sweeps)

    def _tell_times(self):
        if self._rust is not None:
            self._rust.runs(self._clock, self._last, self._returns, self._back, self.seconds)

    def lies_until(self, second):
        """Do not run back before that second of the show: what fell has to come to rest."""
        more = second - self._last
        if more <= 0.0:
            return
        shown = self._clock.shown(second) - self._clock.shown(self._last)
        self._last = second
        self._still += shown
        self.calm += shown
        self._returns += shown
        self.seconds += shown
        self._tell_times()
        if self._shuts:
            pieces, hit = self._shuts
            self._shuts = pieces, hit._replace(at=hit.at + shown)

    def meets(self, found):
        """The pieces hit each other (collisions): *found*: piece -> its falling.Landings."""
        for piece, strikes in found.items():
            way = self._ways[piece]
            way.strikes = (*(hit for hit in way.strikes if hit.at <= way.lets_go), *strikes)
            if self._rust is not None and way.strikes:
                self._rust.lands(self._order[way.number], way.strikes[-1].at)
        self._blows = moved_air.of(self._ways)
        self._tell_feels()

    def shots(self, seconds):
        """The shots.Shots in the air, None for an effect without them."""
        if self._volley is None:
            return None
        return self._volley.at(self.moment(seconds)) if seconds <= self._returns else []

    @property
    def gun(self):
        """The shelling.Gun that fires at it, its times in real seconds; None in other effects."""
        if self._barrage is None:
            return None
        gun = self._barrage.gun
        return gun._replace(fires=tuple(map(self._clock.shown, gun.fires)))

    @property
    def fires(self):
        """The seconds of the show at which its guns fire."""
        return self._barrage.fires if self._barrage else ()

    def ride(self, seconds, last):
        """See shell_ride.Ride.at: the camera behind the first shell after so many real seconds."""
        return self._ride.at(self._clock.played(seconds), last, self._last)

    def landings(self, piece, before, now):
        """See assembly.Assembly.landings. When it has run back, all of it shuts with a blow."""
        found = assembly.landings(self._ways.get(piece), *(
            self._clock.played(min(at, self._returns)) for at in (before, now)))
        pieces, shuts = self._shuts or ((), None)
        return found + [shuts] if piece in pieces and before < shuts.at <= now else found

    def air(self, seconds):
        """See assembly.Assembly.air; when it runs back all is still."""
        if seconds > self._returns:
            return moved_air.STILL
        return moved_air.Air.at(self._blows, self._clock.played(seconds), self._wide)

    def rumbles(self, seconds):
        """See assembly.Assembly.rumbles."""
        return assembly.rumbling(self._style, seconds, self._still)

    @property
    def bursts_at(self):
        """The second at which the first piece goes."""
        return self._clock.shown(self._cut_from)

    @property
    def stands(self):
        """The second at which time runs the slowest."""
        return self._clock.stands

    @property
    def longer(self):
        """See assembly.Assembly.longer."""
        return self._clock.longer

    def runs(self, seconds):
        """See assembly.Assembly.runs."""
        return self._clock.runs(seconds)

    def told(self, seconds):
        """See assembly.Assembly.told."""
        return self._clock.told(seconds, self._still)

    def bursts(self, piece):
        """Whether *piece*, which goes, raises dust where it breaks loose."""
        return self._ways[piece].bursts


_COME_DOWN = frozenset({ways.Blast, ways.Collapse, ways.felled, shaken_ways.Shaken,
                        shaken_ways.Slammed})
