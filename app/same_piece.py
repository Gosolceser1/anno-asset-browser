"""The same piece in another view of an object: what was clicked stays clicked when another
LOD, or the whole object after its first stage, takes the place of a view.

Every view numbers its pieces and small things anew, and each LOD has triangles of its own.
What they share is the parts that the CFG places, each with its number, and where on the
object all of it is. The shares below are the viewer's choice, not game rules.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field
from itertools import chain
from typing import NamedTuple

import clicked_place
import model_triangles
from exploded_layout import Box, box_around
from part_rows import PartRows

ALIKE = 0.15        # of the larger one's size: that far apart the corners of two boxes may be
NEAR = 0.1          # of the clicked floor's size: its surface is no further off in any LOD
TOUCHES = 0.02      # of the same: that much further away than the nearest is still there


@dataclass(frozen=True)
class Mark:
    """What was clicked or chosen in a view, as the next one finds it. *key*: what it is
    there, as part_rows tells a row; *places*: the parts it is of, number -> CFG entry;
    *box*: around it, for one piece or small thing before its joints move it. Of a click also
    the *material*, as ``name_of`` calls it, and the *point*, as ``clicked_place.hit`` does."""
    key: tuple
    places: dict = field(hash=False)
    box: Box
    material: tuple | None = None
    point: tuple | None = None


class Found(NamedTuple):
    """What a Mark is in another model. *key*: as part_rows tells its row; *number*: of the
    piece or small thing, of a piece in it where it is more; *material*: the number of the
    one that was clicked, or of what is there instead; *places*: the parts it is of."""
    key: tuple
    number: int
    material: int | None
    places: set


def name_of(model, material):
    """What names a *material* in every LOD, which numbers them differently."""
    info = (getattr(model, "material_info", None) or {}).get(material) or {}
    return tuple(info.get(what) or "" for what in ("cfg_path", "material_name", "diffuse_path"))


def mark(model, explosion, key, material=None, places=(), point=None):
    """The Mark of *key* in *explosion*; of a click there with the number of the *material*
    and the *places* and the *point* that ``clicked_place.hit`` told."""
    part, unit, piece, thing = key
    split = explosion.split
    if thing is not None:
        box, own = _at_rest(model, split, thing), split.things.triangles_of(thing)
        places = clicked_place.places_of(model, own)
    else:
        box = _at_rest(model, split, piece) if piece is not None else _box_of_all(
            explosion, part, unit)
        pieces = frozenset(explosion.pieces_of(part))
        places = places or {spot.placement for spot in split.spots if spot.piece in pieces}
    entries = getattr(model, "part_entries", None) or {}
    return Mark(key, {own: entries.get(own) for own in places}, box,
                None if material is None else name_of(model, material), point)


def find(mark, model, explosion):
    """The Found of *mark* in *explosion* of another *model*, None when it is not there."""
    places = _same_places(mark.places, model)
    _part, _unit, piece, thing = mark.key
    if mark.point is not None and thing is None:
        return _surface(mark, model, explosion, places)
    there = _numbers_with(model, explosion.split, places)
    if piece is None and thing is None:
        found = _most_common(mark, explosion, there)
    else:
        found = _most_alike(mark, model, explosion, there)
    if found is None:
        return _thing_there(mark, model, explosion, places)
    key, number = found
    return Found(key, number, _material(mark, model, explosion.split, number), places)


def _surface(mark, model, explosion, places):
    """``find`` for a click on a surface: what is where that was. Of what touches there, as a
    lamp and its wall or two floors, it is the one that is most like what was clicked."""
    split, size = explosion.split, mark.box.diagonal
    for materials in (_named(mark, model), None):   # the last LOD of Anno 117 has one for all
        there = {}
        for away, triangle in clicked_place.near(
                model, mark.point, clicked_place.triangles(model, places, materials),
                TOUCHES * size):
            number = split.things.numbers[triangle]
            if not split.things.is_one(number):
                number = split.story_at(number, mark.point[1])
            there[number] = min(there.get(number, (away, triangle)), (away, triangle))
        if not there:
            continue
        number = min(there, key=lambda number: _apart(
            mark.box, _clicked_box(mark, model, explosion, number)))
        away, triangle = there[number]
        key = PartRows(explosion, None, model.triangles).key_of(number)
        if away <= NEAR * size or len(explosion.way.group.units[key[0]]) == 1:
            return Found(key, number, model.triangles[triangle][2], places)
    return None


def _thing_there(mark, model, explosion, places):
    """The small thing where one was clicked that is in other pieces here: a scaffold may be
    one thing in a LOD and four in the next. Not the wall it was on, if it is gone."""
    if mark.point is None:
        return None
    things, reach = explosion.split.things, NEAR * mark.box.diagonal
    there = [(away, triangle) for away, triangle in clicked_place.near(
        model, mark.point, clicked_place.triangles(model, places, _named(mark, model)),
        reach, reach) if things.is_one(things.numbers[triangle])]
    if not there:
        return None
    _away, triangle = min(there)
    number = things.numbers[triangle]
    return Found(PartRows(explosion, None, model.triangles).key_of(number), number,
                 model.triangles[triangle][2], places)


def _named(mark, model):
    """The materials that are called as that of *mark*."""
    return {own for own in model.materials if name_of(model, own) == mark.material}


def _clicked_box(mark, model, explosion, number):
    """The box of what a click like that of *mark* on *number* means: a small thing, one
    piece, or a floor."""
    if mark.key[2] is not None or explosion.split.things.is_one(number):
        return _at_rest(model, explosion.split, number)
    return _box_of_all(explosion, *explosion.place_of(number))


def _most_common(mark, explosion, numbers):
    """``(key, a piece of it)`` of the floor or whole part that is most where the one of
    *mark* is: a LOD may be cut into other floors."""
    units = {explosion.place_of(number) for number in numbers
             if not explosion.split.things.is_one(number)}
    if mark.key[1] is None:
        units = {(part, None) for part, _unit in units}
    if not units:
        return None
    part, unit = min(units, key=lambda unit: _apart(mark.box, _box_of_all(explosion, *unit)))
    number = explosion.pieces_of(part, unit)[0]
    if len(explosion.way.group.units[part]) == 1:
        unit = None
    return (part, unit, None, None), number


def _most_alike(mark, model, explosion, numbers):
    """``(key, number)`` of the piece or small thing that is where the one of *mark* is, and
    as large. Which of the two it is can change from LOD to LOD."""
    boxes = {number: _at_rest(model, explosion.split, number) for number in numbers}
    if not boxes:
        return None
    number = min(boxes, key=lambda number: _apart(mark.box, boxes[number]))
    if _apart(mark.box, boxes[number]) > ALIKE:
        return None
    return PartRows(explosion, None, model.triangles).key_of(number), number


def _apart(one, other):
    """How far the corners of two boxes are apart, as a share of the larger one's size.
    Their common room would not do: a shutter that is a finger's width off shares none."""
    size = max(one.diagonal, other.diagonal)
    away = math.dist(one.low, other.low) + math.dist(one.high, other.high)
    return away / (2.0 * size) if size else away


