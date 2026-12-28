"""Which triangles of an open model belong together: its parts and their pieces.

A part is what the game's object file places by itself (one MODEL or PROP entry,
with everything that hangs on its joints). A piece is what is joined corner to
corner inside a part; small ones stay with the nearest large one. Walls that go
through several stories are cut (story_cuts): the card draws such a piece once
for each story, so its triangles stay as they are. The exploded view moves the
pieces. The sizes below are the viewer's choice, not game rules.
"""
from __future__ import annotations

import math
from array import array
from bisect import bisect
from dataclasses import dataclass, field
from functools import cached_property
from itertools import chain, islice, product

import exploded_layers
import joined_triangles
import model_triangles
import shared_geometry
import small_things
import spectators
import story_cuts
import strips
import triangle_faces
from exploded_layout import Box, box_around

# Shares of the diagonal of the box around the whole model or part.
PART_SHARE = 0.05       # a smaller part goes where the one next to it goes
ASIDE = 3.0             # how much more the way sideways counts for what rises
SPLIT_SHARE = 0.20      # a smaller part is never taken into pieces
PIECE_SHARE = 0.22      # a smaller piece stays with the one next to it
MOST_PIECES = 24        # of one part
CELL_SHARE = 0.01       # bits this small in the same cell of this size go together
STORIES_SHARE = 0.30    # a smaller part is not cut into stories
STORY_BIT = 0.2         # of a story: a bit that reaches less far past a cut stays whole
STANDS_SIZE = 0.03      # of the part's diagonal: a smaller bit is not looked at for that
SAME_BOX = 0.75         # pieces that share this much of their boxes are one
SHEET = 0.1             # of its height: a thing that is no thicker, and reaches at least
BURIED = 0.35           # so much of its height into the ground, belongs to the building when
AT_WALL = 0.1           # that is no further away, also a share of its height


@dataclass(frozen=True)
class Spot:
    """A place on the model, and the piece it goes with."""
    box: Box
    piece: int
    placement: object


@dataclass(frozen=True)
class Split:
    """The pieces of a model. *piece_of*: the piece of each triangle; *parts*:
    the numbers of each part's pieces; *boxes*: the box of each piece's own
    large bit; *spots*: the pieces and the small parts that go with them, to find
    what a lamp or a flame stands on; *stories*: piece -> (the heights where it
    is cut, the numbers of what lies between them), the lowest is the piece;
    *plants*: the numbers of the parts that are trees and bushes; *things*: the
    small things on the pieces (small_things.Things); *crowd*: the numbers of those that
    are people, where they are many (spectators); *copies*: the first triangle of a mesh
    that is drawn on several pieces -> the number of each copy."""
    piece_of: array
    parts: list
    boxes: list
    spots: list
    stories: dict = field(default_factory=dict)
    plants: frozenset = frozenset()
    things: object = None
    crowd: frozenset = frozenset()
    copies: dict = field(default_factory=dict)

    @cached_property
    def reaches(self):
        """The box of each piece with all the small things that go with it: the rocks of a
        floor may lie far from the only large one there."""
        return self.boxes if self.things is None else self.things.reaches(self.boxes)

    def piece_with(self, number):
        """The piece that *number*, a piece or a small thing, belongs to."""
        return number if self.things is None else self.things.piece_of(number)

    def story_at(self, piece, height):
        """What *piece* is at *height*: itself, or the story there."""
        return _story_at(self.stories, piece, height)

    @cached_property
    def _spots_of(self):
        """placement -> its spots: every flame and lamp asks for its own."""
        found = {}
        for spot in self.spots:
            found.setdefault(spot.placement, []).append(spot)
        return found

    def piece_at(self, point, placement=None, rises=False):
        """The piece that *point* belongs to: that of the smallest spot around
        it, or of the nearest one; of *placement* alone when that has any. What
        *rises* from it, like smoke, belongs to what is below rather than beside."""
        aside = ASIDE if rises else 1.0
        nearest = min(self._spots_of.get(placement) or self.spots,
                      key=lambda spot: (round(spot.box.distance(point, aside), 3),
                                        spot.box.diagonal))
        if nearest.piece not in self.stories:
            return nearest.piece
        # The top story may be at the other end: then the nearest one, not that at its height.
        there = self.story_at(nearest.piece, point[1])
        return min(self.stories[nearest.piece][1], key=lambda story: (
            round(self.boxes[story].distance(point, aside), 3), story != there))


    @cached_property
    def triangles_by_piece(self):
        """piece -> the numbers of its triangles."""
        found = {}
        for number, piece in enumerate(self.piece_of):
            found.setdefault(piece, array("I")).append(number)
        return found


