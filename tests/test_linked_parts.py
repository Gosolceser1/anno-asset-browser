"""Parts that hang on a bone, move by themselves and carry others.

1800 diving_vessel's bell did both the first two and stayed behind its hook.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import package_glb  # noqa: E402
import rdm_skin  # noqa: E402

IDENTITY = list(rdm_skin.IDENTITY)
RAISE = {"offset": (0.0, 1.0, 0.0), "offset_speed": 0.0, "offset_turns": False,
         "rotation": (0.0, 0.0, 0.0), "rotation_speed": 0.0}


def shift(x=0.0, y=0.0, z=0.0):
    return rdm_skin.mat_translation(x, y, z)


class PosedRig:
    """A one-joint part whose pose the test sets."""

    def __init__(self):
        self.names = ["joint"]
        self.pose = IDENTITY

    def __len__(self):
        return 1

    def sample(self, clip, _seconds, live=None, blend=None):
        return [list(self.pose if clip is not None else IDENTITY)]


def sample(rig):
    """The rig's matrices with every part playing a clip."""
    clip = type("Clip", (), {"duration": 1.0, "tracks": ()})()
    package = type("Package", (), {"is_package": True, "parts": {
        index: (clip, {}) for index in range(len(rig.rigs))}})()
    return rig.sample(package, 0.0)


def place(matrix):
    return tuple(round(value, 6) for value in matrix[12:15])


class LinkedPartTest(unittest.TestCase):
    def setUp(self):
        self.host, self.rider = PosedRig(), PosedRig()
        self.gate_closed = False
        original = rdm_skin.motion_delta
        self.addCleanup(setattr, rdm_skin, "motion_delta", original)
        rdm_skin.motion_delta = lambda chain, *_a, **_k: list(chain[0])

    def test_a_part_rides_its_bone_and_moves_by_itself(self):
        rig = rdm_skin.CompositeRig(
            [self.host], [([shift(y=1.0)], False, (), 0)], [(0, 0)])
        self.host.pose = shift(x=2.0)
        self.assertEqual(place(sample(rig)[rig.rigid_base]), (2.0, 1.0, 0.0))

    def test_its_own_turn_happens_at_the_moved_bone(self):
        turn = rdm_skin.quat_to_matrix((0.0, 1.0, 0.0, 0.0))  # half turn about Y
        rig = rdm_skin.CompositeRig([self.host], [([turn], False, (), 0)], [(0, 0)])
        self.host.pose = shift(x=2.0)
        moved = sample(rig)[rig.rigid_base]
        self.assertEqual(place(moved), (2.0, 0.0, 0.0))  # not (-2, 0, 0)

    def test_a_host_passes_on_what_carries_it(self):
        # ship joint -> rider (own skeleton) -> tool on the rider's hand
        rig = rdm_skin.CompositeRig(
            [self.host, self.rider], (), [(1, 0), (0, 0)], linked_rigs=[(1, 1)])
        self.host.pose, self.rider.pose = shift(x=2.0), shift(y=3.0)
        matrices = sample(rig)
        self.assertEqual(place(matrices[rig.offsets[1]]), (2.0, 3.0, 0.0))
        self.assertEqual(place(matrices[rig.follower_base]), (2.0, 3.0, 0.0))

    def test_a_moving_object_takes_a_skeleton_along(self):
        rig = rdm_skin.CompositeRig(
            [self.rider], [([shift(z=4.0)], False)], moved_rigs=[(0, 0)])
        self.rider.pose = shift(y=1.0)
        self.assertEqual(place(sample(rig)[0]), (0.0, 1.0, 4.0))

    def test_a_closed_gate_hides_the_skeleton_too(self):
        rig = rdm_skin.CompositeRig([self.rider], [((), False, ("gate",))], moved_rigs=[(0, 0)])
        rig._gates_open = lambda *_args: False
        self.assertEqual(sample(rig)[0], [0.0] * 16)

    def test_an_actor_without_a_skeleton_walks(self):
        rig = rdm_skin.CompositeRig([], [((), False)])
        rig.actor_moves[0] = shift(x=5.0)
        self.assertEqual(place(sample(rig)[0]), (5.0, 0.0, 0.0))

    def test_a_loop_of_links_ends(self):
        rig = rdm_skin.CompositeRig(
            [self.host], (), [(0, 0)], linked_rigs=[(0, 0)])
        self.host.pose = shift(x=2.0)
        self.assertEqual(place(sample(rig)[rig.follower_base]), (2.0, 0.0, 0.0))


class MotionsAboveTest(unittest.TestCase):
    def test_the_link_counts_the_motions_its_host_already_has(self):
        motion = {"kind": "motion", "world": IDENTITY, "local": IDENTITY, "motion": RAISE}
        nodes = [{"name": "hook"}]
        host = ("host.rdm", "owner.cfg", IDENTITY, None, ())
        roots = {package_glb.instance_key("host.rdm", "owner.cfg", None, ()): (
            nodes, 0, [0], [{"joints": [0]}], 0)}
        link = package_glb.BoneLink(model=0, hash=package_glb.bone_hash("hook"))
        chain = (motion, {"kind": "bone", "host": 1, "link": link, "parent": IDENTITY}, motion)
        _world, extras = package_glb.apply_package_rig(chain, IDENTITY, [host], roots, False)
        self.assertEqual(extras["annoBoneLink"]["motionsAbove"], 1)
        self.assertEqual(len(extras["annoMotion"]), 2)


if __name__ == "__main__":
    unittest.main()
