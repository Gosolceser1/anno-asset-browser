"""How much room a moving model needs, for the camera.

Every vertex is put where it is at a few moments of the clip. People walk
around in a building, so most of a crowd cannot change the picture: whoever
stays inside what the building fills, however they move (crowd_reach) or with the
box around them, is left out.
"""
from __future__ import annotations

import crowd_reach
import framing
import shared_geometry
from rdm_skin import IDENTITY


def at_rest(model, yaw, pitch):
    """What a framing.Outline needs of the points of *model* as it is in its file."""
    points = []
    surface = getattr(model, "surface", None)
    for block, first, last in (surface.between(0, len(surface)) if surface is not None
                               else ((None, 0, len(model.triangles)),)):
        if block is not None and block.primitive is not None:
            points += block.primitive.outer(yaw, pitch)
        else:
            points += [corner for triangle in model.triangles[first:last]
                       for corner in triangle[0]]
    return points


def moved_points(model, ranges, poses, walking=None):
    """The vertices of the triangles in *ranges* in each of *poses* (lists of
    joint matrices). *walking*: a list that gets the points of the people and
    animals of a building instead."""
    corners = {}        # (joints, weights) -> the points it moves
    for start, stop in ranges:
        for record, points in shared_geometry.moved_points(model, start, stop):
            corners.setdefault(record, set()).update(points)
    posed = []
    actors = getattr(model.skin, "actor_slots", ())
    for influence, positions in corners.items():
        joints, weights = influence or ((), ())
        total = sum(weights)
        if total <= 0.0:
            posed.extend(positions)
            continue
        walks = walking is not None and any(
            slot in actors for slot, weight in zip(joints, weights) if weight > 0.0)
        into = walking if walks else posed
        moving = [(slot, weight) for slot, weight in zip(joints, weights)
                  if weight > 0.0 and slot >= 0]
        placed = []     # its joints' matrices in the poses already done
        for matrices in poses:
            used = [(matrices[slot], weight) for slot, weight in moving
                    if slot < len(matrices)]
            if used not in placed:
                placed.append(used)
                into.extend(_moved(positions, used, total))
    return posed


def _moved(positions, used, total):
    """*positions* moved by *used*, (matrix, weight) pairs whose weights make *total*."""
    if len(used) == 1 and used[0][1] == total == 1.0:
        m = used[0][0]
        return [(m[0] * px + m[4] * py + m[8] * pz + m[12],
                 m[1] * px + m[5] * py + m[9] * pz + m[13],
                 m[2] * px + m[6] * py + m[10] * pz + m[14]) for px, py, pz in positions]
    points = []
    for px, py, pz in positions:
        x = y = z = 0.0
        for matrix, weight in used:
            x += (matrix[0] * px + matrix[4] * py + matrix[8] * pz + matrix[12]) * weight
            y += (matrix[1] * px + matrix[5] * py + matrix[9] * pz + matrix[13]) * weight
            z += (matrix[2] * px + matrix[6] * py + matrix[10] * pz + matrix[14]) * weight
        points.append((x / total, y / total, z / total))
    return points


class _Crowd:
    """The people of *model*, each posed only when the picture needs it. What it
    needs is added to *walking*."""

    def __init__(self, model, poses, walking):
        self.model, self.poses, self.walking = model, poses, walking
        self.reach = crowd_reach.of(poses)
        self.ranges = {}        # start -> stop of the triangles that are left to it
        self._waiting = []      # (cubes that hold someone, what to do once those matter)

    def copy(self, run, boxes):
        """A repeated primitive: the corners of the box around it count."""
        self._wait(run, boxes, lambda: self.walking.extend(
            shared_geometry.box_corners(boxes, run.shift, self.poses)))

    def first(self, run, boxes):
        """What the copies repeat, or what is there once: its vertices count."""
        self.ranges[run.start] = stop = run.start + run.count

        def pose():
            self.walking.extend(
                moved_points(self.model, [(run.start, stop)], self.poses, self.walking))

        def box():
            corners = shared_geometry.box_corners(boxes, run.shift, self.poses)
            self._waiting.append(([(*corner, 0.0) for corner in corners], pose))
        self._wait(run, boxes, box)

    def _wait(self, run, boxes, then):
        cubes = self.reach and self.reach.room(run.source, boxes, run.shift)
        if cubes:
            self._waiting.append((cubes, then))
        else:
            then()

    def pose_all(self):
        while self._waiting:
            _cubes, then = self._waiting.pop()
            then()

    def extent(self, rim, yaw, pitch):
        """The framing.extent of the points *rim* and of everybody."""
        while True:
            known = len(self.walking)
            seen = framing.extent(rim + self.walking, yaw, pitch)
            while len(self.walking) == known:
                within = framing.Within(seen, yaw, pitch)
                waiting, self._waiting, out = self._waiting, [], []
                for one in waiting:
                    (self._waiting if within(one[0]) else out).append(one)
                if not out:
                    return seen
                for _cubes, then in out:
                    then()


