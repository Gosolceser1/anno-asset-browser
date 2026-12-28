"""How a building that was taken apart is there again: every piece goes home from where it lies,
softly and by itself, the lowest and heaviest first. It is not the effect run backwards: then
each blow would be a kick without a cause.

A look of the viewer, not something the games do.
"""
from __future__ import annotations

import math

LASTS = 0.45            # of the way back: so long each piece is on its way,
GROUND = 0.5            # and the ground with all that stands on it, which goes first
ARC = 0.12              # of how far it goes over the ground: so high it is lifted over the others
SEEN = 0.35             # of its way: until then all of what had faded is there
STILL = (0.0, 0.0, 0.0)


def soft(share):
    """0 to 1 without any jerk: it starts and ends still, and speeds up and brakes softly."""
    share = min(1.0, max(0.0, share))
    return share ** 3 * (share * (6.0 * share - 15.0) + 10.0)


class WayHome:
    """For a disassembly.Disassembly with *ways* (piece -> its Leaving) whose pieces have the
    *boxes*. All times are shares of the way back."""

    def __init__(self, ways, boxes):
        low, large = {}, {}
        for piece, way in ways.items():
            low[way] = min(low.get(way, math.inf), boxes[piece].low[1])
            large[way] = max(large.get(way, 0.0), boxes[piece].diagonal)
        own = sorted(low, key=lambda way: (round(low[way], 2), -way.weight))
        # Each waits for as much as it is large itself: else the hundreds of small things at the
        # foot would take up the time, and the walls would all come at the end.
        until = sum(large[way] for way in own[:-1]) or 1.0
        begins, before = {}, 0.0
        for way in own:
            begins[way] = (1.0 - LASTS) * before / until
            before += large[way]
        self._begins = {piece: begins[way] for piece, way in ways.items()}

    def share(self, piece, gone):
        """How far *piece* is home, 0 to 1, after the share *gone*."""
        begins = self._begins.get(piece)
        return self.ground(gone) if begins is None else soft((gone - begins) / LASTS)

    @staticmethod
    def ground(gone):
        """The same for the ground and who stands on it."""
        return soft(gone / GROUND)


def way_of(way, share):
    """What is left of the *way* that something lies off its place."""
    if share >= 1.0:
        return STILL
    left, (x, y, z) = 1.0 - share, way
    return x * left, y * left + ARC * math.hypot(x, z) * math.sin(math.pi * share), z * left


def angle_of(angle, share):
    """The same for its turn, the shorter way round."""
    return math.remainder(angle, math.tau) * (1.0 - share)


def faded_of(faded, share):
    return faded * (1.0 - soft(share / SEEN))


def pose_of(pose, share):
    """The same for a ``(way, quaternion, pivot)`` of a chunk (shards)."""
    way, (x, y, z, w), pivot = pose
    if w < 0.0:
        x, y, z, w = -x, -y, -z, -w
    half = math.acos(min(1.0, w))
    size = math.sin(half)
    if size < 1e-6:
        return way_of(way, share), (0.0, 0.0, 0.0, 1.0), pivot
    left = half * (1.0 - share)
    much = math.sin(left) / size
    return way_of(way, share), (x * much, y * much, z * much, math.cos(left)), pivot
