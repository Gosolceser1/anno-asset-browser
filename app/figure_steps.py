"""The plain figures of pose_steps, worked out by the compiled library (rust/picture).

Plain is who has one skeleton and hangs on nothing, with the things in his hands that only
follow him, show and hide; and a thing by itself that is driven about, turns or swings by the
clock. That is most of the Hippodrome. ``taken`` hands them over with all they play and the
ways they walk; pose_steps keeps the others, and everybody when there is no library.
"""
from __future__ import annotations

import ctypes
import math
import weakref
from array import array

import cfg_text
import day_fade
import rdm_skin
import rust_library
import unit_scale
from feedback_motion import MOVE, RAMP, TURN
from feedback_timeline import EngineTimeline
from rdm_skin import clip_duration, sequence_length

VERSION = 10
NO_ROOM = 3
_KINDS = {TURN: 0.0, MOVE: 1.0, RAMP: 2.0}
_NONE = -1.0
_POINTER, _SIZE, _NUMBER = ctypes.c_void_p, ctypes.c_size_t, ctypes.c_double
_CALLS = {
    "crowd_new": (_POINTER, ()),
    "crowd_free": (None, (_POINTER,)),
    "crowd_add": (ctypes.c_int32, (_POINTER, *(_POINTER, _SIZE) * 4, _NUMBER, _NUMBER)),
    "owners_new": (_POINTER, (_POINTER, _POINTER)),
    "owners_free": (None, (_POINTER,)),
    "owners_add": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "owners_seen": (ctypes.c_int32, (_POINTER, _NUMBER, *(_POINTER,) * 2, _SIZE, _POINTER, _SIZE)),
    "lamps_new": (_POINTER, (ctypes.c_uint32, _POINTER)),
    "lamps_free": (None, (_POINTER,)),
    "lamps_add": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "lamps_rows": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _NUMBER, _POINTER)),
    "lamps_strongest": (ctypes.c_int32, (_POINTER, _SIZE, _NUMBER, _POINTER, _SIZE, _SIZE,
                                         _POINTER, _POINTER)),
    "sprites_new": (_POINTER, ()),
    "sprites_free": (None, (_POINTER,)),
    "sprites_add": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "sprites_begin": (ctypes.c_int32, (_POINTER, _NUMBER, _POINTER, _SIZE, _POINTER)),
    "sprites_stand": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _POINTER, _NUMBER, _POINTER)),
    "sprites_order": (ctypes.c_int32, (_POINTER,) * 7),
    "sprites_rows": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _POINTER, _SIZE,
                                      *(_POINTER,) * 3, _SIZE)),
    "census": (ctypes.c_int32, (_POINTER, _SIZE, _SIZE, _NUMBER, _POINTER)),
    "from_above": (ctypes.c_int32, (_POINTER,) * 4),
    "steps_down": (ctypes.c_int32, (_POINTER,) * 3),
    "lamp_cells": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _POINTER, _POINTER, _SIZE,
                                    *(_POINTER,) * 3)),
    "people_levels": (ctypes.c_int32, (_POINTER, _SIZE, *(_POINTER,) * 3)),
    "plays_new": (_POINTER, ()),
    "plays_free": (None, (_POINTER,)),
    "plays_sequence": (ctypes.c_int32, (_POINTER, _POINTER, _POINTER, _SIZE)),
    "plays_record": (ctypes.c_int32, (_POINTER, _POINTER, _POINTER, _SIZE)),
    "figures_new": (_POINTER, (_POINTER, _SIZE, _POINTER, _POINTER)),
    "figures_free": (None, (_POINTER,)),
    "figures_bind": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "figures_tracks": (ctypes.c_int32, (_POINTER, *(_POINTER, _SIZE) * 2)),
    "figures_skeleton": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "figures_joint": (ctypes.c_int32, (_POINTER, _SIZE, _SIZE, _NUMBER, _POINTER)),
    "figures_add": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE)),
    "figures_thing": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _POINTER)),
    "figures_picture": (ctypes.c_int32, (_POINTER, _NUMBER, ctypes.c_uint8, _POINTER, _NUMBER,
                                         *(_POINTER, _SIZE) * 2, _POINTER)),
    "figures_loose": (ctypes.c_int32, (_POINTER, _SIZE, _SIZE, _NUMBER, _POINTER)),
    "figures_bones": (ctypes.c_int32, (_POINTER, _POINTER, _SIZE, _NUMBER, _POINTER)),
    "figures_shorten": (ctypes.c_int32, (_POINTER, _NUMBER, ctypes.c_uint8)),
    "figures_hold": (ctypes.c_int32, (_POINTER, _SIZE, _NUMBER, _NUMBER, _NUMBER)),
}