def split(model, bones=None):
    """The Split of *model* as its joints stand in *bones* (their matrices)."""
    if joined_triangles.compiled() is None:
        model_triangles.written_out(model)      # from here on they are asked for in turn
    groups, posed = _parts_of(model), _Posed(model, bones)
    boxes = {}
    for part, runs in groups.items():
        boxes[part] = box_around(_there(map(posed.box, runs)))
    boxes = {part: box for part, box in boxes.items() if box}
    if not boxes:
        return None
    size = box_around(boxes.values()).diagonal
    if not size and bones:
        return split(model)     # everything is put away just now, like the guards of a gate
    large = [part for part, box in boxes.items() if box.diagonal >= PART_SHARE * size]
    large = large or [max(boxes, key=lambda part: boxes[part].diagonal)]
    plants = {part for part in large if _is_plant(model, groups[part])}
    crowd = spectators.Crowd(model, {part: groups[part] for part in boxes},
                             [part for part in large if part not in plants], posed)
    large = [part for part in large if part not in crowd.figures]
    made = _Numbers(len(model.triangles))
    copied = _copied_triangles(model)
    for part in large:
        runs = groups[part]
        bits = []
        single = [run for run in runs if run[0] not in copied]
        # A bush among others is one thing; its leaves would only be a cloud.
        whole_plant = len(large) > 1 and part in plants
        if single and not whole_plant and boxes[part].diagonal >= SPLIT_SHARE * size:
            bits = _connected(model, single, bones)
            whole = ((posed.box(run), range(run[0], run[0] + run[1]))
                     for run in runs if run[0] in copied)
            bits += [bit for bit in whole if bit[0]]
            bits.sort(key=lambda bit: -bit[0].diagonal)
        thin = strips.find(model, bits, PIECE_SHARE * boxes[part].diagonal)
        cuts = ()
        if bits and boxes[part].diagonal >= STORIES_SHARE * size:
            cuts = _cuts(model, bits, boxes[part], thin)
        made.add_part(model, runs, boxes[part], bits, cuts, thin)
    own, solid = list(made.spots), made.spots_of(
        number for number, part in enumerate(large) if part in crowd.carry)
    crowd.look_down(
        lambda triangle, height: _story_at(made.stories, made.piece_of[triangle], height),
        lambda box: made.beside(box, solid))
    for part, box in boxes.items():
        if part in crowd.there:
            made.stand(groups[part], crowd.there[part])
        elif part not in large:
            made.ride(groups[part], box, made.beside(box, own), made.small)
    made.take_off_the_ground()
    things = small_things.number(made.piece_of, len(made.boxes), made.people, made.small)
    return Split(made.piece_of, made.parts, made.boxes, made.spots, made.stories,
                 frozenset(number for number, part in enumerate(large) if part in plants),
                 things, *crowd.numbers(things))


def _is_plant(model, runs):
    """Whether most triangles of *runs* have a material that sways like a plant."""
    infos = getattr(model, "material_info", None) or {}
    swaying = total = 0
    for start, count, _placement in runs:
        total += count
        swaying += sum(last - first for material, first, last
                       in model_triangles.between(model, start, start + count)
                       if (infos.get(material) or {}).get("plant_wind"))
    return 2 * swaying > total


