"""The ways that people walk around an object of the games, and what they do meanwhile.

The GLB says them (``rust/export/src/walks.rs``): a lead that is seen once, then a round that begins
again and again. Here the way becomes keys on Blender's timeline, and each of their movements a
strip, up to the end of the scene.
"""
import math

import bpy
from blender_smoke import number_of

STEPS = "Anno people"
MOST = 1000                             # rounds
SAME = 1e-3                             # of a frame


def configure_anno_walks(glb):
    """Gives everybody their way and their steps: how many people."""
    nodes = glb.doc.get("nodes") or ()
    told = {number: said["walks"] for number, node in enumerate(nodes)
            if (said := (node.get("extras") or {}).get("annoRda") or {}).get("walks")}
    found = {number_of(own): own for own in bpy.data.objects} if told else {}
    scene = bpy.context.scene
    second = scene.render.fps / scene.render.fps_base
    longest = max((own["length"] for number, own in told.items() if number in found), default=0.0)
    scene.frame_end = max(scene.frame_end, math.ceil(longest * second))
    count = 0
    for number, own in told.items():
        holds = found.get(number)
        if holds is None or own["length"] <= 0.0:
            continue
        times = _Times(own, second, scene.frame_end)
        _goes(holds, own, times)
        for part in holds.children_recursive:
            if part.type == "MESH":
                _comes(part, own, times)
            elif part.type == "ARMATURE" and part.animation_data:
                _steps(part, own, times)
        count += 1
    return count


class _Times:
    """What the frames of the scene are in the time of somebody's way."""

    def __init__(self, own, second, end):
        self.lead, self.second = own["lead"], second
        self.length, self.end = own["length"], end
        self.round = self.length - self.lead

    def of(self, begins, ends, more=0.0):
        """The frames of what lasts from *begins* to *ends*, each time that it comes: up to the end of the
        scene and *more* frames."""
        for again in range(MOST):
            if again and (ends <= self.lead or self.round <= 0.0):
                return
            by = again * self.round
            start = max(begins, self.lead) if again else begins
            if (start + by) * self.second > self.end + more:
                return
            if ends > start:
                yield (start + by) * self.second, (ends + by) * self.second, by


def _goes(holds, own, times):
    holds.rotation_mode = "QUATERNION"
    rows = own["keys"]
    keys = []
    more = own["length"] * times.second     # the end of the scene lies between two keys: the next one counts
    for at, row in enumerate(rows):
        after = rows[at + 1][0] if at + 1 < len(rows) else own["length"]
        keys.extend((frame, row) for frame, _end, _by in times.of(row[0], after, more))
    keys.sort(key=lambda own: own[0])
    # From y up to z up.
    _curves(holds, "location", keys, lambda row: (row[1], -row[3], row[2]))
    _curves(holds, "rotation_quaternion", keys, lambda row: (row[5], 0.0, 0.0, row[4]))
    _curves(holds, "scale", keys, lambda row: (row[6],) * 3)


def _curves(owner, path, keys, values, steps="LINEAR"):
    """The *keys* of all channels of that property: pairs of a frame and what *values* reads."""
    owner.keyframe_insert(path, frame=0)
    motion = owner.animation_data
    channels = motion.action.layers[0].strips[0].channelbag(motion.action_slot).fcurves
    rows = [(frame, values(row)) for frame, row in keys]
    kind = bpy.types.Keyframe.bl_rna.properties["interpolation"].enum_items[steps].value
    for curve in (own for own in channels if own.data_path == path):
        curve.keyframe_points.clear()
        curve.keyframe_points.add(len(rows))
        flat = [part for frame, row in rows for part in (frame, float(row[curve.array_index]))]
        curve.keyframe_points.foreach_set("co", flat)
        curve.keyframe_points.foreach_set("interpolation", [kind] * len(rows))
        curve.update()


def _comes(part, own, times):
    """Nothing of them is there while they are not seen at all."""
    marks = own["seen"]
    keys = []
    for at, (begins, share) in enumerate(marks):
        ends, then = marks[at + 1] if at + 1 < len(marks) else (own["length"], share)
        is_hidden = share <= 0.0 and then <= 0.0
        keys.extend((frame, (is_hidden,)) for frame, _end, _by in times.of(begins, ends))
    if any(hidden for _frame, (hidden,) in keys):
        keys.sort(key=lambda own: own[0])
        for name in ("hide_render", "hide_viewport"):
            _curves(part, name, keys, lambda row: row, "CONSTANT")


def _steps(figure, own, times):
    """A strip for each movement: the clip again and again, from the moment that the way says."""
    motion = figure.animation_data
    clips = {}
    for track in motion.nla_tracks:
        for strip in track.strips:
            clips.setdefault(track.name, (strip.action, strip.action_slot))
    runs = [(start, end, (one["since"] + by) * times.second, clips[one["plays"]])
            for one in own["plays"] if one["plays"] in clips
            for start, end, by in times.of(one["from"], one["to"])]
    if not runs:
        return
    motion.action = None                # it would lie over the strips
    track = motion.nla_tracks.new()
    track.name = STEPS
    for start, end, since, (action, slot) in sorted(runs, key=lambda own: own[:2]):
        first, last = _range(action, slot)
        long = last - first
        if long <= SAME:
            _strip(track, action, slot, (start, end), (first, first + 1.0))
            continue
        gone = (start - since) % long
        if SAME < gone < long - SAME:   # it has begun before
            until = min(end, start + long - gone)
            clip = first + gone, first + gone + until - start
            _strip(track, action, slot, (start, until), clip)
            start = until
        if end - start > SAME:
            _strip(track, action, slot, (start, end), (first, last))


def _range(action, slot):
    """The first and the last frame of what the *action* has for one figure."""
    channels = action.layers[0].strips[0].channelbag(slot).fcurves
    ranges = [own.range() for own in channels]
    return min(own[0] for own in ranges), max(own[1] for own in ranges)


def _strip(track, action, slot, frames, clip):
    after = max((own.frame_end for own in track.strips), default=0.0)
    strip = track.strips.new(action.name, math.ceil(max(after, frames[0])) + 1, action)
    strip.action_slot = slot
    strip.use_sync_length = False
    strip.action_frame_start, strip.action_frame_end = clip
    strip.scale = 1.0
    strip.repeat = max((frames[1] - frames[0]) / (clip[1] - clip[0]), 0.1)
    strip.frame_start, strip.frame_end = frames
    strip.extrapolation = "HOLD_FORWARD"    # no frame between two strips is without one
