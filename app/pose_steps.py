"""People worked out ten times a second, the pictures in between drawn from that.

Both games step what plays at a building every tenth of a second of game time and look one
step ahead (Anno 117 0x143720020, Anno 1800 0x140d55c80); for a picture between two steps
the receiver goes straight from one place to the next (117 command 0x8d, 0x1422cc570; 1800
command 0x57, 0x141c55780). Here the graphics card does that (gl_pose).

What differs is the viewer's own. Each figure has its own moment within the tenth of a
second, so that no picture has to work out all of them. The step also holds how far its
clips are. Where two steps are not a straight line apart (another clip, the clip's start
again, somebody comes or goes, a quick turn), and for what keeps a state from picture to
picture (springs, colours, sizes), the figure is worked out for every picture. Who walks
straight on or stands, as his timeline tells, needs no step before that ends. Who has no
timeline stands and plays his clips: he needs none while one clip runs evenly.

A figure is a skeleton with all that hangs on it.
"""
from __future__ import annotations

import heapq
import math
from array import array

import figure_steps
from pose_tables import MATRIX_FLOATS, Frame
from rdm_skin import IDENTITY

STEP = 0.1                  # seconds of the animation between two steps, as in both games
LONG_STEP = 0.4             # and for who goes straight on, while the camera moves: people's
# sizes follow it. Else each such step may be twice as long as the last one, up to
LONGEST_STEP = 2.0
RESTS = 0.5                 # seconds after which a camera that has not moved rests
EARLY = 0.001               # how long before a change such a step ends
# The viewer's own limits of what counts as a straight line within one step.
TURN = 0.35                 # how much a number of the turn may change (20 degrees)
WAY = 1.5                   # metres
RUSH = 3.0                  # how many times faster than the clock a clip may run
EVEN = 0.002                # seconds that a clip may be off the clock in such a step
JUMP = 0.0001               # seconds before and after a clip begins again
WAITS = 1.0                 # and so long nobody is asked again who did not run on evenly
LONGEST = 0.5               # after a longer pause between two pictures all start anew
LIMITS = (STEP, LONG_STEP, LONGEST_STEP, RESTS, EARLY, TURN, WAY, RUSH, EVEN, JUMP, WAITS)
_BEGAN, _RATE = 7, 11       # in the bottom row of a first placement (gl_pose)


class Unit:
    """One figure: its *parts*, the numbers of what is *loose* behind the parts, and the
    records of the model that move them."""

    __slots__ = ("parts", "loose", "actors", "walkers", "steady", "fades", "gated",
                 "share", "due", "next", "ahead", "waits",
                 "jumps", "held", "lag", "sized", "long",
                 "swings")

    def __init__(self, parts, loose, rigid):
        self.parts, self.loose = parts, loose
        self.steady = all(map(steady, rigid.values()))
        self.gated = any(gates for _chain, _mirrored, gates, _follower in rigid.values())
        # The slots whose gates fade: how far they are belongs to one moment.
        self.fades = [slot for slot, entry in rigid.items()
                      if any(gate.get("fade") for gate in entry[2])]
        self.ahead = ()         # what Fades were at the next step
        self.actors, self.walkers = [], []
        self.share = 1.0
        self.due = 0.0          # when its next step begins
        self.next = None        # the Rows of that moment
        self.sized = False      # whether his size follows the camera
        self.swings = False     # whether a clip moves a placement: no straight line for long
        self.long = LONG_STEP   # how long his next step may be if he goes straight on
        self.held = None        # the second at which he was stopped (PoseSteps.hold)
        self.lag = 0.0          # the seconds he stood still so far: he is behind by them
        self.jumps = False      # whether something begins anew then: that is not how it goes on
        self.waits = 0.0        # from then on he may be asked for a long step without a timeline


    def own(self, seconds):
        """How far he himself is when the package is at *seconds*."""
        return (seconds if self.held is None else self.held) - self.lag


class Rows:
    """What the tables hold of one figure at one moment."""

    __slots__ = ("places", "clips")

    def __init__(self, places, clips):
        self.places = places    # [(number of the placement, matrix)]
        self.clips = clips      # [(part, mode, its layers)]


def steady(entry):
    """Whether the rigid slot *entry* (CompositeRig.rigid) stands still or is gone, and keeps
    nothing from picture to picture but how far it has faded."""
    chain, _mirrored, gates, _follower = entry
    return not chain and not any(
        gate.get("color") or gate.get("slice") is not None for gate in gates)


