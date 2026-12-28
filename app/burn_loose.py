"""What the burning hole leaves hanging in the air, so that it burns too.

A statue whose feet have burned away does not keep its spear up. The rest of the
model is split into the pieces that still hold together; a small one that reaches
neither the ground nor another piece, but did before, is loose.
"""
from __future__ import annotations

import math
from typing import NamedTuple

import burn_edge

MOST = 12               # pieces; gl_slice has room for no more
# Of the hole's radius:
REACH = 1.7             # how far around it is looked
LARGEST = 0.9           # half a piece's length: a larger one holds itself
SMALLEST = 0.015        # a smaller one is not seen
TOUCHES = 0.04          # what is this near holds it
WELD = 0.002            # corners this near are one
CELL = 0.15             # of the squares by which neighbours are found
MOST_ENDS = 40          # of a piece's corners that are looked at for what holds it
ROPE = 0.03             # of its length: half as wide is a rope, unless it is upright
LEANS = 0.3             # of its length: how far to the side a rope goes at least
TOGETHER = 0.09         # of the hole's radius: pieces this near side by side burn as one
WIDER = 1.25            # the fire around it than the piece itself
AT_ONCE = 1000          # small steps of work between two looks at the clock
STARTS = 0.7            # of burn_edge.SECONDS: when it catches fire
LASTS = 1.4             # seconds until it is gone


class Loose(NamedTuple):
    """The capsule around a loose piece: from *low*, where it catches fire, to *high*."""
    low: tuple
    high: tuple
    radius: float
    starts: float = STARTS * burn_edge.SECONDS      # seconds after the hole was lit


def now(pieces, seconds):
    """How far the Loose *pieces* have burned *seconds* after the hole was lit: as many
    capsules (low, high, radius) as burn already."""
    burning = []
    for low, high, radius, starts in pieces:
        share = min((seconds - starts) / LASTS, 1.0)
        if share > 0.0:
            burning.append(Loose(low, tuple(a + (b - a) * share for a, b in zip(low, high)),
                                 radius * min(1.0, 4.0 * share), starts))
    return tuple(burning)


def gone_at(pieces, place):
    """The second at which the fire has reached *place* in one of the Loose *pieces*;
    endless where none of them is."""
    first = math.inf
    for low, high, radius, starts in pieces:
        way = _minus(high, low)
        long = _dot(way, way)
        share = min(max(_dot(_minus(place, low), way) / long, 0.0), 1.0) if long else 0.0
        if math.dist(place, tuple(a + b * share for a, b in zip(low, way))) <= radius:
            first = min(first, starts + share * LASTS)
    return first


def _squares(low, high, side):
    """The squares of the ground, *side* wide, that a box from *low* to *high* covers."""
    return [(x, z) for x in range(math.floor(low[0] / side), math.floor(high[0] / side) + 1)
            for z in range(math.floor(low[2] / side), math.floor(high[2] / side) + 1)]


class _Pieces:
    """Corners joined to pieces (union-find)."""

    def __init__(self):
        self.of = {}

    def root(self, corner):
        of = self.of
        above = of.setdefault(corner, corner)
        while above != of[above]:
            of[above] = of[of[above]]
            above = of[above]
        of[corner] = above
        return above

    def join(self, a, b):
        self.of[self.root(a)] = self.root(b)


def _whole_edge(a, b, hole):
    """Whether the fire leaves the edge from *a* to *b* in one piece; both ends stay."""
    if math.dist(a, hole.centre) >= hole.radius + math.dist(a, b):
        return True                         # too far away to reach the hole
    crossed = [share for share in hole.crossings(a, b) if 0.0 < share < 1.0]
    return len(crossed) < 2


def _end(stays, gone, hole):
    """Where the fire ends the edge from the corner that *stays* to the other one."""
    shares = [share for share in hole.crossings(stays, gone) if 0.0 < share < 1.0]
    return [tuple(a + (b - a) * min(shares) for a, b in zip(stays, gone))] if shares else []


def _distance(point, triangle):
    """From *point* to the nearest place on *triangle*, and that place."""
    a, b, c = triangle
    ab, ac = _minus(b, a), _minus(c, a)
    ap = _minus(point, a)
    normal = (ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2],
              ab[0] * ac[1] - ab[1] * ac[0])
    area = _dot(normal, normal)
    if area > 1e-24:
        second = _dot(normal, (ap[1] * ac[2] - ap[2] * ac[1], ap[2] * ac[0] - ap[0] * ac[2],
                               ap[0] * ac[1] - ap[1] * ac[0])) / area
        third = _dot(normal, (ab[1] * ap[2] - ab[2] * ap[1], ab[2] * ap[0] - ab[0] * ap[2],
                              ab[0] * ap[1] - ab[1] * ap[0])) / area
        if second >= 0.0 and third >= 0.0 and second + third <= 1.0:
            at = tuple(x + y * second + z * third for x, y, z in zip(a, ab, ac))
            return math.dist(point, at), at
    best = None
    for start, end in ((a, b), (b, c), (c, a)):
        way = _minus(end, start)
        long = _dot(way, way)
        share = min(max(_dot(_minus(point, start), way) / long, 0.0), 1.0) if long else 0.0
        at = tuple(x + y * share for x, y in zip(start, way))
        far = math.dist(point, at)
        if best is None or far < best[0]:
            best = far, at
    return best


