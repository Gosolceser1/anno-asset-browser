"""The outline of a model in the picture, for names that follow it: a name stands
beside what is as high as it, not beside the far end of a long row.

It is the convex outline of the boxes, which changes smoothly while the camera
turns; along the boxes themselves the names would jump."""
from __future__ import annotations


class Outline:
    """Around *points* ``(x, y)`` of the picture."""

    def __init__(self, points):
        self._corners = _hull(points)

    def reach(self, top, bottom):
        """(the left, the right end) of the outline between two heights, or where it
        is nearest to them."""
        heights = [y for _x, y in self._corners]
        first, last = min(heights), max(heights)
        top, bottom = (min(max(y, first), last) for y in (top, bottom))
        found = [x for x, y in self._corners if top <= y <= bottom]
        for (x, y), (u, v) in zip(self._corners, self._corners[1:] + self._corners[:1]):
            for at in (top, bottom):
                if min(y, v) <= at <= max(y, v) and y != v:
                    found.append(x + (u - x) * (at - y) / (v - y))
        return min(found), max(found)


def _hull(points):
    """The corners of the convex outline of *points*, in order."""
    points = sorted(set(points))
    if len(points) < 3:
        return points
    found = []
    for row in (points, points[::-1]):
        half = []
        for point in row:
            while len(half) > 1 and _turn(half[-2], half[-1], point) <= 0.0:
                half.pop()
            half.append(point)
        found += half[:-1]
    return found


def _turn(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