def units(tables, model):
    """The ``Unit``s of the package *model* with these *tables*."""
    skin = tables.skin
    above = {("part", part): carrier for part, carrier in skin.carriers()}
    above.update((("follower", slot), ("part", part))
                 for slot, (part, *_joint) in enumerate(skin.followers))
    above.update((("rigid", slot), ("follower", entry[3]))
                 for slot, entry in enumerate(skin.rigid) if entry[3] is not None)

    def top(name):
        seen = set()
        while name in above and name not in seen:
            seen.add(name)
            name = above[name]
        return min(seen) if name in seen else name

    groups = {}
    for part in range(len(skin.rigs)):
        groups.setdefault(top(("part", part)), ([], []))[0].append(part)
    for number in range(len(skin) - 1 - skin.rigid_base):
        groups.setdefault(top(tables.name(number)), ([], []))[1].append(number)
    rigid = len(skin.rigid)
    found = [Unit(parts, loose, {number: skin.rigid[number] for number in loose
                                 if number < rigid})
             for parts, loose in groups.values()]
    of_part = {part: unit for unit in found for part in unit.parts}
    of_loose = {number: unit for unit in found for number in unit.loose}
    for entry in getattr(model, "_feedback_parts", None) or ():
        if entry[0] in of_part:
            of_part[entry[0]].actors.append(entry)
    for entry in getattr(model, "_feedback_walkers", None) or ():
        of_loose[entry[0]].walkers.append(entry)
    carried = {part for part, _carrier in skin.carriers()}
    for at, unit in enumerate(found):
        unit.swings = not carried.isdisjoint(unit.parts) or any(
            number not in tables.hung
            and (number >= rigid or skin.rigid[number][3] is not None) for number in unit.loose)
        unit.sized = bool(unit.walkers) or any(
            entry[-1].get("size") is not None for entry in unit.actors)
        unit.share = 0.5 + 0.5 * (at + 1) / len(found)
    return found, of_part, of_loose