def _still_points(model, ranges, poses, yaw, pitch, crowd):
    """``(points, ranges)``: what a framing.Outline needs of the primitives in
    *ranges* that stand as they are in all of *poses*, and where the rest is. What
    is there once and somebody's of *crowd* is left to it."""
    surface = getattr(model, "surface", None)
    if surface is None:
        return [], ranges
    actors = getattr(model.skin, "actor_slots", ())
    known = {}

    def stands(record):
        found = known.get(record)
        if found is None:
            slots = [slot for slot, weight in zip(*record) if weight > 0.0]
            found = known[record] = bool(slots) and actors.isdisjoint(slots) and all(
                0 <= slot < len(matrices) and list(matrices[slot]) == IDENTITY
                for matrices in poses for slot in slots)
        return found

    points, rest = [], []
    for start, stop in ranges:
        for block, first, last in surface.between(start, stop):
            if block.primitive is None or last - first != block.count or block.shift:
                rest.append((first, last))
            elif isinstance(block.skin, tuple) and stands(block.skin):
                points += block.primitive.outer(yaw, pitch)
            elif not (crowd.reach and isinstance(block.skin, dict) and _is_left_to(
                    crowd, shared_geometry.Run(first, block.count, first, 0), actors)):
                rest.append((first, last))
    return points, rest


def _is_left_to(crowd, run, actors):
    """Leave the primitive of *run* to *crowd* if all of it is on *actors*."""
    if actors.isdisjoint(crowd.model.vertex_skin[run.start * 3][0]):
        return False
    boxes = shared_geometry.boxes(crowd.model, run)
    if not boxes or any(joint not in actors for joint, *_box in boxes):
        return False
    crowd.first(run, boxes)
    return True


def of(model, poses, yaw, pitch):
    """``(framing.extent, framing.Outline)`` of *model* in *poses*, or None without
    a point. The outline is of what stands still: who walks past a building does
    not make its picture smaller."""
    walking = []
    crowd = _Crowd(model, poses, walking)
    posed = shared_geometry.copies_bounds(
        model, poses, getattr(model.skin, "actor_slots", ()), walking, crowd)
    left_out = dict(crowd.ranges)
    # What is drawn at places of its own is nowhere else (copies_bounds has them).
    left_out.update((run.start, run.start + run.count)
                    for run in shared_geometry.placed_runs(model) if not run.repeats)
    still, moving = _still_points(
        model, list(_without(shared_geometry.own_ranges(model), left_out)), poses, yaw, pitch,
        crowd)
    posed += still + moved_points(model, moving, poses, walking)
    if not posed:
        crowd.pose_all()
        if not walking:
            return None
    outline = framing.Outline(posed or walking, yaw, pitch)
    return crowd.extent(outline.rim, yaw, pitch), outline


def _without(ranges, left_out):
    """*ranges* without those of *left_out* (start -> stop), each inside one of them."""
    for start, stop in ranges:
        for begin in sorted(at for at in left_out if start <= at < stop):
            if begin > start:
                yield start, begin
            start = left_out[begin]
        if stop > start:
            yield start, stop
