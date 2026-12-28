"""Nobody walks in the air: who is off the ground in an effect of the Show menu stands still.

One clock plays all people. An effect only moves the pieces they are, or the floor they stand
on, so without this they would walk on while they fly. Here is found who that is at the
moment; pose_steps holds their own time and lets it go on from there when they are back.
"""
from __future__ import annotations

import math

import moving_pieces
import riders
from exploded_layout import box_around
from shared_geometry import corner_skins

LIFTED = 0.1            # of his own height: from so far off his place somebody is in the air
TILTED = 0.05           # and so far his floor may lean, in radians


class HeldPeople:
    """The people of one *split* (model_parts.Split) of *model*. *people*: the numbers of the
    pieces that are one of them; those of a crowd are the split's own."""

    def __init__(self, split, model, people):
        self._split, self._model = split, model
        boxes = split.boxes
        on = riders.carriers(boxes, people, box_around(boxes).diagonal)
        self._stands = [(person, on.get(person), boxes[person]) for person in people
                        if person < len(boxes)]
        self._stands += [(thing, split.piece_with(thing), split.things.box_of(thing))
                         for thing in split.crowd]
        self._told = None           # they, as moving_pieces hands them to rust/crowd
        self._bones = {}            # number of a person -> one bone of each of his parts

    def off(self, offsets, things, turns):
        """The numbers of those who are off their place: *offsets* of the pieces, *things*
        those of the small things on them, *turns* of both (Explosion)."""
        found, floors = set(), {}
        for number, floor, box in self._stands:
            far = LIFTED * (box.high[1] - box.low[1])
            if floor is not None and floor not in floors:
                floors[floor] = math.hypot(*offsets[floor]), _leans(turns, floor)
            way, leans = floors.get(floor, (0.0, False))
            own = offsets[number] if number < len(offsets) else things.get(number)
            if (leans or way > far or _leans(turns, number)
                    or own is not None and math.hypot(*own) > far):
                found.add(number)
        return found

    def off_in(self, explosion):
        """``off`` in the *explosion* now, by rust/crowd while that moves it."""
        if getattr(explosion, "in_rust", None) is None:
            return self.off(explosion.offsets, explosion.things_moved, explosion.turns)
        if self._told is None:
            self._told = moving_pieces.walkers([
                (number, floor, LIFTED * (box.high[1] - box.low[1]))
                for number, floor, box in self._stands])
        flies = explosion.walkers_off(self._told)
        return {own[0] for own, off in zip(self._stands, flies) if off}

    def units(self, numbers, unit_of):
        """The pose_steps.Units of the people *numbers*; *unit_of*: that of a bone."""
        found = {unit_of(bone) for number in numbers for bone in self._bones_of(number)}
        found.discard(None)
        return found

    def _bones_of(self, number):
        if number not in self._bones:
            split = self._split
            triangles = (split.triangles_by_piece.get(number, ())
                         if number < len(split.boxes) else split.things.triangles_of(number))
            bones, before = set(), None
            for triangle in triangles:
                if before is None or triangle != before + 1:    # a run is of one part
                    for joints, weights in corner_skins(
                            self._model.vertex_skin, triangle * 3, triangle * 3 + 1):
                        bones.update(joint for joint, weight in zip(joints, weights) if weight)
                before = triangle
            self._bones[number] = bones
        return self._bones[number]


def _leans(turns, number):
    return number in turns and abs(turns[number][1]) > TILTED


class Holding:
    """Tells the poses of a viewer from frame to frame who stands still."""

    def __init__(self):
        self._flight = self._people = None
        self._off, self._units = frozenset(), frozenset()
        self._behind = False        # whether anybody has stood still since the view opened

    def step(self, explosion, steps, model, plays, people_among):
        """*steps*: the pose_steps.PoseSteps of *model*, None without; *plays*: whether the
        clock runs: without it the poses are exact and nobody is behind the others;
        *people_among*: see exploded_labels."""
        if steps is None:
            return
        if explosion is None or not plays:
            if self._behind:
                steps.catch_up()
            self.__init__()
            return
        if explosion.flight is None:
            if self._flight is not None:
                steps.hold(())
            self._flight = self._people = None
            return
        if self._flight is not explosion.flight:
            self._flight = explosion.flight
            self._off, self._units = frozenset(), frozenset()
            self._people = HeldPeople(explosion.split, model, people_among(
                range(len(explosion.split.boxes))))
        off = self._people.off_in(explosion)
        if off != self._off:
            self._off, self._units = off, self._people.units(off, steps.unit_of)
        self._behind = self._behind or bool(self._units)
        steps.hold(self._units)     # each time: right after a new start he takes nobody