class NotPlain(ValueError):
    """This figure stays with pose_steps."""


class _Given(ctypes.Structure):
    """rust/picture figure_calls.rs, Given."""

    _fields_ = [("first", _POINTER), ("second", _POINTER), ("floats", _SIZE),
                ("parts_at", _SIZE), ("layers_at", _SIZE), ("room", _SIZE), ("epoch", _NUMBER),
                ("stands", _POINTER), ("known", _POINTER), ("places", _SIZE)]


def library_calls():
    """The calls of rust/picture by their names, None without the library."""
    library = rust_library.load("picture", VERSION)
    if library is not None and not hasattr(library, "calls"):
        library.calls = {}
        for name, (answer, takes) in _CALLS.items():
            call = getattr(library, "anno_picture_" + name)
            call.restype, call.argtypes = answer, takes
            library.calls[name] = call
    return library and library.calls


def address(numbers):
    return numbers.buffer_info()[0]


def _done(answer):
    if answer != rust_library.DONE:
        raise NotPlain(answer)


def constant_numbers():
    """motion.rs, Constants; all 0 when they are NOT FOUND: then nothing turns by itself."""
    known = rdm_skin._motion_constants() or {}
    return array("d", (known.get("two_pi", 0.0), known.get("half", 0.0),
                       known.get("oscillation_scale", 0.0)))


def link_numbers(link):
    """What rdm_skin.motion_delta reads of *link*, if the clock alone moves it."""
    motion, world = link.get("motion"), link["world"]
    if (motion is None or link.get("gate") is not None or motion.get("spring_enabled")
            or int(motion.get("alignment") or 0)):
        raise NotPlain
    still, back = rdm_skin._still_frame(world, None)
    turn = None
    if any(motion.get("rotation", (0, 0, 0))):
        turn = rdm_skin._turn(motion["rotation"])       # None: its constants are NOT FOUND
    axis, angle = turn or (None, 0.0)
    return (*world, *back, *still, *motion.get("offset", (0.0, 0.0, 0.0)),
            float(motion.get("offset_speed", 0.0)), bool(motion.get("offset_turns")),
            *((0.0,) if axis is None else (1.0, *axis)), angle,
            float(motion.get("rotation_speed", 0.0)), float(motion.get("oscillation", 0.0)))


def size_numbers(size):
    """What unit_scale.UnitScale *size* reads from its record."""
    return (float(size.game == "117"), *size.rule, *size.world, *size._center, *size._extent)


def add_timeline(calls, crowd, timeline):
    """Hand *timeline*, an EngineTimeline, over to *crowd*."""
    motion = array("d")
    for start, base, piece in timeline.motion:
        motion.extend((start, base, _KINDS[piece.kind], piece.ms, *piece.start, *piece.end,
                       piece.yaw, piece.turn, piece.v0, piece.v1))
    lists = [motion, array("d", (entry[0] for entry in timeline.clips))]
    for marks in (timeline.opacity, timeline.scales):
        lists.append(array("d"))
        for mark in marks:
            lists[-1].extend(mark)
    return calls["crowd_add"](
        crowd, *(value for own in lists for value in (address(own), len(own))),
        timeline.lead, timeline.length)


def taken(tables, model, units, limits):
    """The ``Figures`` of the plain ones among *units* (pose_steps.Unit), None without any or
    without the library. *limits*: pose_steps' numbers in the order of figures.rs, Limits."""
    calls = library_calls()
    if calls is None or getattr(model, "_object_size", None) is not None:
        return None             # the camera sizes the main object: pose_steps knows how
    making = _Making(calls, tables, model)
    for number, unit in enumerate(units):
        making.add(number, unit)
    return making.finish(len(units), limits)


