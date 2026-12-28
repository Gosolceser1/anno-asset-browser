"""The dashed lines between the floors of an open building, from corner to corner, as
architects draw them: they show what stands on what. The sizes are the viewer's choice.
"""
from __future__ import annotations

DASH, SPACE = 0.012, 0.008      # of the building's diagonal
SHORTEST = 0.02                 # of it: less room between two floors gets no lines
INSIDE = 0.03                   # of the floors' width: so far in from the corners


def between(below, above, diagonal):
    """The ``(from, to)`` dashes from the top of the floor in *below* to the foot of the
    one in *above*, at the corners of the ground that both cover."""
    foot, head = below.high[1], above.low[1]
    if head - foot < SHORTEST * diagonal:
        return []
    corners = []
    for axis in (0, 2):
        low, high = max(below.low[axis], above.low[axis]), min(below.high[axis], above.high[axis])
        if low >= high:
            return []               # one stands beside the other
        room = INSIDE * (high - low)
        corners.append((low + room, high - room))
    found, step = [], (DASH + SPACE) * diagonal
    for x in corners[0]:
        for z in corners[1]:
            for number in range(int((head - foot) / step) + 1):
                start = foot + number * step
                end = min(head, start + DASH * diagonal)
                if end > start:
                    found.append(((x, start, z), (x, end, z)))
    return found


def of(floors, diagonal):
    """The dashes between all of *floors*, the boxes of a building's, lowest first."""
    return [line for below, above in zip(floors, floors[1:])
            for line in between(below, above, diagonal)]
