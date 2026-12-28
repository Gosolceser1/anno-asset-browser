"""Joints a clip does not name, in the engine's two clip pose paths.

Decoded from Anno1800.exe (addresses in ``rdm_skin.SkinRig.sample`` and
``clip_pose``). The case that exposed it: 1800 cargo_carriage_horse_lod0.rdm's
skeleton root is Dummy_LOD0 (rest Rx(-90)); cargo_carriage_horse_idle_01.rdm
calls it Dummy003 and keys "Bip Horse" in model space. Kept at its rest, the
root turned every carriage horse onto its side.
"""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text  # noqa: E402
import clip_pose  # noqa: E402
import shader_sources  # noqa: E402
from rdm_animation import AnimationTrack, RdmAnimation  # noqa: E402
from rdm_skin import IDENTITY, SkinRig, mat_inverse, mat_mul, trs_matrix  # noqa: E402

HALF = 0.5 ** 0.5
RX_MINUS_90 = (-HALF, 0.0, 0.0, HALF)
NO_TURN = (0.0, 0.0, 0.0, 1.0)


def _track(name, rotation=NO_TURN, translation=(0.0, 0.0, 0.0)):
    return AnimationTrack(name, [0.0, 1.0], [rotation] * 2, [translation] * 2)


def _clip(*tracks):
    return RdmAnimation(1.0, 30, list(tracks))


def _chain(*names):
    """Joints one unit above each other, each the child of the one before."""
    rest = [trs_matrix((0.0, 1.0, 0.0)) for _ in names]
    inverse = [trs_matrix((0.0, -float(i + 1), 0.0)) for i in range(len(names))]
    return SkinRig(list(names), list(range(-1, len(names) - 1)), rest, inverse)


def _horse():
    """Root at Rx(-90); the body one unit above the ground in model space."""
    root = trs_matrix(None, RX_MINUS_90)
    body_world = trs_matrix((0.0, 1.0, 0.0))
    return SkinRig(["Dummy_LOD0", "Bip"], [-1, 0],
                   [root, mat_mul(mat_inverse(root), body_world)],
                   [mat_inverse(root), mat_inverse(body_world)])


def _origin(rig, matrices, slot):
    return mat_mul(matrices[slot], mat_inverse(rig.inverse_bind[slot]))[12:15]


