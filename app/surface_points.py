"""Where a name's line may touch a piece of the exploded view: on its surface.

The box around a gable, a tree or a few scattered pieces has much empty room at
its sides. For each piece the places of its surface next to the middles of its
box's four upright sides are kept, and a line ends at the best of those.
"""
from __future__ import annotations

import math
from itertools import chain

import triangle_faces

MOST_LOOKED_AT = 20000      # triangles of a model, evenly spread over it
SLACK = 0.02                # of a box's diagonal: a place this far outside is still in it


def sides(box):
    """The middles of the four upright sides of *box*."""
    x, y, z = box.middle
    return (box.low[0], y, z), (box.high[0], y, z), (x, y, box.low[2]), (x, y, box.high[2])


def points_of(model, split):
    """For each piece of *split* the places on it nearest to its box's sides."""
    count, own = len(model.triangles), {}       # piece -> those of its triangles looked at
    for number in range(0, count, max(1, count // MOST_LOOKED_AT)):
        if split.crowd and split.things.numbers[number] in split.crowd:
            continue            # they are drawn elsewhere, all over the piece
        own.setdefault(split.piece_of[number], []).append(number)
    pieces, asked, first = [], [], 0
    for whole, numbers in own.items():
        end = first + len(numbers)
        cuts, stories = split.stories.get(whole) or ((), (whole,))
        for piece, low, high in zip(stories, (-math.inf, *cuts), (*cuts, math.inf)):
            pieces.append(piece)
            asked.append((first, end, low, high, sides(split.boxes[piece])))
        first = end
    faces = triangle_faces.of(model, list(chain.from_iterable(own.values())))
    found = [[] for _box in split.boxes]
    for piece, places in zip(pieces, faces.nearest(asked)):
        found[piece].append(places)     # those of a story, and of what is on that story
    return [tuple(dict.fromkeys(_next_to(sides(box), own)))
            for box, own in zip(split.boxes, found)]


def _next_to(goals, found):
    """For each of *goals* the nearest of its places in each of *found*, if any."""
    for goal, *places in zip(goals, *found):
        there = [at for at in places if at]
        if there:
            yield min(there, key=lambda at: math.dist(at, goal))


def nearest(goal, pieces, points, offsets, box):
    """The place on *pieces*, moved by their *offsets*, that is next to *goal*;
    *goal* itself when none of theirs is in *box*."""
    slack = SLACK * box.diagonal
    low, high = [v - slack for v in box.low], [v + slack for v in box.high]
    found = [at for piece in pieces for at in (
        tuple(a + b for a, b in zip(point, offsets[piece])) for point in points[piece])
        if all(a <= v <= b for a, v, b in zip(low, at, high))]
    return min(found, key=lambda at: math.dist(at, goal), default=goal)
