"""What one sees of a model from outside: from its four sides and from above.

A floor's beams, floorboards and inner walls can have more surface than the
walls or the roof around them. A floor is called after what shows.
"""
from __future__ import annotations

import math
from collections import Counter

CELLS = 96              # along the model's longest side: the viewer's choice
# (across, up, along) as axes, and the ends of the last one to look from.
VIEWS = ((0, 1, 2, (False, True)), (2, 1, 0, (False, True)), (0, 2, 1, (True,)))


def seen(triangles, owners, box, pieces):
    """For each of *pieces* pieces, ``{material: cells of the views it fills}``.
    *triangles*: their corners; *owners*: ``(piece, material)`` of each; *box*:
    around all of them."""
    cell = max(b - a for a, b in zip(box.low, box.high)) / CELLS
    found = [Counter() for _piece in range(pieces)]
    if cell <= 0.0:
        return found
    looks = [(across, up, along, int((box.high[across] - box.low[across]) / cell) + 1,
              [(end, {}) for end in ends]) for across, up, along, ends in VIEWS]
    # In cells; most triangles are smaller than one and cover no middle.
    left, under, front = (value / cell + 0.5 for value in box.low)
    ceil = math.ceil
    for corners, owner in zip(triangles, owners):
        (a, b, c), (d, e, f), (g, h, i) = corners
        if a > d:
            a, d = d, a
        if b > e:
            b, e = e, b
        if c > f:
            c, f = f, c
        covers = (ceil((g if g < a else a) / cell - left) <= (g if g > d else d) / cell - left,
                  ceil((h if h < b else b) / cell - under) <= (h if h > e else e) / cell - under,
                  ceil((i if i < c else c) / cell - front) <= (i if i > f else f) / cell - front)
        if covers[0] + covers[1] + covers[2] < 2:
            continue
        for across, up, along, wide, views in looks:
            if not (covers[across] and covers[up]):
                continue
            flat = [((point[across] - box.low[across]) / cell,
                     (point[up] - box.low[up]) / cell, point[along]) for point in corners]
            for x, y, depth in _cells(*flat):
                spot = y * wide + x
                for end, known in views:
                    before = known.get(spot)
                    if before is None or (depth > before[0]) == end and depth != before[0]:
                        known[spot] = depth, owner
    for *_look, views in looks:
        for _end, known in views:
            for _depth, (piece, material) in known.values():
                found[piece][material] += 1
    return found


def _cells(a, b, c):
    """``(x, y, depth)`` of the cells whose middle a flat triangle covers."""
    low_x = math.ceil(min(a[0], b[0], c[0]) - 0.5)
    high_x = math.floor(max(a[0], b[0], c[0]) - 0.5)
    if low_x > high_x:
        return
    low_y = math.ceil(min(a[1], b[1], c[1]) - 0.5)
    high_y = math.floor(max(a[1], b[1], c[1]) - 0.5)
    if low_y > high_y:
        return
    size = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
    if not size:
        return
    for y in range(low_y, high_y + 1):
        for x in range(low_x, high_x + 1):
            to_x, to_y = x + 0.5 - a[0], y + 0.5 - a[1]
            second = (to_x * (c[1] - a[1]) - (c[0] - a[0]) * to_y) / size
            third = ((b[0] - a[0]) * to_y - to_x * (b[1] - a[1])) / size
            if second >= 0.0 and third >= 0.0 and second + third <= 1.0:
                yield x, y, a[2] + second * (b[2] - a[2]) + third * (c[2] - a[2])
