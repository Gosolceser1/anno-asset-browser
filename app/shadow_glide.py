"""The ends of the sun shadow map's parts glide while the camera moves.

What the picture shows changes a little with every frame, and with it where one
part of the map ends and the next begins; followed at once, the shadows' edges
jump. Both games mix last frame's ends into the new ones (``cLastFrameBlend`` in
csCalculateSplits of shadow.fx), the less the further the camera moved or turned.
PROVEN for each game on its own; its numbers are in shadow_partitions_1800 and
_117.
"""
from __future__ import annotations

import math
from dataclasses import dataclass

NOISE_STEPS = 255       # cBlueNoiseTex has 8 bits: parts mix in so many steps


@dataclass(frozen=True)
class Glide:
    """Every field was read from the game."""
    jump: float             # moving this far in a frame is a jump: no mixing
    jump_slope: float       # how the share changes with the distance
    turn: float             # cosine of a turn that is a jump
    turn_range: float
    most: float

    def share(self, moved, turned):
        """last frame's share for a camera that *moved* so far and whose
        directions ahead have the cosine *turned*."""
        near = _clamped((moved - self.jump) * self.jump_slope)
        return near * _clamped((_clamped(turned) - self.turn) / self.turn_range) * self.most


class Ends:
    """The ends of one view's parts, from frame to frame."""

    def __init__(self, glide, overlap):
        self.glide, self.overlap = glide, overlap
        self.moving = False     # the next frame of the same view differs
        self._last = None       # (parts, ends, eye, ahead)

    def forget(self):
        """What comes next is another scene."""
        self._last, self.moving = None, False

    def next(self, count, wanted, eye, ahead):
        """The ends to draw with when the frame shows *wanted*."""
        ends = tuple(wanted)
        if self.glide is not None and self._last is not None and self._last[0] == count:
            _count, before, last_eye, last_ahead = self._last
            share = self.glide.share(math.dist(eye, last_eye),
                                     sum(a * b for a, b in zip(ahead, last_ahead)))
            # Not the last part: its end is where the shadows stop.
            ends = tuple(end + (old - end) * share if part + 1 < count else end
                         for part, (end, old) in enumerate(zip(wanted, before)))
        self.moving = any(self._seen(end, goal) for end, goal in zip(ends, wanted))
        if not self.moving:
            ends = tuple(wanted)
        self._last = count, ends, tuple(eye), tuple(ahead)
        return ends

    def _seen(self, end, goal):
        """Whether the way left is more than one step of the noise that mixes
        two parts where they overlap."""
        return abs(end - goal) * NOISE_STEPS > goal * (self.overlap - 1.0)


def _clamped(value):
    return min(max(value, 0.0), 1.0)
