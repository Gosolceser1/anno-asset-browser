"""What moves together in the Layers view: the floors of a building.

The game's files do not mark floors. They are found from how the pieces of a
part lie in height: a floor starts where a wide piece starts and no other wide
piece goes through. The base and the roof may reach into the walls. A part with
nothing wide, like a tree, stays whole. Where walls in one piece were cut into
stories (story_cuts), a floor starts too. The sizes below are the viewer's
choice, not game rules.
"""
from __future__ import annotations

import math
from dataclasses import dataclass

from exploded_layout import LAYERS, Box, Layout, box_around, spread

MAIN_SHARE = 0.3        # of the model's diagonal: a smaller part stays with a larger one
FLAT_SHARE = 0.05       # of the model's diagonal: a lower part is ground and stays
GROUND_RISE = 0.5       # of the model's height: what is higher is no ground to look at
YARD_SHARE = 0.3        # of the largest building's ground area: a smaller part is no building
STANDS_SHARE = 0.15     # of that building's height: what starts below stands on the ground
INSIDE_SHARE = 0.6      # of its ground area: such a part of another's is one with it
NEAR_SHARE = 0.08       # of a part's height: floors that start this near are one
WIDE_SHARE = 0.4        # of the widest one's ground area, of those beside and above it: such
#                         a piece is a wall ring or a roof
LEAST_WIDE = 0.1        # of the widest one's of all: a chimney or a mast is neither
HANGS_SHARE = 0.08      # of the area of its floor: what is smaller may hang down, like a banner
CARRIES_SHARE = 0.25    # of the widest one's ground area: the lowest floor has a piece like that,
LOW_SHARE = 0.25        # or reaches higher than this, of the part's height above the ground
TALL_SHARE = 0.08       # of the part's height: a flatter one starts no floor
THROUGH_SHARE = 0.045   # of the part's height: walls of two floors may overlap this much
ON_TOP_SHARE = 0.4      # of the walls' height: a roof starts, or a base ends, beyond it
GAP_SHARE = 0.09        # free space between two floors, of the part's diagonal
LIFT_SHARE = 0.8        # of the part's height: all these spaces together are at least this
LOOK_IN = 0.4           # of the narrower side of the floor below: so much room lets one look in
MOST_LIFT = 2.2         # of the part's height: but together these are no more, or a tower with
#                         many floors would be lost in the distance


@dataclass(frozen=True)
class Grouping:
    """*parts*: the pieces of each part; *units*: for each part, the pieces of
    each thing in it that moves by itself; *boxes*: the box of each of those;
    *whole*: the box of each part, without the small ones that go with it;
    *ground*: the numbers of the parts that stay: the ground and what stands on
    it without being a building, like trees and flag poles."""
    parts: list
    units: list
    boxes: list
    whole: list
    ground: frozenset = frozenset()


def piece_by_piece(split):
    """Every piece moves by itself."""
    return Grouping(split.parts, [[[piece] for piece in own] for own in split.parts],
                    [[split.boxes[piece] for piece in own] for own in split.parts],
                    _whole(split))


