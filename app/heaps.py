"""A heap of what has come down: how high the next piece comes to lie on it. Nothing hangs in
the air, and what is broken gives way under what is heavy: a piece rests on the highest quarter
of what is under it, the rest of it is pushed in.

A look of the viewer, not something the games do.
"""
from __future__ import annotations

FIELDS = 24             # the heap is measured in so many squares each way
HOLDS = 0.25            # the share of the ground under a piece that has to be as high as it lies


class Heap:
    """On the *ground*, a height, in the middle of the square that is *wide* each way about
    the point (x, z) *middle*; what lies further out counts as at its edge."""

    def __init__(self, middle, wide, ground):
        self._low = [at - 0.5 * wide for at in middle]
        self._step = max(wide, 1e-6) / FIELDS
        self._high = [[ground] * FIELDS for _row in range(FIELDS)]

    def _under(self, axis, middle, half):
        """The squares along that axis that are under what is there."""
        first, last = (min(FIELDS - 1, max(0, int((at - self._low[axis]) / self._step)))
                       for at in (middle - half, middle + half))
        return slice(first, last + 1)

    def holds(self, place, half):
        """How high something lies at the point (x, z) *place*, *half* as wide and deep."""
        own = self._under(1, place[1], half[1])
        found = sorted((high for row in self._high[self._under(0, place[0], half[0])]
                        for high in row[own]), reverse=True)
        return found[int(HOLDS * (len(found) - 1))]

    def lies(self, place, half, top):
        """Something lies there from now on, up to the height *top*."""
        own = self._under(1, place[1], half[1])
        for row in self._high[self._under(0, place[0], half[0])]:
            row[own] = [max(high, top) for high in row[own]]
