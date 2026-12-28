"""What a shot at a building meets first: points on its real walls, not on the boxes around its
pieces, which are mostly air where a wall is round or has a yard behind it.

A look of the viewer, not something the games do.
"""
from __future__ import annotations

import math

import assembly_ways

MOST = 6000             # points on a model, at the most
EACH = 3                # of those on one triangle at the most
SIDE = 3, 16            # so many to a side of a box: with many boxes, and with few
CLOSE = 0.03            # of the model's size: what is so near to a shot is in its way
CORNERS = ((1 / 3, 1 / 3), (0.6, 0.2), (0.2, 0.6))     # where on a triangle they are


def on_walls(split, triangles):
    """``{piece: its points}`` on the *triangles* of a model_parts.Split; what is no piece is left
    out. The larger ones have more. Slow: it is called beside the drawing."""
    pieces, found = len(split.boxes), {}
    step = max(1, len(triangles) // (8 * MOST))
    sizes = []
    for number in range(0, len(triangles), step):
        piece = split.piece_of[number]
        if piece < pieces:
            a, b, c = triangles[number][0]
            u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
            sizes.append((0.5 * math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2],
                                           u[0] * v[1] - u[1] * v[0]), piece, a, u, v))
    whole, wanted = sum(size[0] for size in sizes), 0.0
    for area, piece, a, u, v in sizes:
        wanted += MOST * area / (whole or 1.0)
        for s, t in CORNERS[:min(EACH, int(wanted))]:
            found.setdefault(piece, []).append(
                tuple(p + s * q + t * r for p, q, r in zip(a, u, v)))
        wanted -= int(wanted)
    return found


def on_boxes(boxes):
    """The same on the sides and the top of the *boxes*, for a model whose walls are not known."""
    found = {}
    each = min(SIDE[1], max(SIDE[0], int(math.sqrt(MOST / 5 / max(1, len(boxes))))))
    for piece, box in enumerate(boxes):
        own = found[piece] = []
        for i in range(each):
            for j in range(each):
                s, t = (i + 0.5) / each, (j + 0.5) / each
                x, y, z = (low + share * (high - low) for low, high, share in zip(
                    box.low, box.high, (s, t, s)))
                own += [(x, y, box.low[2]), (x, y, box.high[2]), (box.low[0], y, z),
                        (box.high[0], y, z), (x, box.high[1],
                                              box.low[2] + t * (box.high[2] - box.low[2]))]
    return found


class Sight:
    """The building as a shot sees it that comes the unit *way*. *points*: ``{number: points}``;
    what is so *near* to its line is met."""

    def __init__(self, points, way, near):
        flat = math.hypot(way[0], way[2]) or 1.0
        self._side = way[2] / flat, 0.0, -way[0] / flat
        self._up = (way[1] * self._side[2], way[2] * self._side[0] - way[0] * self._side[2],
                    -way[1] * self._side[0])
        self._near, self._first, self.seen = max(near, 1e-6), {}, []
        placed = []
        for number, own in points.items():
            for point in own:
                u, v, deep = (sum(a * b for a, b in zip(point, axis))
                              for axis in (self._side, self._up, way))
                cell = math.floor(u / self._near), math.floor(v / self._near)
                placed.append((u, v, deep, cell, number, point))
                self._first[cell] = min(deep, self._first.get(cell, math.inf))
        for u, v, deep, cell, number, point in placed:
            if deep <= self._before(cell) + self._near:
                self.seen.append((u, v, number, point))

    def _before(self, cell):
        """How deep the first thing in the way to that *cell* is."""
        return min(self._first.get((cell[0] + i, cell[1] + j), math.inf)
                   for i in (-1, 0, 1) for j in (-1, 0, 1))

    def middle_of(self, number, high=-math.inf):
        """The seen point of that *number* over the height *high* that is nearest to the middle of
        those, None when nothing of it is seen."""
        own = [seen for seen in self.seen if seen[2] == number and seen[3][1] >= high]
        if not own:
            return None
        u, v = (sum(seen[axis] for seen in own) / len(own) for axis in (0, 1))
        return min(own, key=lambda seen: math.hypot(seen[0] - u, seen[1] - v))[3]

    def spread(self, count, high):
        """``[(number, point)]``: *count* seen points over the height *high*, from one side to the
        other, by chance how high up."""
        own = sorted(seen for seen in self.seen if seen[3][1] >= high)
        found = []
        for turn in range(count if own else 0):
            part = own[turn * len(own) // count:(turn + 1) * len(own) // count] or own
            found.append(part[int(assembly_ways.chance(turn, 4) * len(part)) % len(part)][2:])
        return found


def way_down(toward, angle):
    """The unit way of what comes from *toward* (x, z) and falls at that *angle*."""
    return -toward[0] * math.cos(angle), -math.sin(angle), -toward[1] * math.cos(angle)


def seen_from(points, way, size):
    return Sight(points, way, CLOSE * size)
