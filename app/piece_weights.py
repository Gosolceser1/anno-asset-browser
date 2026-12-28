"""What the pieces of a building weigh, what each of them stands on, in which storey it is, and
how all that gives way when something heavy hits it: for the assembly and the taking apart of
the exploded view.

A look of the viewer, not something the games have: a piece is taken for a hollow box of
stone, and all sizes and times are made up here.
"""
from __future__ import annotations

import bisect
import heapq
import math
from typing import NamedTuple

from exploded_layout import box_around

NEAR = 0.01             # of the building's diagonal: what is nearer than this touches
UNDER = 0.15            # of the narrower one's width: so much lies over the other at least
GIVES = 0.014           # of the size of the motions: how far the whole building would give way
SINKS = 0.05            # seconds until that is furthest,
SETTLED = 0.45          # and until all is back
BESIDE = 0.35           # of it moves what is not under the blow
RATTLES = 0.005         # of that size: how far the lightest pieces rattle meanwhile,
RATTLING = 14.0         # and how often a second
MOST_FELT = 6           # so many blows are felt at once, the hardest,
LEAST_FELT = 0.0002     # and of that size: what moves nothing further than this is not
FIELDS = 32             # the ground is looked through in so many squares each way
LARGE = 0.12            # of the outside of the largest piece: what is smaller makes no storey,
CROSSES = 0.06          # of the building's height: so far one may reach into the next one,
THICK = 0.12            # and so high it is at least


def surface(box):
    """The outside of *box*."""
    wide, high, deep = (b - a for a, b in zip(box.low, box.high))
    return 2.0 * (wide * high + high * deep + deep * wide)


def weight(box, whole):
    """0 to 1: how heavy what is in *box* is beside the building in *whole*. The pieces are
    hollow, so their walls count and not the room in them."""
    return min(1.0, math.sqrt(surface(box) / max(surface(whole), 1e-12)))


def carriers(boxes):
    """For each of *boxes* the numbers of those that carry it: all that is under it and, where
    nothing there reaches up to its foot, the heavier ones that it hangs on. None begins
    higher up than what it carries, so there are no circles."""
    near = NEAR * box_around(boxes).diagonal if boxes else 0.0
    lowest = min((box.low[1] for box in boxes), default=0.0)
    order = sorted(range(len(boxes)), key=lambda number: (
        boxes[number].low[1], -surface(boxes[number]), number))
    found, beside = [()] * len(boxes), _Beside(boxes, near)
    for place, number in enumerate(order):
        box = boxes[number]
        before = [(order[own], boxes[order[own]]) for own in beside.then(place, box)]
        under = [other for other, below in before
                 if below.middle[1] < box.middle[1] and _overlaps(box, below)]
        stands = box.low[1] < lowest + near or any(
            boxes[other].high[1] > box.low[1] - near for other in under)
        if not stands:
            outside = surface(box)
            under += [other for other, near_it in before if other not in under
                      and surface(near_it) > outside and _touches(box, near_it, near)]
        found[number] = tuple(under)
    return found


class _Beside:
    """Which of *boxes* are over the same squares of the ground: what is not is nowhere
    *near* each other, and a model can have thousands of pieces."""

    def __init__(self, boxes, near):
        around = box_around(boxes) if boxes else None
        self._near = near
        self._low = around and (around.low[0] - near, around.low[2] - near)
        self._step = around and max(
            [around.high[axis] - around.low[axis] + 2.0 * near for axis in (0, 2)]) / FIELDS or 1.0
        self._there = {}

    def _squares(self, box):
        (left, front), near, step = self._low, self._near, self._step
        columns = range(int((box.low[0] - near - left) / step),
                        int((box.high[0] + near - left) / step) + 1)
        rows = range(int((box.low[2] - near - front) / step),
                     int((box.high[2] + near - front) / step) + 1)
        return [(column, row) for column in columns for row in rows]

    def then(self, place, box):
        """The places, in turn, of those asked for before that are beside *box*, whose own
        *place* is known from now on."""
        found = set()
        for square in self._squares(box):
            there = self._there.setdefault(square, [])
            found.update(there)
            there.append(place)
        return sorted(found)


def _overlaps(box, other):
    """Whether one of them is over the other, seen from above."""
    for axis in (0, 2):
        least = min(box.high[axis] - box.low[axis], other.high[axis] - other.low[axis])
        both = min(box.high[axis], other.high[axis]) - max(box.low[axis], other.low[axis])
        if both < UNDER * least or both < 0.0:
            return False
    return True


def _touches(box, other, near):
    return all(low < high + near and below < above + near for low, above, below, high in zip(
        box.low, box.high, other.low, other.high))


