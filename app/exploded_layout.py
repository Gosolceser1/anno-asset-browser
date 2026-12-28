"""Where the parts of an exploded view go: apart, but no further than needed.

Every part is a box. The parts are set down one after the other from the middle
outwards, and each moves along its direction until it is clear of those already
there. Nothing here knows about a model or a game.
"""
from __future__ import annotations

import math
from dataclasses import dataclass
from functools import cached_property

import exploded_ways

# Layers sets the parts down like Outward, but level; for the rest see exploded_layers.
LAYERS, OUTWARD, UPWARD, SIDEWAYS = "Layers", "Outward", "Upward", "Sideways"
LENGTHWAYS, DIAGONAL, AROUND = "Lengthways", "Diagonal", "Around"
EVERY_WAY, SPIRAL = "Every way", "Spiral"
FLOOR_PLANS, LAID_OUT = "Floor plans", "Laid out"       # see exploded_trays
DIRECTIONS = (LAYERS, FLOOR_PLANS, OUTWARD, AROUND, EVERY_WAY, UPWARD, SPIRAL, SIDEWAYS,
              LENGTHWAYS, DIAGONAL, LAID_OUT)
ROWS = (SIDEWAYS, LENGTHWAYS, DIAGONAL)     # all parts along one line
GAP_SHARE = 0.03        # free space between two parts, of the whole's diagonal
LARGE_SHARE = 0.8       # of the largest part's diagonal: it can be the one that stays
STRAIGHT_OUT = 1.5      # straight away from the middle, unless this much further
_NEAR = 1e-6


@dataclass(frozen=True)
class Box:
    low: tuple
    high: tuple

    @classmethod
    def of(cls, points):
        axes = list(zip(*points))
        return cls(tuple(map(min, axes)), tuple(map(max, axes))) if axes else None

    @cached_property
    def middle(self):
        return tuple((a + b) * 0.5 for a, b in zip(self.low, self.high))

    @cached_property
    def diagonal(self):
        return math.dist(self.low, self.high)

    def at(self, offset):
        return Box(tuple(a + b for a, b in zip(self.low, offset)),
                   tuple(a + b for a, b in zip(self.high, offset)))

    def moved(self, m):
        """The box around this one after the matrix *m* (column-major)."""
        x, y, z = self.middle
        a, b, c = ((high - low) * 0.5 for low, high in zip(self.low, self.high))
        middle = [m[i] * x + m[4 + i] * y + m[8 + i] * z + m[12 + i] for i in range(3)]
        reach = [abs(m[i]) * a + abs(m[4 + i]) * b + abs(m[8 + i]) * c for i in range(3)]
        return Box(tuple(p - r for p, r in zip(middle, reach)),
                   tuple(p + r for p, r in zip(middle, reach)))

    def distance(self, point, aside=1.0):
        """How far *point* is outside the box, 0 inside; *aside*: how much more
        the way sideways counts than that up or down."""
        (x, y, z), (a, b, c), (d, e, f) = point, self.low, self.high
        return math.hypot(max(a - x, x - d, 0.0) * aside, max(b - y, y - e, 0.0),
                          max(c - z, z - f, 0.0) * aside)

    def shared_with(self, other):
        """The share of the two boxes' common room, 0 to 1; flat ones count as
        a little thick."""
        thick = 0.01 * max(self.diagonal, other.diagonal)
        both = own = its = 1.0
        for a, b, c, d in zip(self.low, self.high, other.low, other.high):
            both *= max(0.0, min(b, d) - max(a, c) + thick)
            own *= b - a + thick
            its *= d - c + thick
        return both / (own + its - both) if own + its > both else 1.0


def box_around(boxes):
    """The box around all *boxes*, None for none."""
    boxes = list(boxes)
    if not boxes:
        return None
    return Box(tuple(map(min, zip(*(box.low for box in boxes)))),
               tuple(map(max, zip(*(box.high for box in boxes)))))


@dataclass(frozen=True)
class Layout:
    """*ways*: the unit direction of each box; *offsets*: how far each goes;
    *order*: their numbers, the one that stays first and the outermost last."""
    ways: list
    offsets: list
    order: list


