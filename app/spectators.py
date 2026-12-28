"""The people of a building that is full of them: what each goes with in the exploded view.

A figure is in the model once and drawn at many places, all over the stands. Everybody goes
with the piece under their own feet, and so do the horses and carts of a parade. The nearest
box, which is enough for a lamp, does not tell: the pieces of a large building lie in each
other's boxes. A few people are parts like any other. The number below is the viewer's
choice, not a game rule.
"""
from __future__ import annotations

from itertools import islice

import model_triangles
import people_names
import standing_on
import timetables
from exploded_layout import Box, box_around

CROWD = 24              # people: more are a crowd


class Crowd:
    """The people of *model* where they are a crowd. *groups*: part -> its runs; *solid*: the
    parts that one can stand on, if they are no people; *posed*: where all is now
    (model_parts._Posed). *figures*: part of people -> the box of each figure."""

    def __init__(self, model, groups, solid, posed):
        self._ways = getattr(model, "part_ways", None) or {}
        people = {part: runs for part, runs in groups.items()
                  if part in self._ways or _are_people(model, part, runs)}
        self._model, self._groups, self._posed = model, groups, posed
        self.carry = [part for part in solid if part not in people]
        many = sum(max(map(posed.times, runs)) for runs in people.values()) > CROWD
        self.figures = ({part: posed.figures(runs) for part, runs in people.items()}
                        if many and self.carry else {})
        self._wait_for_the_others()
        self._under = {}            # part -> the piece of each figure
        self.there = {}             # part -> {piece: the box of those on it}, the most first

    def _wait_for_the_others(self):
        """Who is not there now is where they will stand, as tall as most people are."""
        tall = sorted(box.high[1] - box.low[1]
                      for boxes in self.figures.values() for box in boxes if box.diagonal)
        for part, boxes in self.figures.items():
            if part in self._ways and not any(box.diagonal for box in boxes):
                feet = timetables.stands_at(self._ways[part])
                if feet and tall:
                    head = feet[0], feet[1] + tall[len(tall) // 2], feet[2]
                    self.figures[part] = [Box(feet, head)] * len(boxes)

    def look_down(self, piece_at, beside):
        """Find what is under their feet: *piece_at*(triangle, height) is the piece there,
        *beside*(box) the one for who is over nothing."""
        ones = [box for boxes in self.figures.values() for box in boxes]
        seen = self._below([(box.middle[0], box.high[1], box.middle[2]) for box in ones])
        under = iter([beside(box) if hit is None else piece_at(*hit)
                      for box, hit in zip(ones, seen)])
        for part, boxes in self.figures.items():
            self._under[part] = list(islice(under, len(boxes)))
            on = {}
            for box, piece in zip(boxes, self._under[part]):
                on.setdefault(piece, []).append(box)
            self.there[part] = {piece: box_around(on[piece])
                                for piece in sorted(on, key=lambda piece: -len(on[piece]))}

    def _below(self, places):
        """What standing_on.under finds for *places*. The paving that a building lays on the
        ground is not there where the game cuts the ground away, for an arena or a cellar."""
        runs, paving = [], []
        for part in self.carry:
            for run in self._groups[part]:
                laid = _look(self._model, run[0]).get("terrain_decal")
                (paving if laid else runs).append(run)
        found = standing_on.under(self._model, runs, places)
        if paving:
            cut = getattr(self._model, "terrain_cutouts", None) or ()
            there = [place for place, away in enumerate(standing_on.within(cut, places))
                     if not away]
            for place, hit in zip(there, standing_on.under(
                    self._model, paving, [places[place] for place in there])):
                if hit and (found[place] is None or hit[1] > found[place][1]):
                    found[place] = hit
        return found

    def numbers(self, things):
        """``(the numbers of the people, Split.copies)`` among *things*, small_things.Things.
        A group has one on each piece that some of it are on."""
        people, copies = set(), {}
        for part, boxes in self.there.items():
            runs = self._groups[part]
            own = things.on_each(things.numbers[runs[0][0]], boxes)
            people.update(filter(things.is_one, own.values()))
            if len(own) > 1:
                each = [own[piece] for piece in self._under[part]]
                copies.update((run[0], each) for run in runs
                              if self._posed.times(run) == len(each))
        return frozenset(people), copies


def _look(model, triangle):
    """What is known of the material of *triangle*, a number."""
    infos = getattr(model, "material_info", None) or {}
    return infos.get(model_triangles.material_at(model, triangle)) or {}


def _are_people(model, part, runs):
    """Whether *part* itself, whatever it carries, is from the folders of the people."""
    first = next((start for start, _count, placement in runs if placement == part), runs[0][0])
    info = _look(model, first)
    path = info.get("model_path") or info.get("cfg_path") or ""
    return people_names.WHERE in path.replace("\\", "/").lower()
