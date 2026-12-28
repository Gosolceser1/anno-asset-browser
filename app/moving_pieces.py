"""The exploded view whose pieces rust/crowd moves (motion.rs).

One call a picture moves all pieces; where they are stays there, and is only fetched when
somebody asks for it. What the user does (a click, a pull, another direction) follows the rules
of exploded_motion: for that the state comes back here, and with the next picture it goes over
again. An effect of the Show menu runs there as well (flying.rs), with what breaks in it and what
the pieces hit (breaking.rs). Without the libraries all of it plays in Python.
"""
from __future__ import annotations

import ctypes
import math
import struct
import time
import weakref
from array import array
from functools import cache, wraps
from itertools import chain, islice, starmap

import collisions
import piece_rows
import rigid_bodies
import rust_library
import tumbling
from assembly import Assembly
from exploded_motion import STILL, Explosion

_WAY, _TURN, _POINT = struct.Struct("<4dI4x"), struct.Struct("<7dI4x"), struct.Struct("<3d")
_LIFT, _PUSH, _SPIN = struct.Struct("<8d2I"), struct.Struct("<5dI4x"), struct.Struct("<10dI4x")
_RISE = struct.Struct("<5dI4x")
_STANDER, _HUNG = struct.Struct("<7d2I"), struct.Struct("<4d2I")
_WALKER = struct.Struct("<d2I")
_NOWHERE = 0xffffffff
_BROKEN, _RIDER, _CHUNK = struct.Struct("<3d3I4x"), struct.Struct("<3d3I4x"), struct.Struct("<10d")


class _Told(ctypes.Structure):
    """A list as rust/crowd reads it, and as it hands one over."""
    _fields_ = [("at", ctypes.c_void_p), ("count", ctypes.c_size_t)]


def _lists(*names):
    return [(name, _Told) for name in names]


def _flags(*names):
    return [(name, ctypes.c_uint32) for name in names]


class _Plan(ctypes.Structure):
    _fields_ = [*_lists("apart", "room", "inside", "part_waits", "piece_waits", "fronts",
                        "spins", "clouds"),
                *_flags("parts_move", "pieces_move", "bursts")]


class _Clock(ctypes.Structure):
    _fields_ = [(name, ctypes.c_double) for name in (
        "shown", "target", "speed", "turn", "hand_share", "adrift", "last", "air_at",
        "peeled_shown", "peeled", "flown")]


class _State(ctypes.Structure):
    _fields_ = [("clock", _Clock), *_lists(
        "rise", "offsets", "faded", "things", "turns", "rooted", "rooted_things", "left",
        "left_faded", "left_things", "tipped", "hand", "lifts", "lift_numbers", "pushes",
        "push_numbers", "levels", "hidden", "alone", "off", "front_things"),
                *_flags("part_alone", "thing_alone", "shows_fronts"),
                ("diagonal", ctypes.c_double)]


class _Answer(ctypes.Structure):
    _fields_ = [("clock", _Clock), ("rise_now", ctypes.c_double),
                *_flags("moves", "changed", "drifted", "rises", "turned", "flies",
                        "broke", "apart")]


class _View(ctypes.Structure):
    _fields_ = _lists("offsets", "faded", "arranged", "rooted", "things", "came_off",
                      "rooted_things", "hand", "gone", "turns", "lifts", "pushes")


class _Flight(ctypes.Structure):
    _fields_ = [*((name, ctypes.c_void_p) for name in (
                    "show", "shown", "pushes", "blows", "moment")),
                ("lasts", ctypes.c_double), ("pieces", ctypes.c_size_t),
                ("begins_still", ctypes.c_uint32)]


