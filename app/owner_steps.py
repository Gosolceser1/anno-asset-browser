"""Where the owners of effects and lamps are, worked out by the compiled library (rust/picture).

``actor_effects.seen_at`` tells it for one of them and says where the rules come from. A large
building asks for hundreds in every picture; ``seen`` asks once for all whose steps need no more
than the clock, and leaves the others, and everybody when there is no library, to seen_at.
"""
from __future__ import annotations

import weakref
from array import array

import actor_effects
import day_fade
import figure_steps
import rust_library
import unit_scale
from feedback_timeline import EngineTimeline
from figure_steps import NotPlain, address

ANSWER = 3 + 2 * 16        # rust/picture owner_calls.rs: flags, local, opacity, two matrices
_SEEN, _MOVED, _TURNED = 1, 2, 4
_NONE = -1.0
_KEPT = "_owner_steps"      # attribute of an emitter: (its Owners, its number there)
_PYTHON, STANDS = -1, -2   # in place of a number: seen_at tells it, or it is always there
_MOVES = ("actor", "unitScale", "moves")    # record fields that say more than that


def seen(emitters, elapsed, eye=None, context=None):
    """``actor_effects.seen_at`` of every one of *emitters*."""
    fresh = [one for one in emitters if _KEPT not in one.__dict__]
    if fresh:
        _take(fresh)
    stands, answers, found = actor_effects.Seen(elapsed, None, 1.0), {}, []
    for one in emitters:
        owners, number = one.__dict__[_KEPT]
        if number == STANDS:
            found.append(stands)
        elif number == _PYTHON:
            found.append(actor_effects.seen_at(one, elapsed, eye, context))
        else:
            if owners not in answers:
                answers[owners] = owners.at(elapsed, eye, context)
            found.append(answers[owners][number])
    return found


def owners_of(emitters):
    """``(owners, places)``: the Owners of most of *emitters*, None when nobody moves, and of
    each its number there, STANDS, or None for one of whom only ``seen`` tells."""
    fresh = [one for one in emitters if _KEPT not in one.__dict__]
    if fresh:
        _take(fresh)
    kept = [one.__dict__[_KEPT] for one in emitters]
    count = {}
    for owners, number in kept:
        if owners is not None and number >= 0:
            count[owners] = count.get(owners, 0) + 1
    most = max(count, key=count.get, default=None)
    return most, [number if number == STANDS or number >= 0 and owners is most else None
                  for owners, number in kept]


def _take(emitters):
    """Hand over those of *emitters* that are plain, and note on each where it is."""
    calls, owners, places = figure_steps.library_calls(), None, {}
    moving = [one for one in emitters if any(map(one.record.get, _MOVES))]
    if calls is not None and moving:
        making = _Making(calls)
        for one in moving:
            try:
                places[id(one)] = making.add(one.record, getattr(one, "follow", None))
            except NotPlain:
                pass
        owners = making.finish()
    if owners is None:
        places = {}
    for one in emitters:
        setattr(one, _KEPT, (None, STANDS))
    for one in moving:
        setattr(one, _KEPT, (owners, places.get(id(one), _PYTHON)))


class _Making:
    """Packs the owners of one package, each timeline once."""

    def __init__(self, calls):
        self._calls, self._crowd = calls, calls["crowd_new"]()
        self._timelines, self._nights, self._games = {}, {}, set()
        self._packed = []

    def add(self, record, follow):
        """The number of *record*'s owner among them."""
        packed, size = array("d"), record.get("unitScale")
        mirrored = bool(record.get("mirrored"))
        if "actor" in record:
            packed.append(1.0)
            packed.extend(self._script(actor_effects.ActorScript(record)))
        else:
            packed.append(0.0)
        if size is None:
            packed.append(0.0)
        else:
            size = unit_scale.UnitScale(unit_scale.mirrored(size) if mirrored else size)
            if self._games | {size.game} != {size.game}:
                raise NotPlain
            self._games.add(size.game)
            packed.append(1.0)
            packed.extend(figure_steps.size_numbers(size))
        packed.append(mirrored)
        links = record.get("moves") or ()
        if links and (follow or record.get("follow")):
            place = record.get("matrix")
            if place is None:
                raise NotPlain
            packed.extend((1.0, *place, *actor_effects.mat_inverse(place)))
        else:
            packed.append(0.0)
        packed.append(len(links))
        for link in links:
            packed.extend(figure_steps.link_numbers(link))
        self._packed.append(packed)
        return len(self._packed) - 1

    def _script(self, script):
        timeline = script.timeline
        if type(timeline) is not EngineTimeline:
            raise NotPlain
        if id(timeline) not in self._timelines:
            if figure_steps.add_timeline(self._calls, self._crowd, timeline):
                raise NotPlain
            self._timelines[id(timeline)] = len(self._timelines), timeline      # kept alive
        night = (_NONE if script.night is None
                 else self._nights.setdefault(script.night, len(self._nights)))
        yield from (self._timelines[id(timeline)][0], night, script.length, script.lead)
        yield from script.frame
        yield from script.unframe
        yield len(script.windows)
        for window in script.windows:
            yield from window

    def finish(self):
        """The Owners, or None without any."""
        numbers = figure_steps.constant_numbers()
        handle = self._calls["owners_new"](address(numbers), self._crowd)
        if not handle:
            return None
        owners = Owners(self._calls, handle, len(self._packed), self._nights,
                        next(iter(self._games), None))
        answers = [self._calls["owners_add"](handle, address(own), len(own))
                   for own in self._packed]
        return owners if answers and not any(answers) else None


class Owners:
    """What the library keeps of them; *nights*: night_people.Night -> its number."""

    def __init__(self, calls, handle, count, nights, game):
        self._calls, self._handle, self._game = calls, handle, game
        self._end = weakref.finalize(self, calls["owners_free"], handle)
        self._nights = [(night, day_fade.DayRun(night.seconds)) for night in nights]
        self._answers = array("d", bytes(8 * ANSWER * count))
        self._asked = self._told = None
        self._found = ()

    def at(self, elapsed, eye, context):
        """The Seen of each, None for one out of sight; the same picture asks more than once."""
        answers, _count = self.answers(elapsed, eye, context)
        if self._told is not self._asked:
            self._found, self._told = self._read(answers), self._asked
        return self._found

    def answers(self, elapsed, eye, context):
        """The same as the library writes it, ANSWER numbers for each, and how many they are."""
        day = (context or {}).get("day", 1.0)
        out = tuple(run.step(night.out(day)) for night, run in self._nights)
        asked = elapsed, eye, out
        if asked != self._asked:
            self._asked = None
            self._tell(*asked)
            self._asked = asked
        return self._answers, len(self._answers) // ANSWER

    def _tell(self, elapsed, eye, out):
        factor = (None if eye is None or self._game is None
                  else unit_scale.camera_factor(self._game, eye.fov))
        there = None if factor is None else array("d", (*eye.position, factor))
        nights, answers = array("d", out), self._answers
        done = self._calls["owners_seen"](
            self._handle, elapsed, there and address(there), address(nights), len(nights),
            address(answers), len(answers))
        if done != rust_library.DONE:
            raise RuntimeError(f"the owners of effects and lamps cannot be worked out ({done})")

    @staticmethod
    def _read(answers):
        found = []
        for at in range(0, len(answers), ANSWER):
            flags = int(answers[at])
            found.append(actor_effects.Seen(
                answers[at + 1],
                answers[at + 3:at + 19].tolist() if flags & _MOVED else None,
                answers[at + 2],
                answers[at + 19:at + 35].tolist() if flags & _TURNED else None)
                if flags & _SEEN else None)
        return found