class PoseSteps:
    """The frames of one playing package. *tables*: its PoseTables."""

    def __init__(self, tables, model):
        self.tables, self.model = tables, model
        self.units, self._of_part, self._of_loose = units(tables, model)
        self._plain = figure_steps.taken(tables, model, self.units, LIMITS)
        self._kept = self._others()
        self._room = 1              # layers that each part has a place for
        self.stands = {}            # part -> the matrix that places it now or at its next step
        self.forget()

    def _others(self):
        """``[(number, unit)]`` of those whom the library does not work out."""
        plain = self._plain.numbers if self._plain is not None else ()
        return [(number, unit) for number, unit in enumerate(self.units) if number not in plain]

    def stand(self, part):
        """The matrix that places *part* now or at its next step, None: as it was built."""
        if self._plain is not None:
            known, matrix = self._plain.stand(part)
            if known:
                return matrix
        return self.stands.get(part)

    def plain_bone(self, slot, seconds):
        """The matrix of the bone *slot* of somebody whom the library works out, else None."""
        tables, plain = self.tables, self._plain
        if plain is None:
            return None
        if slot >= tables.skin.rigid_base:
            return plain.loose(slot - tables.skin.rigid_base, seconds)
        part, joint = tables.slots[slot * 4:slot * 4 + 2]
        return plain.bone(part, joint, seconds) if part in plain.parts else None

    def plain_bones(self, seconds):
        """slot -> ``plain_bone`` of all of them at once."""
        return self._plain.bones(self.tables, seconds) if self._plain is not None else {}

    def forget(self):
        """The next frame does not follow the last one."""
        self._now = None
        self._day = None
        self._eye, self._moved = None, -math.inf    # the camera, and when it moved last
        self._epoch = 0.0           # small numbers for the card's seconds
        self._order = []            # (due, number of the unit)
        self._each = set()          # the units worked out for every picture
        self._stop = set()          # the units that were held since the last picture
        self._seen = {}             # unit -> its Palette of this picture

    def hold(self, wanted):
        """Only the *wanted* units stand still from the next frame on; who is let go carries
        on from there, behind the others by the time he stood."""
        now, stop, go = self._now, set(), set()
        for number, unit in enumerate(self.units):
            if (unit in wanted) != (unit.held is not None):
                (stop if unit in wanted else go).add(number)
        if now is None or not (stop or go):
            return
        for number in stop:
            self.units[number].held = now
        for number in go:
            unit = self.units[number]
            unit.lag, unit.held = unit.lag + now - unit.held, None
            unit.due, unit.next, unit.waits, unit.jumps = now, None, 0.0, False
        if self._plain is not None:
            for number in (stop | go) & self._plain.numbers:
                self._plain.hold(number, self.units[number], now)
            stop, go = stop - self._plain.numbers, go - self._plain.numbers
        self._order = [entry for entry in self._order if entry[1] not in stop]
        self._order += [(now, number) for number in go if self.units[number].steady]
        heapq.heapify(self._order)
        self._each -= {self.units[number] for number in stop}
        self._each |= {self.units[number] for number in go}
        self._stop |= {self.units[number] for number in stop}

    def catch_up(self):
        """Nobody is held or behind any more; the next frame starts anew."""
        if any(unit.lag or unit.held is not None for unit in self.units):
            for unit in self.units:
                unit.lag, unit.held = 0.0, None
            if self._plain is not None:
                for number in self._plain.numbers:
                    self._plain.hold(number, self.units[number])
            self.forget()

    def frame(self, seconds, context, eye, day):
        """The ``Frame`` *seconds* into the package's animation, for the camera *eye* and
        the *day*'s share (GlbModel.step_feedback_actors)."""
        people = getattr(self.model, "people", None)
        self._world = context, eye, people.out(day) if people is not None else {}
        self._seen = {}
        if day != self._day:            # some go home, all in the same moment
            self._day = day
            self._shorten(seconds, True)
        if eye != self._eye:
            rested, self._eye = seconds - self._moved > RESTS, eye
            self._moved = seconds
            if rested and self._now is not None:
                self._shorten(seconds)
        if self._now is None or not 0.0 <= seconds - self._now <= LONGEST:
            self._start(seconds)
        else:
            self._go_on(seconds)
        self._now = seconds
        texels = self._first + self._second
        return Frame(texels, Now(self, seconds, self._world, self._seen),
                     len(self._first) // 4, seconds - self._epoch)

    def _shorten(self, seconds, everybody=False):
        """The camera moves again: whose size follows it is looked at soon, one after the other:
        all in one picture take long, and are due together again after each step."""
        if self._plain is not None:
            self._plain.shorten(seconds, everybody)
        self._order, apart = [], (LONG_STEP - STEP) / max(1, len(self.units))
        for number, unit in self._kept:
            if unit.steady and unit.held is None:
                if (unit.sized or everybody) and unit.due > seconds + LONG_STEP:
                    unit.due, unit.jumps = seconds + STEP + apart * (number + 1), True
                self._order.append((unit.due, number))
        heapq.heapify(self._order)

    def _start(self, seconds):
        self.forget()
        tables = self.tables
        self.model.skin.fades = {}
        self._epoch = seconds
        parts = len(tables.first_place)
        self._parts_at = tables.places * MATRIX_FLOATS
        self._layers_at = self._parts_at + parts * 4
        self._first = array("f", bytes(4 * (self._layers_at + parts * self._room * 4)))
        self._first[(tables.places - 1) * MATRIX_FLOATS:self._parts_at] = array("f", IDENTITY)
        self._second = array("f", self._first)
        if not self._put_plain(seconds, True):
            return self._start(seconds)
        for number, unit in self._kept:
            unit.next, unit.waits, unit.jumps = None, 0.0, False
            unit.due = seconds + STEP * (number + 1) / len(self.units)
            if unit.held is None:
                self._each.add(unit)
            if unit.steady and unit.held is None:
                self._order.append((unit.due, number))
            if not self._stand(unit, seconds):
                return self._start(seconds)     # there was too little room
        return None

    def _put_plain(self, seconds, anew):
        """Let the library put its figures into the tables; False when all must start again:
        with more room, or without it after an error."""
        if self._plain is None:
            return True
        context, eye, out = self._world
        night = (context or {}).get("night", False)
        try:
            room = self._plain.picture(seconds, anew, eye, self._moved, out, night, self)
        except figure_steps.NotPlain:
            self._plain = None
            self._kept = self._others()
            return False
        self._room = max(self._room, room)
        return not room

    def _go_on(self, seconds):
        if not self._put_plain(seconds, False):
            self._start(seconds)
            return
        order = self._order
        while order and order[0][0] <= seconds:
            number = heapq.heappop(order)[1]
            unit = self.units[number]
            self._each.discard(unit)
            begins, rows = unit.due, unit.next
            if rows is not None and not unit.jumps:
                self._put_fades(unit.ahead)
            else:
                begins, rows = seconds, self._rows(unit, seconds)[0]
            late = seconds - begins > STEP * 0.5
            goes_on = self._look_ahead(
                unit, rows, begins, seconds + STEP * unit.share if late else begins + STEP)
            heapq.heappush(order, (unit.due, number))
            if not goes_on:
                self._each.add(unit)
            elif not (self._write(self._first, rows)
                      and self._write(self._second, unit.next)):
                self._start(seconds)
                return
            else:
                self._time(rows, begins - self._epoch, 1.0 / (unit.due - begins))
        for unit in (*self._each, *self._stop):
            if not self._stand(unit, seconds):
                self._start(seconds)
                return
        self._stop.clear()

    def _look_ahead(self, unit, rows, begins, soon):
        """Work out the next step of *unit*, which shows *rows* when this one *begins*: at
        *soon*, or later if nothing changes until then. Whether it goes there straight."""
        known = self._fades(unit)
        ends, until, unit.jumps = [soon], begins, False
        lines = self._timelines(unit)
        if not unit.gated and (lines or not unit.swings):
            until = min((timeline.straight_until(unit.own(begins)) + unit.lag
                         if hasattr(timeline, "straight_until") else begins for timeline in lines),
                        default=math.inf if begins >= unit.waits else begins)
            long = LONG_STEP if unit.sized and begins - self._moved < RESTS else unit.long
            long = min(long, LONG_STEP) if unit.swings else long
            longer = min(until - EARLY, soon + (long - STEP) * unit.share)
            if longer > soon:
                ends.insert(0, longer)
        for end in ends:
            unit.due, unit.next = end, self._rows(unit, end)[0]
            goes_on = straight(rows, unit.next, end - begins)
            if goes_on and not lines and end > soon:
                goes_on = evenly(rows, unit.next, end - begins)
            if goes_on:
                if end > soon:
                    unit.long = min(LONGEST_STEP, 2.0 * long)
                break
            unit.long = LONG_STEP
            if not lines and end > soon:
                unit.waits = begins + WAITS
        if not goes_on and not unit.gated:
            goes_on = self._up_to_the_jump(unit, rows, begins, until)
        unit.ahead = self._fades(unit)
        self._put_fades(known)
        return goes_on

    def _up_to_the_jump(self, unit, rows, begins, until):
        """Shorten the next step of *unit*, which does not go there straight, to where a clip
        begins again or the timeline tells something new (*until*). Whether it is straight
        then; if not it stays as it was."""
        due, following = unit.due, unit.next
        jumps = [due - later for (_part, _mode, own), (_same, _as, then) in zip(
                     rows.clips, following.clips)
                 for (row, moment, _share), (then_row, later, _then_share) in zip(own, then)
                 if row == then_row and later < moment]
        if until < due:
            jumps.append(until)
        jumps = [at for at in jumps if at > begins + 4 * JUMP]
        if not jumps:
            return False
        at = min(jumps)
        before = self._rows(unit, at - JUMP)[0]
        if not straight(rows, before, at - begins):
            return False
        unit.due, unit.next, unit.jumps = at + JUMP, before, True
        return True

    @staticmethod
    def _timelines(unit):
        return [entry[1] for entry in (*unit.actors, *unit.walkers) if entry[1] is not None]

    def _fades(self, unit):
        """How far the gates of *unit* have faded, and when."""
        return [(run.share, run.share.share, run.share.last)
                for slot in unit.fades
                for run in self.tables.skin.gate_runs(slot) if run.share is not None]

    @staticmethod
    def _put_fades(known):
        for run, share, last in known:
            run.share, run.last = share, last

    def _stand(self, unit, seconds):
        """Work out *unit* for this picture alone; False without room."""
        rows, self._seen[unit] = self._rows(unit, seconds)
        if not self._write(self._first, rows):
            return False
        self._time(rows, 0.0, 0.0)
        return True

    def pose(self, unit, seconds, world):
        """The Palette of *unit* at any moment."""
        (context, eye, out), seconds = world, unit.own(seconds)
        animated = self.tables.animation.parts
        for entry in unit.walkers:
            self.model.step_walker(entry, seconds, eye, out)
        for entry in unit.actors:
            self.model.step_actor(entry, seconds, animated, eye, out)
        return self.tables.some(unit.parts, unit.loose, seconds, context)

    def _rows(self, unit, seconds):
        tables, skin = self.tables, self.model.skin
        palette = self.pose(unit, seconds, self._world)
        plays, stands, loose = palette.told()
        fades = skin.fades_now()
        places, clips = [], []
        for part in unit.parts:
            first = tables.first_place[part]
            opacity = skin.opacity_of_part(part) if fades else None
            self.stands[part] = stands[part][0]
            for number, stand in enumerate(stands[part], first):
                places.append((number, _faded(stand or IDENTITY, opacity)))
            clips.append((part, *tables.shown_layers(part, plays, stands[part])))
        for number in unit.loose:
            places.append((tables.part_places + number, _faded(
                loose[number], skin.opacity_behind(number) if fades else None)))
        return Rows(places, clips), palette

    def _write(self, table, rows):
        """Put *rows* into *table*; False when a part shows more clips than it has room for."""
        room = self._room
        for number, matrix in rows.places:
            at = number * MATRIX_FLOATS
            table[at:at + MATRIX_FLOATS] = array("f", matrix)
        for part, mode, layers in rows.clips:
            if len(layers) > room:
                self._room = len(layers)
                return False
            first = self._layers_at + part * room * 4
            at = self._parts_at + part * 4
            table[at:at + 4] = array("f", (first // 4, len(layers), mode, 0.0))
            for layer in layers:
                table[first:first + 4] = array("f", (*layer, 0.0))
                first += 4
        return True

    def _time(self, rows, began, rate):
        for number, _matrix in rows.places:
            self._first[number * MATRIX_FLOATS + _BEGAN] = began
            self._first[number * MATRIX_FLOATS + _RATE] = rate

    def unit_of(self, slot):
        """The Unit that the bone *slot* belongs to, None for the static one."""
        base = self.tables.skin.rigid_base
        return (self._of_loose.get(slot - base) if slot >= base
                else self._of_part[self.tables.slots[slot * 4]])


def _faded(matrix, opacity):
    """*matrix* with what *opacity* lacks to 1 in its bottom row."""
    return matrix if opacity is None else [*matrix[:3], 1.0 - opacity, *matrix[4:]]


def straight(rows, following, seconds):
    """Whether what lies between the Rows *rows* and those *seconds* later is a straight
    line, near enough."""
    for (_number, a), (_same, b) in zip(rows.places, following.places):
        if a is b or a == b:
            continue
        if not (any(a[:3]) and any(b[:3])):
            return False                        # comes or goes
        if any(abs(a[k] - b[k]) > TURN for k in (0, 1, 2, 4, 5, 6, 8, 9, 10)):
            return False
        if any(abs(a[k] - b[k]) > WAY for k in (12, 13, 14)):
            return False
    # A clip that begins again within a long step would show in what the clock passed.
    for (_part, mode, own), (_same, then_mode, then) in zip(rows.clips, following.clips):
        if mode != then_mode or len(own) != len(then):
            return False
        for (row, moment, _share), (then_row, later, _then_share) in zip(own, then):
            if row != then_row or not 0.0 <= later - moment <= RUSH * seconds:
                return False
    return True


def evenly(rows, following, seconds):
    """Whether each figure of *rows* plays one clip that runs with the clock, or none, until the
    Rows *following*, *seconds* later: then nothing else happened in between."""
    return all(len(own) <= 1 and all(
        abs(later - moment - seconds) <= EVEN
        for (_row, moment, _share), (_same, later, _then) in zip(own, then))
        for (_part, _mode, own), (_as, _then_mode, then) in zip(rows.clips, following.clips))


class Now:
    """Reads like the pose_tables.Palette of the whole package, but works out a figure only
    when one of its bones is asked for."""

    def __init__(self, steps, seconds, world, seen):
        self._steps, self._seconds, self._world = steps, seconds, world
        self._seen = seen                       # Unit -> Palette

    def stand(self, part):
        """The matrix that places *part*, to a step exactly."""
        return self._steps.stand(part)

    def __len__(self):
        return len(self._steps.tables.skin)

    def __iter__(self):
        plain = self._steps.plain_bones(self._seconds)
        return (plain[slot] if slot in plain else self[slot] for slot in range(len(self)))

    def __getitem__(self, slot):
        if not 0 <= slot < len(self):
            raise IndexError(slot)
        unit = self._steps.unit_of(slot)
        if unit is None:
            return list(IDENTITY)
        plain = self._steps.plain_bone(slot, self._seconds)
        if plain is not None:
            return plain
        if unit not in self._seen:
            self._seen[unit] = self._steps.pose(unit, self._seconds, self._world)
        return self._seen[unit][slot]