class _Breaks(ctypes.Structure):
    _fields_ = [*((name, ctypes.c_void_p) for name in ("shards", "chunks", "filmed", "film")),
                ("floats", ctypes.c_size_t), ("bodies", ctypes.c_size_t),
                *((name, ctypes.c_double) for name in ("frames", "blends", "size")),
                ("zero", ctypes.c_double * 3), *_lists("pieces", "homes", "riders"),
                ("breaks", ctypes.c_size_t),
                *_lists("numbers", "poses", "lay_numbers", "lay_poses")]


class _Apart(ctypes.Structure):
    _fields_ = _lists("numbers", "poses", "lay_numbers", "lay_poses")


class _Crew(ctypes.Structure):
    _fields_ = _lists("standers", "lamps")


@cache
def _library():
    library = piece_rows.compiled()
    if library is not None:
        library.anno_crowd_motion.restype = ctypes.c_void_p
        library.anno_crowd_motion.argtypes = ctypes.c_size_t, ctypes.c_size_t
        library.anno_crowd_motion_free.argtypes = ctypes.c_void_p,
        library.anno_crowd_motion_free.restype = None
        library.anno_crowd_motion_step.argtypes = (
            ctypes.c_void_p, ctypes.c_double, ctypes.c_uint32, ctypes.c_void_p)
    return library


class _FromRust:
    """An attribute that is fetched from rust/crowd when it is asked for and has moved since."""

    def __set_name__(self, _kind, name):
        self._name = name

    def __get__(self, explosion, _kind=None):
        if explosion is None:
            return self
        found = explosion.__dict__[self._name] = explosion._fetched(self._name)
        return found


def _by_the_rules(name):
    """The method *name* of exploded_motion.Explosion, which finds the state here."""
    rule = getattr(Explosion, name)

    @wraps(rule)
    def does(self, *given, **named):
        self._take_back()
        return rule(self, *given, **named)
    return does


