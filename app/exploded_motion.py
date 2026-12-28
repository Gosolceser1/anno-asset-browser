"""How far each piece of an exploded view is on its way, moment by moment.

One amount, 0 to 1, opens the model in two stages: first its parts go apart,
then each part goes into its pieces. The outer ones leave first. A model with
one part, or with parts of one piece each, has one stage. What moves together
inside a part is a unit: a floor in the Layers view, one piece in the others.
One part or unit can also be opened alone, while the rest stays in place and
fades, and pieces can be moved by hand on top of all that.
"""
from __future__ import annotations

import math
import time
from dataclasses import dataclass, replace
from functools import cached_property

import adrift
import assembly
import exploded_layers
import exploded_trays
import floor_fronts
import floors_rise
import joint_carriers
import peeled_floors
import picked_up
import plumb_lines
import loose_things
import small_feedback
import shards
import small_things
import swaying
import tumbling
import way_home
from pushed_people import PushedPeople
from exploded_layout import (
    DIAGONAL, FLOOR_PLANS, LAID_OUT, LAYERS, OUTWARD, ROWS, Box, above_ground, box_around,
    row_way, spread)

PARTS_APART = 0.5       # the amount at which the parts are apart and still whole
HEAD_START = 0.6        # how much later the innermost leaves, in lengths of one move
QUICKNESS = 9.0         # of the glide, per second: it settles in about 0.6 s
A_SPOT, DOWN = 2, (0.0, -1.0, 0.0)     # a lamp's type, and where it shines without an aim
LONGEST_STEP = 0.05     # seconds; a slow frame does not make it jump
SETTLED = 0.0005
ALIKE = 6               # digits of a size: parts that differ by less are equally large
MIN_STEP = 0.004        # seconds: the first step after a rest, which has no length yet
LEANS = 0.001           # of its turn: less is none
TURN_SECONDS = 0.5      # from one direction to another
STILL = (0.0, 0.0, 0.0)
LEASH = 0.1             # of what the camera shows: so far a man walks before it follows
LEAST_LOOK = 0.2        # of the model's diagonal the camera shows around a small thing
AROUND = 3.0            # or so many times the thing, where that is less
SWINGS_ON, FASTEST = 0.1, 12.0      # seconds at most in one picture, and metres a second
CLOSEST_LOOK = 0.04     # but no less than this of the model's diagonal
FIRE = "117"            # smoke and flames grow in both games as the lamps of Anno 117 do
FADED = 0.85            # the share of a part that is not drawn while another is open alone
LEAST_WAY = 0.1         # of a part's diagonal: its pieces go at least so far, or a tall, thin
#                         model would hardly seem to open
MOST_LINES = 12         # guide lines; where there are more, only what has a name gets one
SHORT = 0.01            # of the model's diagonal: a shorter way gets no guide line


@dataclass(frozen=True)
class Plan:
    """One direction's way for every piece: where its part goes while the parts
    are whole (*apart*), where it goes to make room for the open ones (*room*),
    and the piece's own way inside its part (*inside*); with the share of a
    move that it waits, for its part and for itself. *group*: what moves
    together (exploded_layers.Grouping). *floors*: that are floors, one over the other;
    *fronts*: what comes off their walls (floor_fronts.Fronts); *beside*: all goes to its
    own place at once, not first the parts (exploded_trays); *plans*: those are floors."""
    group: exploded_layers.Grouping
    apart: list
    room: list
    inside: list
    part_waits: list
    piece_waits: list
    parts_move: bool
    pieces_move: bool
    floors: bool = False
    fronts: floor_fronts.Fronts = floor_fronts.Fronts()
    beside: bool = False
    plans: bool = False

    @property
    def by_floor(self):
        """Whether the units are floors, wherever they go."""
        return self.floors or self.plans

    @property
    def parts_apart(self):
        """The amount at which the parts are apart, before they open."""
        if self.beside:
            return 0.0
        return PARTS_APART if self.parts_move and self.pieces_move else 1.0

    @cached_property
    def largest(self):
        """The number of the largest part that comes apart and is no ground, None
        without one: a hedge in one piece may well be longer than the house."""
        whole = self.group.whole
        ground = self.group.ground | exploded_layers.ground_of(whole)
        return max((part for part, units in enumerate(self.group.units)
                    if part not in ground and len(units) > 1),
                   key=lambda part: whole[part].diagonal, default=None)

    @cached_property
    def place_of(self):
        """piece -> (the number of its part, of its unit in there)."""
        return {piece: (part, number) for part, units in enumerate(self.group.units)
                for number, unit in enumerate(units) for piece in unit}

    def offsets(self, amount):
        """The way of each piece at *amount*."""
        first, second = self._stages(amount)
        second = self.fronts.lifted(second)
        found = []
        opened = _ease(second)
        for apart, room, inside, part_wait, piece_wait in zip(
                self.apart, self.room, self.inside, self.part_waits, self.piece_waits):
            part, piece = _started(first, part_wait), _started(second, piece_wait)
            found.append(tuple((a + (b - a) * opened) * part + c * piece
                               for a, b, c in zip(apart, room, inside)))
        return self._with_fronts(found, self.front_share(amount))

    def _stages(self, amount):
        """The amounts of the parts and of the pieces in them."""
        if not self.parts_move:
            return 1.0, amount
        if not self.pieces_move:
            return amount, 0.0
        return (min(1.0, amount / PARTS_APART),
                max(0.0, (amount - PARTS_APART) / (1.0 - PARTS_APART)))

    def front_share(self, amount):
        """A function: a floor's wait -> the share of their way of what comes off it."""
        # Where no floor moves, what is on the walls goes with the amount alone.
        second = self._stages(amount)[1] if self.pieces_move else amount
        return lambda wait: floor_fronts.share_at(second, wait)

    def _with_fronts(self, found, share):
        for piece, way in self.fronts.ways.items():
            part = share(self.piece_waits[piece])
            if part:
                found[piece] = _moved(found[piece], (value * part for value in way))
        return found

    def rising(self, rise):
        """The way of each piece while the floors_rise.Rise *rise* plays."""
        part = rise.part()
        found = [tuple(a * part + b * floor for a, b in zip(room, inside))
                 for room, inside, floor in zip(
                     self.room, self.inside, map(rise.floor, self.piece_waits))]
        return self._with_fronts(found, rise.front)

    def alone(self, split, part, unit):
        """piece -> (its way, its wait) when only that *unit* of *part*, or all
        of the part (None), opens."""
        units = self.group.units[part]
        if unit is None and len(units) > 1:
            return {piece: (self.inside[piece], self.piece_waits[piece])
                    for own in units for piece in own}
        pieces = units[unit or 0]
        layout = _far_enough([split.boxes[piece] for piece in pieces], OUTWARD)
        return dict(zip(pieces, zip(layout.offsets, _waits(layout.order))))