def spread(boxes, direction, ways=None):
    """The Layout that parts *boxes* along *direction*. *ways*: the directions
    of an earlier one to keep, so that a second stage goes on from the first."""
    whole = box_around(boxes)
    gap = GAP_SHARE * whole.diagonal
    if direction in (LAYERS, OUTWARD, AROUND, EVERY_WAY):
        around = direction in (AROUND, EVERY_WAY)
        stays = _base(boxes, whole.middle if around else None)
        middle = whole.middle if around else boxes[stays].middle
        order = sorted(range(len(boxes)), key=lambda number: (
            number != stays, math.dist(boxes[number].middle, middle)))
    elif direction == SPIRAL:
        order = sorted(range(len(boxes)), key=lambda number: boxes[number].middle[1])
    else:
        line = ways[0] if ways else (0.0, 1.0, 0.0) if direction == UPWARD else (
            row_way(boxes, direction))
        order = sorted(range(len(boxes)), key=lambda number: sum(
            at * along for at, along in zip(boxes[number].middle, line)))
    found = [(0.0, 0.0, 0.0)] * len(boxes)
    offsets = list(found)
    placed = []
    for step, number in enumerate(order):
        box, start = boxes[number], 0.0
        if direction in (AROUND, EVERY_WAY):
            way, start = exploded_ways.outward(box, whole.middle, level=direction == AROUND)
        elif direction == SPIRAL:
            way, start = exploded_ways.up_the_spiral(box, whole, step, len(order))
        if ways is not None:
            way = ways[number]
        elif direction in (AROUND, EVERY_WAY, SPIRAL):
            pass
        elif direction in (LAYERS, OUTWARD):
            way = _way_out(box, middle, placed, gap, level=direction == LAYERS)
        else:
            way = line
        length = 0.0
        if placed:
            begins = box.at(tuple(start * value for value in way)) if start else box
            length = start + travel(begins, way, placed, gap)
        found[number] = way
        offsets[number] = tuple(length * value for value in way)
        placed.append(box.at(offsets[number]))
    if direction in ROWS:
        # To both sides alike, so that the model stays where one looks.
        now, home = box_around(placed), whole
        back = [(now.high[axis] - home.high[axis] + now.low[axis] - home.low[axis]) * 0.5
                if axis != 1 and abs(line[axis]) > _NEAR else 0.0 for axis in range(3)]
        offsets = [tuple(value - less for value, less in zip(offset, back)) for offset in offsets]
    return Layout(found, offsets, order)


def above_ground(boxes, ground, ways=None, direction=OUTWARD, rooted=frozenset()):
    """``spread`` along *direction* for whole parts, but the numbers in *ground* keep to the
    bottom: the topmost of them stays, and what stands on them is lifted clear. The
    trees, *rooted* in it, stay on it and only make way."""
    standing = [number for number in range(len(boxes)) if number not in ground | rooted]
    if not ground or not standing:
        return spread(boxes, direction, ways)
    gap = GAP_SHARE * box_around(boxes).diagonal
    laid = spread([boxes[number] for number in standing], direction,
                  ways and [ways[number] for number in standing])
    found = [(0.0, 0.0, 0.0)] * len(boxes)
    offsets = list(found)
    for number, way, offset in zip(standing, laid.ways, laid.offsets):
        found[number], offsets[number] = way, offset
    placed = [boxes[number].at(offsets[number]) for number in standing]
    lowest_last = sorted(ground, key=lambda number: -boxes[number].middle[1])
    for number in lowest_last:
        down = travel(boxes[number], (0.0, -1.0, 0.0), placed, gap)
        offsets[number] = (0.0, -down, 0.0)
        placed.append(boxes[number].at(offsets[number]))
    lift = -offsets[lowest_last[0]][1]
    offsets = [(x, y + lift, z) for x, y, z in offsets]
    middle = box_around(boxes).middle
    trees = sorted(rooted - ground, key=lambda number: math.dist(boxes[number].middle, middle))
    placed = [boxes[number].at(offsets[number]) for number in standing]
    axis = None         # a stair goes over them
    if direction in (SIDEWAYS, LENGTHWAYS) and not ways:
        axis = 0 if row_way(boxes, direction)[0] else 2
    for number in trees:
        way = ways[number] if ways else _way_aside(boxes[number], middle, placed, gap, axis)
        length = travel(boxes[number], way, placed, gap)
        found[number], offsets[number] = way, tuple(length * value for value in way)
        placed.append(boxes[number].at(offsets[number]))
    return Layout(found, offsets, [*lowest_last, *trees,
                                   *(standing[number] for number in laid.order)])