class MovingPieces(Explosion):
    """An exploded_motion.Explosion that rust/crowd moves."""

    offsets, faded, things_moved, turns = (_FromRust() for _ in range(4))
    _arranged, _came_off, _rooted, _by_hand, _lifts, _pushes = (_FromRust() for _ in range(6))
    things_faded = _FromRust()
    _MOVE = ("offsets", "faded", "things_moved", "things_faded", "turns", "_arranged",
             "_came_off", "_rooted", "_by_hand", "_lifts", "_pushes")

    (open_to, turn_to, open_alone, hide, unhide, show_hidden, peel, assemble, pull, push,
     put_back, _hand_on, _place) = map(_by_the_rules, (
         "open_to", "turn_to", "open_alone", "hide", "unhide", "show_hidden", "peel", "assemble",
         "pull", "push", "put_back", "_hand_on", "_place"))

    def __init__(self, *given, **named):
        self._motion = None         # rust/crowd's part of it
        self._away = False          # whether that has the state now
        self._given_plan = None     # the Plan it has
        self._given = [], []        # the lifts and pushes as they went over
        self._turned_there = 0
        self._out = frozenset()     # what is lifted
        self._told_flight = None    # the effect that plays there,
        self._told_film = None      # and the film of what hits each other in it
        super().__init__(*given, **named)

    @property
    def in_rust(self):
        """The motion that has the state now, None while that is here."""
        return self._motion if self._away else None

    @property
    def turn_count(self):
        return self._turned_there if self._away else len(self.turns)

    def lift(self, number, toward, eye=None, at_once=False):
        # Asked in every picture: mostly nothing is lifted, or the same as before.
        if number is not None:
            number = self.flying(number)
        if number is None and not self._out or number is not None and number in self._out:
            return
        self._take_back()
        super().lift(number, toward, eye, at_once)
        self._out = self.lifted

    def step(self, now=None, plays=False):
        if not self._can_go_over() or not self._hand_over():
            self._take_back()
            return super().step(now, plays)
        told = _Answer()
        self._done(_library().anno_crowd_motion_step(
            self._motion, time.perf_counter() if now is None else now,
            bool(plays) + 2 * bool(self.waits), ctypes.addressof(told)))
        clock = told.clock
        self._glide.shown, self._glide._speed = clock.shown, clock.speed
        self._turn, self._hand_share = clock.turn, clock.hand_share
        self._adrift, self.peeled._shown = clock.adrift, clock.peeled_shown
        self._last, self._air_at = _time(clock.last), _time(clock.air_at)
        self._flown = clock.flown
        if not told.flies:
            self._flight = self.shards = self._told_flight = self._told_film = None
        elif told.broke:
            self.shards.comes_from(self._chunks_there, self._parts_there())
        if not told.rises:
            self.rise = None
        else:
            self.rise.now = told.rise_now
        if told.moves or told.changed:
            for name in self._MOVE:
                self.__dict__.pop(name, None)
        self.version += told.changed + told.broke
        self._drifts += told.drifted
        self._turned_there = told.turned
        return bool(told.moves)

    @staticmethod
    def _done(told):
        if told != rust_library.DONE:
            raise RuntimeError(f"anno_crowd said {told}")

    # -- there and back ---------------------------------------------------------
    def _take_back(self):
        """From now on the state is here."""
        if self._away:
            for name in self._MOVE:
                getattr(self, name)
            if self.shards is not None:
                self.shards.fetch()
            self._away = False

    def _fetched(self, name):
        """One of _MOVE as it is there now."""
        view = _View()
        self._done(_library().anno_crowd_motion_view(
            ctypes.c_void_p(self._motion), ctypes.byref(view)))
        if name == "_rooted":
            return (list(_read(view.rooted, _POINT)), self.faded, _ways(view.rooted_things))
        if name in ("offsets", "_arranged"):
            return list(_read(getattr(view, name.strip("_")), _POINT))
        if name == "things_faded":
            return {number: gone for *_way, gone, number in _read(view.gone, _WAY)}
        if name == "faded":
            return array("d", ctypes.string_at(view.faded.at, 8 * view.faded.count)).tolist()
        if name == "turns":
            return dict(starmap(self._turn_from, _read(view.turns, _TURN)))
        if name == "_lifts":
            return [self._lift_from(*own) for own in _read(view.lifts, _WAY)]
        if name == "_pushes":
            return [self._push_from(*own) for own in _read(view.pushes, _WAY)]
        return _ways(getattr(view, {"things_moved": "things", "_came_off": "came_off",
                                    "_by_hand": "hand"}[name]))

    def _turn_from(self, x, y, z, angle, a, b, c, number):
        spin = self._spins[1].get(number)
        if spin is None or spin.axis != (x, y, z) or spin.pivot != (a, b, c):
            spin = tumbling.Spin((x, y, z), (a, b, c), 1.0)
        return number, (spin, angle)

    def _lift_from(self, _x, _y, _z, share, place):
        lift = self._given[0][place]
        lift.share = share
        return lift

    def _push_from(self, x, y, z, _more, place):
        push = self._given[1][place]
        push._speed = [x, y, z]
        return push

    def _hand_over(self):
        """Whether rust/crowd has the state now."""
        if self._away and self._told_flight is self._flight:
            self._tell_breaks()
            return True
        library = _library()
        if library is None:
            return False
        if self._motion is None:
            things = self.split.things
            pieces = len(self.split.boxes)
            self._motion = library.anno_crowd_motion(
                pieces, pieces + (len(things.hosts) if things else 0))
            weakref.finalize(self, library.anno_crowd_motion_free, self._motion)
        motion, way = ctypes.c_void_p(self._motion), self.way
        if self._given_plan is not way:
            lists = self._plan_lists(way)
            self._done(library.anno_crowd_motion_plan(motion, ctypes.byref(_Plan(
                *(own[1] for own in lists), way.parts_move, way.pieces_move,
                bool(way.fronts.ways or way.fronts.things)))))
            self._given_plan = way
        self._given = list(self._lifts), list(self._pushes)
        lists = self._state_lists(way)
        glide, peeled = self._glide, self.peeled
        self._done(library.anno_crowd_motion_state(motion, ctypes.byref(_State(
            _Clock(glide.shown, glide.target, glide._speed, self._turn, self._hand_share,
                   self._adrift, _number(self._last), _number(self._air_at), peeled._shown,
                   peeled.number, self._flown),
            *(own[1] for own in lists), self.part is not None, bool(self.shown_things),
            self._shows_fronts, self._home.diagonal))))
        self._away, self._turned_there = True, len(self.turns)
        if self._told_flight is not self._flight:
            self._tell_flight(motion)
        else:
            self._told_film = None      # where the chunks are now may be new
            self._tell_breaks()
        return True

    # -- an effect --------------------------------------------------------------
    def _tell_flight(self, motion):
        flight, library = self._flight, _library()
        if flight is None:
            self._done(library.anno_crowd_motion_flight(motion, None))
            self._told_flight = self._told_film = None
            return
        rust = flight._rust
        calls = [ctypes.cast(getattr(rust._library, "anno_effects_flight_" + name),
                             ctypes.c_void_p) for name in ("shown", "pushes", "blows", "moment")]
        self._done(library.anno_crowd_motion_flight(motion, ctypes.byref(_Flight(
            rust._where, *calls, flight.seconds, len(self.split.boxes),
            not isinstance(flight, Assembly)))))
        self._told_flight, self._told_film = flight, None
        self._tell_crew(motion)
        self._tell_breaks()

    def _tell_crew(self, motion):
        """Who stands on the ground there, and what hangs."""
        people, split = self._pushed, self.split
        solid, (hanging, _standing) = getattr(people, "_solid", {}), self.loose
        standers = _rows(_STANDER, (
            (*feet, people._shares.get(number, 1.0), *solid.get(number, STILL), number,
             _NOWHERE if people.host[number] is None else people.host[number])
            for number, feet in people._feet.items()))
        lamps = _rows(_HUNG, (
            (*point, max(1e-3, point[1] - split.things.box_of(number).low[1]), number,
             split.piece_with(number)) for number, point in hanging.items()))
        self._done(_library().anno_crowd_motion_crew(
            motion, ctypes.byref(_Crew(standers[1], lamps[1]))))

    def loosen(self, loose):
        super().loosen(loose)
        if self._flight is not None and self._told_flight is self._flight:
            self._tell_crew(ctypes.c_void_p(self._motion))

    def _with_lamps(self, found, things, turns):
        if self._told_flight is not self._flight:
            return super()._with_lamps(found, things, turns)
        # They swing in rust/crowd: for this one picture they hang as they did in the last.
        things, turns = dict(things), dict(turns)
        for number in self.loose[0]:
            for own, was in ((things, self.things_moved), (turns, self.turns)):
                if number in was:
                    own[number] = was[number]
        return things, turns

    def _can_go_over(self):
        """Whether all that this effect does can be worked out there."""
        flight, broken = self._flight, self.shards
        return flight is None or getattr(flight, "_rust", None) is not None and (
            broken is None or not broken.cells or broken._rust is not None)

    def _tell_breaks(self):
        """What breaks there, and once more when the film of what hits each other is ready."""
        broken = self.shards
        if broken is None or not (broken.cells or broken.hits):
            return
        hits = broken.hits if broken.hits is not None and broken.hits.film is not None else None
        film = hits and hits.film
        if self._told_film == (film,):
            return
        library, cells = self._flight._rust._library, broken.cells
        falls, bodies = (hits.falls, hits._parts) if hits else ({}, {})
        whole = [number for number in falls if number not in cells and number in bodies]
        pieces = [(*_apart_when(broken._breaks[number]), falls.get(number, math.nan), number,
                   bodies[number][0] if number in falls else 0, len(own))
                  for number, own in cells.items()]
        pieces += [(math.nan, math.nan, falls[number], number, bodies[number][0], 1)
                   for number in whole]
        homes = [own.box(chunk).middle for own in cells.values() for chunk in range(len(own))]
        homes += [bodies[number][1][0].middle for number in whole]
        lists = (_rows(_BROKEN, pieces), _points(homes),
                 _rows(_RIDER, self._riders(cells, {*whole})))
        chunks = [own for poses in (broken.poses, broken._lay or {}) for own in (
            _numbers(poses), _rows(_CHUNK, (
                (*way, *turn, *pivot) for own in poses.values() for way, turn, pivot in own)))]
        self._done(_library().anno_crowd_motion_breaks(ctypes.c_void_p(self._motion), ctypes.byref(
            _Breaks(broken._rust and broken._rust._where,
                    *(ctypes.cast(getattr(library, "anno_effects_" + name), ctypes.c_void_p)
                      for name in ("shards_at", "poses")),
                    film and film.data.buffer_info()[0], len(film.data) if film else 0,
                    film.count if film else 0, rigid_bodies.FRAMES, collisions.BLENDS,
                    *((hits._size, tuple(hits._zero)) if hits else (1.0, STILL)),
                    *(own[1] for own in lists), len(cells), *(own[1] for own in chunks)))))
        self._told_film = film,

    def _riders(self, cells, whole):
        """Who stands on what breaks or falls: ``(his feet, he, the piece, its chunk)``."""
        for person, piece in getattr(self._flight, "riders", {}).items():
            box = self.split.boxes[person]
            feet = box.middle[0], box.low[1], box.middle[2]
            if piece in cells:
                yield *feet, person, piece, cells[piece].nearest(feet)
            elif piece in whole:
                yield *feet, person, piece, _NOWHERE

    def _apart_there(self):
        found = _Apart()
        self._done(_library().anno_crowd_motion_apart(
            ctypes.c_void_p(self._motion), ctypes.byref(found)))
        return found

    def _parts_there(self):
        """What is in chunks there: number of a piece -> how many."""
        cells = self.shards.cells
        return {number: len(cells[number]) for number in _whole(self._apart_there().numbers)}

    def _chunks_there(self):
        """The same with where they are, and how they lay as the way home began, or None."""
        found, cells = self._apart_there(), self.shards.cells
        return (_chunks_of(cells, found.numbers, found.poses),
                _chunks_of(cells, found.lay_numbers, found.lay_poses) or None)

    def walkers_off(self, told):
        """Which of those that ``walkers`` *told* are in the air now, a byte for each."""
        _data, rows = told
        found = ctypes.create_string_buffer(rows.count or 1)
        self._done(_library().anno_crowd_motion_off(
            ctypes.c_void_p(self._motion), ctypes.c_void_p(rows.at),
            ctypes.c_size_t(rows.count), found))
        return found.raw[:rows.count]

    def _plan_lists(self, way):
        fronts, waits = way.fronts, way.piece_waits
        if fronts.clouds and self._spins[0] is not fronts:
            self._spins = fronts, tumbling.of(self.split, fronts)
        spins = self._spins[1] if fronts.clouds else {}
        return [
            *map(_points, (way.apart, way.room, way.inside)),
            *map(_doubles, (way.part_waits, way.piece_waits)), _told_ways(fronts.ways),
            _rows(_SPIN, ((*spin.axis, *spin.pivot, spin.most, spin.light, spin.whole, waits[
                fronts.things[number][0] if number in fronts.things else number], number)
                          for number, spin in spins.items())),
            _numbers([stays for stays, _outermost in fronts.clouds])]

    def _state_lists(self, way):
        """All of _State that is a list, in its order."""
        rise, left, rooted = self.rise, self._left, self._rooted
        left = left or (self.offsets, self.faded, {})
        rooted = rooted or ((), (), {})
        rises = [] if rise is None else [(
            rise._last, rise._starts, getattr(rise, "_fallen", 0.0), rise.seconds, rise.now,
            not rise.opens)]
        lifts, pushes = self._given
        peeled = self.peeled
        fronts = way.fronts.things if self._shows_fronts else {}
        return [
            _rows(_RISE, rises), _points(self.offsets), _doubles(self.faded),
            _told_ways(self.things_moved), _told_turns(self.turns), _points(rooted[0]),
            _told_ways(rooted[2]), _points(left[0]), _doubles(left[1]), _told_ways(left[2]),
            _told_turns(self._tipped), _told_ways(self._by_hand),
            _rows(_LIFT, ((*own.toward, *own.front, own.share, own.out, len(own.numbers))
                          for own in lifts)),
            _numbers(chain.from_iterable(own.numbers for own in lifts)),
            _rows(_PUSH, ((*own._speed, own._glides, own._least, len(own.pieces))
                          for own in pushes)),
            _numbers(chain.from_iterable(own.pieces for own in pushes)),
            _rows(_WAY, ((0.0, 0.0, 0.0, level, piece) for piece, level in
                         peeled._levels.items() if piece not in peeled._stays)),
            _numbers(self.hidden),
            _rows(_WAY, ((*own, wait, piece) for piece, (own, wait) in self._alone.items())),
            _told_ways(self._off),
            _rows(_WAY, ((*out, way.piece_waits[piece], thing)
                         for thing, (piece, out) in fronts.items()
                         if self.part is None or way.place_of[piece][0] == self.part))]