class PosePathTests(unittest.TestCase):
    def assert_vector(self, got, expected):
        for a, b in zip(got, expected):
            self.assertAlmostEqual(a, b, places=5)

    def test_renamed_root_keeps_the_body_up_on_both_paths(self):
        rig = _horse()
        clip = _clip(_track("Dummy003", (0.0, -HALF, 0.0, HALF)),
                     _track("Bip", translation=(0.0, 1.0, 0.0)))
        for live in (False, True):
            self.assert_vector(_origin(rig, rig.sample(clip, 0.0, live=live), 1),
                               (0.0, 1.0, 0.0))

    def test_a_named_root_plays_its_own_track(self):
        # The same body under a root the clip does turn (Rx 90) lies down.
        rig = _horse()
        clip = _clip(_track("Dummy_LOD0", RX_MINUS_90),
                     _track("Bip", translation=(0.0, 1.0, 0.0)))
        self.assertAlmostEqual(_origin(rig, rig.sample(clip, 0.0), 1)[1], 0.0, places=5)

    def test_unnamed_middle_joint(self):
        rig = _chain("hip", "spine", "head")
        clip = _clip(_track("hip", translation=(5.0, 1.0, 0.0)),
                     _track("head", translation=(0.0, 1.0, 0.0)))
        baked = rig.sample(clip, 0.0, live=False)
        # Baked: the spine's vertices stay at bind; the head is a root.
        self.assert_vector(baked[1], IDENTITY)
        self.assert_vector(_origin(rig, baked, 2), (0.0, 1.0, 0.0))
        # Live: the spine takes the hip's frame and the head hangs below it.
        live = rig.sample(clip, 0.0, live=True)
        self.assert_vector(_origin(rig, live, 1), (5.0, 1.0, 0.0))
        self.assert_vector(_origin(rig, live, 2), (5.0, 2.0, 0.0))

    def test_placement_moves_every_joint_of_a_baked_pose(self):
        rig = _chain("hip", "spine", "head")
        rig.root_prefix = {0: trs_matrix((10.0, 0.0, 0.0))}
        clip = _clip(_track("hip", translation=(0.0, 1.0, 0.0)),
                     _track("head", translation=(0.0, 3.0, 0.0)))
        matrices = rig.sample(clip, 0.0, live=False)
        for slot in range(3):
            self.assert_vector(_origin(rig, matrices, slot), (10.0, slot + 1.0, 0.0))

    def test_a_clip_that_names_no_joint_is_not_played(self):
        rig = _chain("hip", "spine")
        bind = rig.sample(None, 0.0)
        for live in (False, True):
            # Names match byte for byte: "Hip" is not "hip".
            posed = rig.sample(_clip(_track("Hip", translation=(9.0, 9.0, 9.0))),
                               0.0, live=live)
            self.assertEqual(posed, bind)

    def test_only_the_first_of_two_joints_with_one_name_is_driven(self):
        rig = _chain("hip", "hip")
        posed = rig.sample(_clip(_track("hip", translation=(0.0, 4.0, 0.0))), 0.0, live=False)
        self.assert_vector(_origin(rig, posed, 0), (0.0, 4.0, 0.0))
        self.assert_vector(posed[1], IDENTITY)

    def test_one_name_drives_each_separate_part(self):
        # 1800 scenario_marker_01.rdm: two skeleton parts repeat their names.
        part = trs_matrix((0.0, 1.0, 0.0))
        rig = SkinRig(["pin", "pin"], [-1, -1], [part, part], [mat_inverse(part)] * 2)
        posed = rig.sample(_clip(_track("pin", translation=(0.0, 4.0, 0.0))), 0.0, live=False)
        for slot in range(2):
            self.assert_vector(_origin(rig, posed, slot), (0.0, 4.0, 0.0))


class PathChoiceTests(unittest.TestCase):
    CFG = "<Config><ConfigType>MAIN</ConfigType>" \
          "<RenderPropertyFlags>{}</RenderPropertyFlags></Config>"
    AIRSHIP, BENCH = 201458304, 134348928  # shipped airship.cfg, bench_01.cfg

    def setUp(self):
        self.game = "1800"
        # The exe's bit, so the test runs without a game installed.
        for target, name, value in (
                (shader_sources, "current_game", lambda: self.game),
                (clip_pose, "_LIVE_MASK_CACHE", {"1800": 1 << 26})):
            patch = mock.patch.object(target, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def test_the_cfg_flag_selects_the_live_path(self):
        self.assertTrue(clip_pose.uses_live_pose(self.CFG.format(self.AIRSHIP)))
        self.assertFalse(clip_pose.uses_live_pose(self.CFG.format(self.BENCH)))

    def test_without_a_cfg_or_a_readable_exe_the_pose_is_baked(self):
        self.assertFalse(clip_pose.uses_live_pose())
        with mock.patch.object(clip_pose, "_LIVE_MASK_CACHE", {"1800": None}):
            self.assertFalse(clip_pose.uses_live_pose(self.CFG.format(self.AIRSHIP)))

    def test_anno_117_keeps_the_live_rule(self):
        self.game = "117"
        self.assertTrue(clip_pose.uses_live_pose(self.CFG.format(self.BENCH)))

    def test_the_default_animation_carries_the_path(self):
        cfg = self.CFG.format(self.AIRSHIP) + (
            "<Models><Config><ConfigType>MODEL</ConfigType><FileName>a.rdm</FileName>"
            "<Animations><Config><ConfigType>ANIMATION</ConfigType>"
            "<FileName>idle.rdm</FileName><LoopCount>0</LoopCount><Scale>1</Scale>"
            "</Config></Animations></Config></Models>")
        raw, timing = cfg_text.cfg_default_animation(cfg, 0)
        self.assertEqual(raw, "idle.rdm")
        self.assertTrue(timing["live_pose"])


if __name__ == "__main__":
    unittest.main()