class _Numbers:
    """Numbers the pieces while the parts are looked through."""

    def __init__(self, triangles):
        self.piece_of = array("H", bytes(2 * triangles))
        self.parts, self.boxes, self.spots, self.stories = [], [], [], {}
        self.small = []         # (box, triangles, piece) of the small things
        self.people = []        # the same of those in a crowd

    def add_part(self, model, runs, box, bits, cuts, thin):
        """A part of its own; *bits*: its ``(box, triangles)``, largest first; *cuts*:
        the heights at which its walls are cut; *thin*: strips.find, the bits
        that go with another."""
        first = len(self.boxes)
        placement = runs[0][2]
        pieces = _large([bit for number, bit in enumerate(bits) if number not in thin],
                        box.diagonal)
        if len(pieces) < 2 and not cuts:
            self.parts.append([first])
            self.boxes.append(box)
            self._mark(runs, first)
            self.spots.append(Spot(box, first, placement))
            self._small([(*bit, first) for bit in bits], box, thin)
            return
        pieces = pieces or [box]        # nothing but small bits: one piece, cut into stories
        self.parts.append(list(range(first, first + len(pieces))))
        self.boxes += pieces
        large = [Spot(piece, first + number, placement) for number, piece in enumerate(pieces)]
        self.spots += large
        if cuts:
            self._cut(model, bits, large, cuts, box)
        floors, far = _Floors(self, large, cuts), _far(box, cuts)

        def flies(number):
            """Whether the bit comes off the wall as it is, so that no cut goes through it."""
            return number in thin or bits[number][0].diagonal < PIECE_SHARE * box.diagonal
        if cuts:
            floors.know(self._cut_alike(model, [bit for number, bit in enumerate(bits)
                                                if not flies(number)], cuts, box))
            floors.fill([bit for bit, _triangles in bits
                         if not any(_crosses(bit, cut, far) for cut in cuts)], far)
        cell = CELL_SHARE * box.diagonal
        whole, narrow = [], set()       # the bits that no cut goes through; its strips
        known = {}              # cell -> the piece of a bit in it (one part had 100,000 bits)
        went = {}               # went: bit -> the piece it goes with
        # A strip goes with what it lies on, wherever that went, so it comes after it.
        for number in sorted(range(len(bits)), key=lambda number: number in thin):
            bit, triangles = bits[number]
            place = tuple(math.floor(value / cell) for value in bit.middle)
            piece = known.get(place)
            if number in thin:
                piece = went[thin[number]]
            elif piece is None or bit.diagonal > cell:
                piece = known[place] = _nearest(large, bit).piece
            through = [cut for cut in cuts if _crosses(bit, cut, far) and not flies(number)]
            if through:
                went[number] = piece = floors.cut_too(piece, bit, through)
            else:
                went[number] = piece
                piece = _story_at(self.stories, piece, bit.middle[1])
                # Beams reach their wall through others, and may lie high above it.
                if number not in thin or _is_apart(bit, bits[thin[number]][0], far):
                    went[number] = piece = floors.beside(piece, bit)
                if number in thin:
                    narrow.add(len(whole))
                whole.append((bit, triangles, piece))
            for triangle in triangles:
                self.piece_of[triangle] = piece
        for number, base in _on_a_base(whole, cuts, far, box.diagonal).items():
            bit, triangles, _piece = whole[number]
            whole[number] = bit, triangles, whole[base][2]
            for triangle in triangles:
                self.piece_of[triangle] = whole[base][2]
        self._small(whole, box, narrow)

    def _small(self, bits, box, thin=frozenset()):
        """Keep the small ones of *bits*, ``(box, triangles, piece)``, of the part
        in *box*, and the strips, whose numbers are in *thin*."""
        on_piece = {}
        for number, (bit, triangles, piece) in enumerate(bits):
            if number in thin or (
                    small_things.LEAST <= bit.diagonal / box.diagonal < PIECE_SHARE):
                on_piece.setdefault(piece, []).append((bit, triangles))
        for piece, own in on_piece.items():
            size = small_things.WOVEN * box.diagonal
            alone = [bit for bit in own if bit[0].diagonal >= size]
            woven = small_things.joined([bit for bit in own if bit[0].diagonal < size])
            self.small += [(*one, piece) for one in alone + woven]

    def _cut(self, model, bits, large, cuts, box, every=False):
        """Make stories of the pieces *large* that go through *cuts*, from those of *bits*
        that make up each, or *every* one."""
        far = _far(box, cuts)
        for spot in large:
            own = [cut for cut in cuts if _crosses(spot.box, cut, far)]
            if not own:
                continue
            faces = triangle_faces.of(model, [
                triangle for bit, triangles in bits
                if every or spot.box == box or bit.shared_with(spot.box) >= SAME_BOX
                for triangle in triangles])
            found = _story_boxes(faces, spot.box, own)
            if len(found) < 2:
                continue
            numbers = [spot.piece, *range(len(self.boxes), len(self.boxes) + len(found) - 1)]
            self.boxes[spot.piece] = found[0]
            self.boxes += found[1:]
            self.parts[-1] += numbers[1:]
            self.stories[spot.piece] = own, numbers

    def _cut_alike(self, model, bits, cuts, box):
        """Pieces of their own for small *bits*, like the posts of a front, that go
        through lines at which no piece is cut together: one for all with the same."""
        known, alike = [set(own) for own, _numbers in self.stories.values()], {}
        far = _far(box, cuts)
        for bit in bits:
            through = tuple(cut for cut in cuts if _crosses(bit[0], cut, far))
            if through and not any(own.issuperset(through) for own in known):
                alike.setdefault(through, []).append(bit)
        made = []
        for own in alike.values():
            spot = Spot(box_around(bit for bit, _triangles in own), len(self.boxes), None)
            self.boxes.append(spot.box)
            self.parts[-1].append(spot.piece)
            self._cut(model, own, [spot], cuts, box, every=True)
            if spot.piece in self.stories:
                made.append(spot)
            else:                       # nothing to cut in one of the stories
                self.boxes.pop()
                self.parts[-1].pop()
        return made

    def ride(self, runs, box, piece, things):
        """A small part that goes with *piece* of another one; it is put into *things*,
        ``self.small`` or ``self.people``."""
        self._mark(runs, piece)
        self.spots.append(Spot(box, piece, runs[0][2]))
        things.append((box, [number for start, count, _placement in runs
                             for number in range(start, start + count)], piece))

    def stand(self, runs, boxes):
        """People of a crowd, on several pieces: on each in one of the *boxes*, piece -> box.
        The mesh itself goes with the first."""
        (piece, box), *others = boxes.items()
        self.ride(runs, box, piece, self.people)
        self.spots += [Spot(box, piece, runs[0][2]) for piece, box in others]

    def take_off_the_ground(self):
        """Give the building its sheets that stand in the ground beside a wall, like the
        leaves of a door: they reach as deep into it as they are high over it, which no
        fence, lamp or plant does."""
        ground = exploded_layers.ground_of(self.boxes)
        walls = [Spot(box, number, None) for number, box in enumerate(self.boxes)
                 if ground and number not in ground
                 and box.middle[1] > max(self.boxes[piece].high[1] for piece in ground)]
        for number, (box, triangles, piece) in enumerate(self.small):
            if piece not in ground or not walls:
                continue
            wide, high, deep = (b - a for a, b in zip(box.low, box.high))
            if (min(wide, deep) > SHEET * high
                    or self.boxes[piece].low[1] - box.low[1] < BURIED * high):
                continue
            # That beside most of its height, not the floor that lies on it.
            beside = [spot for spot in walls if _apart(spot.box, box) <= AT_WALL * high]
            if beside:
                wall = max(beside, key=lambda spot: min(spot.box.high[1], box.high[1])
                           - max(spot.box.low[1], box.low[1])).piece
                self.small[number] = box, triangles, wall
                for triangle in triangles:
                    self.piece_of[triangle] = wall

    def spots_of(self, parts):
        """The spots on the pieces of the *parts*, numbers in ``self.parts``."""
        own = {piece for part in parts for piece in self.parts[part]}
        return [spot for spot in self.spots if spot.piece in own]

    def beside(self, box, spots):
        """The piece that *box* is next to, of those of *spots*."""
        return _story_at(self.stories, _nearest(spots, box).piece, box.middle[1])

    def _mark(self, runs, piece):
        for start, count, _placement in runs:
            self.piece_of[start:start + count] = array("H", [piece]) * count


