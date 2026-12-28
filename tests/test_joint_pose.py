"""Single joints are exactly those of the whole pose, in both games' ways."""
import random
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import rdm_skin  # noqa: E402
from joint_pose import JointPose  # noqa: E402
from rdm_animation import AnimationTrack, RdmAnimation  # noqa: E402

PARENTS = (-1, 0, 1, 1, 3, 0)
UNSORTED = (2, 0, -1, 1, 3, 2)          # parents that come after their children


def matrix(number):
    turn = [number.uniform(-1.0, 1.0) for _ in range(4)]
    return rdm_skin.trs_matrix([number.uniform(-2.0, 2.0) for _ in range(3)], turn)


def rig(parents):
    number = random.Random(5)
    names = [f"j{slot}" for slot in range(len(parents))]
    return rdm_skin.SkinRig(names, list(parents), [matrix(number) for _ in parents],
                            [matrix(number) for _ in parents])


def clip(joints, seed):
    number = random.Random(seed)
    return RdmAnimation(1.0, 30, [AnimationTrack(
        name, [0.0, 1.0], [tuple(number.uniform(-1.0, 1.0) for _ in range(4)) for _ in range(2)],
        [tuple(number.uniform(-1.0, 1.0) for _ in range(3)) for _ in range(2)])
        for name in joints])


class JointPoseTests(unittest.TestCase):
    def assert_like_the_whole(self, parents, play):
        shown = rig(parents)
        wanted = (shown.sample(None, 0.0, {}) if play is None else
                  shown.sample(play.clip, play.moment, {}, play.live, play.blend))
        for order in (range(len(parents)), reversed(range(len(parents)))):
            pose = JointPose(shown, play)
            for joint in order:
                self.assertEqual(pose[joint], wanted[joint], joint)

    def test_every_joint_of_a_clip(self):
        # j3 has no track: Anno 117 (live) passes its parent on, a baked pose does not.
        played = clip(("j0", "j1", "j2", "j4", "j5"), 1)
        for parents in (PARENTS, UNSORTED):
            for live in (True, False):
                with self.subTest(parents=parents, live=live):
                    self.assert_like_the_whole(parents, rdm_skin.Play(played, 0.3, live, []))

    def test_clips_that_fade_into_each_other(self):
        played, gone = clip(("j0", "j1", "j3"), 1), clip(("j0", "j1", "j4"), 2)
        for live in (True, False):
            self.assert_like_the_whole(
                PARENTS, rdm_skin.Play(played, 0.3, live, [(gone, 0.8, 0.25)]))

    def test_the_pose_at_rest(self):
        self.assert_like_the_whole(PARENTS, None)
        self.assert_like_the_whole(PARENTS, rdm_skin.Play(clip(("other",), 1), 0.3, False, []))


class StillFrameTests(unittest.TestCase):
    def test_a_link_keeps_what_does_not_change(self):
        world = matrix(random.Random(2))
        state = {}
        first = rdm_skin._still_frame(world, state)
        self.assertIs(rdm_skin._still_frame(world, state)[1], first[1])
        self.assertEqual(rdm_skin._still_frame(world, None)[1], first[1])
        other = matrix(random.Random(3))
        self.assertEqual(rdm_skin._still_frame(other, state)[1], rdm_skin.mat_inverse(other))


class HiddenHostTests(unittest.TestCase):
    def test_what_hangs_on_a_hidden_actor_is_hidden_without_a_pose(self):
        parts = rdm_skin.CompositeRig(
            [rig(PARENTS)], rigid=[((), False, ())], followers=[(0, 2)], moved_rigs=[(0, 0)])
        parts.actor_moves[0] = [0.0] * 16
        asked = types.SimpleNamespace(__getitem__=None)     # reading a joint would fail
        deltas = parts.placement_deltas(asked, 0.0, {})
        self.assertFalse(any(deltas["follower", 0]))


if __name__ == "__main__":
    unittest.main()
