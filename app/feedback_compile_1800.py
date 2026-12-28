"""One pass of an Anno 1800 feedback loop, compiled as the engine does it.

An .fc loop is a list of elements (walk, play, wait, turn, show ...). At every
start and repeat of a loop the engine turns it into timed movement pieces and
events (0x144032940, container 0x14402dfa0), rolling its dice again each time.
An element that cannot run aborts the whole loop. Times are milliseconds from
the start of the pass.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field

import feedback_actors as fc
from feedback_motion import MOVE, Piece

PLAY, SHOW, SCALE, LOCK = "play", "show", "scale", "lock"


class Aborted(Exception):
    """The element cannot run; the engine drops the whole loop."""


@dataclass
class Pass:
    """A compiled loop pass."""
    pieces: list = field(default_factory=list)
    events: list = field(default_factory=list)     # (ms, kind, values)
    barriers: list = field(default_factory=list)   # (ms, id, shifts the clip)
    ms: int = 0


class Compiler:
    """Compiles the loops of one actor.

    *actor* gives what the engine asks the actor for: ``sequence_ms(sequence)`` in
    milliseconds (0 when it lacks the sequence) and ``mover(factor, sequence,
    scale)``, its movement descriptor. ``position``, ``yaw``, ``scale`` and
    ``locked`` carry over from pass to pass.

    feedback_compile_117 builds on this class: it replaces every rule that
    Anno117.exe does differently.
    """

    # What the constructors set where a file leaves the tag out.
    SPLINE_FROM_HERE = False        # MoveToSplineStart
    RANDOM_DIRECTION = True         # UseRandomDirection
    ACTIONS = {}                    # element type -> method, filled below

    def __init__(self, document, actor, planner, dice, position, yaw):
        self.document, self.actor = document, actor
        self.planner, self.dice = planner, dice
        self.constants = planner.c
        self.position, self.yaw = position, yaw
        self.scale = 1.0
        self.locked = False
        self.done = Pass()

    def compile(self, loop, show=None):
        """The Pass of *loop*, or None when the engine aborts it.

        *show*: the visibility a FadeVisibility state fades to first.
        """
        self.done = Pass()
        before = self.position, self.yaw
        try:
            if show is not None:
                self._show(show, 1, 0)
            self._run(loop.elements)
        except Aborted:
            self.position, self.yaw = before
            return None
        return self.done

    # -- the cursor --------------------------------------------------------
    def _add(self, pieces):
        for piece in pieces:
            if self.locked:
                piece = Piece(piece.kind, piece.ms, piece.start, piece.end, self.yaw,
                              0.0, piece.v0, piece.v1)
            self.done.pieces.append(piece)
            self.done.ms += piece.ms
        if pieces:
            self.position = pieces[-1].end
            self.yaw = self.done.pieces[-1].end_yaw

    def _stay(self, ms):
        if ms > 0:
            self._add([Piece(MOVE, ms, self.position, self.position, self.yaw)])

    def _event(self, kind, *values, offset=0):
        self.done.events.append((self.done.ms + offset, kind, values))

    # -- elements ----------------------------------------------------------
    def _run(self, elements):
        index = 0
        while index < len(elements):
            element = elements[index]
            if element.kind in (fc.ELEMENT_WALK, fc.ELEMENT_SPLINE):
                index = self._walk_run(elements, index)
                continue
            action = self.ACTIONS.get(element.kind)
            if action is None:
                raise Aborted(f"element type {element.kind} is not decoded")
            action(self, element)
            index += 1

    def _play(self, element):
        """BRDI::vfunc2 0x14402f570."""
        fields = element.fields
        sequence = whole(fields, "m_IdleSequenceID")
        self._event(PLAY, sequence, _flag(fields, "ResetStartTime", False))
        self._stay(self._play_ms(fields, sequence))

    def _play_listed(self, element):
        """BRDO::vfunc2 0x144030060: one of the list, always from its start."""
        listed = fc._numbers(element.fields.get("m_SequenceIds", ""))
        sequence = self._playable(listed)
        self._event(PLAY, sequence, True)
        self._stay(self._play_ms(element.fields, sequence))

    def _playable(self, listed):
        """A drawn id the actor has, else the next one it has."""
        if listed:
            first = self.dice.below(len(listed))
            for step in range(len(listed)):
                sequence = listed[(first + step) % len(listed)]
                if self.actor.sequence_ms(sequence) > 0:
                    return sequence
        raise Aborted("no listed sequence can play")

    def _play_ms(self, fields, sequence):
        low = whole(fields, "MinPlayTime")
        if low > 0:
            return self.dice.between(low, whole(fields, "MaxPlayTime"))
        low = whole(fields, "MinPlayCount", 1)
        if low > 0:
            return self.actor.sequence_ms(sequence) * self.dice.between(
                low, whole(fields, "MaxPlayCount"))
        return 0

    def _wait(self, element):
        """BRDJ::vfunc2 0x144031b90."""
        low = whole(element.fields, "MinTime")
        if low < 0:
            raise Aborted("negative wait")
        self._stay(self.dice.between(low, whole(element.fields, "MaxTime")))

    def _branch(self, element):
        """BRDG::vfunc2 0x14402dca0: a fresh roll for each entry in turn."""
        sure = self.constants.sure_percent
        for percent, elements in element.branches:
            if percent >= sure or self.dice.below(sure) < percent:
                self._run(elements)
                return

    def _container(self, element):
        self._run(element.elements)

    def _show_element(self, element):
        fields = element.fields
        self._show(_flag(fields, "ShowObject", True), whole(fields, "FadingMode", 1),
                   whole(fields, "TimeOffset"))

    def _show(self, visible, mode, offset):
        """BRDM::vfunc2 0x144032270: only mode 2 waits for the fade."""
        self._event(SHOW, visible, mode != 0, offset=offset)
        self._stay(self.constants.show_wait_ms if mode == 2 else self.constants.event_ms)

    def _barrier(self, element):
        """BRDN::vfunc2 0x14402d9c0."""
        offset = whole(element.fields, "TimeOffset")
        self.done.barriers.append((self.done.ms + offset,
                                   whole(element.fields, "BarrierId"), offset != 0))
        self._stay(self.constants.event_ms)

    def _lock(self, element):
        """BRDK::vfunc2 0x14402f810: walks keep the present facing."""
        self.locked = _flag(element.fields, "LockDirection", True)
        self._event(LOCK, self.locked)
        self._stay(self.constants.event_ms)

    def _scale(self, element):
        """BRDL::vfunc2 0x1440311d0."""
        low = number(element.fields, "m_MinScaleFactor", 1.0)
        high = number(element.fields, "m_MaxScaleFactor", 1.0)
        if low <= 0.0:
            raise Aborted("scale is not positive")
        self.scale = low + self.dice.share() * (high - low) if high > low else low
        self._event(SCALE, self.scale)
        self._stay(self.constants.event_ms)

    def _turn(self, element):
        """BRDQ::vfunc2 0x144031da0."""
        fields = element.fields
        if whole(fields, "TurnToDummyId"):
            dummy = self.document.dummies.get(fields.get("TurnToDummy", ""))
            to = dummy.position if dummy else (0.0, 0.0, 0.0)
            target = math.atan2(to[2] - self.position[2], to[0] - self.position[0])
        else:
            target = self.yaw + number(fields, "TurnAngleF", 0.0)
        sequence = whole(fields, "TurnSequence")
        mover = self.actor.mover(0.0, sequence, self.scale)
        self._event(PLAY, sequence, False)
        self._add([self._turned(target, mover)])

    def _turned(self, target, mover):
        if mover is None or mover.turn_speed <= 0.0:
            raise Aborted("the actor cannot turn")
        return self.planner.turn(self.position, self.yaw, target, mover.turn_speed)

    def _centre(self, fields):
        """The centre dummy's position and the radius of types 11 and 13."""
        dummy = self.document.dummies.get(fields.get("CenterDummy", ""))
        radius = number(fields, "RandomRadiusF", 0.0)
        if dummy is None or radius <= 0.0:
            raise Aborted("no centre dummy or radius")
        return dummy.position, radius

    def _random_walk(self, element):
        """BRDR::vfunc2 0x14402ef70: to a point anywhere in the circle."""
        fields = element.fields
        centre, radius = self._centre(fields)
        start = (self.position if _flag(fields, "WalkFromCurrentPosition", True) else centre)
        angle = self.dice.share() * self.constants.two_pi
        reach = self.dice.share() * radius
        target = (centre[0] + math.cos(angle) * reach, centre[1],
                  centre[2] + math.sin(angle) * reach)
        facing = (number(fields, "TargetDirectionF", 0.0)
                  if _flag(fields, "UseTargetDirection", False) else None)
        self._walk([start, target], *self._gait(element), facing, 0.0, 0.0)

    def _random_place(self, element):
        """BRDP::vfunc2 0x144031740: put at a point of the square, no walk."""
        fields = element.fields
        centre, radius = self._centre(fields)
        x, z = ((self.dice.share() * 2.0 - 1.0) * radius for _ in range(2))
        yaw = ((self.dice.share() - 0.5) * self.constants.two_pi
               if _flag(fields, "UseRandomDirection", self.RANDOM_DIRECTION)
               else number(fields, "RotationY", 0.0))
        point = (centre[0] + x, centre[1], centre[2] + z)
        self._add([Piece(MOVE, self.constants.event_ms, point, point, yaw)])

    # -- walks -------------------------------------------------------------
    def _joins(self, first, other):
        """BRDD/BRDH::vfunc8: *other* continues the path *first* starts."""
        return (other.kind in (fc.ELEMENT_WALK, fc.ELEMENT_SPLINE) and self._from_current(first)
                and self._gait(first) == self._gait(other))

    def _from_current(self, element):
        if element.kind == fc.ELEMENT_SPLINE:
            return _flag(element.fields, "MoveToSplineStart", self.SPLINE_FROM_HERE)
        return _flag(element.fields, "WalkFromCurrentPosition", True)

    def _gait(self, element):
        """(WalkSequence, speed factor); types 11 and 15 name it SpeedFactor."""
        fields = element.fields
        return (whole(fields, "WalkSequence"),
                number(fields, "SpeedFactorF", number(fields, "SpeedFactor", 0.0)))

    def _target(self, fields):
        """The dummy a walk goes to, or None."""
        return self.document.dummies.get(fields.get("TargetDummy", ""))

    def _walk_run(self, elements, index):
        """BRDD::vfunc1 0x14402fc50: walks that follow on are one path."""
        first = elements[index]
        end = index + 1
        while end < len(elements) and self._joins(first, elements[end]):
            end += 1
        # The walk does not brake when the repeated loop walks straight on.
        rolls_on = end == len(elements) and self._joins(first, elements[0])
        points = []
        for element in elements[index:end]:
            self._way_points(element, element is first, points)
        if len(points) < 2:
            raise Aborted("a walk needs two points")
        yaw = self.yaw
        if first.kind == fc.ELEMENT_SPLINE and not self._from_current(first):
            yaw = _heading(points[0], points[1])
        last = elements[end - 1]
        facing = None
        if last.kind == fc.ELEMENT_WALK and _flag(last.fields, "UseTargetDummyDirection", True):
            dummy = self._target(last.fields)
            facing = dummy.rotation_y if dummy else 0.0
        self._walk(points, *self._gait(first), facing, None, None if rolls_on else 0.0, yaw)
        return end

    def _way_points(self, element, leads, points):
        fields = element.fields
        if element.kind == fc.ELEMENT_SPLINE:
            if leads and self._from_current(element):
                points.append(self.position)
            points.extend(self._spline_points(fields))
            return
        if leads:
            if self._from_current(element):
                points.append(self.position)
            else:
                self._dummy_point(self.document.dummies.get(fields.get("StartDummy", "")), points)
        self._dummy_point(self._target(fields), points)

    @staticmethod
    def _dummy_point(dummy, points):
        if dummy is not None:
            points.append(dummy.position)

    def _spline_points(self, fields):
        spline = self.document.splines.get(fields.get("SplineName", ""))
        points = [tuple(point) for point in spline.points] if spline else []
        return points[::-1] if _flag(fields, "FollowBackwards", False) else points

    def _walk(self, points, sequence, factor, facing, start_speed, end_speed, yaw=None):
        """Plan and add a walk; a speed of None is the actor's full speed."""
        mover = self.actor.mover(factor, sequence, self.scale)
        if mover is None:
            raise Aborted("the actor has no movement values")
        self._event(PLAY, sequence, True)
        if facing is None:
            # The heading of the last raw leg: where the planner drops a
            # point, the actor turns on the spot at the end (0x141c18a10).
            facing = _heading(points[-2], points[-1]) % self.constants.two_pi
        pieces = self.planner.plan(
            points, self.yaw if yaw is None else yaw, facing,
            mover.speed if start_speed is None else start_speed,
            mover.speed if end_speed is None else end_speed, mover)
        self._add(pieces or [])

    def _spline_stops(self, element):
        """BRCW::vfunc2 0x144030370: a spline with a scene at each stop."""
        fields = element.fields
        spline = self.document.splines.get(fields.get("SplineName", ""))
        points = self._spline_points(fields)
        if len(points) < 2:
            raise Aborted("no spline points")
        listed = fc._numbers(fields.get("SequenceIds", ""))
        keeps_yaw = _flag(fields, "MoveToSplineStart", False)
        at = 0
        for stop in [*self._stops(fields, spline, len(points)), None]:
            to = len(points) - 1 if stop is None else stop
            section = points[at:to + 1]
            if len(section) > 1:
                yaw = self.yaw if keeps_yaw else _heading(section[0], section[1])
                self._walk(section, *self._gait(element), None, 0.0, 0.0, yaw)
                at = to
            if stop is not None:
                sequence = self._playable(listed)
                self._event(PLAY, sequence, True)
                self._stay(self.actor.sequence_ms(sequence))

    def _stops(self, fields, spline, count):
        """Point indices of the stops (0x144031010), in walking order."""
        stops = fc._numbers(fields.get("StopIndices", ""))
        if not stops:
            stops = list(range(spline.control_count or count))
            while len(stops) > max(whole(fields, "RandomStops"), 0):
                del stops[self.dice.below(len(stops))]
        mapping = spline.mapping
        return [mapping[stop] if stop < len(mapping) else stop
                for stop in stops if (mapping[stop] if stop < len(mapping) else stop) < count]


