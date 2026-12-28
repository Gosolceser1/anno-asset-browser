"""Parts with one skeleton, clip and moment are posed once, each where it stands."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import rdm_skin  # noqa: E402

IDENTITY = list(rdm_skin.IDENTITY)


class TurningClip:
    """Joint ``a`` moves along x with time, joint ``b`` along y."""
    duration = 4.0

    def __init__(self):
        self.tracks = [SimpleNamespace(name=name, times=[0.0, 4.0]) for name in "ab"]
        self.sampled = 0

    def sample_track(self, track, seconds):
        self.sampled += 1
        move = (seconds, 0.0, 0.0) if track.name == "a" else (0.0, seconds, 0.0)
        return (0.0, 0.0, 0.7071067811865476, 0.7071067811865476), move


def rig(x, names=("a", "b")):
    made = rdm_skin.SkinRig(list(names), [-1, 0], [IDENTITY, IDENTITY],
                            [IDENTITY, rdm_skin.mat_translation(0.0, -1.0, 0.0)])
    made.root_prefix = {0: rdm_skin.mat_translation(x, 0.0, 0.0)}
    return made


class SharedPoseTest(unittest.TestCase):
    def pose(self, rigs, live, starts=None):
        clip = TurningClip()
        starts = starts or [0.0] * len(rigs)
        timing = [{"length": 4.0, "live_pose": live, "clips": [
            {"clip": clip, "start": start, "end": 4.0, "scale": 1.0, "loops": 0}]}
            for start in starts]
        package = SimpleNamespace(is_package=True, parts={
            index: (clip, timing[index]) for index in range(len(rigs))})
        return rdm_skin.CompositeRig(rigs).sample(package, 1.5), clip.sampled

    def test_shared_poses_equal_separate_ones(self):
        for live in (True, False):
            with self.subTest(live=live):
                shared, once = self.pose([rig(0.0), rig(5.0), rig(-3.0)], live)
                with mock.patch.object(rdm_skin, "_twin_groups",
                                       lambda rigs: [None] * len(rigs)):
                    separate, each = self.pose([rig(0.0), rig(5.0), rig(-3.0)], live)
                self.assertEqual((once, each), (2, 6))
                for left, right in zip(shared, separate, strict=True):
                    for a, b in zip(left, right, strict=True):
                        self.assertAlmostEqual(a, b, places=12)

    def test_another_moment_or_skeleton_is_posed_by_itself(self):
        self.assertEqual(self.pose([rig(0.0), rig(5.0)], True, [0.0, 1.0])[1], 4)
        self.assertEqual(self.pose([rig(0.0), rig(5.0, ("a", "c"))], True)[1], 3)


if __name__ == "__main__":
    unittest.main()