class _Floors:
    """Finds a piece on the same floor for a bit of a part that is cut: one that goes
    with the floor above would hang down from it."""

    def __init__(self, numbers, large, cuts):
        self._numbers = numbers
        self._stories, self._large, self._cuts = numbers.stories, large, cuts
        self._own = {}          # floor -> the Spots of the pieces on it
        self._of = {}           # piece -> its floor
        if cuts:
            self._take(numbers.parts[-1])

    def _take(self, pieces):
        """The *pieces* carry what is on the floors that have none yet."""
        found = {}
        for piece in pieces:
            box = self._numbers.boxes[piece]
            floor = self._floor(box)
            if floor not in self._own:
                found.setdefault(floor, []).append(Spot(box, piece, None))
        self._own.update(found)
        self._of.update((spot.piece, floor) for floor, own in found.items() for spot in own)

    def know(self, pieces):
        """The Spots *pieces* are cut too, but only what has no other piece on its floor
        goes with them: they can be all around the building."""
        self._large = self._large + pieces
        self._take([number for spot in pieces for number in self._stories[spot.piece][1]])

    def fill(self, bits, least):
        """A piece of its own for the *bits* (their boxes) on each floor without one, like
        the many posts and beams of a roof, when they reach higher than *least*."""
        lost = {}
        for bit in bits:
            floor = self._floor(bit)
            if floor not in self._own:
                lost.setdefault(floor, []).append(bit)
        for floor, own in sorted(lost.items()):
            box = box_around(own)
            if box.high[1] - box.low[1] > least:
                spot = Spot(box, len(self._numbers.boxes), None)
                self._numbers.boxes.append(box)
                self._numbers.parts[-1].append(spot.piece)
                self._own[floor], self._of[spot.piece] = [spot], floor

    def _floor(self, box):
        return bisect(self._cuts, box.middle[1])

    def beside(self, piece, bit):
        """*piece*, or the nearest one on the floor that *bit* is on."""
        floor = self._floor(bit)
        if not self._cuts or self._of.get(piece) == floor or floor not in self._own:
            return piece
        return _nearest(self._own[floor], bit).piece

    def cut_too(self, piece, bit, through):
        """*piece*, or the nearest one that is cut wherever *bit* goes *through* a line."""
        def fits(number):
            return number in self._stories and set(through) <= set(self._stories[number][0])
        if fits(piece):
            return piece
        found = [spot for spot in self._large if fits(spot.piece)]
        return _nearest(found, bit).piece if found else piece


