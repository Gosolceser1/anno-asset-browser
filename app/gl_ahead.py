"""Records the materials of a run of blocks before its first picture is drawn.

The first time a material is drawn all its settings are made and written down, the
second time they are compared with those of the one before (gl_material_states). For
the hologram of a large model that is thousands at once, and the picture stands still.
So a few are done in each frame before, as soon as the exploded view is open.
"""
from __future__ import annotations

import time

SECONDS = 0.001         # of a frame, until all are done
ROUNDS = 2              # write them down, then compare neighbours


class Ahead:
    """How far one run is."""

    def __init__(self):
        self._recorded, self._count, self._done = None, 0, 0

    def go_on(self, states, count, apply, clock=time.perf_counter):
        """Let ``apply(number)`` make the settings of some more of *count* blocks in
        *states* (MaterialStates, begun); from the first when those were forgotten."""
        if states.recorded is not self._recorded or count != self._count:
            self._recorded, self._count, self._done = states.recorded, count, 0
        until = clock() + SECONDS
        while self._done < ROUNDS * count:
            apply(self._done % count)
            self._done += 1
            if clock() >= until:
                return
