"""Which feedback actors an Anno 1800 object gets, and their whole performance.

Spawner 0x140ed4ab0: a roll per config, a count, a random entry of the actor
list for each actor. Every actor then runs its loops (0x144033e10): Loop0
once, Loop1 again and again, each pass compiled anew (feedback_compile_1800)
and started from the loop's DefaultState when that applies (0x140ed52a0).
Barriers hold actors until everyone registered for them has arrived
(0x144032ed0, release 0x140ed5a30).

The engine plays on for ever with new draws. The viewer gets a recording:
PREVIEW_MS long at least, repeated from a point where the actor (or the group
that waits for each other) is as it was before.
"""
from __future__ import annotations

from collections import Counter
from dataclasses import dataclass, field, replace

import feedback_actors as fc
from feedback_compile_1800 import PLAY, SCALE, SHOW, Compiler, barrier_ids
from feedback_motion import MOVE, Mover, Piece, Planner, sample
from feedback_random_1800 import Dice
from feedback_timeline import EngineTimeline

# Viewer choices, not engine values: how much of an endless random
# performance is recorded before it repeats.
PREVIEW_MS = 120_000
MEETING_MS = 3 * PREVIEW_MS     # for actors that meet, until a common repeat
MAX_PASSES = 40

# HeightAdaptationMode, 0x140cad270. 0 keeps the object's height plus y; on
# flat ground 4 is 1.
_ON_GROUND = (1, 4)     # ground, plus y
_ON_FLOOR = 2            # 0x140cad5da: terrain or building floor, plus y
_ABOVE_GROUND = 3        # 0x140cad5c6: max(terrain, y)
_PLAIN_HEIGHT = 1        # RenderFlags bit that turns the dummies' modes off
_ARC_STEPS = {"Low": "arc_step_low", "Medium": "arc_step_medium", "High": "arc_step_high"}


@dataclass
class Sources:
    """What the plan asks the game data for.

    ``variations(guid)``: how many Object/Variations an asset has;
    ``length(guid, variation, sequence)``: milliseconds, 0 when its CFG lacks
    the sequence; ``speed(guid, variation, sequence)``: the CFG's Speed or
    None; ``movement(guid)``: its Walking values by field name, or None.
    ``guid`` None is the object itself (MainObject configs). ``event(id)``: a
    117 sequence event, or None.
    """
    variations: object
    length: object
    speed: object
    movement: object
    event: object = None


@dataclass
class Result:
    actors: list = field(default_factory=list)     # feedback_actors.Actor
    skipped: list = field(default_factory=list)    # (config index, reason)
    waiting: int = 0      # actors a barrier never releases
    jumps: int = 0        # recordings whose end does not meet their start


def plan(document, state, sources, constants, source, forced_guid=0, dice=Dice,
         track=None, planner=Planner, stand=None, floor=None, ground=0.0):
    """The Result for an object in feedback *state*.

    *source*: the game's random generator (feedback_random.Session).
    *forced_guid*: the asset's DefaultActorVariation (0: none). *dice*, *track*,
    *planner* and *stand* (dummy -> the dummy at its height on flat ground):
    another game's own rules (feedback_spawn_117). *floor*: the object's
    building_floor_1800.Floor, or None; *ground*: the ground's height seen from it.
    """
    result = Result()
    dice = dice(source, constants)
    planner, track = planner(constants), track or Track
    tracks = []
    grounded = _on_flat_ground(document, stand or (lambda dummy: _stand(dummy, floor, ground)))
    percent = constants.percent
    for number, config in enumerate(document.configs):
        if not config.main_object and dice.below(percent) > _or(config.create_chance, percent):
            result.skipped.append((number, "not spawned this time (CreateChance)"))
            continue
        for index in range(_count(document, config, dice)):
            if not config.main_object and not config.is_always_visible_actor:
                dice.share()        # both games draw here and refuse nobody
            chosen = _choose(config, forced_guid, sources, dice)
            plain = _or(config.render_flags, 0) & _PLAIN_HEIGHT
            tracks.append(track(document if plain else grounded, config, number, index, chosen, state,
                                sources, planner, dice))
    _perform(tracks)
    for played in tracks:
        _collect(played, result)
    return result


def _on_flat_ground(document, stand):
    """*document* with every dummy where *stand* puts it: the preview's
    ground is flat at the object's height."""
    def tree(groups):
        return [([stand(dummy) for dummy in dummies], tree(inside)) for dummies, inside in groups]

    return replace(document, groups=tree(document.groups),
                   dummies={name: stand(dummy) for name, dummy in document.dummies.items()})