def layered(split):
    """The Grouping by floors, lowest first; small parts stay with the floor
    they stand next to, and the yard around a building stays where it is."""
    whole = _whole(split)
    least = MAIN_SHARE * box_around(whole).diagonal
    main = [part for part, box in enumerate(whole) if box.diagonal >= least]
    main = main or [max(range(len(whole)), key=lambda part: whole[part].diagonal)]
    upright = [part for part in main if not is_flat(whole[part], box_around(whole))]
    # A tree is no building, however large it is, unless there is nothing else.
    built = [part for part in upright if part not in split.plants]
    trees = split.plants if built else ()
    largest = max((whole[part] for part in built or upright), key=_area, default=None)

    def beside(part):
        return part in trees or _is_small(whole[part], largest)
    # What is much smaller and starts higher hangs on a building: it is no part.
    main = [part for part in main if part not in upright
            or not beside(part) or _stands_beside(whole[part], largest)]
    buildings, grounds = [], []
    for part in sorted(main, key=lambda part: -whole[part].diagonal):
        if part not in upright or beside(part):
            grounds.append([part])
            continue
        host = next((own for own in buildings if _stands_in(whole[part], whole[own[0]])), None)
        if host is None:
            buildings.append([part])
        else:
            host.append(part)
    units, boxes, place = [], [], {}
    for number, together in enumerate(buildings + grounds):
        pieces = [piece for part in together for piece in split.parts[part]]
        if number < len(buildings) and not split.plants.issuperset(together):
            floors = _floors(split, pieces)
        else:                       # what stays does not open either, plants have no floors
            floors = [(pieces, box_around(split.boxes[piece] for piece in pieces))]
        units.append([own for own, _box in floors])
        boxes.append([box for _own, box in floors])
        for floor, (own, _box) in enumerate(floors):
            place.update((piece, (number, floor)) for piece in own)
    settled = list(place)
    for part, own in enumerate(split.parts):
        if part not in main:
            middle = whole[part].middle
            host = min(settled, key=lambda piece: (split.boxes[piece].distance(middle),
                                                   split.boxes[piece].diagonal))
            number, floor = place[host]
            units[number][floor].extend(own)
    boxes = [[_with_hanging(split, unit, box) if floor and number < len(buildings) else box
              for floor, (unit, box) in enumerate(zip(own, around))]
             for number, (own, around) in enumerate(zip(units, boxes))]
    return Grouping([[piece for unit in own for piece in unit] for own in units], units, boxes,
                    [box_around(whole[part] for part in own) for own in buildings + grounds],
                    frozenset(range(len(buildings), len(units))) if buildings else frozenset())


def _with_hanging(split, pieces, ring):
    """The box *ring* of a floor's walls, down to where the lowest of its *pieces* starts: a
    small tower would hang into the floor below."""
    low = min((split.boxes[piece].low[1] for piece in pieces
               if _area(split.boxes[piece]) >= HANGS_SHARE * _area(ring)), default=ring.low[1])
    return Box((ring.low[0], min(low, ring.low[1]), ring.low[2]), ring.high)


def without_floors(split, group):
    """The Grouping *group*, but every piece of its buildings moves by itself;
    small parts stay with the piece they stand next to, the ground stays."""
    whole = _whole(split)
    least = MAIN_SHARE * box_around(whole).diagonal
    units, boxes = [], []
    for number, pieces in enumerate(group.parts):
        if number in group.ground:
            units.append([pieces])
            boxes.append(group.boxes[number])
            continue
        held = set(pieces)
        parts = [part for part, own in enumerate(split.parts) if held.issuperset(own)]
        largest = max(whole[part].diagonal for part in parts)
        main = [piece for part in parts if whole[part].diagonal >= min(least, largest)
                for piece in split.parts[part]]
        own_units = {piece: [piece] for piece in main}
        for piece in held.difference(main):
            middle = split.boxes[piece].middle
            own_units[min(main, key=lambda near: split.boxes[near].distance(middle))].append(piece)
        units.append(list(own_units.values()))
        boxes.append([split.boxes[piece] for piece in main])
    return Grouping([[piece for unit in own for piece in unit] for own in units], units, boxes,
                    group.whole, group.ground)


def ground_of(boxes):
    """The numbers of the parts in *boxes* that are the ground of the others: flat,
    wide and at the bottom."""
    whole = box_around(boxes)
    # From the ground, not from the foot of a deep foundation.
    lowest = whole.high[1] - (1.0 - STANDS_SHARE) * rise(whole)
    return frozenset(number for number, box in enumerate(boxes)
                     if box.diagonal >= MAIN_SHARE * whole.diagonal and is_flat(box, whole)
                     and box.low[1] < lowest)


def rooted(boxes, plants, ground):
    """The numbers of those *plants* that stand on the *ground*, not on a balcony."""
    if not ground:
        return frozenset()
    top = max(boxes[number].high[1] for number in ground)
    top += STANDS_SHARE * rise(box_around(boxes))
    return frozenset(number for number in plants if boxes[number].low[1] < top)


def is_flat(box, whole):
    """Whether the part in *box* is only ground in the model in *whole*: low,
    and not up in the air like a line of flags."""
    thin = FLAT_SHARE * whole.diagonal
    return _height(box) < thin and box.low[1] < whole.high[1] - rise(whole) + thin


