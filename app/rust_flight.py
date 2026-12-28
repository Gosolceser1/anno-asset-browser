"""Where the pieces of a building that is taken apart or assembled are: worked out by rust/effects
(flight.rs, rise.rs) for all of them in one call a picture. A disassembly.Disassembly or an
assembly.Assembly hands over what it has made of the
model; the ways themselves are made there anew, by the same rules.
"""
from __future__ import annotations

import ctypes
from array import array

import assembly_ways
import disassembly_ways as ways
import mechanical_ways
import moving_ground
import rust_breaking
import rust_library
import shaken_ways
import swept_away
import tumbling

STILL = (0.0, 0.0, 0.0)
EACH = 11               # numbers for a piece: way, faded, angle, axis, pivot
KINDS = {way: number for number, way in enumerate((     # as Kind::ALL in leaving/mod.rs
    ways.Blast, ways.Struck, ways.Collapse, ways.felled, ways.blown, ways.Floating, ways.Sucked,
    ways.Whirled, ways.Lifted, ways.Swallowed, shaken_ways.Shaken, shaken_ways.Slammed))}
COMES = {way: number for number, way in enumerate((     # as Kind::ALL in coming/mod.rs
    assembly_ways.GroundRises, assembly_ways.FlyIn, assembly_ways.Drop, assembly_ways.Rain,
    assembly_ways.Grow, assembly_ways.Wave, assembly_ways.Whirl, assembly_ways.Orbit,
    assembly_ways.Magnet, assembly_ways.Rebuild, mechanical_ways.Fold,
    mechanical_ways.Clockwork, assembly_ways.Unblast))}
APART, TOGETHER = 0, 1  # which of the two shows it is
GROUNDS = {moving_ground.Ground: 0, moving_ground.Quaking: 1, moving_ground.Stormy: 2,
           moving_ground.Weightless: 3, moving_ground.Hauled: 4, moving_ground.Sagging: 5,
           moving_ground.Whirled: 6, moving_ground.Lifted: 7, moving_ground.Sucked: 8}
_NUMBERS = ctypes.POINTER(ctypes.c_double)


def _library():
    library = rust_library.load("effects", rust_breaking.VERSION)
    if library is not None and library.anno_effects_flight_at.argtypes is None:
        size, number, there = ctypes.c_size_t, ctypes.c_double, ctypes.c_void_p
        library.anno_effects_flight_new.argtypes = _NUMBERS, size, ctypes.POINTER(there)
        library.anno_effects_flight_at.argtypes = there, number, number, _NUMBERS, size
        library.anno_effects_flight_shown.argtypes = there, number, _NUMBERS, size
        library.anno_effects_flight_times.argtypes = there, _NUMBERS, size
        library.anno_effects_flight_feels.argtypes = there, _NUMBERS, size
        library.anno_effects_flight_pushes.argtypes = there, number, there, size, there
        library.anno_effects_flight_blows.argtypes = there, number, there, size, there, there
        library.anno_effects_flight_lands.argtypes = there, size, number
        library.anno_effects_flight_free.argtypes = there,
        library.anno_effects_flight_free.restype = None
    return library


def _scene(scene):
    return (*scene.whole.low, *scene.whole.high, scene.ground, scene.size, *scene.toward,
            len(scene.manner.throws), *(value for throw in scene.manner.throws for value in throw))


def _pieces(boxes, own, uncut, riders):
    """*own*: the piece -> the number of its way."""
    found = array("d", (len(boxes),))
    for piece, box in enumerate(boxes):
        found.extend((*box.low, *box.high, own.get(piece, -1), piece in uncut,
                      riders.get(piece, -1)))
    return found