class _Making:
    """Packs the figures of one package, each thing they share once."""

    def __init__(self, calls, tables, model):
        self._calls, self._tables, self._skin = calls, tables, model.skin
        self._crowd, self._plays = calls["crowd_new"](), calls["plays_new"]()
        self._timelines, self._sequences, self._records = {}, {}, {}
        self._counts = {"timelines": 0, "sequences": 0, "records": 0}
        self._clips, self._bound = {}, array("d")
        self._nights, self._packed, self._games = {}, {}, set()
        self._things, self._loose = {}, {}      # number of the unit -> packed; thing -> unit
        self._days = {}     # (part of the day, seconds of fading) -> number
        self._skeletons = {}        # part that stands for it -> (number, packed)
        self._carried = {part for part, _carrier in self._skin.carriers()}

    def add(self, number, unit):
        try:
            if unit.parts:
                self._packed[number] = self._figure(number, unit)
            else:
                self._things[number] = self._thing(unit)
                self._loose[unit.loose[0]] = number
        except NotPlain:
            pass

    def finish(self, units, limits):
        """The Figures, or None when there is nobody."""
        calls, numbers = self._calls, array("d", limits)
        handle = calls["figures_new"](address(numbers), units, self._crowd, self._plays)
        if not handle:
            return None
        figures = Figures(calls, handle, self._tables, self._packed, self._things, self._nights,
                          self._games, self._days, self._loose)
        answers = [calls["figures_bind"](handle, address(self._bound), len(self._bound))]
        keys, rows = self._tables.keys, self._tables.tracks
        answers.append(calls["figures_tracks"](handle,
                                               address(keys), len(keys), address(rows), len(rows)))
        answers += [calls["figures_skeleton"](handle, address(packed), len(packed))
                    for _number, packed in self._skeletons.values()]
        answers += [calls["figures_add"](handle, address(packed), len(packed))
                    for packed in self._packed.values()]
        constants = constant_numbers()
        answers += [calls["figures_thing"](handle, address(packed), len(packed), address(constants))
                    for packed in self._things.values()]
        fits = (self._packed or self._things) and len(self._games) < 2 and not any(answers)
        return figures if fits else None

    def _figure(self, number, unit):
        if (len(unit.parts) != 1 or unit.swings or len(unit.actors) > 1
                or unit.parts[0] in self._carried):
            raise NotPlain
        part, tables = unit.parts[0], self._tables
        roots, places = tables.place_roots[part], self._skin.rigs[part].root_prefix
        timeline, state = None, {}
        if unit.actors:
            _part, timeline, slots, base, state = unit.actors[0]
            if state["carried"] or not set(roots) <= set(slots):
                raise NotPlain
            places = base
        clip, timing = tables.animation.parts.get(part) or (None, None)
        timing = timing or {}
        packed = array("d", (number, part, tables.first_place[part], self._timeline(timeline),
                             self._night(state.get("night"))))
        packed.extend(self._what_plays(part, clip, timing))
        packed.append(self._skeleton(part))
        frame, size = state.get("frame"), state.get("size")
        packed.extend((0.0,) if frame is None else (1.0, *frame[0], *frame[1]))
        packed.extend((0.0,) if size is None else self._size(size))
        packed.append(len(roots))
        for root in roots:
            place = places.get(root)
            packed.extend((0.0,) if place is None else (1.0, *place))
        unused = (timing.get("unused") or ()) if unit.actors else ()
        packed.extend((float(timing.get("length") or 0.0), timing.get("lead", 0.0), len(unused)))
        for window in unused:
            packed.extend(window)
        packed.extend(self._what_he_holds(number, unit))
        return packed

    def _what_he_holds(self, owner, unit):
        """The things on his bones, which stand still there."""
        tables, skin = self._tables, self._skin
        walkers = {entry[0]: entry for entry in unit.walkers}
        packed = array("d", (len(unit.loose),))
        for number in unit.loose:
            if number not in tables.hung:
                raise NotPlain
            kind, slot = tables.name(number)
            chain, _mirrored, gates, follower = (
                skin.rigid[slot] if kind == "rigid" else ((), False, (), slot))
            if chain:
                raise NotPlain
            _slot, timeline, _frame, night, _size = walkers.get(number) or (None,) * 5
            packed.extend((tables.part_places + number, *skin._unbind[follower],
                           number in walkers, self._timeline(timeline), self._night(night),
                           skin.followers[follower][1], number in skin.fading_slots, len(gates)))
            for gate in gates:
                packed.extend(self._gate(gate))
            self._loose[number] = owner
        return packed

    # -- what shows and hides it -------------------------------------------
    def _gate(self, gate):
        """What cfg_text.GateRun reads of *gate*."""
        day, clock, fade = gate.get("slice"), gate.get("clock"), gate.get("fade")
        if fade and not fade["time"] > 0.0:
            raise NotPlain
        packed = [_NONE if day is None else self._days.setdefault(
            (day, gate.get("dayFade")), len(self._days))]
        packed += [1.0, *self._clock(clock)] if clock else [0.0]
        packed.append(gate.get("need") or 0)
        packed += ([1.0, fade["mode"] == cfg_text.ShareRun.MODE_ALPHA, fade["time"]] if fade
                   else [0.0])
        if not gate.get("color"):
            return [*packed, 0.0]
        colors = cfg_text.ColorStates.from_dict(gate["color"])
        packed += [1.0, colors.listens, colors.start_invisible, len(colors.states)]
        for color, seconds, need in colors.states:
            packed += [color[3], seconds, need]
        return packed

    def _clock(self, clock):
        """What state_clock.state_at reads of *clock*, a record."""
        if clock.get("layers"):
            return [0.0, *self._clocks(clock["layers"])]
        script = clock.get("script")
        if script is not None:
            packed = [1.0, script["length"], script["lead"], len(script["runs"])]
            for run in script["runs"]:
                packed += run
            return packed + self._clocks(script["clocks"])
        windows = clock.get("condition_windows", ())
        packed = [2.0, clock.get("length", 0.0), clock.get("looped", True),
                  clock.get("speed", 1.0), len(windows)]
        for window in windows:
            packed += [window["bits"], window["start"], window["end"]]
        return packed

    def _clocks(self, clocks):
        return [len(clocks), *(value for clock in clocks for value in self._clock(clock))]

    # -- what moves by itself ----------------------------------------------
    def _thing(self, unit):
        rigid = self._skin.rigid
        if len(unit.loose) != 1 or unit.loose[0] >= len(rigid) or len(unit.walkers) > 1:
            raise NotPlain
        slot = unit.loose[0]
        chain, mirrored, gates, follower = rigid[slot]
        if gates or follower is not None:
            raise NotPlain
        _slot, timeline, frame, night, size = (*unit.walkers, (None,) * 5)[0]
        packed = array("d", (self._tables.part_places + slot, self._timeline(timeline),
                             self._night(night)))
        packed.extend((0.0,) if frame is None else (1.0, *frame[0], *frame[1]))
        packed.extend((0.0,) if size is None else self._size(size))
        packed.extend((bool(chain and mirrored), len(chain)))
        for link in chain:
            packed.extend(link_numbers(link))
        return packed

    def _skeleton(self, part):
        """The number of the skeleton of *part*, which its twins share (PoseTables)."""
        tables, stands_for = self._tables, self._tables.pose_skeletons[part]
        if stands_for not in self._skeletons:
            rig, packed = self._skin.rigs[stands_for], array("d")
            roots = tables.place_roots[stands_for]
            for joint, parent in enumerate(rig.parents):
                packed.extend((parent, roots.index(rig._roots[joint]), *rig.rest[joint],
                               *rig.inverse_bind[joint]))
            self._skeletons[stands_for] = len(self._skeletons), packed
        return self._skeletons[stands_for][0]

    def _night(self, night):
        return _NONE if night is None else self._nights.setdefault(night, len(self._nights))

    def _size(self, size):
        """What unit_scale.UnitScale reads from its record."""
        self._games.add(size.game)
        return (1.0, *size_numbers(size))

    def _shared(self, known, kind, thing, make):
        """The number of *thing*, which *make* hands over the first time; it is kept alive."""
        if id(thing) not in known:
            _done(make())
            known[id(thing)] = self._counts[kind], thing
            self._counts[kind] += 1
        return known[id(thing)][0]

    # -- where he walks ----------------------------------------------------
    def _timeline(self, timeline):
        if timeline is None:
            return _NONE
        if type(timeline) is not EngineTimeline:
            raise NotPlain
        return self._shared(self._timelines, "timelines", timeline,
                            lambda: add_timeline(self._calls, self._crowd, timeline))

    # -- what he plays -----------------------------------------------------
    def _what_plays(self, part, clip, timing):
        """His record or his sequence, and how his joints combine (pose_tables)."""
        if clip is None:
            return _NONE, _NONE, 0.0
        live = timing.get("live_pose")
        if live is None:
            import clip_pose
            live = clip_pose.uses_live_pose()
        mode = 0.0 if live else 1.0
        if timing.get("starts"):
            return self._record(part, timing), _NONE, mode
        return _NONE, self._sequence(part, clip, timing), mode

    def _clip(self, part, clip):
        """The number of *clip* on the skeleton of *part*."""
        key = self._tables.pose_skeletons[part], id(clip)
        if key not in self._clips:
            row = self._tables._binding(part, clip)
            self._clips[key] = len(self._bound) // 2, clip
            self._bound.extend((_NONE if row is None else row, clip_duration(clip)))
        return self._clips[key][0]

    def _record(self, part, timing):
        key = self._tables.pose_skeletons[part], id(timing)
        if key in self._records:
            return self._records[key][0]
        steps = array("d")
        for window in timing["clips"]:
            own = window["timing"] or {}
            once = _NONE
            if not own.get("looped", True):
                once = float(own.get("length") or 0.0) / (float(own.get("speed") or 0.0) or 1.0)
            steps.extend((window["start"], window["since"], window["sequence"],
                          self._sequence(part, window["clip"], own), once))
        head = array("d", (timing["length"], timing.get("lead", 0.0), timing.get("blend") or 0.0,
                           timing.get("blend_floor") or 0.0))
        _done(self._calls["plays_record"](self._plays, address(head), address(steps), len(steps)))
        self._records[key] = self._counts["records"], timing
        self._counts["records"] += 1
        return self._records[key][0]

    def _sequence(self, part, clip, timing):
        """The number of what rdm_skin.sequence_pose shows of *clip* by *timing*."""
        key = self._tables.pose_skeletons[part], id(clip), id(timing) if timing else None
        if key in self._sequences:
            return self._sequences[key][0]
        if timing.get("starts"):
            raise NotPlain
        clips = timing.get("clips")
        if not clips:
            clips = [self._bare(clip, timing)]
        windows = array("d")
        for entry in clips:
            scale = entry.get("scale")
            if scale is None or float(scale) == 0.0:
                continue
            source, inside, loops = entry.get("clip", clip), entry.get("timing"), entry.get("loops")
            windows.extend((
                self._clip(part, source), clip_duration(source), float(entry.get("start") or 0.0),
                float(entry.get("end") or 0.0), float(scale),
                math.nan if loops is None else int(loops),
                _NONE if inside is None else self._sequence(part, source, inside)))
        speed = float(timing.get("speed") or 1.0)
        head = array("d", (self._clip(part, clip), speed if speed > 0.0 else 1.0,
                           sequence_length(timing, clip), bool(timing.get("looped", True)),
                           bool(timing.get("alone"))))
        _done(self._calls["plays_sequence"](
            self._plays, address(head), address(windows), len(windows)))
        self._sequences[key] = self._counts["sequences"], clip, timing
        self._counts["sequences"] += 1
        return self._sequences[key][0]

    @staticmethod
    def _bare(clip, timing):
        """The one window of a clip without a sequence, as sequence_pose makes it."""
        scale = timing.get("scale")
        if scale is None:
            raise NotPlain
        return {"clip": clip, "start": float(timing.get("start") or 0.0),
                "end": float(timing.get("end") or 0.0), "scale": scale, "loops": 0}


