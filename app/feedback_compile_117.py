"""One pass of an Anno 117 feedback loop, compiled as that engine does it.

Every element was traced in Anno117.exe (compile 0x144575910, containers
0x144570120). Where its rule turned out to be the one of Anno 1800 the shared
Compiler does the work; this module holds what 117 does its own way:

- a random sequence (type 12) names a sequence event, never a list of numbers;
- a walk may go to a random dummy of a group (0x144570e20);
- other values for tags a file leaves out;
- an actor without movement values snaps round instead of ending the loop.

Type 15 (a spline with stops) is in no shipped 117 file and not built.
"""
from __future__ import annotations

import feedback_actors as fc
from feedback_compile_1800 import Aborted, Compiler as SharedCompiler, PLAY, number, whole
from feedback_motion import TURN, Piece


class Compiler(SharedCompiler):
    SPLINE_FROM_HERE = True         # MoveToSplineStart left out
    RANDOM_DIRECTION = False        # UseRandomDirection left out (0x14456825a db)
    ACTIONS = {kind: action for kind, action in SharedCompiler.ACTIONS.items()
               if kind != fc.ELEMENT_SPLINE_STOPS}

    def _play_event(self, element):
        """0x1445726b0: SequenceEventID; m_SequenceIds is never looked at."""
        sequence = self._chosen(self.actor.event(whole(element.fields, "SequenceEventID", -1)))
        self._event(PLAY, sequence, True)
        self._stay(self._play_ms(element.fields, sequence))

    ACTIONS[fc.ELEMENT_PLAY] = _play_event

    def _chosen(self, event):
        """0x144975b50: by Probability among the ones the actor has, else the
        event's default."""
        if event is None:
            raise Aborted("no such sequence event")
        owned = [(sequence, weight) for sequence, weight in event.choices
                 if self.actor.sequence_ms(sequence) > 0]
        drawn = self.dice.weighted([weight for _sequence, weight in owned]) if owned else None
        if drawn is not None:
            return owned[drawn][0]
        if event.default is not None and self.actor.sequence_ms(event.default) > 0:
            return event.default
        raise Aborted("the actor has no sequence of the event")

    def _target(self, fields):
        """0x144570e20: DummyGroup is a depth and that many child numbers; each
        call draws again, so the heading may come from another dummy."""
        way = fc._numbers(fields.get("DummyGroup", ""))
        if not way or way[0] == -1:
            return super()._target(fields)
        groups, dummies = self.document.groups, []
        for index in way[1:1 + max(way[0], 0)]:
            if not 0 <= index < len(groups):
                return None
            dummies, groups = groups[index]
        return dummies[self.dice.below(len(dummies))] if dummies else None

    def _gait(self, element):
        fields = element.fields
        sequence = whole(fields, "WalkSequence")
        if element.kind == fc.ELEMENT_RANDOM_WALK:
            return sequence, number(fields, "SpeedFactor", self.constants.random_walk_factor)
        old = number(fields, "SpeedFactor", 0.0) * self.constants.old_speed_share
        return sequence, number(fields, "SpeedFactorF", old)

    def _turned(self, target, mover):
        if mover.turn_speed > 0.0:
            return super()._turned(target, mover)
        return Piece(TURN, self.constants.event_ms, self.position, self.position, self.yaw,
                     self.planner.short_angle(target - self.yaw))