def told_apart(scene, movers, boxes, uncut, riders, ground, largest):
    """The numbers that told.rs reads. *movers*: ``[(the maker of its way, the assembly.Mover, its
    own Scene, starts, lasts)]``; *largest*: the number of the heaviest of them."""
    found = array("d", (APART, *_scene(scene), len(movers)))
    own = {}
    for number, (maker, mover, there, starts, lasts) in enumerate(movers):
        own.update(dict.fromkeys(mover.pieces, number))
        storey = next((at for at, one in enumerate(there.storeys)
                       if mover.number in one.mover.pieces), 0)
        found.extend((KINDS[maker], starts, lasts, mover.number, mover.weight))
        for box in (mover.box, mover.reach, there.stack):
            found.extend((*box.low, *box.high))
        found.extend((there.bare, storey, len(there.storeys)))
        for one in there.storeys:
            found.extend((one.foot, one.mover.number))
        struck = there.struck
        found.extend((0.0,) if struck is None else (
            2.0 if struck.place is not None else 1.0, struck.hard, *(struck.place or STILL),
            *(struck.way or STILL)))
    return found + _pieces(boxes, own, uncut, riders) + _ground(ground, largest)


def told_together(scene, comers, held, boxes, uncut, riders, ground):
    """The same for an Assembly. *comers*: ``[(the assembly.Mover, its Way)]``, first those that
    hit something, each after all that carry it; *held*: the places in there of what carries
    each of these."""
    storeys, own = scene.storeys, {}
    place = {storey.mover.number: number for number, storey in enumerate(storeys)}
    found = array("d", (TOGETHER, *_scene(scene), scene.manner.hops, scene.manner.swings, max(
        (storey.mover.reach.high[1] for storey in storeys), default=scene.whole.high[1])))
    found.extend((len(storeys), *(storey.foot for storey in storeys), len(comers)))
    for number, (mover, way) in enumerate(comers):
        own.update(dict.fromkeys(mover.pieces, number))
        found.extend((COMES[type(way)], way.starts, way.lasts, mover.number, mover.weight,
                      *mover.box.low, *mover.box.high, *mover.reach.low, *mover.reach.high,
                      place.get(mover.number, 0)))
    found.append(len(held))
    for carriers in held:
        found.extend((len(carriers), *carriers))
    return found + _pieces(boxes, own, uncut, riders) + _ground(ground)


def _ground(ground, largest=None):
    more = {moving_ground.Quaking: lambda: (ground._begins,),
            moving_ground.Weightless: lambda: (ground._begins, ground._crash, ground._falls),
            moving_ground.Hauled: lambda: (*ground._lifts, ground._rises, ground._slams,
                                           ground._hammers),
            moving_ground.Sagging: lambda: (-1 if largest is None else largest,)}
    return array("d", (
        GROUNDS[type(ground)], *more.get(type(ground), tuple)(), *ground.pivot, ground.half,
        ground.ends, len(ground._hits), *(value for hit in ground._hits for value in hit)))


def _sweep(sweep):
    """See Sweep::told in sweep.rs."""
    kinds = {swept_away.Throws: lambda: (1, sweep.begins, sweep._far, sweep._up, *sweep._middle),
             swept_away.Stumbles: lambda: (2, sweep.begins, sweep.ends),
             swept_away.Swept: lambda: (3, sweep.begins),
             swept_away.Whirled: lambda: (4, sweep.begins),
             swept_away.Sucked: lambda: (5, sweep.begins),
             swept_away.Slides: lambda: (6, sweep.begins),
             swept_away.Lifted: lambda: (7, sweep.begins, sweep._crash),
             swept_away.Slammed: lambda: (8, *sweep._lifts, sweep._rises, sweep._slams,
                                          sweep._hammers)}
    return kinds.get(type(sweep), lambda: (0,))()


