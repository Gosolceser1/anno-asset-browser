"""The directions of the exploded view that set things down beside each other on the
ground: all pieces in rows, or the floors of each building beside it.

Unlike in the others, each thing has a place to go to, not a way to go along. The sizes
are the viewer's own, not game rules.
"""
from __future__ import annotations

import math

from exploded_layers import ground_of, rise
from exploded_layout import GAP_SHARE, Box, Layout, box_around, travel

FLOOR_GAP = 0.06        # free space between two floors, of the whole's diagonal
RIGHT = (1.0, 0.0, 0.0) # the level way that the rows of floors go
BROADER = 1.5           # the rows of pieces are together so much wider than deep


def in_rows(boxes, ground=frozenset()):
    """The Layout that sets *boxes* down in rows, the deepest first, around where the
    whole stands. The numbers in *ground* stay, and the rows are just above them."""
    whole, still = box_around(boxes), (0.0, 0.0, 0.0)
    offsets = [still] * len(boxes)
    moving = [number for number in range(len(boxes)) if number not in ground]
    if not moving:
        moving, ground = list(range(len(boxes))), frozenset()
    gap = GAP_SHARE * whole.diagonal
    level = (max(boxes[number].high[1] for number in ground) + gap if ground
             else whole.high[1] - rise(whole))
    order = sorted(moving, key=lambda number: -_size(boxes[number], 2))
    area = sum((_size(boxes[number], 0) + gap) * (_size(boxes[number], 2) + gap)
               for number in moving)
    limit = max(math.sqrt(area * BROADER), max(_size(boxes[number], 0) for number in moving))
    rows, right = [[]], 0.0
    for number in order:
        wide = _size(boxes[number], 0)
        if rows[-1] and right + wide > limit:
            rows.append([])
            right = 0.0
        rows[-1].append((number, right))
        right += wide + gap
    deep = sum(_size(boxes[row[0][0]], 2) + gap for row in rows) - gap
    back = whole.middle[2] - deep * 0.5
    for row in rows:
        last, start = row[-1]
        left = whole.middle[0] - (start + _size(boxes[last], 0)) * 0.5
        depth = _size(boxes[row[0][0]], 2)      # the first of a row is the deepest
        for number, at in row:
            box = boxes[number]
            offsets[number] = (left + at - box.low[0], level - box.low[1],
                               back + (depth - _size(box, 2)) * 0.5 - box.low[2])
        back += depth + gap
    return Layout(offsets=offsets, order=[*sorted(ground), *order], ways=[still] * len(boxes))


def beside_the_house(boxes, floors, right=RIGHT):
    """The Layout that takes the upper floors of each building down: a row for each
    building, beside all of the model, the lowest floor stays where it is. *boxes*: of all
    that there is; *floors*: for each building the numbers of its floors, lowest first;
    *right*: the level way that the rows go."""
    whole, offsets = box_around(boxes), [(0.0, 0.0, 0.0)] * len(boxes)
    gap, ground = FLOOR_GAP * whole.diagonal, whole.high[1] - rise(whole)
    # All that stays is one, or a floor would come to stand in the yard.
    placed = [Box((whole.low[0], min(whole.low[1], ground), whole.low[2]), whole.high)]
    for own in floors:
        for number in own[1:]:
            box, (x, _y, z) = boxes[number], boxes[own[0]].middle
            start = x - box.middle[0], ground - box.low[1], z - box.middle[2]
            length = travel(box.at(start), right, placed, gap)
            offsets[number] = tuple(a + length * b for a, b in zip(start, right))
            placed.append(box.at(offsets[number]))
    # The highest are the last, so they leave first and nothing goes through them.
    level = {number: rank for own in floors for rank, number in enumerate(own)}
    order = sorted(range(len(boxes)), key=lambda number: level.get(number, 0))
    return Layout(offsets=offsets, order=order, ways=[(0.0, 0.0, 0.0)] * len(boxes))


def ground_pieces(split):
    """The numbers of the pieces of *split* (model_parts.Split) that are the ground."""
    parts = [box_around(split.boxes[piece] for piece in own) for own in split.parts]
    return frozenset(piece for part in ground_of(parts) for piece in split.parts[part])


def _size(box, axis):
    return box.high[axis] - box.low[axis]