def _minus(a, b):
    return a[0] - b[0], a[1] - b[1], a[2] - b[2]


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _around(points):
    """The Loose around *points*, its low end first."""
    middle = tuple((min(axis) + max(axis)) / 2.0 for axis in zip(*points))
    one = max(points, key=lambda point: math.dist(point, middle))
    other = max(points, key=lambda point: math.dist(point, one))
    low, high = sorted((one, other), key=lambda point: point[1])
    way = _minus(high, low)
    long = _dot(way, way)
    wide = 0.0
    for point in points:
        share = min(max(_dot(_minus(point, low), way) / long, 0.0), 1.0) if long else 0.0
        wide = max(wide, math.dist(point, tuple(x + y * share for x, y in zip(low, way))))
    return Loose(low, high, wide)


def _is_rope(points):
    """Whether the piece with these corners is a rope: it holds nothing up."""
    around = _around(points)
    way = _minus(around.high, around.low)
    return (around.radius < ROPE * math.hypot(*way)
            and math.hypot(way[0], way[2]) > LEANS * math.hypot(*way))


def _joined(pieces, apart):
    """*pieces* (Loose, the largest first) without those that lie beside a larger one,
    no farther than *apart*: that one grows instead. A beam has many small parts."""
    found = []
    for piece in pieces:
        for number, large in enumerate(found):
            wide = max(_beside(end, large) for end in (piece.low, piece.high)) + piece.radius
            if wide <= max(apart, large.radius):
                found[number] = large._replace(radius=max(wide, large.radius))
                break
        else:
            found.append(piece)
    return found


def _beside(point, piece):
    """How far *point* is from the line in the middle of *piece*."""
    way = _minus(piece.high, piece.low)
    long = _dot(way, way)
    share = min(max(_dot(_minus(point, piece.low), way) / long, 0.0), 1.0) if long else 0.0
    return math.dist(point, tuple(x + y * share for x, y in zip(piece.low, way)))


