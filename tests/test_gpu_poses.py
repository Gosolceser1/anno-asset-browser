"""The graphics card poses a package as CompositeRig.sample does."""
import ctypes
import itertools
import math
import os
import sys
import tkinter as tk
import unittest
from array import array
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import gl_pose  # noqa: E402
import gl_viewer  # noqa: E402
import pose_tables  # noqa: E402
import rdm_skin  # noqa: E402
from rdm_animation import RdmAnimation  # noqa: E402
from rdm_skin import mat_translation, quat_to_matrix  # noqa: E402

GL_FRAMEBUFFER, GL_TEXTURE_2D = 0x8D40, 0x0DE1
GL_VERTEX_ARRAY_BINDING = 0x85B5


def turned(axis, angle):
    sine = math.sin(angle / 2)
    return (axis[0] * sine, axis[1] * sine, axis[2] * sine, math.cos(angle / 2))


def track(name, step, keys=5):
    """A joint that turns and moves, with keys at uneven times."""
    axis = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.6, 0.8))[step % 3]
    times = [0.4 * key * (1.0 + 0.1 * key) for key in range(keys)]
    return SimpleNamespace(
        name=name, times=times, aligned=False, duration=lambda: times[-1],
        rotations=[turned(axis, 0.9 * key * (step + 1)) for key in range(keys)],
        translations=[(0.3 * key, 0.1 * step, -0.2 * key * step) for key in range(keys)])


def clip(*names, first=0):
    tracks = [track(name, first + step) for step, name in enumerate(names)]
    return SimpleNamespace(tracks=tracks, duration=max(t.times[-1] for t in tracks),
                           sample_track=lambda *args: RdmAnimation.sample_track(None, *args))


def rig(names, parents, x=0.0):
    count = len(names)
    made = rdm_skin.SkinRig(
        list(names), list(parents),
        [rdm_skin.mat_mul(mat_translation(0.1 * slot, 0.5, 0.0),
                          quat_to_matrix(turned((0.0, 0.0, 1.0), 0.2 * slot)))
         for slot in range(count)],
        [mat_translation(-0.1 * slot, -0.5 * slot, 0.2) for slot in range(count)])
    for root in set(made._roots):
        made.root_prefix[root] = rdm_skin.mat_mul(
            mat_translation(x, 0.0, float(root)), quat_to_matrix(turned((0.0, 1.0, 0.0), x)))
    return made


def looped(played, live=True):
    return {"length": played.duration, "looped": True, "live_pose": live,
            "clips": [{"clip": played, "start": 0.0, "end": 0.0, "scale": 1.0, "loops": 0}]}


def replaced(old, new, live=True, blend=0.5):
    """*new* replaces *old* after a second, as a feedback actor's steps do."""
    windows = [{"clip": played, "since": since, "sequence": number,
                "timing": looped(played, live)}
               for number, (played, since) in enumerate(((old, 0.0), (new, 1.0)))]
    return {"length": 9.0, "live_pose": live, "clips": windows, "starts": [0.0, 1.0],
            "blend": blend, "blend_floor": 1.0 / 1024.0}


def package(*parts):
    return rdm_skin.PackageAnimation({
        index: part for index, part in enumerate(parts) if part is not None})


class GpuPoseTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            cls.root = tk.Tk()
        except tk.TclError as exc:
            raise unittest.SkipTest(str(exc)) from exc
        cls.root.withdraw()
        canvas = tk.Canvas(cls.root, width=8, height=8)
        canvas.pack()
        cls.root.update()
        try:
            cls.renderer = gl_viewer.GLMeshRenderer(canvas)
        except gl_viewer.GLUnavailable as exc:
            cls.root.destroy()
            raise unittest.SkipTest(str(exc)) from exc
        # Not in the try: a shader that does not build is a failure, no skip.
        cls.addClassCleanup(cls.root.destroy)
        cls.addClassCleanup(cls.renderer.destroy)
        cls.renderer._build_skin_program()

    def drawn(self, count):
        """The bone texture's first *count* matrices, as flat floats."""
        gl, (width, rows) = self.renderer.gl, self.renderer._bone_tex_size
        frame = ctypes.c_uint()
        gl.glGenFramebuffers(1, ctypes.byref(frame))
        gl.glBindFramebuffer(GL_FRAMEBUFFER, frame.value)
        gl.glFramebufferTexture2D(GL_FRAMEBUFFER, 0x8CE0, GL_TEXTURE_2D,
                                  self.renderer._bone_tex, 0)
        pixels = (ctypes.c_float * (width * rows * 4))()
        gl.glReadPixels(0, 0, width, rows, 0x1908, 0x1406, pixels)
        gl.glBindFramebuffer(GL_FRAMEBUFFER, 0)
        gl.glDeleteFramebuffers(1, ctypes.byref(frame))
        return array("f", pixels)[:count * 16]

    def assert_drawn(self, skin, wanted):
        for ours, theirs in zip(self.drawn(len(skin)), itertools.chain.from_iterable(wanted),
                                strict=True):
            self.assertAlmostEqual(ours, theirs, delta=1e-4)

    def check(self, skin, animation, moments=(0.0, 0.3, 1.2, 1.4, 7.7)):
        tables = pose_tables.PoseTables(skin, animation)
        for seconds in moments:
            with self.subTest(seconds=seconds):
                wanted = skin.sample(animation, seconds)
                self.renderer.set_bones(wanted, skin.opacities())
                expected = self.drawn(len(skin))
                self.renderer.set_bones([])
                frame = tables.frame(seconds)
                self.renderer.pose_bones(tables, frame)
                for ours, theirs in zip(self.drawn(len(skin)), expected, strict=True):
                    self.assertAlmostEqual(ours, theirs, delta=1e-4)
                self.assertEqual(len(frame.palette), len(wanted))
                for slot, matrix in enumerate(wanted):
                    for ours, theirs in zip(frame.palette[slot], matrix, strict=True):
                        self.assertAlmostEqual(ours, theirs, places=9)

    def test_live_and_baked_joints_the_clip_does_not_name(self):
        played = clip("hip", "leg", "toe")
        for live in (True, False):
            with self.subTest(live=live):
                skin = rdm_skin.CompositeRig([
                    rig(("hip", "knee", "leg", "foot", "toe"), (-1, 0, 1, 2, 3), 2.0)])
                self.check(skin, package((played, looped(played, live))))

    def test_a_parent_listed_after_its_child(self):
        played = clip("hand", "arm", "body")
        for live in (True, False):
            with self.subTest(live=live):
                skin = rdm_skin.CompositeRig([rig(("hand", "arm", "body"), (1, 2, -1))])
                self.check(skin, package((played, looped(played, live))))

    def test_several_roots_and_a_repeated_name(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig(("a", "b", "b", "a", "b"), (-1, 0, 1, -1, 3), 1.0)])
        for live in (True, False):
            with self.subTest(live=live):
                self.check(skin, package((played, looped(played, live))))

    def test_clips_that_fade_into_each_other(self):
        old, new = clip("a", "b"), clip("b", "a", "c", first=2)
        for live in (True, False):
            with self.subTest(live=live):
                skin = rdm_skin.CompositeRig([rig("abc", (-1, 0, 1), 3.0), rig("abc", (-1, 0, 1))])
                timing = replaced(old, new, live)
                self.check(skin, package((old, timing), (new, looped(new, live))),
                           (0.5, 1.0, 1.01, 1.25, 1.49, 6.0, 9.2, 10.1))

    def test_parts_without_a_clip_keep_their_rest_pose(self):
        stranger = clip("nobody")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0), 1.0), rig("ab", (-1, 0), 2.0)])
        self.check(skin, package(None, (stranger, looped(stranger))))

    def test_riders_tools_sizes_and_hidden_actors(self):
        played = clip("a", "b")
        horse, rider, hidden = (rig("ab", (-1, 0), x) for x in (1.0, 2.0, 3.0))
        hidden.root_prefix = {0: [0.0] * 16}
        skin = rdm_skin.CompositeRig(
            [horse, rider, hidden], [([], False)], [(0, 1)], linked_rigs=[(1, 0)])
        skin.actor_moves = {0: mat_translation(4.0, 0.0, 0.0)}
        skin.object_size = [2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 1.0]
        skin.actor_slots = frozenset((*range(skin.offsets[2], skin.offsets[2] + 2),
                                      skin.follower_base))
        parts = [(played, looped(played))] * 3
        self.check(skin, package(*parts))

    def test_fading_actors(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0)), rig("ab", (-1, 0), 1.0)],
                                     [([], False)])
        skin.fades = {2: 0.25, 3: 0.25, skin.rigid_base: 0.5}
        animation = package((played, looped(played)), (played, looped(played)))
        with mock.patch.object(gl_viewer.shader_sources, "dither_pattern",
                               return_value=(1.0, 2.0)):
            self.check(skin, animation)
        with mock.patch.object(gl_viewer.shader_sources, "dither_pattern", return_value=None):
            self.check(skin, animation)

    def test_a_fading_gate_needs_no_dither_pattern(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))], [([], False, [{"kind": "gate"}])])
        skin.fading_slots = frozenset({0})
        skin._runs_of = lambda *_args: [mock.Mock(alpha=lambda *_args: 0.3)]
        with mock.patch.object(gl_viewer.shader_sources, "dither_pattern", return_value=None):
            self.check(skin, package((played, looped(played))))
        self.assertAlmostEqual(self.drawn(len(skin))[skin.rigid_base * 16 + 3], 0.7, places=5)

    def test_more_bones_than_one_row_and_a_clip_found_late(self):
        played, late = clip("a", "b"), clip("b", first=1)
        skin = rdm_skin.CompositeRig([rig("abc", (-1, 0, 1), float(x)) for x in range(100)])
        animation = package(*[(played, looped(played))] * 100)
        tables = pose_tables.PoseTables(skin, animation)
        version = tables.version
        animation.parts[7] = (late, looped(late))
        self.renderer.pose_bones(tables, tables.frame(0.7))
        self.assertGreater(tables.version, version)
        self.assert_drawn(skin, skin.sample(animation, 0.7))

    def test_a_clip_found_after_the_first_picture(self):
        played, late = clip("a", "b"), clip("b", first=1)
        skin = rdm_skin.CompositeRig([rig("abc", (-1, 0, 1)), rig("abc", (-1, 0, 1), 1.0)])
        animation = package(*[(played, looped(played))] * 2)
        tables = pose_tables.PoseTables(skin, animation)
        self.renderer.pose_bones(tables, tables.frame(0.7))
        animation.parts[1] = (late, looped(late))
        self.renderer.pose_bones(tables, tables.frame(0.7))
        self.assert_drawn(skin, skin.sample(animation, 0.7))

    def test_sized_and_fading_parts_with_several_roots(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, -1), 1.0), rig("ab", (-1, -1), 2.0)])
        skin.object_size = mat_translation(0.0, 9.0, 0.0)
        skin.actor_slots = frozenset((2, 3))        # the camera sizes these on their own
        skin.fades = {2: 0.25, 3: 0.25}
        with mock.patch.object(gl_viewer.shader_sources, "dither_pattern",
                               return_value=(1.0, 2.0)):
            self.check(skin, package(*[(played, looped(played))] * 2))

    def test_twins_beside_another_skeleton(self):
        played = clip("a", "b", "c")
        skin = rdm_skin.CompositeRig([rig("cab", (-1, 0, 1)), rig("ab", (-1, 0), 1.0),
                                      rig("ab", (-1, 0), 2.0), rig("cab", (-1, 0, 1), 3.0)])
        self.check(skin, package(*[(played, looped(played))] * 4))

    def test_moments_on_and_beyond_the_keys(self):
        ends = clip("a", "b")
        ends.tracks[1] = track("b", 1, keys=2)      # ends before its clip
        early = clip("a", "b")
        early.duration = 1.0                        # the clip ends before its keys
        shared = clip("a", "b")
        for number, times in enumerate(([0.0, 0.0, 0.5, 1.0, 1.0], [0.5, 0.5, 0.5, 1.0, 2.0])):
            shared.tracks[number].times = times
        shared.duration = 2.0
        for played in (ends, early, shared):
            skin = rdm_skin.CompositeRig([rig("ab", (-1, 0), 1.0)])
            self.check(skin, package((played, looped(played))),
                       (0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, *ends.tracks[0].times))

    def test_keys_half_a_turn_apart_turn_the_same_way(self):
        parts, rigs = [], []
        for number in range(60):
            axis = (math.sin(number), math.cos(number), 0.7)
            size = math.sqrt(sum(value * value for value in axis))
            axis = tuple(value / size for value in axis)
            played = clip("a")
            played.tracks[0].times = [0.0, 1.0, 2.0]
            played.tracks[0].translations = [(0.0, 0.0, 0.0)] * 3
            played.tracks[0].rotations = [tuple(array("f", turned(axis, angle))) for angle in
                                          (0.3 * number, 0.3 * number + math.pi, 1.0)]
            played.duration = 2.0
            parts.append((played, looped(played)))
            rigs.append(rig("a", (-1,), float(number)))
        self.check(rdm_skin.CompositeRig(rigs), package(*parts), (0.5, 1.5))

    def test_the_mesh_stays_bound_for_the_shadow_pass(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))])
        tables = pose_tables.PoseTables(skin, package((played, looped(played))))
        self.renderer.pose_bones(tables, tables.frame(0.5))
        bound = ctypes.c_int()
        self.renderer.gl.glGetIntegerv(GL_VERTEX_ARRAY_BINDING, ctypes.byref(bound))
        self.assertTrue(bound.value)
        self.assertEqual(bound.value, self.renderer.vao.value)

    def test_tables_the_driver_refuses_are_reported(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))])
        tables = pose_tables.PoseTables(skin, package((played, looped(played))))
        self.renderer.set_bones([])
        poses = gl_pose.PosePass(self.renderer)
        self.addCleanup(poses.destroy)
        with mock.patch.object(poses, "_drain_errors", side_effect=[0, 0x505]):
            with self.assertRaises(RuntimeError):
                poses.draw(tables, tables.frame(0.5))
        self.assertIsNone(poses.shown[0])

    def test_reading_a_whole_part_reads_each_joint_once(self):
        played = clip("a", "b", "c")
        skin = rdm_skin.CompositeRig([rig("abc", (-1, 0, 1))])
        palette = pose_tables.PoseTables(skin, package((played, looped(played)))).frame(0.5).palette
        with mock.patch.object(played, "sample_track", side_effect=played.sample_track) as sampled:
            for slot in range(3):
                self.assertEqual(len(palette[slot]), 16)
        self.assertEqual(sampled.call_count, 3)

    def test_one_joint_needs_only_those_above_it(self):
        played = clip("a", "b", "c", "d")
        skin = rdm_skin.CompositeRig([rig("abcd", (-1, 0, 1, 0))])
        animation = package((played, looped(played)))
        wanted = skin.sample(animation, 0.5)
        palette = pose_tables.PoseTables(skin, animation).frame(0.5).palette
        with mock.patch.object(played, "sample_track", side_effect=played.sample_track) as sampled:
            self.assertEqual(palette[3], wanted[3])
            self.assertEqual(sampled.call_count, 2)
            self.assertEqual(palette[2], wanted[2])     # shares the root
        self.assertEqual(sampled.call_count, 4)

    def test_a_hidden_part_is_not_posed(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))])
        skin.rigs[0].root_prefix[0] = [0.0] * 16
        tables = pose_tables.PoseTables(skin, package((played, looped(played))))
        with mock.patch.object(played, "sample_track") as sampled:
            palette = tables.frame(0.5).palette
            self.assertFalse(any(palette[1]))
        sampled.assert_not_called()

    def test_equal_poses_are_made_once_and_placed_apart(self):
        played = clip("a", "b", "c")
        late = dict(looped(played), clips=[dict(looped(played)["clips"][0], start=0.2)])
        skin = rdm_skin.CompositeRig([rig("abc", (-1, 0, 1), x) for x in (0.0, 1.0, 2.0)])
        animation = package((played, looped(played)), (played, looped(played)), (played, late))
        wanted = skin.sample(animation, 0.5)
        palette = pose_tables.PoseTables(skin, animation).frame(0.5).palette
        with mock.patch.object(played, "sample_track", side_effect=played.sample_track) as sampled:
            for slot in range(9):
                for ours, theirs in zip(palette[slot], wanted[slot], strict=True):
                    self.assertAlmostEqual(ours, theirs, places=9)
        self.assertEqual(sampled.call_count, 2 * 3)   # two poses for three parts

    def test_a_palette_keeps_its_moment(self):
        played = clip("a", "b")
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0), 1.0)])
        animation = package((played, looped(played)))
        wanted = skin.sample(animation, 0.6)
        palette = pose_tables.PoseTables(skin, animation).frame(0.6).palette
        skin.rigs[0].root_prefix[0] = mat_translation(50.0, 0.0, 0.0)
        for ours, theirs in zip(palette[1], wanted[1], strict=True):
            self.assertAlmostEqual(ours, theirs, places=9)

    def test_what_the_tables_cannot_hold_is_said(self):
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))])
        skin.rigs[0].parents = [1, 0]
        with self.assertRaises(pose_tables.Unsupported):
            pose_tables.PoseTables(skin, package())
        skin = rdm_skin.CompositeRig([rig("ab", (-1, 0))])
        skin.actor_slots = frozenset((1,))
        with self.assertRaises(pose_tables.Unsupported):
            pose_tables.PoseTables(skin, package())


if __name__ == "__main__":
    unittest.main()