def is_ground(box, whole):
    """Whether the part in *box* lies flat in the model in *whole*: a fence is as
    low as ground beside the field it stands on, but the highest thing there."""
    return is_flat(box, whole) and _height(box) <= GROUND_RISE * _height(whole)


def _is_small(box, largest):
    """Whether *box* is much smaller across than the *largest* building, and
    neither what that stands on, like stilts, nor a tower that is higher."""
    under = box.low[1] < largest.low[1] and _stands_in(box, largest)
    tower = box.high[1] > largest.high[1] and _area(box) >= LEAST_WIDE * _area(largest)
    return _area(box) < YARD_SHARE * _area(largest) and not under and not tower


def _stands_beside(box, largest):
    """Whether *box* stands on the ground that the *largest* building is on."""
    return box.low[1] < largest.low[1] + STANDS_SHARE * _height(largest)


def side_by_side(boxes, ground, ways=None):
    """exploded_layout.spread for whole buildings; what is only *ground* stays."""
    moving = [number for number in range(len(boxes)) if number not in ground]
    laid = spread([boxes[number] for number in moving], LAYERS,
                  ways and [ways[number] for number in moving])
    found = Layout([(0.0, 0.0, 0.0)] * len(boxes), [(0.0, 0.0, 0.0)] * len(boxes),
                   [*sorted(ground), *(moving[number] for number in laid.order)])
    for number, way, offset in zip(moving, laid.ways, laid.offsets):
        found.ways[number], found.offsets[number] = way, offset
    return found


def _stands_in(box, other):
    """Whether *box* stands mostly on the ground area of *other*."""
    across, deep = (min(box.high[axis], other.high[axis]) - max(box.low[axis], other.low[axis])
                    for axis in (0, 2))
    return min(across, deep) > 0.0 and across * deep >= INSIDE_SHARE * _area(box)


def stack(boxes):
    """The Layout that lifts floors (lowest first) off each other."""
    whole = box_around(boxes)
    # A low building with two floors would hardly open by its diagonal alone.
    gap = max(GAP_SHARE * whole.diagonal, LIFT_SHARE * rise(whole) / max(1, len(boxes) - 1))
    most = max(gap, MOST_LIFT * rise(whole) / max(1, len(boxes) - 1))
    lift, lifts = 0.0, [0.0]
    for below, above in zip(boxes, boxes[1:]):
        narrow = min(high - low for low, high in ((below.low[axis], below.high[axis])
                                                  for axis in (0, 2)))
        lift += (max(0.0, below.high[1] - above.low[1])
                 + min(most, max(gap, LOOK_IN * narrow)))
        lifts.append(lift)
    return Layout([(0.0, 1.0, 0.0)] * len(boxes), [(0.0, value, 0.0) for value in lifts],
                  list(range(len(boxes))))


def _whole(split):
    return [box_around(split.boxes[piece] for piece in own) for own in split.parts]


def floor_lines(boxes):
    """``(heights, eaves)``: where floors start between the pieces of a part in
    *boxes*, lowest first, and where its roof does, None without one."""
    whole = box_around(boxes)
    height = rise(whole)
    walls = _walls(boxes, height)
    cuts = sorted({box.low[1] for box in walls
                   if not any(_through(other, box.low[1]) > THROUGH_SHARE * height
                              for other in walls)})
    # Two that start at almost the same height are one.
    cuts = [cut for number, cut in enumerate(cuts)
            if number == 0 or cut - cuts[number - 1] > THROUGH_SHARE * height]
    edges = _with_base(cuts, walls, whole)
    return edges, _eaves(edges, walls, whole)


def _walls(boxes, height):
    """The tall and wide ones of *boxes*, in a part of this *height*."""
    tall = [box for box in boxes if _height(box) >= TALL_SHARE * height]
    widest = max(map(_area, tall), default=0.0)
    return [box for box in tall if _area(box) >= max(LEAST_WIDE * widest, WIDE_SHARE * max(
        _area(other) for other in tall
        if other is box or other.high[1] > box.low[1] + THROUGH_SHARE * height))]


def rise(box):
    """How high *box* stands: from the ground, where its foundation reaches
    below that (both games build on the height 0)."""
    return box.high[1] - (max(0.0, box.low[1]) if box.high[1] > 0.0 else box.low[1])