class Figures:
    """The plain figures of one package. *packed*, *things*: number of the unit -> what was handed
    over. *days*: the kinds of day gates. *loose*: thing behind the parts -> its unit."""

    def __init__(self, calls, handle, tables, packed, things, nights, games, days,
                 loose):
        self._calls, self._handle = calls, handle
        self._end = weakref.finalize(self, calls["figures_free"], handle)
        self._places = {number: place for place, number in enumerate((*packed, *things))}
        self.numbers = frozenset(self._places)
        self._loose = {thing: number for thing, number in loose.items() if number in self._places}
        self._days = [(part, day_fade.DayRun(seconds)) for part, seconds in days]
        self._part_places = tables.part_places
        self.parts = {int(own[1]): place for place, own in enumerate(packed.values())}
        self._first = {int(own[1]): int(own[2]) for own in packed.values()}
        self._asked = None          # (the slots of bones, what to ask the library for them)
        self._nights = list(nights)
        self._game = next(iter(games), None)        # whose rule sizes them
        self._stands = array("d", bytes(8 * 16 * tables.places))
        self._known = array("B", bytes(tables.places))

    def picture(self, seconds, anew, eye, moved, out, night, steps):
        """Put the picture into the tables of *steps* (PoseSteps), its first one *anew*. How much
        room they need for each one's clips when it is too little, else 0."""
        factor = (None if eye is None or self._game is None
                  else unit_scale.camera_factor(self._game, eye.fov))
        there = None if factor is None else array("d", (*eye.position, factor))
        nights = array("d", (out.get(night, 1.0) for night in self._nights))
        days = array("d", (run.step(cfg_text.day_slice_shown(part, night))
                           for part, run in self._days))
        given = _Given(
            address(steps._first), address(steps._second), len(steps._first), steps._parts_at,
            steps._layers_at, steps._room, steps._epoch,
            address(self._stands), address(self._known), len(self._known))
        answer = self._calls["figures_picture"](
            self._handle, seconds, anew, there and address(there), moved,
            address(nights), len(nights), address(days), len(days), ctypes.addressof(given))
        if answer == NO_ROOM:
            return given.room
        _done(answer)
        return 0

    def shorten(self, seconds, everybody):
        self._calls["figures_shorten"](self._handle, seconds, everybody)

    def hold(self, number, unit, now=None):
        """Unit *number* was held or let go (pose_steps.Unit)."""
        self._calls["figures_hold"](
            self._handle, self._places[number], math.nan if unit.held is None else unit.held,
            unit.lag, math.nan if now is None else now)

    def bone(self, part, joint, seconds):
        """The matrix of *joint* of *part*, one of these, at *seconds*, seen as in the last
        picture: that of the figure's pose_tables.Palette."""
        matrix = array("d", bytes(8 * 16))
        _done(self._calls["figures_joint"](self._handle, self.parts[part], joint, seconds,
                                           address(matrix)))
        return list(matrix)

    def loose(self, number, seconds):
        """The same of the *number*-th thing behind the parts, None for one of somebody else."""
        owner = self._loose.get(number)
        if owner is None:
            return None
        matrix = array("d", bytes(8 * 16))
        _done(self._calls["figures_loose"](self._handle, self._places[owner],
                                           self._part_places + number, seconds, address(matrix)))
        return list(matrix)

    def bones(self, tables, seconds):
        """slot -> what ``bone`` and ``loose`` tell, for all bones of *tables* that are of
        these, in one call."""
        if self._asked is None:
            slots, asked, base = [], array("I"), tables.skin.rigid_base
            for slot in range(len(tables.skin)):
                if slot >= base:
                    owner = self._loose.get(slot - base)
                    if owner is None:
                        continue
                    asked.extend((self._places[owner], self._part_places + slot - base, 1))
                else:
                    part, joint = tables.slots[slot * 4:slot * 4 + 2]
                    if part not in self.parts:
                        continue
                    asked.extend((self.parts[part], joint, 0))
                slots.append(slot)
            self._asked = slots, asked
        slots, asked = self._asked
        if not slots:
            return {}
        found = array("d", bytes(8 * 16 * len(slots)))
        _done(self._calls["figures_bones"](self._handle, address(asked), len(slots), seconds,
                                           address(found)))
        numbers = found.tolist()
        return {slot: numbers[at:at + 16] for slot, at in zip(slots, range(0, len(numbers), 16))}

    def stand(self, part):
        """``(True, the matrix that places *part*)``, None for as it was built; ``(False, None)``
        for a part of somebody else."""
        first = self._first.get(part)
        if first is None:
            return False, None
        return True, list(self._stands[first * 16:first * 16 + 16]) if self._known[first] else None