class Flight:
    """All pieces of one show."""

    def __init__(self, library, where, pieces):
        self._library, self._where, self._pieces = library, where, pieces
        self.poses = array("d", bytes(8 * EACH * pieces))
        self._found = (ctypes.c_double * len(self.poses)).from_buffer(self.poses)

    def __del__(self):
        self._library.anno_effects_flight_free(self._where)

    def lands(self, way, at):
        """The last blow of that way comes at another second (collisions)."""
        self._library.anno_effects_flight_lands(self._where, way, at)

    def feels(self, blows, size, sweep=None):
        """What it does to the air and to people: its moved_air.Blows *blows* in a model with that
        diagonal (*size*), and its swept_away.Sweep."""
        told = array("d", _sweep(sweep))
        told.extend((size, len(blows)))
        for blow in blows:
            told.extend((blow.at, *blow.place, blow.hard))
        self._library.anno_effects_flight_feels(
            self._where, (ctypes.c_double * len(told)).from_buffer(told), len(told))

    def pushes(self, seconds, feet):
        """``[None or (way, tumbling.Spin, angle, faded)]`` after so many real *seconds* of all who
        have their *feet* there, see swept_away; None when it cannot."""
        there = array("d", (value for own in feet for value in own))
        found = array("d", bytes(8 * EACH * len(feet)))
        if self._library.anno_effects_flight_pushes(
                self._where, seconds, there.buffer_info()[0], len(feet),
                found.buffer_info()[0]) != rust_library.DONE:
            return None
        return [(tuple(row[:3]), tumbling.Spin(tuple(row[5:8]), tuple(row[8:]), 1.0), row[4],
                 row[3]) if any(row[5:8]) else None
                for row in (found[at:at + EACH] for at in range(0, len(found), EACH))]

    def blows(self, seconds, places):
        """``([the wind (x, z) at each of the *places* (x, z)], how fast the show runs then)``, see
        moved_air.push and slow_motion.Clock.runs; None when it cannot."""
        there = array("d", (value for own in places for value in own))
        found, runs = array("d", bytes(16 * len(places))), ctypes.c_double()
        if self._library.anno_effects_flight_blows(
                self._where, seconds, there.buffer_info()[0], len(places),
                found.buffer_info()[0], ctypes.byref(runs)) != rust_library.DONE:
            return None
        return list(zip(found[::2], found[1::2])), runs.value

    def runs(self, clock, last, returns, back, ends):
        """The slow_motion.Clock of the show; from the real second *returns* on it goes back from
        its second *last*, in so many as *back*, and it *ends* when all is at home."""
        told = array("d", (clock.longer, last, returns, back, ends, len(clock.knots)))
        for knot in clock.knots:
            told.extend(knot)
        self._library.anno_effects_flight_times(
            self._where, (ctypes.c_double * len(told)).from_buffer(told), len(told))

    def work_out(self, seconds):
        """Fill ``poses`` for so many real *seconds* after it began; whether it went well."""
        return self._library.anno_effects_flight_shown(
            self._where, seconds, self._found, self._pieces) == rust_library.DONE

    def at(self, seconds):
        """What Disassembly.at and Assembly.at give, None when it cannot."""
        if not self.work_out(seconds):
            return None
        poses, offsets, turns = self.poses, [], {}
        for piece, start in enumerate(range(0, len(poses), EACH)):
            way = tuple(poses[start:start + 3])
            offsets.append(way if way != STILL else STILL)
            if angle := poses[start + 4]:
                turns[piece] = tumbling.Spin(tuple(poses[start + 5:start + 8]),
                                             tuple(poses[start + 8:start + 11]), 1.0), angle
        return offsets, list(poses[3::EACH]), turns


def flight_of(told, *show):
    """The Flight of what ``told_apart`` or ``told_together`` makes of the *show*, None without
    the library or when it refuses."""
    library = _library()
    if library is None:
        return None
    numbers, where = told(*show), ctypes.c_void_p()
    done = library.anno_effects_flight_new(
        (ctypes.c_double * len(numbers)).from_buffer(numbers), len(numbers), ctypes.byref(where))
    boxes = show[2 if told is told_apart else 3]
    return Flight(library, where, len(boxes)) if done == rust_library.DONE else None