def _floors(split, pieces):
    """``(pieces, box of its walls)`` of each floor of a part, lowest first."""
    boxes, stories = split.boxes, split.stories
    later = {number for _cuts, numbers in stories.values() for number in numbers[1:]}
    uncut = [box_around(boxes[number] for number in stories[piece][1])
             if piece in stories else boxes[piece] for piece in pieces if piece not in later]
    edges, eaves = floor_lines(uncut)
    height = rise(box_around(uncut))
    edges = sorted({*edges, *(cut for piece in pieces if piece in stories
                              for cut in stories[piece][0])})
    edges = apart(edges, height)
    walls = _walls(uncut, height)
    floors = [[] for _edge in range(len(edges) + 2)]
    for piece in pieces:
        # Gables reach far up into a roof and still are walls.
        on_top = eaves is not None and boxes[piece].low[1] >= eaves - THROUGH_SHARE * height
        floors[-1 if on_top else _floor_of(boxes[piece], edges)].append(piece)
    floors = [own for own in floors if own]
    ground = max(boxes[piece].high[1] for piece in pieces) - height
    widest = max(map(_area, uncut))
    while len(floors) > 1 and _lies_about([boxes[piece] for piece in floors[0]], widest,
                                          ground + LOW_SHARE * height):
        floors[:2] = [floors[0] + floors[1]]
    found = []
    for own in floors:
        rings = [boxes[piece] for piece in own
                 if boxes[piece] in walls or piece in stories or piece in later]
        ring = box_around(rings or [max((boxes[piece] for piece in own), key=_area)])
        found.append((own, ring))
    return found


def apart(edges, height):
    """*edges* (lowest first) without those that start as good as where the one below
    does, in a part of this *height*."""
    return [edge for number, edge in enumerate(edges)
            if number == 0 or edge - edges[number - 1] > NEAR_SHARE * height]


def _lies_about(boxes, widest, top):
    """Whether *boxes* are bushes, benches and barrels on the ground and no floor
    that carries the others: none is wide, and none reaches higher than *top*."""
    return (max(map(_area, boxes)) < CARRIES_SHARE * widest
            and max(box.high[1] for box in boxes) < top)


def _eaves(cuts, walls, whole):
    """The height at which a roof starts that the walls below reach into; None
    without one."""
    if not walls:
        return None
    floor = max((cut for cut in cuts if cut < whole.high[1]), default=whole.low[1])
    roof = max(walls, key=lambda box: box.high[1])
    others = [box for box in walls if box is not roof]
    if (roof.low[1] > floor + ON_TOP_SHARE * (whole.high[1] - floor)
            and all(box.middle[1] < roof.low[1] or box.low[1] >= roof.low[1]
                    or (box.low[1] <= floor and _area(box) < _area(roof)) for box in others)):
        return roof.low[1]
    return None


def _with_base(cuts, walls, whole):
    """*cuts* with one more on a base that reaches up into the walls."""
    if not walls:
        return cuts
    base = min(walls, key=lambda box: box.low[1])
    inner = [cut for cut in cuts if cut > base.low[1]]
    ceiling = min(inner, default=whole.high[1])
    others = [box for box in walls if box is not base]
    if (base.high[1] < ceiling and all(box.middle[1] > base.high[1] for box in others)
            and base.high[1] < base.low[1] + ON_TOP_SHARE * (ceiling - base.low[1])):
        return sorted(cuts + [base.high[1]])
    return cuts


def _floor_of(box, edges):
    """The number of the floor that most of *box* is in."""
    limits = [-math.inf, *edges, math.inf]
    low, high = box.low[1], box.high[1]
    if high - low < 1e-6:
        return sum(edge <= low + 1e-6 for edge in edges)
    shares = [min(high, above) - max(low, below) for below, above in zip(limits, limits[1:])]
    return shares.index(max(shares))


def _through(box, cut):
    """How far *box* reaches past *cut* on the side where it reaches less."""
    return min(cut - box.low[1], box.high[1] - cut)


def _height(box):
    return box.high[1] - box.low[1]


def _area(box):
    return (box.high[0] - box.low[0]) * (box.high[2] - box.low[2])