def plan(split, direction, right=exploded_trays.RIGHT):
    """The Plan that takes *split* (model_parts.Split) apart along *direction*;
    *right*: the level way that is to the right in the picture. In Layers the pieces of a building without floors move outward."""
    if direction == LAID_OUT:
        ground = exploded_trays.ground_pieces(split)
        return _beside(split, exploded_layers.piece_by_piece(split),
                       lambda boxes, _floors: exploded_trays.in_rows(boxes, ground))
    if direction == FLOOR_PLANS:
        group = exploded_layers.layered(split)
        made = _beside(split, group, lambda boxes, floors: exploded_trays.beside_the_house(
            boxes, floors, right), plans=True)
        # Without upper floors there is nothing to take down.
        return made if made.pieces_move else plan(split, LAID_OUT)
    if direction != LAYERS:
        group = exploded_layers.piece_by_piece(split)
        ways = None
        if direction in ROWS:           # one row, not one for every part
            way = row_way(split.boxes, direction)
            if direction == DIAGONAL:
                way = right[0] * way[1], way[1], right[2] * way[1]
            ways = [way] * len(split.boxes)
        return _planned(split, direction, group,
                        [_far_enough(boxes, direction, ways) for boxes in group.boxes], ways)
    group = exploded_layers.layered(split)
    made = _planned(split, LAYERS, group, [exploded_layers.stack(boxes) for boxes in group.boxes],
                    fronts=floor_fronts.of(split, group))
    if made.parts_move or made.pieces_move:
        return made
    group = exploded_layers.without_floors(split, group)
    made = _planned(split, LAYERS, group, [_far_enough(boxes, OUTWARD) for boxes in group.boxes])
    made = replace(made, floors=False)
    return made if made.pieces_move else plan(split, OUTWARD)


def _beside(split, group, lay, plans=False):
    """The Plan that takes each unit of *group* to its own place on the ground, as
    *lay* (all their boxes, the numbers of each part's units) says."""
    units = [unit for own in group.units for unit in own]
    boxes = [box_around(split.boxes[piece] for piece in unit) for unit in units]
    numbers, count = [], 0
    for own in group.units:
        numbers.append(range(count, count + len(own)))
        count += len(own)
    if not plans:               # one by one, as the pieces of *split* are numbered
        order = [unit[0] for unit in units]
        laid = lay(list(map(_footprint, split.boxes, split.reaches)), None)
        ways, waits = laid.offsets, _waits(laid.order)
        ways, waits = [ways[piece] for piece in order], [waits[piece] for piece in order]
    else:
        laid = lay(boxes, numbers)
        ways, waits = laid.offsets, _waits(laid.order)
    still = [STILL] * len(split.boxes)
    inside, piece_waits = list(still), [0.0] * len(split.boxes)
    for unit, way, wait in zip(units, ways, waits):
        for piece in unit:
            inside[piece], piece_waits[piece] = way, wait
    return Plan(group, still, still, inside, [0.0] * len(split.boxes), piece_waits,
                False, any(map(any, inside)), beside=True, plans=plans)


def _footprint(box, reach):
    """The room that a piece in *box* takes on the ground with its small things, which
    *reach* so far. It stands on its own foot: a flag may hang lower."""
    return Box((reach.low[0], box.low[1], reach.low[2]),
               (reach.high[0], box.high[1], reach.high[2]))


class Plans(dict):
    """direction -> its Plan for *split*, worked out when it is first asked for."""

    def __init__(self, split):
        super().__init__()
        self._split = split
        self._right = exploded_trays.RIGHT

    def look_from(self, yaw):
        """The camera is turned by *yaw*: what goes to the right goes there in the picture."""
        right = math.cos(yaw), 0.0, -math.sin(yaw)
        if right != self._right:
            self._right = right
            for direction in (FLOOR_PLANS, DIAGONAL):
                self.pop(direction, None)

    def __missing__(self, direction):
        self[direction] = plan(self._split, direction, self._right)
        return self[direction]


def _far_enough(boxes, direction, ways=None):
    """``spread``, but all further when nobody would see it (LEAST_WAY)."""
    layout = spread(boxes, direction, ways)
    longest = max(math.hypot(*offset) for offset in layout.offsets)
    least = LEAST_WAY * box_around(boxes).diagonal
    if not 0.0 < longest < least:
        return layout
    return replace(layout, offsets=[tuple(value * least / longest for value in offset)
                                    for offset in layout.offsets])


def _planned(split, direction, group, inner, ways=None, fronts=floor_fronts.Fronts()):
    """The Plan of *group*, whose parts open inside as in *inner*, and go along
    *ways* where those are given; *fronts*: what comes off the walls of its floors."""
    opened = [box_around([box.at(offset) for box, offset in zip(boxes, layout.offsets)]
                         + ([whole] if direction == LAYERS else []))
              for whole, boxes, layout in zip(
                  group.whole, (more or own for more, own in zip(
                      fronts.reach or group.boxes, group.boxes)), inner)]
    if direction == LAYERS:
        first = exploded_layers.side_by_side(group.whole, group.ground)
        second = exploded_layers.side_by_side(opened, group.ground, first.ways)
    else:
        # What stands on the ground would go around it, or lift it.
        ground = exploded_layers.ground_of(group.whole)
        rooted = exploded_layers.rooted(group.whole, split.plants, ground)

        def lay(boxes, direction, ways=None):
            return above_ground(boxes, ground, ways, direction, rooted)
        first = lay(group.whole, direction, ways)
        second = lay(opened, direction, first.ways)
    count = len(split.boxes)
    apart, room, inside = [STILL] * count, [STILL] * count, [STILL] * count
    part_waits, piece_waits = [0.0] * count, [0.0] * count
    waits = _waits(first.order)
    for part, units in enumerate(group.units):
        own_waits = _waits(inner[part].order)
        for number, unit in enumerate(units):
            for piece in unit:
                apart[piece], room[piece] = first.offsets[part], second.offsets[part]
                inside[piece] = inner[part].offsets[number]
                part_waits[piece], piece_waits[piece] = waits[part], own_waits[number]
    moves = any(map(any, apart)), any(map(any, inside))
    return Plan(group, apart, room, inside, part_waits, piece_waits, *moves,
                floors=direction == LAYERS, fronts=fronts)


def _waits(order):
    """The share of the head start each of *order* waits: 0 for the outermost."""
    last = max(1, len(order) - 1)
    waits = [0.0] * len(order)
    for rank, number in enumerate(order):
        waits[number] = 1.0 - rank / last
    return waits


def _carrier_of(record):
    """The placement whose joint carries a light or an effect, or None."""
    return (record.get("joint") or {}).get("placement")


def _started(amount, wait):
    """The share of its way of what waits *wait*, when all are at *amount*."""
    return _ease(min(1.0, max(0.0, amount * (1.0 + HEAD_START) - wait * HEAD_START)))


def _moved(point, way):
    return tuple(a + b for a, b in zip(point, way))


def _between(old, new, share):
    return tuple(a + (b - a) * share for a, b in zip(old, new))


def _ease(share):
    return share * share * (3.0 - 2.0 * share)


class Glide:
    """A number that follows its target smoothly, whenever it is asked."""

    def __init__(self):
        self.target = self.shown = self._speed = 0.0

    def step(self, seconds):
        """Go on by *seconds*; True while it moves."""
        away = self.shown - self.target
        if abs(away) < SETTLED and abs(self._speed) < SETTLED:
            moved, self.shown, self._speed = away != 0.0, self.target, 0.0
            return moved
        # A critically damped spring: no jump at the start, no swinging past.
        fall = math.exp(-QUICKNESS * seconds)
        pull = (self._speed + QUICKNESS * away) * seconds
        self._speed = (self._speed - QUICKNESS * pull) * fall
        self.shown = min(1.0, max(0.0, self.target + (away + pull) * fall))
        return True


