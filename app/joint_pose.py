"""Single joints of a posed skeleton, without posing the rest of it.

A tool in a hand or a lamp on a mast asks for one joint; only that joint and
those above it are worked out, each once. The results are, number for number,
those of ``SkinRig.sample`` without a placement.
"""
from __future__ import annotations

from rdm_skin import IDENTITY, mat_mul

_OPEN = object()                # not worked out yet


class JointPose:
    """The joints of *rig*, whose joints form trees, as *play* (rdm_skin.Play;
    None: no clip) shows them. ``pose[joint]`` is its skinning matrix."""

    def __init__(self, rig, play):
        self._rig = rig
        self._play = play
        self._tracks = rig._joint_tracks(play.clip) if play is not None else ()
        moves = any(self._tracks)
        self._baked = moves and not play.live
        self._local = [_OPEN] * len(rig) if moves else rig.rest
        self._world = {}
        self._skin = {}

    def __getitem__(self, joint):
        found = self._skin.get(joint)
        if found is None:
            above = self._above(joint)
            self._sample(above)
            world = self._baked_world(joint) if self._baked else self._live_world(above)
            found = self._skin[joint] = (list(IDENTITY) if world is None else
                                         mat_mul(world, self._rig.inverse_bind[joint]))
        return found

    def _above(self, joint):
        """*joint* and the joints it hangs on, the root last."""
        chain = [joint]
        while self._rig.parents[chain[-1]] >= 0:
            chain.append(self._rig.parents[chain[-1]])
        return chain

    def _sample(self, joints):
        """Read the clip for those of *joints* that are still open."""
        wanted = {joint for joint in joints if self._local[joint] is _OPEN}
        if not wanted:
            return
        play = self._play
        local = self._rig._local_pose(play.clip, play.moment, [
            track if slot in wanted else None for slot, track in enumerate(self._tracks)],
            play.blend)
        for joint in wanted:
            self._local[joint] = local[joint]

    def _live_world(self, above):
        """As SkinRig._world: a joint without a track passes its parent's frame on."""
        world = None
        for joint in reversed(above):
            if joint not in self._world:
                local = self._local[joint]
                local = IDENTITY if local is None else local
                self._world[joint] = local if world is None else mat_mul(world, local)
            world = self._world[joint]
        return world

    def _baked_world(self, joint):
        """As SkinRig._baked_skin: joints are composed in index order, with what
        their parent holds by then; None without a track."""
        if joint not in self._world:
            world, parent = self._local[joint], self._rig.parents[joint]
            if world is not None and parent >= 0:
                carrier = self._baked_world(parent) if parent < joint else self._local[parent]
                if carrier is not None:
                    world = mat_mul(carrier, world)
            self._world[joint] = world
        return self._world[joint]
