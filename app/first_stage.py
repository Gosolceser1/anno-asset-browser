"""The building before its people: what a large package shows first.

A wonder with its crowd takes half a minute to open, and most of that is the
crowd. What stands still is shown before the people are even looked up; the whole
package takes its place later (view_state.swap). How many people make that worth
it is the viewer's choice, not a game rule.
"""
from __future__ import annotations

import copy
import time
from collections import Counter
from dataclasses import replace

import package_glb
import shared_parts
import view_state

LEAST_LATER = 200       # people; fewer hardly delay the picture
SPARE = 3               # hippodrome: both stages took 10.7 GB, 900 bytes a triangle are 4
LONGEST_WAIT = 20.0     # seconds for its first picture, then the loading goes on
NOTE = "Its people are being added"
FAILED = "Its people could not be added; the debug log says why"


def worth_it(people):
    """Whether *people* still to come are a reason to show the building before."""
    return people >= LEAST_LATER


class FirstStage:
    """What of a package stands still, and the call that takes its GLB."""

    def __init__(self, show, instances, rigs, skinned_keys):
        """*instances*: the package's placements without its people, numbered from 1;
        *rigs* has those that something moves or carries; *skinned_keys*: the parts with
        a skeleton."""
        self._show = show
        self.keys = set()       # the parts it needs
        self._instances = []
        self._placed = Counter()        # those parts -> how often each one stands there
        for number, instance in enumerate(instances, 1):
            rdm, owner, world, diffs, overrides = instance
            key = package_glb.instance_key(rdm, owner, diffs, overrides)
            if key in skinned_keys or (rigs.get(number) or {}).get("chain"):
                # It keeps its number, but no part has this name.
                instance = "", owner, world, diffs, overrides
            else:
                self.keys.add(key)
                self._placed[key] += 1
            self._instances.append(instance)

    def fits(self, parts):
        """Is there memory for the building twice? The whole package brings it again."""
        still = sum(_triangles(parts[key]) * times for key, times in self._placed.items()
                    if key in parts)
        return view_state.room_for(2 * still * SPARE)

    def show(self, parts, mirror_1800, options, trace_id=""):
        """Join the *parts* that are needed, by their keys, and show them.
        *options*: those of the whole package for merge_glb_instances."""
        own = {key: _own_copy(part) for key, part in parts.items() if key in self.keys}
        if own:
            glb, _textures = package_glb.merge_glb_instances(
                own, self._instances, None, trace_id=trace_id, mirror_1800=mirror_1800,
                **{name: value for name, value in options.items()
                   if name not in ("rigs", "sequences", "timelines")})
            self._show(glb)


def _triangles(part):
    """How many triangles a converted part has."""
    doc = shared_parts.open_part(part)[0]
    accessors = doc.get("accessors", ())
    return sum(accessors[primitive["indices"]]["count"] // 3
               for mesh in doc.get("meshes", ()) for primitive in mesh["primitives"]
               if "indices" in primitive)


def _own_copy(part):
    """*part* for one more merge: that writes the chosen colours into it."""
    if isinstance(part, shared_parts.SharedPart):
        return replace(part, doc=copy.deepcopy(part.doc))
    return part


def wait_until_drawn(viewer_now, model, cancelled):
    """Hold the loading thread until *model* is in the picture: Python runs one
    thread at a time, and the first picture took 16 s beside the loading.
    *viewer_now*: a call that gives the open 3D view."""
    until = time.monotonic() + LONGEST_WAIT
    while time.monotonic() < until and not cancelled():
        viewer = viewer_now()
        if getattr(viewer, "model", None) is model and (
                viewer._gl_failed or viewer._gpu_stats.get("frames")):
            return
        time.sleep(0.02)


def is_first(model):
    """Whether *model* waits for the rest of its package."""
    return bool(getattr(model, "first_stage", False))