class Explosion:
    """The exploded view of one model: *split* and the way of each piece now.

    ``offsets`` and ``faded`` (the share of each piece that is not drawn) change
    with ``step`` and ``pull`` alone; ``version`` counts the changes. ``part`` is
    the number of the part that is open alone, None for all, and ``unit`` that of
    the only unit that is open in there."""

    def __init__(self, split, direction=OUTWARD, plans=None, yaw=0.0):
        self.split = split
        if plans is None:
            plans = Plans(split)
            plans.look_from(yaw)
        self.plans = plans
        self.direction = direction
        self.way                                # not only once the picture waits for it
        self.offsets = [STILL] * len(split.boxes)
        self.faded = [0.0] * len(split.boxes)
        self.part = self.unit = None
        self.piece = None                       # one piece of the unit is open alone
        self.shown_things = frozenset()         # the one small thing shown alone, if any
        self.hidden = frozenset()               # numbers of pieces and things not drawn
        self._now = {}                          # small thing -> where its joints have it
        self.things_moved = {}                  # small thing -> its way off its piece
        self.things_faded = {}                  # small thing -> its own share not drawn
        self.turns = {}                         # piece or thing -> (its Spin, the angle now)
        self._spins = None, {}                  # floor_fronts.Fronts, the Spins of those
        self._lifts = []                        # picked_up.Lift: clicked, and on their way back
        self._pushes = []                       # picked_up.Push: still gliding on
        self._adrift, self._air_at = 0.0, None  # seconds the pieces hang in the air, and when
        self._off = {}                          # the same once it has arrived
        self._alone = {}                        # piece -> (its way, its wait)
        self.game = "1800"                      # whose lamps flicker (small_feedback)
        self.version = 0
        self._drifts = 0                        # how often only what hangs in the air moved
        self._rooted = None                     # where all else was then
        self._glide = Glide()
        self._arranged = self.offsets           # without what was moved by hand
        self._left, self._turn = None, 1.0      # what it had before the last change
        self._came_off = {}                     # things_moved without the hand's
        self._by_hand, self._hand_share = {}, 1.0       # piece -> its way; 0: put back
        self._last = None
        self._home = box_around(split.boxes)
        self._reach = box_around(split.reaches)
        self._looks_at, self._looked_at = None, None    # the box of what is alone, and before
        self._carriers = {}                     # what stands on a piece -> the piece
        self._places = {}                       # the same -> as the how many-th it came
        self._stands_on = {}                    # the same -> the small thing there, or None
        self._goal = None, None                 # what it was worked out for, the ways
        self._flight, self._flown = None, 0.0   # assembly.Assembly or disassembly.Disassembly, the seconds it played
        self.waits = False                      # the flight stands still: it is not ready yet
        self._shut = None, None, None           # what the closed model's ways are for, and they
        self.shards = None                      # shards.Shards: what breaks in the flight
        self.loose = {}, {}                     # what hangs and what stands: loose_things.find
        self._tipped = {}                       # its turns when it was broken off
        self.rise = None                        # floors_rise.Rise while the floors lift off
        self.peeled = peeled_floors.Peeled(self.plans[LAYERS].group)    # floors taken off

    @property
    def amount(self):
        return self._glide.shown

    @property
    def target(self):
        return self._glide.target

    @property
    def opens(self):
        """Whether there is anything to take apart."""
        return len(self.split.boxes) > 1

    @property
    def way(self):
        """The Plan of the direction it opens in."""
        return self.plans[self.direction]

    @property
    def parts_apart(self):
        return self.way.parts_apart

    @property
    def opens_to(self):
        """How far it opens at first: the floors at once, but not all pieces."""
        return 1.0 if self.direction == LAYERS or self.way.beside else self.parts_apart

    def open_to(self, amount, at_once=False):
        """Glide to *amount*, 0 (together, also what was moved by hand) to 1 (all pieces
        apart)."""
        if not amount:
            self.put_back()
        if self._flight is not None and amount:
            self._rearrange()
        if self.rise is not None and amount != self._glide.target:
            self._rearrange()           # on from where the floors are now
            self._glide.shown = self._glide.target
        if (amount == 1.0 and not at_once and self.rise is None and self.part is None
                and self.way.floors and not self._glide.shown and self._flight is None):
            self.rise = floors_rise.Rise(max(map(len, self.way.group.units)),
                                         self.way.parts_move)
        elif (not amount and not at_once and self.rise is None and self.part is None
              and self.way.floors and self._glide.shown == self._glide.target == 1.0
              and self._turn >= 1.0):
            self.rise = floors_rise.Fall(max(map(len, self.way.group.units)),
                                         self.way.parts_move)
        self._glide.target = amount
        if at_once:
            self._glide.shown = amount
            self._turn = 1.0
            self._place()

    def turn_to(self, direction, yaw=None):
        """Go on along another of DIRECTIONS; *yaw*: of the camera now, if it counts."""
        if direction != self.direction:
            if yaw is not None:
                self.plans.look_from(yaw)
            self._rearrange()
            self.peeled.take(0)
            self.direction = direction
            self.part = self.unit = self.piece = None       # it has other units
            self.shown_things, self._off, self._looks_at = frozenset(), {}, None

    def open_alone(self, part, unit=None, piece=None, thing=None):
        """Open only the part numbered *part*, one unit of it or one *piece* of
        that, and fade the others; None: all. The small things of a piece that is
        alone come off it; of those only *thing* is shown, if given."""
        shown = frozenset() if thing is None else frozenset((thing,))
        if (part, unit, piece, shown) == (self.part, self.unit, self.piece, self.shown_things):
            return
        self._rearrange()
        if shown != self.shown_things:
            self.version += 1       # from one thing to the next no piece moves or fades
        self.part, self.unit, self.piece, self.shown_things = part, unit, piece, shown
        if part is None:
            self._alone = {}
        elif piece is None:
            self._alone = self.way.alone(self.split, part, unit)
        else:
            self._alone = {piece: (STILL, 0.0)}
        self._off = {}
        if len(self._alone) == 1 and self.split.things is not None:
            only = next(iter(self._alone))
            self._off = {thing: way for thing, way in small_things.ways_off(
                self.split.things, only, self.split.boxes[only]).items()
                if thing not in self.split.crowd}
        self._looks_at = self._box_alone()

    def _box_alone(self):
        """Around what is alone once it is open, None while all is shown. Of a tiny
        thing it is larger, so that one still sees where that is."""
        if self.part is None:
            return None
        boxes = ([self._stands(thing).at(self._off.get(thing, STILL))
                  for thing in self.shown_things]
                 or [box for piece, (way, _wait) in self._alone.items()
                     for box in self._all_of(piece, way)] + self._burst_off())
        box, home = box_around(boxes), self._home.diagonal
        least = min(LEAST_LOOK * home, max(CLOSEST_LOOK * home, AROUND * box.diagonal))
        if box.diagonal >= least:
            return box
        half = least / (2.0 * math.sqrt(3.0))
        return Box(*(tuple(value + side * half for value in box.middle) for side in (-1, 1)))

    def _all_of(self, piece, way):
        """The boxes of *piece* on its *way* and of all the small things that go with it,
        which come off it when it is alone."""
        if not self._off:
            return [self.split.reaches[piece].at(way)]
        return [self.split.boxes[piece].at(way), *(
            self._stands(thing).at(way).at(self._off.get(thing, STILL))
            for thing in self.split.things.on(piece))]

    def _burst_off(self):
        """What is furthest out of all that flies off the floors of the part that is alone."""
        if not self._shows_fronts:
            return []
        return [box.at(self._alone[stays][0]).at(out)
                for stays, outermost in self.way.fronts.clouds if stays in self._alone
                for box, out in outermost]

    def _stands(self, thing):
        """The box of a small *thing* on its piece, before it comes off that."""
        return self._now.get(thing) or self.split.things.box_of(thing)

    def follow(self, boxes):
        """The small things of *boxes*, thing -> its box, are there now. True when the
        camera has to go after the one that is alone: not for every step of it."""
        self._now = boxes
        if not self.shown_things or self._looks_at is None:
            return False
        looks = self._looks_at
        way = [there - here for there, here in zip(self._box_alone().middle, looks.middle)]
        far, free = math.hypot(*way), LEASH * looks.diagonal
        if far <= free:
            return False
        self._looks_at = looks.at(tuple(value * (1.0 - free / far) for value in way))
        return True

    def hide(self, numbers):
        """Do not draw the pieces or small things *numbers*."""
        self.hidden |= frozenset(numbers)
        self._place()
        self.version += 1

    def unhide(self, numbers):
        """Draw *numbers* again, with the piece a small thing is on and the small things
        on a piece; a floor that was taken off comes back with those below it."""
        numbers, split = frozenset(numbers), self.split
        hosts = frozenset(map(split.piece_with, numbers))
        self.hidden = frozenset(one for one in self.hidden if one not in numbers | hosts
                                and split.piece_with(one) not in numbers)
        while self.peeled.pieces & hosts:
            self.peeled.take(self.peeled.number - 1)
        self._place()
        self.version += 1

    def show_hidden(self):
        self.hidden = frozenset()
        self._place()
        self.version += 1

    def is_hidden(self, pieces):
        """Whether all of *pieces* are hidden."""
        return self.gone.issuperset(pieces)

    def pieces_of(self, part, unit=None):
        group = self.way.group
        return group.parts[part] if unit is None else group.units[part][unit]

    def next_inside(self, number):
        """What a double click on *number*, a piece or a small thing, opens alone,
        as ``open_alone`` takes it: a small thing at once, as soon as the pieces
        are apart. None when the click means a whole part or floor, or leads out."""
        things, piece = self.split.things, self.split.piece_with(number)
        if things is None or self.shown_things or (
                piece not in self._alone if self.part is not None
                else self.way.floors or self.target <= self.parts_apart < 1.0):
            return None
        part, unit = self.place_of(piece)
        units = self.way.group.units[part]
        if self.way.floors and self.unit is None and len(units) > 1:
            return None                 # first the floor
        if len(units) == 1:
            unit = None
        own = piece if len(units[unit or 0]) > 1 else None
        if things.is_one(number):
            return part, unit, own, number
        opened = part, unit, own
        if opened == (self.part, self.unit, self.piece) or not things.on(piece):
            return None
        return (*opened, None) if self.part is not None else None

    def back_inside(self):
        """One step back from what ``next_inside`` opened; False when nothing is."""
        if self.shown_things:
            self.open_alone(self.part, self.unit, self.piece)
        elif self.piece is not None:
            self.open_alone(self.part, self.unit)
        else:
            return False
        return True

    def thing_box(self, thing):
        """The box of a small *thing* where it is now."""
        return self._stands(thing).at(self.offset_of(thing))

    def piece_box(self, piece):
        """The box of one *piece* where it is now."""
        return self.split.boxes[piece].at(self.offsets[piece])

    def offset_of(self, number):
        """How far *number*, a piece or a small thing, is from its place."""
        return _moved(self.offsets[self.split.piece_with(number)],
                      self.things_moved.get(number, STILL))

    def next_alone(self, place):
        """What a double click at *place* (part, unit), or beside the model
        (None), opens alone: first the part, then the unit, and back out again."""
        units = self.way.group.units
        now = (self.part, self.unit)
        if place is not None:
            part, _unit = place
            goal = (part, None)
            if len(units[part]) > 1 and (len(units) == 1 or self.part == part):
                goal = place
            if goal != now and (len(units) > 1 or goal[1] is not None):
                return goal
        if self.unit is not None and len(units) > 1:
            return self.part, None
        return None, None

    def peel(self, number):
        """Take the top *number* floors off, 0 for none; False when nothing changes: only
        a building with floors has any."""
        if number and (not self.way.floors or self.part is not None):
            return False
        changed = self.peeled.take(number)
        self.version += changed
        return changed

    @property
    def gone(self):
        """The numbers of what is not drawn: hidden, or on a floor that is off."""
        return self.hidden | self.peeled.pieces if self.peeled.number else self.hidden

    def assemble(self, flight):
        """Let the closed model's pieces fly in as the assembly.Assembly *flight* says."""
        self.open_alone(None)
        self._flight, self._flown, self._turn = flight, 0.0, 1.0
        self.shards = (shards.Shards(self.split, flight, self.split.crowd)
                       if hasattr(flight, "breaks") else None)
        self.loosen(self.loose)
        self._place()

    def loosen(self, loose):
        """From now on the things of *loose* (loose_things.find) swing and fall over."""
        self.loose = hanging, standing = loose
        if self._flight is not None:
            self._pushed = PushedPeople(self.split, self._flight, standing)
            boxes = {number: self.split.things.box_of(number) for number in hanging}
            self._swings = loose_things.Swinging(hanging, boxes)
            self._sways = swaying.of(hanging, boxes, self.split.piece_with)
            self._swung = self._flown, {}

    @property
    def flight(self):
        """The Assembly or Disassembly that plays, None without one."""
        return self._flight

    @property
    def flown(self):
        """The seconds the ``flight`` has played."""
        return self._flown

    @property
    def floor(self):
        """The height under which nothing is drawn that has moved, None for no such."""
        return self._flight.cut_at(self._flown) if self._flight is not None else None

    @property
    def flies(self):
        """Whether the pieces are flying in."""
        return self._flight is not None

    def _rearrange(self):
        arranged = self._arranged if self._flight is None else self.offsets
        self._tipped = self.turns if self._flight is not None else {}
        self._flight = self.rise = None         # from where the pieces are now it goes on
        self._left = arranged, self.faded, self._came_off
        self._turn = 0.0
        self._looked_at = self._looks_at

    # -- by hand --------------------------------------------------------------
    def place_of(self, piece):
        """(the number of its part, of its unit in there)."""
        return self.way.place_of[piece]

    def held_with(self, piece):
        """The pieces that a hand on *piece* moves: its whole part, until the
        parts open, then its unit; the piece itself once that is open alone or it has
        burst off its floor."""
        alone = self.flying(piece)
        if alone is not None:
            return self._with(alone)
        if piece in self.things_moved and self.split.piece_with(piece) != piece:
            return [piece]              # a small thing that came off
        piece = self.split.piece_with(piece)
        part, unit = self.place_of(piece)
        group = self.way.group
        if (self.part is None and len(group.parts) > 1 and self.way.parts_move
                and self.target <= self.parts_apart):
            return group.parts[part]
        if self.part is not None and (self.unit is not None or len(group.units[part]) == 1):
            return [piece]
        return group.units[part][unit]

    def pull(self, pieces, way):
        """Move *pieces* on by *way* from where they are."""
        for piece, old in self._by_hand.items():        # put_back was still on its way
            self._by_hand[piece] = tuple(value * self._hand_share for value in old)
        self._hand_share = 1.0
        self._pushes = [one for one in self._pushes if not {*one.pieces} & {*pieces}]
        self._hand_on(pieces, way)
        self._place()

    def _hand_on(self, pieces, way):
        for piece in pieces:
            self._by_hand[piece] = _moved(self._by_hand.get(piece, STILL), way)

    def push(self, pieces, speed):
        """A hand let *pieces* go at *speed*: they glide on, and stay where that ends."""
        lights = [spin.light for piece in pieces if (spin := self._spins[1].get(piece))]
        if lights and any(speed):
            self._pushes.append(picked_up.Push(pieces, speed, min(lights), self._home.diagonal))

    def flying(self, number):
        """*number*, a piece or a small thing, or else the piece it is on, when that has
        burst off its floor; None for what has not."""
        if not self.hangs or self._spins[0] is not self.way.fronts:
            return None
        return next((one for one in (number, self.split.piece_with(number))
                     if one in self.turns), None)

    def _with(self, number):
        """What flies with *number* in one: the tiny bits on it too."""
        spin = self._spins[1][number]
        return [one for one, own in self._spins[1].items() if own is spin]

    def lift(self, number, toward, eye=None, at_once=False):
        """Take what flies with *number* out *toward* the camera, or to its *eye*, where it
        stays under the mouse; None: nothing. What was out before floats back."""
        number = None if number is None else self.flying(number)
        there = False
        for one in self._lifts:
            one.out = number is not None and number in one.numbers
            there = there or one.out
        if number is not None and not there:
            thing = self.split.piece_with(number) != number
            box = self.split.things.box_of(number) if thing else self.split.boxes[number]
            if eye is not None:
                toward = picked_up.way_to(eye, _moved(box.middle, self.offset_of(number)))
            self._lifts.append(picked_up.Lift(
                frozenset(self._with(number)), toward,
                picked_up.front(box, self._home.middle, toward), share=float(at_once)))
            if at_once:
                self._place()

    @property
    def lifted(self):
        """The numbers of what is out."""
        return frozenset().union(*(one.numbers for one in self._lifts if one.out))

    def middle_of(self, number):
        """Where the middle of *number*, a piece or a small thing, is now."""
        return (self.piece_box(number) if self.split.piece_with(number) == number
                else self.thing_box(number)).middle

    def home_point(self, number, point):
        """Where *point* on the piece or thing *number* is while the model is together."""
        there = tuple(a - b for a, b in zip(point, self.offset_of(number)))
        turn = self.turns.get(number) or self.turns.get(self.split.piece_with(number))
        return _moved(there, tumbling.shift(turn[0], -turn[1], there)) if turn else there

    def put_back(self):
        """Let what was moved by hand glide back."""
        if self._by_hand and self._hand_share == 1.0:
            self._hand_share -= SETTLED

    def step(self, now=None, plays=False):
        """Move on to the moment *now* (seconds); True while anything goes somewhere. The
        pieces that hang in the air move all the time while the picture *plays*."""
        now = time.perf_counter() if now is None else now
        seconds = 0.0 if self._last is None else min(LONGEST_STEP, now - self._last)
        if self.rise is None:
            moving = self._glide.step(seconds)
        else:
            moving = True
            if not self.rise.step(seconds):
                self.rise = None
            self._glide.shown = self.rise.shown if self.rise else self._glide.target
        moving = self.peeled.step(seconds) or moving
        if self._turn < 1.0:
            self._turn, moving = min(1.0, self._turn + seconds / TURN_SECONDS), True
        if self._hand_share < 1.0:
            self._hand_share -= seconds / TURN_SECONDS
            moving = True
            if self._hand_share <= 0.0:
                self._by_hand, self._hand_share = {}, 1.0
        for one in self._lifts:
            moving = one.step(seconds or MIN_STEP) or moving
        self._lifts = [one for one in self._lifts if one.out or one.share]
        for one in list(self._pushes):
            way = one.step(seconds or MIN_STEP)
            if way is None or not self.hangs:
                self._pushes.remove(one)
            else:
                moving = True
                self._hand_on(one.pieces, way)
        if self._flight is not None:
            if not self.waits:
                self._flown += seconds
            moving = True
            if self._flown >= self._flight.seconds:
                self._flight = self.shards = None
        # A rest does not count as time once it starts to move again.
        self._last = now if moving else None
        drifts = plays and self.hangs
        if drifts and self._air_at is not None:
            self._adrift += min(LONGEST_STEP, now - self._air_at)
        self._air_at = now if drifts else None
        if not self.amount:
            self._adrift = 0.0
        if moving or drifts:
            self._place()
        return moving

    @property
    def hangs(self):
        """Whether pieces hang in the air that have burst off their floor; not while they
        fly back."""
        return bool(self.target and any(self.bursting().values()) and self._flight is None)

    def _ways(self, amount):
        """(the way, the faded share) of each piece at *amount*, once turned."""
        if self.part is None:
            return self.way.offsets(amount), [0.0] * len(self.offsets)
        found = [STILL] * len(self.offsets)
        faded = [FADED] * len(self.offsets)
        if self.shown_things:
            return found, faded
        lifted = self.way.fronts.lifted(amount) if self._shows_fronts else amount
        for piece, (way, wait) in self._alone.items():
            share = _started(lifted, wait)
            found[piece], faded[piece] = tuple(value * share for value in way), 0.0
            if self._shows_fronts and piece in self.way.fronts.ways:
                off = floor_fronts.share_at(amount, wait)
                found[piece] = _moved(found[piece], (
                    value * off for value in self.way.fronts.ways[piece]))
        return found, faded

    @property
    def _shows_fronts(self):
        """Whether what is on the walls comes off: not while one floor is open alone."""
        return self.unit is None and self.piece is None and not self.shown_things

    def _front_share(self):
        """A function: a floor's wait -> the share of the flight of its pieces now."""
        return (self.rise.front if self.rise is not None
                else self.way.front_share(self.amount) if self.part is None
                else lambda wait: floor_fronts.share_at(self.amount, wait))

    def bursting(self):
        """The piece that stays -> the share of their flight of all that flies off its floor."""
        clouds = self.way.fronts.clouds
        if self.part is not None or not clouds:
            return {}
        share = self._front_share()
        return {stays: share(self.way.piece_waits[stays]) for stays, _outermost in clouds}

    def _turned(self):
        """``turns`` for this moment, and how far each of those is off its way: only what
        flies off the floors is tipped over and hangs in the air."""
        fronts = self.way.fronts
        tipped = {number: (spin, angle * (1.0 - _ease(self._turn)))
                  for number, (spin, angle) in self._tipped.items()} if self._turn < 1.0 else {}
        if self.part is not None or not fronts.clouds:
            return tipped, {}
        if self._spins[0] is not fronts:
            self._spins = fronts, tumbling.of(self.split, fronts)
        share, waits, flown, found, off = (
            self._front_share(), self.way.piece_waits, {}, tipped, {})
        for number, spin in self._spins[1].items():
            wait = waits[fronts.things[number][0] if number in fronts.things else number]
            if wait not in flown:
                part = share(wait) * _ease(self._turn)
                flown[wait] = part, tumbling.lean(part)
            part, lean = flown[wait]
            if part > LEANS:
                way, angle = adrift.now(spin, self._adrift)
                off[number] = way[0] * part, way[1] * part, way[2] * part
                found[number] = spin, lean * spin.most + part * angle
        for one in self._lifts:
            for number in one.numbers & found.keys():
                spin, angle, off[number] = one.moved(
                    self._spins[1][number], tumbling.quaternion(*found[number]), off[number])
                found[number] = spin, angle
        return found, off

    def turned(self, number, point, piece=None):
        """How far *point* at home goes as the piece or thing *number* is tipped over now, or
        else the *piece* it is on."""
        turn = self.turns.get(number) or self.turns.get(piece)
        return tumbling.shift(*turn, point) if turn else STILL

    def _clouds(self):
        """What is furthest out of all that flew off each floor, where it is now."""
        way, found = self.way, []
        if self.part is not None or not way.fronts.clouds:
            return found
        share = self._front_share()
        for stays, outermost in way.fronts.clouds:
            part, floor = share(way.piece_waits[stays]), self._arranged[stays]
            found += [box.at(tuple(at + part * a for at, a in zip(floor, out)))
                      for box, out in outermost]
        return found

    def _front_things(self):
        """small thing -> how far it is off the wall of its floor now."""
        way, found, shares = self.way, {}, {}
        if not way.fronts.things or not self._shows_fronts:
            return found
        share = self._front_share()
        for thing, (piece, out) in way.fronts.things.items():
            if self.part is not None and way.place_of[piece][0] != self.part:
                continue
            wait = way.piece_waits[piece]
            if wait not in shares:
                shares[wait] = share(wait)
            if shares[wait]:
                off = shares[wait]
                found[thing] = (out[0] * off, out[1] * off, out[2] * off)
        return found

    def goal(self):
        """The way of each piece once everything has arrived: what is laid out
        by it, like the names, does not jump about while the pieces glide."""
        key = (self.direction, self.part, self.unit, self.piece, self.shown_things,
               self.target)
        if self._goal[0] != key:
            self._goal = key, self._ways(self.target)[0]
        found = self._goal[1]
        if self._by_hand and self._hand_share == 1.0:
            found = list(found)
            for piece, way in self._by_hand.items():
                if piece < len(found):
                    found[piece] = _moved(found[piece], way)
        return found

    def _place(self):
        found, faded = self._closed() if self._flight is not None else self._ways(self.amount)
        if self.rise is not None:
            found = self.way.rising(self.rise)
        if self._turn < 1.0:
            share = _ease(self._turn)
            offsets, shades, _things = self._left
            found = [_between(old, new, share) for old, new in zip(offsets, found)]
            faded = [old + (new - old) * share for old, new in zip(shades, faded)]
        self._arranged, flying = found, None
        if self._flight is not None:            # the camera frames the closed model
            found, faded, flying = self._flight.at(self._flown)
            if self.shards is not None:
                found, flying = self._broken(found, flying)
        elif self.peeled.any:
            found, faded = list(found), list(faded)
            for piece, (up, share) in self.peeled.off(self._home.diagonal).items():
                found[piece] = _moved(found[piece], (0.0, up, 0.0))
                faded[piece] = max(faded[piece], share)
        if self._by_hand:
            share, found = _ease(self._hand_share), list(found)
            for piece, way in self._by_hand.items():
                if piece < len(found):
                    found[piece] = _moved(found[piece], (value * share for value in way))
        things, self.things_faded = self._things_off(), {}
        if self._flight is not None:
            found, faded, things, flying = self._with_people(found, faded, things, flying)
            if self.loose[0]:
                things, flying = self._with_lamps(found, things, flying)
        if self.hidden:
            faded = [1.0 if piece in self.hidden else share for piece, share in enumerate(faded)]
        turns, off = self._turned() if flying is None else (flying, {})
        rooted = found, faded, things
        drifts = rooted == self._rooted and turns.keys() == self.turns.keys()
        self._rooted = rooted
        if off:
            found, things = list(found), dict(things)
            for number, way in off.items():
                if number < len(found):
                    found[number] = _moved(found[number], way)
                else:
                    things[number] = _moved(things.get(number, STILL), way)
        if (found != self.offsets or faded != self.faded or things != self.things_moved
                or turns != self.turns):
            self.offsets, self.faded, self.things_moved = found, faded, things
            self.turns = turns
            self.version += 1
            self._drifts += drifts

    def _closed(self):
        """``_ways`` during an effect: the model under it is closed all the time."""
        way, amount, _found = self._shut
        if way is not self.way or amount != self.amount or self.part is not None:
            self._shut = self.way, self.amount, self._ways(self.amount)
        return self._shut[2]

    def _with_people(self, found, faded, things, turns):
        """The same with the people on the ground where the flight pushes them now."""
        pushed = self._pushed.at(self._flown)
        if not pushed:
            return found, faded, things, turns
        found, faded, things, turns = list(found), list(faded), dict(things), dict(turns)
        for number, (way, spin, angle, gone) in pushed.items():
            host = self._pushed.host[number]
            if angle and host in turns:     # the ground tilts: its own turn goes, not its way
                way = _moved(way, tumbling.shift(*turns[host], spin.pivot))
            if number < len(found):
                found[number] = _moved(found[number], way)
                faded[number] = max(faded[number], gone)
            else:
                things[number] = _moved(things.get(number, STILL), way)
                if gone:
                    self.things_faded[number] = gone
            if angle:
                turns[number] = spin, angle
        self._came_off = things         # broken off, they walk back from there
        return found, faded, things, turns

    def _broken(self, found, turns):
        """*found* and *turns* with the pieces where they hit each other and come to lie; the
        chunks of the broken ones are in ``shards``, with who stood on them."""
        before, (found, turns) = self.shards.poses, self._collided(found, turns)
        self.shards.place(self._flown, found, turns)
        self.version += self.shards.poses != before
        riding = {person: piece for person, piece in getattr(self._flight, "riders", {}).items()
                  if piece in self.shards.poses}
        if riding:
            found, turns = list(found), dict(turns)
            for person, piece in riding.items():
                box = self.split.boxes[person]
                feet = box.middle[0], box.low[1], box.middle[2]
                found[person] = self.shards.carry(piece, feet)
                axis, angle = tumbling.axis_angle(self.shards.turned(piece, feet))
                turns[person] = tumbling.Spin(axis, feet, 1.0), angle
        return found, turns

    def _collided(self, found, turns):
        hits = self.shards.hits
        if hits is None or hits.film is None:
            return found, turns
        now, own, turned = self._flight.moment(self._flown), {}, {}
        home = getattr(self._flight, "home", None)
        for number in hits.falls:
            if number in self.shards.cells:
                continue
            poses = hits.poses(number, now, found[number], turns.get(number))
            if poses is not None:
                (way, quaternion, pivot), = poses
                if home is not None and (share := home(number, self._flown)):
                    way, quaternion, pivot = way_home.pose_of((way, quaternion, pivot), share)
                axis, angle = tumbling.axis_angle(quaternion)
                own[number], turned[number] = way, (tumbling.Spin(axis, pivot, 1.0), angle)
        if not own:
            return found, turns
        for person, piece in getattr(self._flight, "riders", {}).items():
            if piece in own:
                own[person], turned[person] = own[piece], turned[piece]
        return ([own.get(number, way) for number, way in enumerate(found)],
                {**turns, **turned})

    def _with_lamps(self, found, things, turns):
        """*things* and *turns* with those of all that hangs and swings (loose_things)."""
        host_of, (before, was) = self.split.piece_with, self._swung
        real, seconds = self._flown - before, 0.0
        if self._sways is not None:
            return self._swayed(real, found, things, turns)
        if real > 0.0:
            seconds, now = real * self._flight.runs(self._flown), {}

            def speed_of(number, point):
                host = host_of(number)
                way = now[number] = (_moved(found[host], tumbling.shift(*turns[host], point))
                                     if host in turns else found[host])
                gone = [(a - b) / max(seconds, 1e-3) for a, b in zip(way, was.get(number, way))]
                fast = max(1.0, math.hypot(*gone) / FASTEST)
                return [value / fast for value in gone]
            self._swings.step(min(SWINGS_ON, seconds), speed_of,
                              self._flight.air(self._flown).push)
            self._swung = self._flown, now
        swung = self._swings.turns()
        if not swung:
            return things, turns
        things, turns = dict(things), dict(turns)
        for number, (spin, angle) in swung.items():
            host = turns.get(host_of(number))
            if host is not None:        # turned with its piece, and by itself as well
                things[number] = _moved(things.get(number, STILL),
                                        tumbling.shift(*host, spin.pivot))
                turned, angle = tumbling.both((spin, angle), host)
                spin = replace(turned, pivot=spin.pivot)
            turns[number] = spin, angle
        self._came_off = things
        return things, turns

    def _swayed(self, real, found, things, turns):
        """``_with_lamps`` by rust/crowd."""
        flight, wind = self._flight, None
        if real > 0.0:
            real, wind = real * flight.runs(self._flown), flight.air(self._flown).push
            self._swung = self._flown, {}
        swung = self._sways.step(real, found, turns, wind)
        if swung:
            things, turns = dict(things), dict(turns)
            for number, (way, spin, angle) in swung.items():
                if way != STILL:
                    things[number] = _moved(things.get(number, STILL), way)
                turns[number] = spin, angle
            self._came_off = things
        return things, turns

    @property
    def stands(self):
        """Like ``version``, but the same while only what has ``turns`` moves."""
        return self.version - self._drifts

    def _things_off(self):
        """How far each small thing is off its piece now."""
        share = _started(self.amount, 0.0)
        found = {thing: tuple(value * share for value in way)
                 for thing, way in self._off.items()} or self._front_things()
        if self._turn < 1.0:
            turned, old = _ease(self._turn), self._left[2]
            found = {thing: _between(old.get(thing, STILL), found.get(thing, STILL), turned)
                     for thing in {*old, *found}}
        self._came_off = found
        hand = {number: way for number, way in self._by_hand.items()
                if number >= len(self.offsets)}
        if hand:
            share, found = _ease(self._hand_share), dict(found)
            for thing, way in hand.items():
                found[thing] = _moved(found.get(thing, STILL), (value * share for value in way))
        return found

    def carry(self, key, point, placement=None, rises=False):
        """How far what stands at *point* goes along with the piece it stands
        on. *key* names it: it stays with that piece while it moves about.
        *placement*: the placed part that carries it, when that is known;
        *rises*: see ``Split.piece_at``."""
        if key not in self._carriers:
            piece = self._carriers[key] = self.split.piece_at(point, placement, rises)
            self._stands_on[key] = self._thing_around(piece, point)
        piece, thing = self._carriers[key], self._stands_on[key]
        if self.shards is not None and piece in self.shards.poses:
            return self.shards.carry(piece, point)
        way = _moved(self.offsets[piece], self.things_moved.get(thing, STILL))
        return _moved(way, self.turned(thing, point, piece)) if self.turns else way

    def _thing_around(self, piece, point):
        """The smallest small thing on *piece* that *point* is in, like the lamp of a light;
        None without one."""
        near = SHORT * self._home.diagonal
        around = [thing for thing in self.plans[LAYERS].fronts.things
                  if self.split.piece_with(thing) == piece
                  and self.split.things.box_of(thing).distance(point) <= near]
        return min(around, key=lambda thing: self.split.things.box_of(thing).diagonal,
                   default=None)

    def hang(self, model, records):
        """Give each of *records*, (key for ``carry``, record, its JointSeat), to what its
        joint moves in *model*; the others go with what is near."""
        for key, (piece, thing) in joint_carriers.of(model, self.split, records).items():
            self._carriers[key], self._stands_on[key] = piece, thing

    def place(self, records):
        """Find now on which pieces *records* stand, not in the first picture that opens."""
        for record in records:
            self.carry(record.get("_gate_key", id(record)), record["pos"], _carrier_of(record))

    def carried(self, records):
        """*records* (lights, effects) where their pieces are now, without those on
        a hidden one. In an effect a lamp gets dark as its piece fades (``shows``)."""
        flies = self._flight is not None
        if not (flies or self.hidden or self.things_moved or any(map(any, self.offsets))):
            return records
        found, breaks = [], getattr(self._flight, "bursts_at", None)
        joins = isinstance(self._flight, assembly.Assembly)
        for number, record in enumerate(records):
            key = record.get("_gate_key", id(record))
            offset = self.carry(key, record["pos"], _carrier_of(record))
            if self._carriers[key] in self.gone:
                continue
            copy = {**record, "pos": [a + b for a, b in zip(record["pos"], offset)]}
            copy.setdefault("_gate_key", key)
            turn = self._turn_of(key) if self.turns else None
            if turn is not None and ("aim" in record or record.get("type") == A_SPOT):
                aim = record.get("aim") or DOWN
                copy["aim"] = _moved(aim, tumbling.shift(*turn, _moved(turn[0].pivot, aim)))
            if flies:
                share = self.shows(key, record["pos"], offset)
                if breaks is not None and "type" in record:
                    share *= small_feedback.flicker(self.flown, breaks, number, self.game)
                elif joins and "type" in record:
                    share *= small_feedback.goes_on(
                        self.flown, self._flight.calm, number, self.game)
                if share <= 0.0:
                    copy["off"] = True
                elif share < 1.0:
                    copy["opacity"] = record.get("opacity", 1.0) * share
            found.append(copy)
        return found

    def ground_pose(self):
        """The 4x4 matrix, column by column, of how an effect moves the ground now, for what
        lies on it and is no piece, like a river of lava; None while it lies still."""
        uncut = getattr(self._flight, "uncut", None)
        if not uncut:
            return None
        piece = max(uncut, key=lambda number: self.split.boxes[number].diagonal)
        way, turn = self.offsets[piece], self.turns.get(piece)
        if not any(way) and turn is None:
            return None

        def goes(point):
            return _moved(_moved(point, way), tumbling.shift(*turn, point) if turn else STILL)
        rest = goes(STILL)
        found = []
        for axis in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)):
            found += [*(a - b for a, b in zip(goes(axis), rest)), 0.0]
        return [*found, *rest, 1.0]

    def _turn_of(self, key):
        """The (tumbling.Spin, angle) of what *key*, found by ``carry``, stands on, or None."""
        return self.turns.get(self._stands_on[key]) or self.turns.get(self._carriers[key])

    def shows(self, key, point, way):
        """How much there is, 0 to 1, of what stands at *point* and went *way* with its piece
        (``carry`` has found it for *key*) while an effect plays: it fades with the piece, and
        under the ``floor`` it is gone, as the walls are, but not what stands on the ground."""
        piece, floor = self._carriers[key], self.floor
        if (floor is not None and piece not in getattr(self._flight, "uncut", ())
                and any(way) and point[1] + way[1] < floor):
            return 0.0
        return 1.0 - self.faded[piece]

    def carry_effect(self, record, point):
        """``carry`` for the effect *record* that plays at *point*; None when it does
        not show: no smoke comes from a chimney that is hidden or faded."""
        way = self.carry(id(record), point, _carrier_of(record), rises=True)
        if self._flight is not None:
            return way if self.shows(id(record), point, way) > 0.0 else None
        return None if self.faded[self._carriers[id(record)]] >= FADED else way

    def thins(self, record):
        """How much of the effect *record* shows, 0 to 1, after ``carry_effect`` placed it:
        fire and smoke fade with what they come from. Of a building that is put together the
        chimneys and flames start with its lamps, when it stands."""
        if self._flight is None:
            return 1.0
        share = 1.0 - self.faded[self._carriers[id(record)]]
        if isinstance(self._flight, assembly.Assembly):
            if len(self._places) != len(self._carriers):
                self._places = {key: number for number, key in enumerate(self._carriers)}
            share *= small_feedback.goes_on(
                self.flown, self._flight.calm, self._places[id(record)], FIRE)
        return share

    def boxes(self):
        """The box of each piece where it is now."""
        return [box.at(offset) for box, offset in zip(self.split.boxes, self.offsets)]

    def reaches(self):
        """The same, each with all the small things that go with it."""
        return [box.at(offset) for box, offset in zip(self.split.reaches, self.offsets)]

    def arranged_boxes(self):
        """``reaches`` without what was moved by hand: the camera frames these. While
        something is alone, they are the box around that."""
        clouds = self._clouds()
        # Of what flew off a floor only the outermost count: large ones have hundreds.
        flying = self.way.fronts.ways if clouds and self._turn >= 1.0 else ()
        found = clouds + [box.at(offset) for piece, (box, offset) in enumerate(
            zip(self.split.reaches, self._arranged)) if piece not in flying]
        now, before = self._looks_at, self._looked_at
        if self._turn >= 1.0:
            return found if now is None else [now] * len(found)
        if now is before is None:
            return found
        share = _ease(self._turn)
        return [Box(_between((before or box).low, (now or box).low, share),
                    _between((before or box).high, (now or box).high, share)) for box in found]

    def box_of(self, part, unit=None, offsets=None):
        """The box of the walls of a part or unit where it is now, or with
        *offsets*, without the small things that go with it, like a line of
        flags. Where its pieces went different ways, that around all of them."""
        group = self.way.group
        offsets = self.offsets if offsets is None else offsets
        units = range(len(group.units[part])) if unit is None else (unit,)
        found = []
        for number in units:
            pieces = self._staying(group.units[part][number])
            ways = {offsets[piece] for piece in pieces}
            if len(ways) == 1:
                found.append(group.boxes[part][number].at(ways.pop()))
            else:
                found += [self.split.boxes[piece].at(offsets[piece]) for piece in pieces]
        return box_around(found)

    def named_boxes(self):
        """``((part, unit), its box)``, the largest first once all have arrived;
        the unit is None for a whole part, which is named unless one looks at
        what is in it, it is the only building there, or it is the largest one and
        its pieces go apart too."""
        if self.shown_things:
            return [((self.part, self.unit), self.box_named((self.part, self.unit)))]
        goal = self.goal()
        found = [(key, self.box_of(*key), round(self.box_of(*key, goal).diagonal, ALIKE))
                 for key in self.named_keys()]
        return [(key, box) for key, box, _size in sorted(found, key=lambda item: -item[2])]

    def named_keys(self):
        """The (part, unit) of ``named_boxes`` in the order of their numbers."""
        if self.shown_things:
            return [(self.part, self.unit)]
        found, units = [], self.way.group.units
        opened = (self.way.largest if self.part is None and self.way.pieces_move
                  and self.target > self.way.parts_apart else None)
        for part, own in enumerate(units):
            if self.part not in (None, part) or self.is_hidden(self.pieces_of(part)):
                continue
            only = len(units) - len(self.way.group.ground) == 1
            inside = len(own) > 1 and (
                part == self.part or only or part == opened
                or self.way.beside and self.target > 0.0)
            for number in range(len(own)) if inside else (None,):
                if (self.unit in (None, number) or not inside) and not (
                        inside and self.is_hidden(own[number])):
                    found.append((part, number))
        return found

    def box_named(self, key, offsets=None):
        """The box that the name of (part, unit) *key* belongs to: ``box_of``, or that
        of the small thing that is alone."""
        if self.shown_things:
            return box_around(self.thing_box(thing) for thing in self.shown_things)
        return self.box_of(*key, offsets)

    def reach_named(self, key, offsets):
        """``box_named`` with all the small things that go with it: a name covers none."""
        if self.shown_things:
            return self.box_named(key)
        return box_around(self.split.reaches[piece].at(offsets[piece])
                          for piece in self._staying(self.pieces_of(*key)))

    def _staying(self, pieces):
        """Those of *pieces* that do not burst off their floor, all if every one does."""
        return [piece for piece in pieces if piece not in self.way.fronts.ways] or pieces

    def guides(self, named=None):
        """``(from, to)`` lines that show where each part and unit came from. A
        piece that is alone stays where it is. Of more than MOST_LINES only those of
        the *named* (part, unit), None for all: fifty side by side show nothing."""
        if self.piece is not None:
            return []
        if self.way.floors:
            return self._between_floors()
        lines, chosen, shortest = [], [], SHORT * self._home.diagonal
        for part, units in enumerate(self.way.group.units):
            if self.part not in (None, part):
                continue
            if self.part is not None and (self.unit is not None or len(units) == 1):
                units = [[piece] for piece in units[self.unit or 0]]
            heads = [max(unit, key=lambda piece: self.split.boxes[piece].diagonal)
                     for unit in units]
            largest = max(heads, key=lambda piece: self.split.boxes[piece].diagonal)
            stays = min(heads, key=lambda piece: math.hypot(*self._inner_way(piece)))
            for number, piece in enumerate(heads):
                if piece in self.hidden:
                    continue
                middle = self.split.boxes[piece].middle
                start = STILL if piece == stays or self.way.beside else self.offsets[stays]
                if math.dist(start, self.offsets[piece]) > shortest:
                    lines.append((_moved(middle, start), _moved(middle, self.offsets[piece])))
                    if named is None or (part, number) in named or (
                            piece == largest and (part, None) in named):
                        chosen.append(lines[-1])
        return lines if len(lines) <= MOST_LINES else chosen

    def _between_floors(self):
        """The dashes from floor to floor of each building that is shown."""
        if self.unit is not None:
            return []
        found = []
        for part, units in enumerate(self.way.group.units):
            if len(units) > 1 and self.part in (None, part):
                floors = [self.box_of(part, number) for number, own in enumerate(units)
                          if not self.is_hidden(own)]
                found += plumb_lines.of(floors, self._home.diagonal)
        return found

    def _inner_way(self, piece):
        return self.way.inside[piece] if self.part is None else self._alone[piece][0]

    @property
    def looks_close(self):
        """How far the camera has come near to what is alone, 0 to 1."""
        now, before = (float(box is not None) for box in (self._looks_at, self._looked_at))
        return before + (now - before) * (_ease(self._turn) if self._turn < 1.0 else 1.0)

    @property
    def home_middle(self):
        """The middle of the closed model's box."""
        return self._reach.middle

    def grown(self):
        """How far the open model reaches past the closed one, towards the low
        and the high end of each axis."""
        now = box_around(self.arranged_boxes())
        return (tuple(a - b for a, b in zip(now.low, self._reach.low)),
                tuple(a - b for a, b in zip(now.high, self._reach.high)))