def _way_aside(box, middle, placed, gap, axis=None):
    """The shortest level way for *box* out from *middle*, along *axis* alone where
    one is given."""
    x, _y, z = (at - centre for at, centre in zip(box.middle, middle))
    ways = [(math.copysign(1.0, x), 0.0, 0.0), (0.0, 0.0, math.copysign(1.0, z))]
    if axis is not None:
        return ways[axis // 2]
    length = math.hypot(x, z)
    if length > _NEAR:
        ways.insert(0, (x / length, 0.0, z / length))
    return min(ways, key=lambda way: travel(box, way, placed, gap))


def _base(boxes, middle=None):
    """The box that stays: a large one, and the lowest of those, or the one nearest to
    the *middle*."""
    largest = max(box.diagonal for box in boxes)
    return min((number for number, box in enumerate(boxes)
                if box.diagonal >= LARGE_SHARE * largest),
               key=lambda number: boxes[number].middle[1] if middle is None
               else math.dist(boxes[number].middle, middle))


def row_side(boxes):
    """The axis along which *boxes* go to stand in a row: the short side of the
    whole, as they get past each other sooner, unless they stand side by side there
    already."""
    whole = box_around(boxes)
    wide, deep = (whole.high[axis] - whole.low[axis] for axis in (0, 2))
    short, long = (0, 2) if wide <= deep else (2, 0)
    way, gap = tuple(float(index == short) for index in range(3)), GAP_SHARE * whole.diagonal
    moves = any(travel(box, way, boxes[:number], gap) for number, box in enumerate(boxes))
    return short if moves else long


def row_way(boxes, direction):
    """The one way that all *boxes* go in a direction of ROWS: Lengthways is across
    Sideways, and Diagonal is as much up as it is along the x axis."""
    side = 0 if direction == DIAGONAL else row_side(boxes)
    if direction == LENGTHWAYS:
        side = 2 - side
    up = 1.0 if direction == DIAGONAL else 0.0
    length = math.hypot(1.0, up)
    return tuple(up / length if index == 1 else float(index == side) / length
                 for index in range(3))


def _way_out(box, middle, placed, gap, level):
    """Straight away from *middle*, or along the axis that is much shorter.
    Nothing goes down but what lies right below the middle; *level*: nothing
    goes down, nor up but what is right above."""
    away = [at - centre for at, centre in zip(box.middle, middle)]
    if math.hypot(away[0], away[2]) > gap:
        away[1] = 0.0 if level else max(0.0, away[1])
    elif level:
        away = [0.0, 1.0, 0.0]
    length = math.hypot(*away)
    if length < _NEAR:
        return (0.0, 1.0, 0.0)
    straight = tuple(value / length for value in away)
    ways = [tuple(math.copysign(1.0, away[axis]) if index == axis else 0.0 for index in range(3))
            for axis in range(3) if abs(away[axis]) > _NEAR]
    shortest = min(ways, key=lambda way: travel(box, way, placed, gap))
    if travel(box, straight, placed, gap) <= STRAIGHT_OUT * travel(box, shortest, placed, gap):
        return straight
    return shortest


def travel(box, way, placed, gap):
    """How far *box* goes along *way* until it is *gap* clear of every box in
    *placed*."""
    slack = _NEAR * (1.0 + gap)
    for axis in range(3):
        if not way[axis]:       # it does not move there: what it is clear of never blocks it
            low, high = box.low[axis], box.high[axis]
            placed = [other for other in placed if low < other.high[axis] + gap - slack
                      and high > other.low[axis] - gap + slack]
    if sum(map(bool, way)) == 1:
        return _past(box, way, placed, gap, slack)
    length = 0.0
    while True:
        # Written out: a building of a thousand pieces asks this millions of times.
        here = box.at(tuple(length * value for value in way))
        (left, bottom, back), (right, top, front) = here.low, here.high
        blocking = []
        for other in placed:
            low, high = other.low, other.high
            if (left < high[0] + gap - slack and right > low[0] - gap + slack
                    and back < high[2] + gap - slack and front > low[2] - gap + slack
                    and bottom < high[1] + gap - slack and top > low[1] - gap + slack):
                blocking.append(other)
        if not blocking:
            return length
        length = max(_clear_of(box, way, other, gap) for other in blocking)


def _past(box, way, placed, gap, slack):
    """``travel`` along one axis alone: past all of *placed* in the order it meets them."""
    axis = next(axis for axis in range(3) if way[axis])
    ahead = way[axis] > 0.0
    near, far = box.low[axis], box.high[axis]
    met = sorted((other.low[axis] - gap + slack - far if ahead
                  else near - other.high[axis] - gap + slack, number)
                 for number, other in enumerate(placed))
    length = 0.0
    for meets, number in met:
        if meets >= length:
            break               # it comes to stand before this one and all after it
        clear = _clear_of(box, way, placed[number], gap)
        if length < clear - slack:
            length = clear
    return length


def _clear_of(box, way, other, gap):
    """The way until *box* has passed *other* on one of the axes."""
    lengths = []
    for value, low, high, near, far in zip(way, box.low, box.high, other.low, other.high):
        if value > _NEAR:
            lengths.append((far + gap - low) / value)
        elif value < -_NEAR:
            lengths.append((near - gap - high) / value)
    return min(lengths)