Compiler.ACTIONS = {
    fc.ELEMENT_IDLE: Compiler._play, fc.ELEMENT_PLAY: Compiler._play_listed,
    fc.ELEMENT_WAIT: Compiler._wait, fc.ELEMENT_BRANCH: Compiler._branch,
    fc.ELEMENT_CONTAINER: Compiler._container, fc.ELEMENT_SHOW: Compiler._show_element,
    fc.ELEMENT_BARRIER: Compiler._barrier, fc.ELEMENT_LOCK_DIRECTION: Compiler._lock,
    fc.ELEMENT_SCALE: Compiler._scale, fc.ELEMENT_TURN: Compiler._turn,
    fc.ELEMENT_RANDOM_WALK: Compiler._random_walk, fc.ELEMENT_WANDER: Compiler._random_place,
    fc.ELEMENT_SPLINE_STOPS: Compiler._spline_stops,
}


def barrier_ids(elements):
    """Every barrier id in *elements*, branches included (0x144033350)."""
    for element in elements:
        if element.kind == fc.ELEMENT_BARRIER:
            yield whole(element.fields, "BarrierId")
        yield from barrier_ids(element.elements)
        for _percent, branch in element.branches:
            yield from barrier_ids(branch)


def _heading(start, end):
    return math.atan2(end[2] - start[2], end[0] - start[0])


def _flag(fields, name, default):
    text = fields.get(name, "")
    return default if not text else text not in ("0", "false", "False")


def whole(fields, name, default=0):
    """The field *name* as a whole number, *default* when it is left out."""
    text = fields.get(name, "")
    try:
        return int(text)
    except ValueError:
        return int(float(text)) if text else default


def number(fields, name, default):
    """The field *name* as a number, *default* when it is left out."""
    text = fields.get(name, "")
    return float(text) if text else default