def _story_at(stories, piece, height):
    if piece not in stories:
        return piece
    cuts, numbers = stories[piece]
    return numbers[bisect(cuts, height)]


def _crosses(bit, cut, least):
    """Whether *bit* reaches further than *least* (_far) to both sides of *cut*."""
    return cut - bit.low[1] > least and bit.high[1] - cut > least


def _on_a_base(bits, cuts, least, size):
    """number -> that of its base, for those of *bits*, ``(box, triangles, piece)`` of a
    part of this *size*, that stand free on a small one just below one of *cuts*, like a
    statue: they belong to its floor and touch nothing on their own."""
    seen = [(number, bit[0]) for number, bit in enumerate(bits)
            if bit[0].diagonal >= STANDS_SIZE * size] if cuts else []
    found, touch = {}, CELL_SHARE * size
    for number, box in seen:
        floor = bisect(cuts, box.middle[1])
        if (not floor or box.low[1] - cuts[floor - 1] > least
                or box.diagonal >= PIECE_SHARE * size):
            continue
        near, (left, low, back), (right, high, front) = [], box.low, box.high
        for other, its in seen:         # most are far off, and there can be thousands
            if (its.low[0] <= right + touch and its.high[0] >= left - touch
                    and its.low[2] <= front + touch and its.high[2] >= back - touch
                    and its.low[1] <= high + touch and its.high[1] >= low - touch
                    and other != number):
                near.append((other, its))
        bases = [other for other, its in near if bisect(cuts, its.middle[1]) < floor
                 and its.diagonal < PIECE_SHARE * size]
        if bases and len(bases) == len(near):
            found[number] = bases[0]
    return found


def _apart(one, other):
    """How much room there is between two boxes, 0 where they meet."""
    return math.hypot(*(max(a - d, c - b, 0.0) for a, b, c, d in zip(
        one.low, one.high, other.low, other.high)))


def _is_apart(bit, other, least):
    """Whether *bit* lies more than *least* above or below *other*."""
    return bit.low[1] - other.high[1] > least or other.low[1] - bit.high[1] > least


