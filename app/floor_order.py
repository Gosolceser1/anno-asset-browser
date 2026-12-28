"""What tells the floors of an open building apart: a name that no other floor has,
and the order of the names beside it. They stand as the floors lie on each other, with
the yard and the ground under them, and a deep foundation under those, however that
looks from where the camera is."""
from __future__ import annotations

from collections import Counter

GROUND, YARD = 0, 1     # what a building stands on, and what stays around it: the lowest first
UNDER = 2               # how many of them


def each_its_own(names):
    """The first of the *names* of each floor. Where floors share that one, the first
    that no other floor has at all, "" without one."""
    first = [own[0] if own else "" for own in names]
    times = Counter(first)
    floors = Counter(name for own in names for name in set(own))
    return [name if times[name] == 1 else next((other for other in own if floors[other] == 1), "")
            for name, own in zip(first, names)]


def stacked(lands, floors, heights=None):
    """``above(key, other)`` for the names of *lands* (part, unit) -> GROUND, YARD or None:
    whether that of *key* belongs over the *other* one. *floors*: whether units are floors.
    *heights*: key -> where what it names has its low end and its middle."""
    def is_deep(floor, land):
        """Whether a lowest *floor* is more under than over the low end of *land*."""
        return bool(heights) and floor[1] == 0 and heights[floor][1] < heights[land][0]

    def level(key):
        if lands[key] is not None:
            return lands[key]
        return None if key[1] is None else UNDER

    def above(key, other):
        here, there = level(key), level(other)
        if not floors or None in (here, there):     # a tree stands where it stands
            return False
        if here < UNDER == there and is_deep(other, key):
            return True
        if there < UNDER == here and is_deep(key, other):
            return False
        return here > there or (here == there == UNDER and key[0] == other[0]
                                and key[1] > other[1])
    return above


def in_order(layout, above):
    """*layout* (exploded_labels.layout_of) with the names of each column in the order
    that *above* asks for, the others as near to their place as can be."""
    left = sorted(layout, key=lambda key: layout[key][1])
    found = {}
    while left:
        key = next((key for key in left if not any(
            above(other, key) and layout[other][0] == layout[key][0]
            for other in left if other != key)), left[0])
        found[key] = layout[key][0], len(found)
        left.remove(key)
    return found
