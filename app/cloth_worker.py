"""Simulates the cloth of the viewer beside the drawing, on another processor core.

This is for where rust/cloth is missing, which steps all of it in the viewer in less time. One
step of a large building's flags takes Python longer than a frame may (6 to 8 ms), so an
interpreter of its own does it (concurrent.futures, from Python 3.14 on). A picture shows the
step begun at the picture before it: one frame late, which nobody sees, and the picture never
waits. While a step takes longer than a frame, the next one covers the time of both, as the
solver does with a slow frame of the game.
"""
from __future__ import annotations

import os
import pickle
from array import array

import cloth_solver

try:
    from concurrent.futures import InterpreterPoolExecutor
except ImportError:     # an older Python: the viewer steps its cloth itself
    InterpreterPoolExecutor = None

# The log file is the viewer's: what is to be said goes back with the corners.
_FINDS_THE_APP = """
import sys, types
sys.path.insert(0, %r)
sys.modules["debug_tools"] = quiet = types.ModuleType("debug_tools")
quiet.log = quiet.exception = lambda *_said, **_fields: None
"""
LEAST_EDGES = 400       # of all cloths together: less is stepped faster than sent about


class Worker:
    """Steps the *runs* (viewer_cloth's parts, which have their places) elsewhere."""

    def __init__(self, runs):
        self._runs = runs
        self._pool = InterpreterPoolExecutor(1)
        # It knows nothing of the app yet, not even where this module is.
        self._pool.submit(exec, _FINDS_THE_APP % os.path.dirname(os.path.abspath(__file__)))
        self._step = self._pool.submit(_begin, pickle.dumps(runs, pickle.HIGHEST_PROTOCOL))
        self._waits = 0.0       # seconds that no step covers yet
        self.resets = 0         # how many cloths went back to rest

    def advance(self, dt, winds):
        """Go on by *dt* seconds with the *winds* of all runs. Returns the corners of the
        last step as viewer_cloth's vertex_ranges, or None while there are no new ones."""
        self._waits += dt
        if not self._step.done():
            return None
        found = self._step.result()     # raises what went wrong there
        self._step = self._pool.submit(_advance, self._waits, winds)
        self._waits = 0.0
        if found is None:
            return None
        self.resets, places, floats = found
        corners, at, ranges = array("f"), 0, []
        corners.frombytes(floats)
        for first_vertex, count in places:
            ranges.append((first_vertex, corners[at:at + count]))
            at += count
        return ranges


def worth_it(runs):
    """Whether *runs* are better stepped elsewhere. Ropes turn with the camera of the very
    picture they are in, so what has some stays here."""
    return (InterpreterPoolExecutor is not None and not cloth_solver.compiled()
            and not any(run.ropes for run in runs)
            and sum(len(run.state.mesh.edges) for run in runs if run.steps) >= LEAST_EDGES)


# -- in the other interpreter -------------------------------------------
_HERE = {}


def _begin(packed):
    _HERE["runs"] = pickle.loads(packed)


def _advance(dt, winds):
    places, floats = [], array("f")
    for run, wind in zip(_HERE["runs"], winds):
        if run.steps:
            run.state.step(dt, wind)
        for first_vertex, corners in run.ranges(None):
            places.append((first_vertex, len(corners)))
            floats += corners
    return (sum(run.state.resets for run in _HERE["runs"] if run.steps), places,
            floats.tobytes())