def _far(whole, cuts):
    """How far a bit of the part *whole* has to reach over one of *cuts* to be cut."""
    levels = sorted((whole.low[1], *cuts, whole.high[1]))
    # A floor often starts right where the part does: that is no story.
    story = min((b - a for a, b in zip(levels, levels[1:])
                 if b - a > CELL_SHARE * whole.diagonal), default=math.inf)
    return STORY_BIT * story


def _cuts(model, bits, box, thin=()):
    """The heights at which to cut a part, whose strips are *thin*; none when it does
    not stand where its triangles are, because a joint moves it."""
    faces = triangle_faces.of(model, [triangle for _box, own in bits for triangle in own])
    still = Box(*faces.ends())
    moved = max(math.dist(still.low, box.low), math.dist(still.high, box.high))
    if moved > CELL_SHARE * box.diagonal:
        return ()
    edges, eaves = exploded_layers.floor_lines(
        _large([bit for number, bit in enumerate(bits) if number not in thin], box.diagonal)
        or [box])
    # Also what goes through a line where a floor or the roof starts anyway: it would hang
    # down from the upper floor.
    edges = edges if eaves is None else [*edges, eaves]
    cuts = story_cuts.heights(faces, box, edges, box.high[1] - exploded_layers.rise(box))
    return exploded_layers.apart(sorted([*edges, *cuts]), exploded_layers.rise(box))


def _story_boxes(faces, box, cuts):
    """The boxes of what lies between *cuts*, around the *faces* (triangle_faces.of) there."""
    levels = [box.low[1], *cuts, box.high[1]]
    found = []
    for low, high in zip(levels, levels[1:]):
        ends = faces.between(low, high)
        if ends is None:
            return []
        around = Box(*ends)
        found.append(Box((around.low[0], max(low, around.low[1]), around.low[2]),
                         (around.high[0], min(high, around.high[1]), around.high[2])))
    return found


def _parts_of(model):
    """part -> its ``(first triangle, count, placement)`` runs. What hangs on a
    joint of another placement belongs to that one."""
    hosts = getattr(model, "part_hosts", None) or {}

    def part_of(placement):
        seen = set()
        while placement in hosts and placement not in seen:
            seen.add(placement)
            placement = hosts[placement]
        return placement

    groups = {}
    runs = getattr(model, "part_runs", None) or [(0, len(model.triangles), None)]
    for run in runs:
        if run[1]:
            groups.setdefault(part_of(run[2]), []).append(run)
    return groups


def _copied_triangles(model):
    """First triangles of the primitives a crowd shares (shared_geometry): the
    card draws those as copies of one mesh, which only move as a whole."""
    return {start for run in getattr(model, "shared_runs", None) or ()
            if run.repeats or run.places for start in (run.start, run.source)}


