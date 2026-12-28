"""Where a small thing of the exploded view is now: a man walks on, and his box was
measured when the model was taken apart."""
from __future__ import annotations

from itertools import chain, product

import model_parts
import shared_geometry
from exploded_layout import Box


class ThingTracker:
    """Measures the things of one *model* that is split into *things*; *copies*: which
    of them each copy of a mesh is (model_parts.Split.copies)."""

    def __init__(self, model, things, copies=None):
        self._model, self._things, self._copies = model, things, copies or {}
        self._placed = {run.start: run.places for run in shared_geometry.placed_runs(model)}
        self._known = {}            # thing -> its corners by the joints that move them
        self._at = {}               # thing -> its first triangle
        self._last = None, {}       # the pose, thing -> its box in there

    def boxes(self, wanted, bones):
        """``{thing: its box}`` of *wanted* as the joints stand in *bones*; what no
        joint moves is not in there."""
        if not bones or getattr(self._model, "vertex_skin", None) is None:
            return {}
        if self._last[0] is not bones:
            self._last = bones, {}
        found = self._last[1]
        for thing in wanted:
            if thing not in found:
                if thing not in self._known:
                    triangles = self._things.triangles_of(thing)
                    self._known[thing] = model_parts.by_joints(self._model, triangles)
                    self._at[thing] = triangles[0] if triangles else None
                found[thing] = self._at_its_places(
                    thing, model_parts.posed_box(self._known[thing], bones))
        return {thing: found[thing] for thing in wanted if found[thing] is not None}

    def _at_its_places(self, thing, box):
        """*box* at all the places where *thing* is drawn."""
        start = self._at[thing]
        places = self._placed.get(start)
        if box is None or not places:
            return box
        corners = places.moved(list(product(*zip(box.low, box.high))))
        each = self._copies.get(start) or [thing] * len(places)
        return Box.of(chain.from_iterable(
            corners[place * 8:place * 8 + 8] for place, own in enumerate(each) if own == thing))
