"""How Anno 117 lets an arrow fly.

Decoded in Anno117.exe, the same code in the analysed and in the installed one
(docs/anno117/engine/arrow-flight.md): 0x143bc2890 sets the place on the way, 0x143285910
the height. The arrow goes evenly to its target; its height is the parabola that
leaves at the ShotAngle and goes through the target, so there is no gravity to look up.
"""
from __future__ import annotations

import math
from typing import NamedTuple


class Flight(NamedTuple):
    """From *start* to *target* at *speed*, over the ground, leaving at *angle* degrees."""
    start: tuple
    target: tuple
    speed: float
    angle: float

    @property
    def far(self):
        """The way over the ground."""
        return math.hypot(self.target[0] - self.start[0], self.target[2] - self.start[2])

    @property
    def seconds(self):
        return self.far / self.speed

    def _curve(self):
        """The slope at the start and how fast it falls. The engine lets it fall by
        0.0005 at least; reaches() keeps clear of shots so steep that this matters."""
        far, slope = self.far, math.tan(math.radians(self.angle))
        return slope, (self.target[1] - self.start[1] - slope * far) / (far * far)

    def at(self, seconds):
        """``(the place, the direction)`` *seconds* after the shot."""
        far = self.far
        share = min(max(seconds / self.seconds, 0.0), 1.0)
        gone = far * share
        slope, fall = self._curve()
        x, _y, z = (a + (b - a) * share for a, b in zip(self.start, self.target))
        flat = [(b - a) / far for a, b in zip(self.start, self.target)]
        rise = slope + 2.0 * fall * gone
        long = math.hypot(1.0, rise)
        return ((x, self.start[1] + slope * gone + fall * gone * gone, z),
                (flat[0] / long, rise / long, flat[2] / long))


def reaches(height, angle):
    """How far away an archer has to stand to hit *height* above the bow."""
    return max(height, 0.0) / math.tan(math.radians(angle))