class _Posed:
    """Where runs of triangles of *model* are as its joints stand in *bones*. A mesh
    that is placed many times is measured once: only its joints differ
    (shared_geometry.Run)."""

    def __init__(self, model, bones):
        self._model, self._bones = model, bones
        self._skins = getattr(model, "vertex_skin", None) if bones else None
        self._shared = sorted(getattr(model, "shared_runs", None) or (),
                              key=lambda run: run.start)
        self._starts = [run.start for run in self._shared]
        self._known = {}        # (first triangle, count) -> joint -> the box it moves
        self._rest = {}         # (first triangle, count) -> ``_at_rest``

    def box(self, run):
        """The box around *run*, None when it has no place now."""
        found, places = self._at_rest(run), self._places(run)
        if found and places:        # drawn at all of them, and nowhere else
            return Box.of(places.moved(list(product(*zip(found.low, found.high)))))
        return found

    def times(self, run):
        """How often *run* is drawn."""
        return shared_geometry.times(self._places(run))

    def figures(self, runs):
        """The box of each figure that *runs* make up: of one at each of its places."""
        found, there = [], _there(map(self._at_rest, runs))
        for run in runs:
            box, places = self._at_rest(run), self._places(run)
            if box not in there:
                continue
            corners = list(product(*zip(box.low, box.high)))
            corners = places.moved(corners) if places else corners
            own = [Box.of(corners[at:at + 8]) for at in range(0, len(corners), 8)]
            if len(own) == len(found):
                found = [box_around(both) for both in zip(found, own)]
            elif len(own) > len(found):
                found = own
        return found

    def _places(self, run):
        """The places that *run* is drawn at (model_places.Places), None for its own."""
        at = bisect(self._starts, run[0]) - 1
        mesh = self._shared[at] if self._skins and at >= 0 else None
        return mesh.places if mesh is not None and mesh.start == run[0] else None

    def _at_rest(self, run):
        """The box around *run* before it is drawn at its places."""
        if run[:2] not in self._rest:
            self._rest[run[:2]] = self._measured(run)
        return self._rest[run[:2]]

    def _measured(self, run):
        start, count, _placement = run
        if not self._skins:
            return self._boxes(start, count, None).get(None)
        moved = {}
        for first, number, shift in self._meshes(start, start + count):
            boxes = self._known.get((first, number))
            if boxes is None:
                by_joint = _by_joint(self._boxes(first, number, shared_geometry.corner_skins(
                    self._skins, first * 3, (first + number) * 3)))
                boxes = self._known[first, number] = {
                    joint: box_around(own) for joint, own in by_joint.items()}
            for joint, box in boxes.items():
                if joint + shift < len(self._bones):
                    moved.setdefault(joint + shift, []).append(box)
        return _around(moved, self._bones)

    def _boxes(self, start, count, records):
        """_record_boxes of *count* triangles from *start* on; *records*: None for one, None."""
        only = None if records is None else _only(records)
        whole = records is None or len(records) == 3 * count
        found = joined_triangles.boxes(
            self._model, start, count, None if only is not None and whole else records)
        if found is not None:
            return {only if record is None else record: Box(*ends)
                    for record, ends in found.items()}
        corners = chain.from_iterable(
            triangle[0] for triangle in self._model.triangles[start:start + count])
        if records is None:
            box = Box.of(corners)
            return {None: box} if box else {}
        return _record_boxes(records, corners)

    def _meshes(self, start, end):
        """``(first triangle, count, joint shift)`` of the meshes that the
        triangles *start* to *end* are copies of."""
        while start < end:
            at = bisect(self._starts, start) - 1
            mesh = self._shared[at] if at >= 0 else None
            if (mesh is not None and mesh.start == start and mesh.count
                    and start + mesh.count <= end):
                yield mesh.source, mesh.count, mesh.shift
                start += mesh.count
            else:
                stop = min([end, *self._starts[at + 1:at + 2]])
                yield start, stop - start, 0
                start = stop


def by_joints(model, triangles):
    """The corners of *triangles*, numbers of such of *model*, for ``posed_box``."""
    records, points = [], []
    for number in triangles:
        corners = model.triangles[number][0]
        own = list(shared_geometry.corner_skins(model.vertex_skin, number * 3, number * 3 + 3))
        records += own if len(own) == 3 else [((), ())] * 3
        points += corners
    return _record_boxes(records, points)


def posed_box(boxes, bones):
    """The box around ``by_joints``, None when no joint moves them."""
    return _posed_box(boxes, bones)


def _posed_box(boxes, bones):
    """The box around *boxes* (_record_boxes) where the joints put them: a corner
    lies between the places that each of its joints alone would give it."""
    moved = _by_joint(boxes)
    return _around({joint: own for joint, own in moved.items() if joint < len(bones)}, bones)


def _only(records):
    """The one that all of *records* are, like those of a wall; None for several."""
    return records[0] if records and records.count(records[0]) == len(records) else None


def _record_boxes(records, points):
    """``{joints and weights: the box of the points that have them}``; *records*:
    those of each of *points*."""
    only = _only(records)
    if only is not None:
        return {only: Box.of(islice(points, len(records)))}
    by_record, last, add = {}, None, None
    for record, point in zip(records, points):
        if record is not last:          # neighbours mostly share one: it is long to look up
            last, add = record, by_record.setdefault(record, set()).add
        add(point)
    return {record: Box.of(points) for record, points in by_record.items()}


def _by_joint(boxes):
    """joint -> those of *boxes* (_record_boxes) that it moves."""
    moved = {}
    for (joints, weights), box in boxes.items():
        for joint, weight in zip(joints, weights):
            if weight > 0.0:
                moved.setdefault(joint, []).append(box)
    return moved


