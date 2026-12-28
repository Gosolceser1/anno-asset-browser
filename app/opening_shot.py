"""The camera's slow move while the floors of a building lift off: a little around it and
up, so that one looks into them. It ends at once when somebody else moves the camera.
"""
from __future__ import annotations

import time

AROUND = 0.75           # radians it goes around the building
LOOKS_DOWN = 0.46       # radians: from here one sees into the floors
LONGER = 1.25           # times the opening: the camera settles last
LONGEST_STEP = 0.05     # seconds: a slow frame does not make it jump


class OpeningShot:
    """Moves the camera of *viewer* along with an exploded_motion.Explosion that rises."""

    def __init__(self, viewer):
        self.viewer = viewer
        self._rise = None       # the floors_rise.Rise it goes with
        self._begun = self._left = None         # (yaw, pitch) at first, and as it left them
        self._played, self._last = 0.0, None

    def skip(self, rise):
        """Leave the camera where it is, also while *rise* plays: the film camera has it."""
        self._rise, self._begun = rise, None

    def step(self, rise, now=None):
        """Go on to the moment *now* (seconds); *rise*: the one that plays now, None
        without. True while the camera moves."""
        viewer, now = self.viewer, time.perf_counter() if now is None else now
        if rise is not None and rise is not self._rise:
            self._begun = self._left = viewer.yaw, viewer.pitch
            self._rise, self._played, self._last = rise, 0.0, now
        if self._begun is None:
            return False
        if (viewer.yaw, viewer.pitch) != self._left:
            self._begun = None              # the user has taken it
            return False
        self._played += min(LONGEST_STEP, now - self._last)
        self._last = now
        share = min(1.0, self._played / (LONGER * self._rise.seconds))
        eased = share * share * share * (share * (6.0 * share - 15.0) + 10.0)
        yaw, pitch = self._begun
        viewer.yaw = yaw + AROUND * eased
        viewer.pitch = pitch + max(0.0, LOOKS_DOWN - pitch) * eased
        self._left = viewer.yaw, viewer.pitch
        if share == 1.0:
            self._begun = None
        return True