def _apart_when(own):
    """``(after which second of the show, before which one)`` a piece with that shards.Break is
    in chunks; no number: neither."""
    if own.closed is not None:
        return math.nan, own.closed
    return min((at for at in (own.opens, own.lands) if at is not None), default=math.nan), math.nan


def _whole(told):
    return array("I", ctypes.string_at(told.at, 4 * told.count)) if told.count else ()


def _chunks_of(cells, numbers, poses):
    """number -> [(way, quaternion, pivot) of each chunk], as shards.Shards has them."""
    rows = ((own[:3], own[3:7], own[7:]) for own in _read(poses, _CHUNK)) if poses.count else ()
    rows = iter(rows)
    return {number: [*islice(rows, len(cells[number]))] for number in _whole(numbers)}


def walkers(people):
    """*people*, each ``(number, that of the floor or None, how far off its place it is in the
    air)``, as ``MovingPieces.walkers_off`` takes them."""
    return _rows(_WALKER, ((far, number, _NOWHERE if floor is None else floor)
                           for number, floor, far in people))


def _time(told):
    return None if math.isnan(told) else told


def _number(time_or_none):
    return math.nan if time_or_none is None else time_or_none


# -- lists that come -------------------------------------------------------------
def _read(told, kind):
    return kind.iter_unpack(ctypes.string_at(told.at, told.count * kind.size))


def _ways(told):
    return {number: (x, y, z) for x, y, z, _more, number in _read(told, _WAY)}


# -- lists that go: each what holds the memory, and the _Told that points to it ---
def _rows(kind, rows):
    data = b"".join(starmap(kind.pack, rows))
    return data, _Told(ctypes.cast(data, ctypes.c_void_p).value, len(data) // kind.size)


def _points(rows):
    values = array("d", chain.from_iterable(rows))
    return values, _Told(values.buffer_info()[0], len(values) // 3)


def _doubles(values):
    values = array("d", values)
    return values, _Told(*values.buffer_info())


def _numbers(values):
    values = array("I", values)
    return values, _Told(*values.buffer_info())


def _told_ways(ways):
    return _rows(_WAY, ((*way, 0.0, number) for number, way in ways.items()))


def _told_turns(turns):
    return _rows(_TURN, ((*spin.axis, angle, *spin.pivot, number)
                         for number, (spin, angle) in turns.items()))