def _near_hole(triangles, hole):
    """*triangles* without those that touch nothing in the box that is looked at."""
    side = (REACH + 2.0 * TOUCHES) * hole.radius
    (left, under, near), (right, over, far) = (
        [c - side for c in hole.centre], [c + side for c in hole.centre])
    for number, found in enumerate(triangles):
        if number % (AT_ONCE // 4) == 0:
            yield None
        if found is None:
            continue
        a, b, c = found[0]
        if not ((a[1] < under and b[1] < under and c[1] < under)
                or (a[1] > over and b[1] > over and c[1] > over)
                or (a[0] < left and b[0] < left and c[0] < left)
                or (a[0] > right and b[0] > right and c[0] > right)
                or (a[2] < near and b[2] < near and c[2] < near)
                or (a[2] > far and b[2] > far and c[2] > far)):
            yield found


def _stand(held, small, ropes):
    """Which pieces stand: *held* on something large, or on one that stands itself and
    is not one of the *ropes*. Until nothing new does."""
    stands = {root for root, by in held.items() if by - small}
    while True:
        more = {root for root, by in held.items()
                if root not in stands and (by & stands) - ropes}
        if not more:
            return stands
        stands |= more


def left_hanging(triangles, hole, ground):
    """Goes through *triangles* (burn_points.triangles_near, REACH around the hole);
    gives None now and then, and the Loose pieces at the end, the largest first."""
    radius, weld = hole.radius, WELD * hole.radius
    after, torn = _Pieces(), []             # torn: the edges that burn through
    places, stays, near = {}, {}, []        # near: corners, their keys
    known = {}                              # corner -> its key
    cut = {}                    # corner -> where the fire ends the edges that go from it
    for found in _near_hole(triangles, hole):
        if found is None:
            yield None
            continue
        keys = []
        near.append((found[0], keys))
        for corner in found[0]:
            key = known.get(corner)
            if key is None:
                x, y, z = corner
                key = known[corner] = round(x / weld), round(y / weld), round(z / weld)
                if key not in places:
                    places[key] = corner
                    stays[key] = not hole.is_gone(corner)
                    after.root(key)
            keys.append(key)
        one, two, three = keys
        for a, b in ((one, two), (two, three), (three, one)):
            if stays[a] and stays[b] and _whole_edge(places[a], places[b], hole):
                after.join(a, b)
                continue
            torn.append((a, b))
            if stays[a] or stays[b]:
                for stay, gone in ((a, b), (b, a)):
                    if stays[stay]:
                        cut.setdefault(stay, []).extend(_end(places[stay], places[gone], hole))
    before = _Pieces()                      # of the pieces that are left, and what is gone
    for number, (a, b) in enumerate(torn):
        if number % AT_ONCE == 0:
            yield None
        before.join(after.root(a), after.root(b))
    hurt, groups = set(), {}
    for number, (key, left) in enumerate(stays.items()):
        if number % AT_ONCE == 0:
            yield None
        if left:
            groups.setdefault(after.root(key), []).append(key)
        else:
            hurt.add(before.root(after.root(key)))
    small, tiny, worked = {}, set(), 0
    for root, keys in groups.items():
        worked += 4 + len(keys)
        if worked >= AT_ONCE // 2:
            worked = 0
            yield None
        points = [places[key] for key in keys]
        points += [end for key in keys for end in cut.get(key, ())]
        low = [min(axis) for axis in zip(*points)]
        high = [max(axis) for axis in zip(*points)]
        half = math.dist(low, high) / 2.0
        outside = any(abs(x - c) > REACH * radius for end in (low, high)
                      for x, c in zip(end, hole.centre))
        if half <= SMALLEST * radius:
            tiny.add(root)              # not seen, and holds nothing
        elif (half < LARGEST * radius and not outside
                and low[1] > ground + 0.1 * radius):
            small[root] = points, low, high
    yield None
    held, burned = {}, set()
    touch = TOUCHES * radius
    ends = {}                   # a flag hangs by its side: any corner may hold a piece
    for root, (points, _low, _high) in small.items():
        points = sorted(set(points), key=lambda point: point[1])
        ends[root] = points[::-(-len(points) // MOST_ENDS)]
        held[root] = set()
        if before.root(root) in hurt:
            burned.add(root)
    boxes = {root: ([min(axis) - touch for axis in zip(*points)],
                    [max(axis) + touch for axis in zip(*points)])
             for root, points in ends.items()}
    stands = set()
    ropes = {root for root, (points, _low, _high) in small.items() if _is_rope(points)}
    side, at = CELL * radius, {}
    for root, box in boxes.items():
        for square in _squares(*box, side):
            at.setdefault(square, []).append(root)
    worked = 0
    for triangle, keys in near:
        worked += 12
        if worked >= AT_ONCE:
            worked = 0
            yield None
        a, b, c = triangle
        bottom = min(a[0], b[0], c[0]), min(a[1], b[1], c[1]), min(a[2], b[2], c[2])
        top = max(a[0], b[0], c[0]), max(a[1], b[1], c[1]), max(a[2], b[2], c[2])
        squares = _squares(bottom, top, side)
        close = {root for square in squares for root in at.get(square, ()) if root in boxes}
        worked += 6 * len(close) + len(squares)
        firm = []
        for root in close:
            low, high = boxes[root]
            if (bottom[0] > high[0] or top[0] < low[0] or bottom[1] > high[1]
                    or top[1] < low[1] or bottom[2] > high[2] or top[2] < low[2]):
                continue
            others = {after.root(key) for key in keys if stays[key]}
            holds = others - tiny if others else {None}
            if root in others:
                continue
            whole = len(others) == 1 and all(stays[key] for key in keys)
            if holds <= held[root] and (root in burned or whole):
                continue                # nothing new to find out here
            worked += 4 * len(ends[root])
            for end in ends[root]:
                if any(x < a - touch or x > c + touch for x, a, c in zip(end, bottom, top)):
                    continue
                far, place = _distance(end, triangle)
                if far <= touch:
                    if hole.is_gone(place):
                        burned.add(root)        # what it stood on is gone
                    else:
                        held[root] |= holds
                        if root not in ropes and (
                                held[root] - small.keys() or held[root] & stands):
                            firm.append(root)
                            break
        for root in firm:       # it stands: nothing more to find out about it
            del boxes[root]
        stands.update(firm)
    stands = _stand(held, small.keys(), ropes)
    loose = burned - stands - ropes
    # A rope hangs from both its ends: it goes with what it was tied to.
    loose |= {root for root in ropes if held[root] & loose
              or any(root in held[other] for other in loose)}
    pieces = [_around(small[root][0]) for root in loose]
    pieces.sort(key=lambda piece: -math.dist(piece.low, piece.high))
    yield [piece._replace(radius=piece.radius * WIDER + 0.02 * radius)
           for piece in _joined(pieces, TOGETHER * radius)[:MOST]]