def _around(moved, bones):
    """The box around *moved*, _by_joint. A joint that is put away, like that of a tool, has
    all it moves in the middle of the model: it counts only if they all are."""
    there = [joint for joint in moved if any(bones[joint][:11])] or moved
    return box_around(box_around(moved[joint]).moved(bones[joint]) for joint in there)


def _there(boxes):
    """Those of *boxes* that are there: not what is put away, unless all is."""
    boxes = [box for box in boxes if box]
    return [box for box in boxes if box.diagonal] or boxes


def _connected(model, runs, bones):
    """``(box, triangles)`` of what is joined corner to corner, largest first."""
    skins = getattr(model, "vertex_skin", None) if bones else None
    records, only = [], None    # the skins of all corners; that of all
    if skins:
        own = [shared_geometry.corner_skins(skins, start * 3, (start + count) * 3)
               for start, count, _placement in runs]
        whole = all(len(records) == run[1] * 3 for records, run in zip(own, runs))
        singles = [_only(records) for records in own]
        if None not in singles and len(set(singles)) == 1 and whole:
            only = singles[0]
        else:
            records = list(chain.from_iterable(own)) if whole else None
    found = None if records is None else joined_triangles.of(model, runs, records)
    if found is None:
        found = _joined_here(model, runs, skins and only is None and own)
    bits = []
    for triangles, boxes in found:
        boxes = {record: Box(*ends) for record, ends in boxes.items()}
        if not skins:
            (box,) = boxes.values()
        else:
            box = _posed_box(boxes if only is None else {only: boxes[None]}, bones)
        if box:
            bits.append((box, triangles))
    bits.sort(key=lambda bit: -bit[0].diagonal)
    return bits


def _joined_here(model, runs, skins):
    """joined_triangles.of without the library; *skins*: those of the corners of each of
    *runs*, or nothing."""
    numbers, parent = {}, []

    def root(number):
        while parent[number] != number:
            parent[number] = parent[parent[number]]
            number = parent[number]
        return number

    firsts = []                 # (triangle, number of its first corner)
    for start, count, _placement in runs:
        for triangle in range(start, start + count):
            ends = []
            for point in model.triangles[triangle][0]:
                number = numbers.get(point)
                if number is None:
                    number = numbers[point] = len(parent)
                    parent.append(number)
                elif parent[number] != number:
                    number = root(number)
                ends.append(number)
            joined, second, third = ends
            if not joined == second == third:
                joined = min(ends)
                for end in ends:
                    parent[end] = joined
            firsts.append((triangle, joined))
    groups = {}
    for triangle, number in firsts:
        groups.setdefault(root(number), []).append(triangle)
    records = {}                # triangle -> the skin of its corners
    for (start, count, _placement), skin in zip(runs, skins or ()):
        records.update((start + number, skin[number * 3:number * 3 + 3])
                       for number in range(count))
    found = []
    for triangles in groups.values():
        corners = chain.from_iterable(model.triangles[triangle][0] for triangle in triangles)
        boxes = (_record_boxes(list(chain.from_iterable(
            records[triangle] for triangle in triangles)), corners)
            if skins else {None: Box.of(corners)})
        found.append((triangles, {record: (box.low, box.high)
                                  for record, box in boxes.items()}))
    return found


def _large(bits, size):
    """The boxes of the pieces of a part *size* across: its large *bits*, those
    in the same place (a wall and its windows) as one."""
    pieces = []
    for box, _triangles in bits:
        if box.diagonal < PIECE_SHARE * size or len(pieces) == MOST_PIECES:
            break
        same = next((index for index, piece in enumerate(pieces)
                     if box.shared_with(piece) >= SAME_BOX), None)
        if same is None:
            pieces.append(box)
        else:
            pieces[same] = box_around((pieces[same], box))
    return pieces


def _nearest(spots, box):
    """The spot that *box* belongs to: the smallest around its middle, or the
    nearest one."""
    middle = box.middle
    return min(spots, key=lambda spot: (
        round(spot.box.distance(middle), 3), math.dist(spot.box.middle, middle)))