def turned_over(held):
    """The other way round: for each number those that it carries."""
    found = [[] for _own in held]
    for number, own in enumerate(held):
        for other in own:
            found[other].append(number)
    return found


def in_order(held, keys):
    """The numbers, the smallest of *keys* first, but each after all of its *held*."""
    waits, carried = [set(own) for own in held], turned_over(held)
    ready = [(keys[number], number) for number, own in enumerate(waits) if not own]
    heapq.heapify(ready)
    order = []
    while ready:
        _key, number = heapq.heappop(ready)
        order.append(number)
        for above in carried[number]:
            waits[above].discard(number)
            if not waits[above]:
                heapq.heappush(ready, (keys[above], above))
    return order


def all_under(held):
    """For each number all that carry it, also those that carry these."""
    found = {}
    for number in in_order(held, [0] * len(held)):
        found[number] = frozenset(held[number]).union(*(found[other] for other in held[number]))
    return [found[number] for number in range(len(held))]


def stacks(held):
    """The numbers in groups of what stands on each other, the largest group first."""
    group = list(range(len(held)))

    def first(number):
        while group[number] != number:
            group[number] = number = group[group[number]]
        return number
    for number, own in enumerate(held):
        for other in own:
            group[first(other)] = first(number)
    found = {}
    for number in range(len(held)):
        found.setdefault(first(number), []).append(number)
    return sorted(found.values(), key=len, reverse=True)


def storeys(boxes, ground):
    """[(how high its foot is, the numbers of those of *boxes* that are in it)] of each storey
    over the *ground*, the lowest first, cut where nothing large goes through: the floors of a
    house, its roof, the top of its tower."""
    if not boxes:
        return []
    outsides = [surface(box) for box in boxes]
    order = sorted(range(len(boxes)), key=lambda number: boxes[number].low[1])
    begins = [ground]           # what reaches into it is no storey of its own
    high, reached = box_around(boxes).high[1] - ground, ground
    for number in order:
        if outsides[number] < LARGE * max(outsides):
            continue
        foot = boxes[number].low[1]
        if foot > max(reached - CROSSES * high, begins[-1] + THICK * high):
            begins.append(foot)
        reached = max(reached, boxes[number].high[1])
    found = [[] for _foot in begins]
    for number in order:
        place = bisect.bisect_right(begins, boxes[number].middle[1]) - 1
        found[max(0, place)].append(number)
    return [(foot, own) for foot, own in zip(begins, found) if own]


class Blow(NamedTuple):
    """Something hits what stands: when, how *hard* (its weight), the unit way it came
    *along*, how high up, the *piece* that hits, and the pieces *under* it."""
    at: float
    hard: float
    along: tuple
    height: float
    pieces: frozenset
    under: frozenset


class GivesWay:
    """How far what stands is moved by *blows*: down or aside, quickly, and back slowly;
    most of all under the blow and high above the *ground*. The *light* pieces (their number
    -> 0 to 1) rattle."""

    def __init__(self, blows, ground, size, light=None):
        self._blows, self._ground, self._size = sorted(blows), ground, size
        self._light = light or {}

    def now(self, seconds):
        """Those of its blows that are felt now, for ``moved``: (the Blow, how far, how far
        that makes the lightest rattle)."""
        found = []
        for blow in self._blows:
            gone = seconds - blow.at
            if gone <= 0.0:
                break
            if gone < SETTLED:
                left, hard = 1.0 - gone / SETTLED, self._size * blow.hard
                felt = gone / SINKS * math.exp(1.0 - gone / SINKS) * left
                if GIVES * hard * felt > LEAST_FELT * self._size:
                    found.append((blow, GIVES * hard * felt, RATTLES * hard * left * left
                                  * math.sin(math.tau * RATTLING * gone)))
        return sorted(found, key=lambda one: -one[1])[:MOST_FELT]

    def moved(self, piece, middle, now):
        """The way of *piece*, whose *middle* is so high, for what ``now`` said."""
        ways, light = [0.0, 0.0, 0.0], self._light.get(piece, 0.0)
        for blow, far, rattles in now:
            if piece not in blow.pieces:
                over = blow.height - self._ground
                far *= min(1.0, max(0.0, (middle - self._ground) / over)) if over > 0.0 else 0.0
                far *= 1.0 if piece in blow.under else BESIDE
                for axis, share in enumerate((math.cos(piece), 0.5, math.sin(piece))):
                    ways[axis] += rattles * light * share
            for axis, share in enumerate(blow.along):
                ways[axis] += share * far
        return tuple(ways)