def _stand(dummy, floor=None, ground=0.0):
    """*dummy* at the height its HeightAdaptationMode gives it, *ground* being
    the ground's height seen from the object."""
    x, y, z = dummy.position
    if dummy.height_mode == _ABOVE_GROUND:
        height, on_ground = max(ground, y), ground > y
    elif dummy.height_mode in _ON_GROUND:
        height, on_ground = ground + y, True
    elif dummy.height_mode == _ON_FLOOR:
        inside = floor.height(x, z) if floor is not None else None
        on_ground = inside is None or ground > inside
        height = (ground if on_ground else inside) + y
    else:
        return dummy
    return replace(dummy, position=(x, height, z), on_ground=on_ground)


def needs_floor(document):
    """Does a dummy of *document* stand on the building's floor?"""
    return has_mode(document, _ON_FLOOR)


def moves_as_one(document):
    """Do all places of *document* move alike when the ground does? False when
    people walk between the ground and a floor or a path of fixed height."""
    grounded = [has_mode(document, mode) for mode in _ON_GROUND]
    if has_mode(document, _ON_FLOOR) or has_mode(document, _ABOVE_GROUND):
        return False
    return not any(grounded) or not (has_mode(document, 0) or document.splines)


def has_mode(document, mode):
    """Has a dummy of *document*, in a group or not, this height mode?"""
    def inside(groups):
        return any(any(dummy.height_mode == mode for dummy in dummies) or inside(below)
                   for dummies, below in groups)

    return inside(document.groups) or any(dummy.height_mode == mode
                                          for dummy in document.dummies.values())


def _or(value, default):
    return default if value is None else value


def _count(document, config, dice):
    if config.multiply_by:
        own = document.top_groups.get(config.multiply_by)
        return own if own is not None else fc._count(document, config)
    low = _or(config.actor_count, 0)
    return low + dice.below(max(low, _or(config.max_actor_count, low)) - low + 1)


def _choose(config, forced_guid, sources, dice):
    """``(guid, variation)``: 0x140ed4ab0 and the variation rule 0x140ca60e0;
    Anno 117 does the same (0x14456dba0, 0x143c311e0)."""
    if config.main_object:
        return None, 0
    if not config.actors:
        return None
    if forced_guid and not config.ignore_force_actor_variation:
        found = next((entry for entry in config.actors if entry[0] == forced_guid), None)
        if found is None:
            return None
        guid, variation = found
    else:
        guid, variation = config.actors[dice.below(len(config.actors))]
    count = sources.variations(guid)
    if not 0 <= variation < count:
        variation = dice.below(count) if count > 1 else 0
    return guid, variation


def _collect(track, result):
    if track.config.main_object:
        result.skipped.append((track.number, "MainObject: the building animates itself"))
        return
    if track.problem:
        result.skipped.append((track.number, track.problem))
        return
    timeline = track.timeline()
    if not timeline.shown:
        result.skipped.append((track.number, "never shown in this state"))
        return
    result.waiting += track.stuck
    result.jumps += track.jump
    placed = fc.Dummy(track.dummy, timeline.origin, timeline.origin_yaw)
    result.actors.append(fc.Actor(
        track.guid, track.variation, fc.actor_matrix(placed, timeline.scale),
        next(iter(timeline.sequences()), fc.NO_SEQUENCE), track.dummy,
        track.number, track.index, timeline,
        getattr(track.document.dummies.get(track.dummy), "on_ground", False)))


@dataclass(frozen=True)
class _Arrival:
    ms: int
    barrier: int
    place: tuple        # which barrier of which loop