def _material(mark, model, split, number):
    """The material of *number*, a piece or a small thing, that *mark* names, else what most
    of it is of; None where all of it was chosen."""
    if mark.material is None:
        return None
    used = model_triangles.materials_of(model.triangles, clicked_place.drawn_with(split, number))
    return next((own for own in used if name_of(model, own) == mark.material),
                max(used, key=used.get, default=None))


def _box_of_all(explosion, part, unit):
    """The box of a floor or a whole part in the closed model."""
    boxes = explosion.way.group.boxes[part]
    return box_around(boxes) if unit is None else boxes[unit]


def _at_rest(model, split, number):
    """The box of a piece or small thing before its joints move it. A story of a wall that is
    cut, and people on their seats, who share one mesh, have only the one where they are."""
    shared = number in split.crowd or number in split.stories
    own = () if shared else split.things.triangles_of(number)
    if own:
        return Box.of(chain.from_iterable(model.triangles[triangle][0] for triangle in own))
    return split.things.box_of(number) if split.things.is_one(number) else split.boxes[number]


def _numbers_with(model, split, places):
    """The numbers of all pieces and small things that are of *places*."""
    found = set()
    for start, count, own in clicked_place.runs(model):
        if own in places:
            found.update(split.things.numbers[start:start + count])
    for piece in found & split.stories.keys():      # its triangles have the lowest one's
        found.update(split.stories[piece][1])
    found.update(copy for copy, mesh in split.things.meshes.items() if mesh in found)
    return found


def _same_places(places, model):
    """The numbers of *places*, ``Mark.places``, in *model*: another state of an object may
    leave some parts out, and what comes after them has other numbers there."""
    entries = getattr(model, "part_entries", None) or {}
    found = set()
    for own, entry in places.items():
        if entries.get(own) == entry:
            found.add(own)
        else:
            found.update(other for other, its in entries.items() if its == entry)
    return found
