"""Where the people of a building can be, without posing them.

A clip turns and shifts the joints of a skeleton, it never stretches them. So a
corner gets no further from where its skeleton stands than the links down to its
joint are long together, plus how far it is from that joint. The camera
(posed_extent) needs no more of most people: even that much further out they would
still be inside what the building fills.
"""
from __future__ import annotations

import math

from pose_tables import Palette


def of(poses):
    """The ``Reach`` of the skeletons in *poses*; None for poses that are not a
    package's pose_tables.Palette."""
    return Reach(poses) if poses and all(isinstance(pose, Palette) for pose in poses) else None


class Reach:
    def __init__(self, palettes):
        """*palettes*: the moments that matter, all of the same PoseTables."""
        self._palettes = palettes
        self._tables = palettes[0].tables
        self._longest = {}      # id(track) -> how far it moves its joint at most
        self._links = {}        # what a skeleton plays -> _links_of
        self._known = {}        # (primitive, what its skeleton plays) -> _measured

    def room(self, primitive, boxes, shift):
        """``[(x, y, z, r)]``: the corners of a primitive stay, at each moment, in one of
        these cubes, r to each side of the point. None where only the pose tells.
        *boxes*: ``(joint, middle, half its size)`` of what each joint moves; they are
        those of *primitive* (its key), here with joints *shift* further on."""
        part = self._tables.slots[(boxes[0][0] + shift) * 4]
        if part < 0:
            return None         # no skeleton: its matrix costs nothing
        found = []
        for palette in self._palettes:
            play, places = palette.shown(part)
            far = play and self._far(primitive, boxes, shift, part, play)
            if not far:
                return None     # at rest: posed once for all of its kind
            for place in places:
                if place is None:
                    found.append((0.0, 0.0, 0.0, far))
                else:
                    found.append((*place[12:15], far * _largest_scale(place)))
        return found

    def _far(self, primitive, boxes, shift, part, play):
        """How far from their root *play* moves the corners in *boxes* at most, None
        where that is not known."""
        skeleton = self._tables.pose_skeletons[part]
        shown = skeleton, play.live, id(play.clip), *(id(clip) for clip, *_rest in play.blend)
        if (primitive, shown) not in self._known:
            rig = self._tables.skin.rigs[skeleton]
            if shown not in self._links:
                self._links[shown] = self._links_of(rig, play)
            first = self._tables.skin.offsets[part] - shift
            self._known[primitive, shown] = _measured(
                [(joint - first, *box) for joint, *box in boxes], self._links[shown], rig)
        return self._known[primitive, shown]

    def _links_of(self, rig, play):
        """Per joint the links down to it, one after the other in a straight line, or
        None where it keeps its corners as they are in the mesh. None for a clip that
        names no joint: it leaves the skeleton at rest."""
        tracks = rig._joint_tracks(play.clip)
        if not any(tracks):
            return None
        # A clip that fades out counts whole: the blend is somewhere between the clips.
        fading = [{track.name: track for track in reversed(clip.tracks)
                   if track.name and track.times} for clip, *_rest in play.blend]
        own = [None if track is None else max(map(self._move_of, (
            track, *(clip[name] for clip in fading if name in clip))))
            for track, name in zip(tracks, rig.names)]
        links = {}

        def down(joint):
            if joint not in links:
                parent, length = rig.parents[joint], own[joint]
                if play.live:       # without a track it passes its parent's frame on
                    length = (length or 0.0) + (down(parent) if parent >= 0 else 0.0)
                elif length is not None and parent >= 0 and own[parent] is not None:
                    # SkinRig._baked_skin: a later parent has only its own move by then.
                    length += down(parent) if parent < joint else own[parent]
                links[joint] = length
            return links[joint]
        return [down(joint) for joint in range(len(rig))]

    def _move_of(self, track):
        if id(track) not in self._longest:
            self._longest[id(track)] = math.sqrt(
                max(x * x + y * y + z * z for x, y, z in track.translations))
        return self._longest[id(track)]


def _measured(boxes, links, rig):
    """How far the corners of *boxes* get, those of the joints of *rig* at the end of
    *links*; None where one is of no joint of it."""
    if links is None or not all(0 <= joint < len(rig) for joint, *_box in boxes):
        return None
    return max(_arm(box, links[joint], rig.inverse_bind[joint]) for joint, *box in boxes)


def _arm(box, link, m):
    """The same for the *box* (its middle and half its size) of one joint with the
    inverse bind matrix *m*; *link* None: the joint leaves it where it is."""
    (x, y, z), (a, b, c) = box
    if link is None:
        return math.hypot(x, y, z) + math.hypot(a, b, c)
    return link + math.hypot(
        m[0] * x + m[4] * y + m[8] * z + m[12], m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14]) + math.hypot(
        abs(m[0]) * a + abs(m[4]) * b + abs(m[8]) * c,
        abs(m[1]) * a + abs(m[5]) * b + abs(m[9]) * c,
        abs(m[2]) * a + abs(m[6]) * b + abs(m[10]) * c)


def _largest_scale(m):
    """How much longer *m* can make a distance, or a little more."""
    axes = m[0:3], m[4:7], m[8:11]
    return math.sqrt(max(sum(abs(a * u + b * v + c * w) for u, v, w in axes)
                         for a, b, c in axes))