class Track:
    """One actor (or the building itself) playing its loops."""

    COMPILER = Compiler

    def __init__(self, document, config, number, index, chosen, state, sources,
                 planner, dice):
        self.document, self.config = document, config
        self.number, self.index = number, index
        self.guid, self.variation = chosen or (None, 0)
        self.sources, self.constants, self.dice = sources, planner.c, dice
        self.compiler = self.COMPILER(document, self, planner, dice, (0.0, 0.0, 0.0), 0.0)
        self.registered = [barrier for loops in config.definitions for loop in loops if loop
                           for barrier in barrier_ids(loop.elements)]
        definition = config.loops.get(state)
        found = definition is not None and 0 <= definition < len(config.definitions)
        self.loops = config.definitions[definition] if found else (None, None, None)
        self.problem = "" if found and any(self.loops[:2]) else "no loop for this state"
        if chosen is None:
            # Its barriers count all the same: 0x144033350 runs before the
            # actor is chosen (0x140ed45f0).
            self.problem = "no actor to choose"
        self.dummy = ""
        self.now = 0
        self.level = 1.0            # opacity; a new actor is visible
        self.stuck = self.jump = False
        self.motion, self.clips = [], []
        self.opacity, self.scales = [(0, 1.0)], [(0, 1.0)]
        self.boundaries = []        # (ms, state) at each start of Loop1
        self.lead = self.length = 0

    # -- what the compiler asks --------------------------------------------
    def sequence_ms(self, sequence):
        return self.sources.length(self.guid, self.variation, sequence)

    def mover(self, factor, sequence, scale):
        """The movement descriptor (0x14402c010, factor rule 0x140ed6f40)."""
        values = self.sources.movement(self.guid)
        if factor <= 0.0:
            speed = self.sources.speed(self.guid, self.variation, sequence)
            factor = _or(speed, 1.0)
            if self.config.apply_scale_to_movement_speed:
                factor *= scale
        return self._movement(factor, values)

    def _movement(self, factor, values):
        if values is None:
            return None
        radians = self.constants.radians
        turn = values["TurnSpeed"] * radians
        return Mover(
            speed=factor * values["ForwardSpeed"], acceleration=values["Acceleration"],
            deceleration=-abs(values["Deceleration"]), turn_speed=turn,
            turn_in_place=values["TurnSpeedInPlace"] * radians or turn,
            turn_radius=values["TurnRadius"], turn_slowdown=values["TurnDeceleration"],
            turn_movement=values["TurnMovement"],
            arc_step=getattr(self.constants, _ARC_STEPS[values["CurveSegmentDensity"]]),
            primitive=bool(values["ForcePrimitiveMovement"]))

    # -- the performance ---------------------------------------------------
    def run(self):
        """Play Loop0 and then Loop1. Yields None at each start of Loop1 and
        an _Arrival at each barrier, for which it is sent the release time or
        None when nobody will ever release it."""
        if self.loops[0]:
            self._start(self.loops[0], True)
            yield from self._pass(0)
        first = True
        while self.loops[1] and not self.stuck:
            self._start(self.loops[1], first and not self.loops[0])
            if first:
                self.compiler.locked = False
            first = False
            self.boundaries.append((self.now, self._state()))
            yield None
            if not (yield from self._pass(1)):
                break
        self._stand()

    def ahead(self):
        """The barriers it can still come to."""
        loops = self.loops[1:] if self.boundaries else self.loops
        return {barrier for loop in loops if loop for barrier in barrier_ids(loop.elements)}

    def _start(self, loop, fresh):
        if fresh or loop.reset:
            self._default_state(loop)

    def _pass(self, number):
        """One pass of a loop; False when it could not run or takes no time."""
        loop = self.loops[number]
        visible = self.level > self.constants.fade_rate
        done = self.compiler.compile(
            loop, loop.visible if loop.fade and loop.visible != visible else None)
        if done is None or not done.ms:
            return False
        yield from self._play(done, number)
        return True

    def _default_state(self, loop):
        """0x140ed52a0: visibility, place, facing and sequence of a loop."""
        if not loop.fade:
            self.level = 1.0 if loop.visible else 0.0
        else:
            self.level = 1.0 if self.level > self.constants.fade_rate else 0.0
        self._set_opacity(self.now)
        dummy = fc._placement(self.document, loop, self.index)
        self.compiler.position = dummy.position if dummy else (0.0, 0.0, 0.0)
        self.compiler.yaw = dummy.rotation_y if dummy else 0.0
        self.dummy = self.dummy or (dummy.name if dummy else "")
        if loop.sequence_id != fc.NO_SEQUENCE:
            self._start_clip(self.now, loop.sequence_id, loop.restart)

    def _state(self):
        compiler = self.compiler
        return (*(round(value, 3) for value in (*compiler.position, compiler.yaw,
                                                compiler.scale, self.level)),
                self.clips[-1][1] if self.clips else fc.NO_SEQUENCE)

    def _play(self, done, number):
        """Record a compiled pass, waiting at its barriers."""
        starts = [(0, self.now)]          # (local ms, recorded ms of local 0)
        waits = []
        for place, (at, barrier, shifts) in enumerate(done.barriers):
            arrival = starts[-1][1] + at
            release = yield _Arrival(arrival, barrier, (number, place))
            if release is None:
                self.stuck = True
                self.compiler.position, self.compiler.yaw = sample(done.pieces, at)
                done.ms = at
                break
            starts.append((at, release - at))
            if release > arrival:
                waits.append((arrival, release, shifts))
        self._record_motion(done, starts)
        self._record_events(done, starts, waits)
        self.now = starts[-1][1] + done.ms

    def _record_motion(self, done, starts):
        for (begin, base), end in zip(starts, [local for local, _base in starts[1:]] + [done.ms]):
            at = 0
            for piece in done.pieces:
                first, last = max(at, begin), min(at + piece.ms, end)
                if last > first:
                    self.motion.append((base + first, base + at, piece))
                    if last < at + piece.ms:
                        held, yaw = piece.at(last - at)
                        self.motion.append((base + last, base + last,
                                            Piece(MOVE, 1, held, held, yaw)))
                at += piece.ms

    def _record_events(self, done, starts, waits):
        def recorded(local):
            """When *local* is played: after the release at a barrier's ms."""
            return local + next(base for begin, base in reversed(starts) if begin <= local)

        fade = None                        # (local start, shows)
        last = done.ms - 1
        for arrival, release, shifts in waits:
            if shifts and self.clips:
                _at, sequence, since = self.clips[-1]
                self.clips.append((release, sequence, since + release - arrival))
        for local, kind, values in sorted(done.events, key=lambda event: event[0]):
            if not 0 <= local <= last:
                continue
            at = recorded(local)
            if kind == PLAY:
                self._start_clip(at, *values)
            elif kind == SCALE:
                self.scales.append((at, values[0]))
            elif kind == SHOW:
                if fade:
                    self._fade(*fade, local, starts, recorded)
                fade = self._show(local, at, *values)
        if fade:
            self._fade(*fade, last, starts, recorded)

    def _start_clip(self, at, sequence, restart):
        if self.clips and self.clips[-1][1] == sequence and not restart:
            return
        while self.clips and self.clips[-1][0] >= at:
            self.clips.pop()
        self.clips.append((at, sequence, at))

    def _show(self, local, at, shows, fades):
        """0x144035510: a fade unless the actor already is as asked."""
        if self.level >= 1.0 if shows else self.level <= 0.0:
            return None
        if fades:
            return local, shows
        self.level = 1.0 if shows else 0.0
        self._set_opacity(at)
        return None

    def _fade(self, begin, shows, until, starts, recorded):
        """Opacity runs straight for fade_ms, as long as local time runs."""
        until = min(until, begin + self.constants.fade_ms)

        def level(local):
            share = min((local - begin) * self.constants.fade_rate, 1.0)
            return share if shows else 1.0 - share

        self.level = level(begin)
        self._set_opacity(recorded(begin))
        for (_from, base), (cut, _next) in zip(starts, starts[1:]):
            if begin < cut <= until:
                self.opacity.append((cut + base, level(cut)))
                self.opacity.append((recorded(cut), level(cut)))
        self.level = level(until)
        self.opacity.append((recorded(until), self.level))

    def _set_opacity(self, at):
        """A step to the present level: the old one holds up to *at*."""
        self.opacity.append((at, self.opacity[-1][1]))
        self.opacity.append((at, self.level))

    def _stand(self):
        """No further pass: the actor stays, its last clip runs on."""
        here = self.compiler.position
        self.motion.append((self.now, self.now, Piece(MOVE, 1, here, here, self.compiler.yaw)))
        sequence = self.clips[-1][1] if self.clips else fc.NO_SEQUENCE
        period = self.sequence_ms(sequence) if sequence > 0 else 0
        self.lead = self.now
        self.length = self.now + (period or int(self.constants.milliseconds))

    # -- the recording -----------------------------------------------------
    def close(self):
        """Repeat the longest stretch of Loop1 between two equal starts, else
        everything after the first start."""
        self.lead, self.length, self.jump = _stretch(self.boundaries)

    def timeline(self):
        clips = [entry for entry in self.clips if entry[0] < self.length]
        return EngineTimeline(
            [entry for entry in self.motion if entry[0] < self.length] or self.motion[:1],
            clips or [(0, fc.NO_SEQUENCE, 0)],
            [entry for entry in self.opacity if entry[0] <= self.length],
            [entry for entry in self.scales if entry[0] <= self.length],
            self.lead, self.length)


def _stretch(marks):
    """``(from, to, jumps)``: the longest span between equal *marks*
    ``(ms, state)``, else between the first and the last."""
    spans = [(last - first, first, last) for number, (first, state) in enumerate(marks)
             for last, other in marks[number + 1:] if other == state]
    if not spans:
        return marks[0][0], marks[-1][0], True
    _span, first, last = max(spans)
    return first, last, False


# -- playing together ------------------------------------------------------
def _perform(tracks):
    """Play every track; those that share barriers play together."""
    for group in _groups(tracks):
        _Performance(group).play()


def _groups(tracks):
    """Tracks joined by the barrier ids they register."""
    groups = []
    for track in tracks:
        ids, members = set(track.registered), []
        for group in [group for group in groups if ids & group[0]]:
            groups.remove(group)
            ids |= group[0]
            members += group[1]
        groups.append((ids, members + [track]))
    return [members for _ids, members in groups]


class _Performance:
    """Tracks playing together, each a generator that stops at its barriers."""

    def __init__(self, tracks):
        self.tracks = [track for track in tracks if not track.problem]
        self.dice = tracks[0].dice
        # Every barrier element of every state counts (0x144033350), so one
        # that is not played here keeps the others waiting, as in the game.
        self.expected = Counter(barrier for track in tracks for barrier in track.registered)
        self.steps = {id(track): track.run() for track in self.tracks}
        self.waiting = {}           # id(track) -> (track, _Arrival)
        self.releases = []          # (ms, (barrier, who waited where))
        self.playing = list(self.tracks)

    def play(self):
        draws = self.dice.count
        while self.playing:
            free = [track for track in self.playing if id(track) not in self.waiting]
            if not free:
                self._give_up()
                continue
            self._advance(min(free, key=lambda track: track.now), None)
            if self._long_enough(draws):
                self._close()
                return
            if self._outlasted():
                self._give_up()

    def _advance(self, track, release):
        try:
            arrival = self.steps[id(track)].send(release)
        except StopIteration:
            self.playing.remove(track)      # it stands still from here on
            return
        if arrival is not None:
            self.waiting[id(track)] = track, arrival
            self._release(arrival.barrier)

    def _release(self, barrier):
        """0x144032ed0: the last to arrive sets everyone going."""
        there = [entry for entry in self.waiting.values() if entry[1].barrier == barrier]
        if len(there) < self.expected[barrier]:
            return
        ms = max(arrival.ms for _track, arrival in there)
        self.releases.append((ms, (barrier, tuple(sorted(
            (track.number, track.index, arrival.place) for track, arrival in there)))))
        for track, _arrival in there:
            del self.waiting[id(track)]
        for track, _arrival in there:
            self._advance(track, ms)

    def _outlasted(self):
        """Somebody waits and none of the others can come, or (a barrier in
        a random branch) none did in MAX_PASSES passes."""
        free = [track for track in self.playing if id(track) not in self.waiting]
        if not self.waiting or not free:
            return False
        barriers = {arrival.barrier for _track, arrival in self.waiting.values()}
        return not any(len(track.boundaries) <= MAX_PASSES and barriers & track.ahead()
                       for track in free)

    def _give_up(self):
        """Those who wait do so for somebody who never comes."""
        stuck = [track for track, _arrival in self.waiting.values()]
        self.waiting.clear()
        for track in stuck:
            self._advance(track, None)

    def _long_enough(self, draws):
        """Nothing random and back at the start, or PREVIEW_MS recorded."""
        starts = [track.boundaries for track in self.playing]
        if not starts or min(map(len, starts)) < 2:
            return False
        settled = self.dice.count == draws and all(marks[-1][1] == marks[-2][1]
                                                   for marks in starts)
        if settled and (not self._meet() or self._meeting() is not None):
            return True
        enough = PREVIEW_MS
        if self._together() and self._meeting() is None:
            enough = MEETING_MS
        return (min(track.now for track in self.playing) >= enough
                or max(map(len, starts)) > MAX_PASSES)

    def _together(self):
        """More than one actor comes to a barrier in every round."""
        return sum(bool(track.ahead()) for track in self.playing) > 1

    def _meet(self):
        return any(track.registered for track in self.playing)

    def _meeting(self):
        """The stretch between two equal releases all players took part in."""
        everybody = {(track.number, track.index) for track in self.playing}
        marks = [(ms, who) for ms, who in self.releases
                 if {entry[:2] for entry in who[1]} == everybody
                 and all(place[0] == 1 for *_who, place in who[1])]
        if len(marks) < 2:
            return None
        lead, length, jumps = _stretch(marks)
        return None if jumps else (lead, length)

    def _close(self):
        shared = self._meeting() if self._meet() else None
        jump = shared is None and self._together()
        if jump:
            # No common repeat found: they jump, but all at the same time.
            shared = (max(track.boundaries[0][0] for track in self.playing),
                      min(track.now for track in self.playing))
        for track in self.playing:
            if shared and shared[1] > shared[0]:
                track.lead, track.length = shared
                track.jump = jump
            else:
                track.close()
