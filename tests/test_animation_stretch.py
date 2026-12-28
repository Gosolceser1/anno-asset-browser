"""Animation diagnostics and joint-hung lights stay faithful to the shipped pose."""
import os
import sys
import types
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import debug_tools  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import rdm_skin  # noqa: E402


IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def _scale_matrix(sx, sy=1.0, sz=1.0, x=0.0, y=0.0, z=0.0):
    return [sx, 0.0, 0.0, 0.0, 0.0, sy, 0.0, 0.0,
            0.0, 0.0, sz, 0.0, x, y, z, 1.0]


def _clip(duration=1.0):
    track = SimpleNamespace(duration=lambda: duration)
    return SimpleNamespace(tracks=[track])


class AnimationStretchTests(unittest.TestCase):
    def _model(self, rig):
        return SimpleNamespace(
            skin=rig,
            vertex_skin=[((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 3,
            triangles=[(((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)),
                        None, 0)])

    def test_hidden_collapsed_part_is_not_reported_as_stretched(self):
        class Rig:
            names = ["joint"]

            def sample_bind_frame(self, _clip, _seconds):
                return [[0.0] * 16]

        report = debug_tools.animation_stretch(
            self._model(Rig()), _clip(), frames=3)
        self.assertEqual(report["bad_pct"], 0.0)
        self.assertEqual(report["joints"], [])

    def test_shrinking_edges_report_max_shrink_and_worst_ratio(self):
        class Rig:
            names = ["joint"]

            def sample_bind_frame(self, _clip, seconds):
                scale = 0.25 if seconds > 0.0 else 1.0
                return [_scale_matrix(scale, scale)]

        report = debug_tools.animation_stretch(
            self._model(Rig()), _clip(), frames=2)
        self.assertEqual(report["max_stretch"], 1.0)
        self.assertAlmostEqual(report["max_shrink"], 4.0)
        self.assertAlmostEqual(report["worst_ratio"], 4.0)
        self.assertEqual(report["worst_time"], 0.5)
        self.assertEqual(report["bad_pct"], 50.0)

    def test_placement_scale_is_not_reported_as_animation_stretch(self):
        # three_headed_gorilla.cfg ORIENTATION_TRANSFORM Scale 3.0: both the
        # bind frame and the posed frame carry the placement scale, so the
        # edge ratio must stay 1.0.
        class Rig:
            names = ["joint"]

            def sample_bind_frame(self, clip, seconds):
                x = 2.0 * seconds if clip is not None else 0.0
                return [_scale_matrix(3.0, 3.0, 3.0, x, 0.0, 0.0)]

        report = debug_tools.animation_stretch(
            self._model(Rig()), _clip(), frames=3)
        self.assertEqual(report["max_stretch"], 1.0)
        self.assertEqual(report["max_shrink"], 1.0)
        self.assertEqual(report["worst_ratio"], 1.0)
        self.assertEqual(report["bad_pct"], 0.0)

    def _warning(self, moved, far_joint, still=200):
        """The stretch line of one triangle whose third corner follows
        *far_joint*, among *still* unmoved ones."""
        class Rig:
            names = ["body", "sleeve"]

            def __len__(self):
                return 2

            def sample_bind_frame(self, _clip, seconds):
                return moved if seconds > 0.0 else [IDENTITY, IDENTITY]

        whole = (1.0, 0.0, 0.0, 0.0)
        body, far = ((0, 0, 0, 0), whole), ((far_joint, 0, 0, 0), whole)
        corners = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
        rest = ((0, 0),) * 3
        model = SimpleNamespace(
            skin=Rig(), vertex_skin=[body, body, far] + [body] * 3 * still,
            triangles=[(corners, rest, 0)] * (still + 1),
            triangle_normals=[corners] * (still + 1), material_info={})
        lines = [line for line in debug_tools.model_health(model, clip=_clip())["warnings"]
                 if "_STRETCH" in line]
        return [(line.split(":")[0], debug_tools.health_level(line)) for line in lines]

    def test_bones_the_clip_moves_apart_are_no_problem(self):
        # 117 trader_caecilia: the clip slides the sleeve bone off the elbow.
        moved = [IDENTITY, _scale_matrix(1.0, y=9.0)]
        self.assertEqual(self._warning(moved, 1), [("SKIN_STRETCH", "INFO")])

    def test_an_edge_that_tears_along_one_bone_is_a_problem(self):
        self.assertEqual(self._warning([_scale_matrix(1.0, 4.0), IDENTITY], 0),
                         [("ANIM_STRETCH", "WARN")])

    def test_widespread_stretch_stays_a_problem(self):
        moved = [IDENTITY, _scale_matrix(1.0, y=9.0)]
        self.assertEqual(self._warning(moved, 1, still=2), [("ANIM_STRETCH", "WARN")])

    def test_live_feedback_prefix_does_not_change_diagnostic_pose(self):
        rig = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        composite = rdm_skin.CompositeRig([rig])
        clip = rdm_skin.PackageAnimation({})
        rig.root_prefix[0] = [0.0] * 16  # what a hidden feedback actor sets
        base = composite.sample_bind_frame(clip, 0.0)
        for got, want in zip(base[0], IDENTITY):
            self.assertAlmostEqual(got, want)
        hidden = composite.sample(clip, 0.0)
        self.assertEqual(hidden[0], [0.0] * 16)

    def test_linked_skinned_part_follows_host_joint_delta(self):
        from rdm_animation import AnimationTrack, RdmAnimation
        host = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        linked = rdm_skin.SkinRig(["j"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        skin = rdm_skin.CompositeRig(
            [host, linked], followers=[(0, 0)], linked_rigs=[(1, 0)])
        clip = RdmAnimation(1.0, 30, [AnimationTrack(
            "root", [0.0, 1.0], [(0.0, 0.0, 0.0, 1.0)] * 2,
            [(5.0, 0.0, 0.0)] * 2)])
        matrices = skin.sample(rdm_skin.PackageAnimation({0: (clip, {})}), 0.0)
        self.assertAlmostEqual(matrices[0][12], 5.0)
        # The linked skinned part's own rig is carried by the host joint delta.
        self.assertAlmostEqual(matrices[1][12], 5.0)


class JointHungLightTests(unittest.TestCase):
    def _light(self, **extra):
        result = {"name": "forge", "cfg": "forge.cfg", "pos": [0.0, 0.0, 0.0],
                  "joint": {"placement": 1, "name": "root"},
                  "local": _scale_matrix(1.0, 1.0, 1.0, 1.0, 2.0, 3.0)}
        result.update(extra)
        return result

    def test_light_follows_host_joint_pose(self):
        rig = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        skin = rdm_skin.CompositeRig([rig])
        parts = [{"placement": 1}]
        original = self._light()
        light = mesh_viewer.bind_joint_lights([original], skin, parts)[0]
        self.assertEqual(light["follow"][0], 0)
        viewer = SimpleNamespace(model=SimpleNamespace(anno_lights=[light]),
                                 _bone_matrices=[_scale_matrix(1.0, 1.0, 1.0,
                                                               5.0, 0.0, 0.0)])
        viewer.bones_now = lambda: mesh_viewer.MeshViewer.bones_now(viewer)
        posed = mesh_viewer.MeshViewer._lights_on_joints(viewer)
        self.assertEqual(posed[0]["pos"], [6.0, 2.0, 3.0])
        # The static light dict itself was not replaced by the posed copy.
        self.assertIsNot(posed[0], light)

    def test_light_goes_out_with_what_it_hangs_on(self):
        rig = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        light = mesh_viewer.bind_joint_lights(
            [self._light()], rdm_skin.CompositeRig([rig]), [{"placement": 1}])[0]
        viewer = SimpleNamespace(model=SimpleNamespace(anno_lights=[light]),
                                 bones_now=lambda: [[0.0] * 16])
        self.assertEqual(mesh_viewer.MeshViewer._lights_on_joints(viewer), [])

    def test_mirrored_light_own_transform_is_bound_as_written(self):
        rig = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        skin = rdm_skin.CompositeRig([rig])
        light = mesh_viewer.bind_joint_lights(
            [self._light(mirrored=True,
                         local=_scale_matrix(1.0, 1.0, 1.0, 1.0, 0.0, 0.0))],
            skin, [{"placement": 1}])[0]
        viewer = SimpleNamespace(model=SimpleNamespace(anno_lights=[light]),
                                 _bone_matrices=[list(IDENTITY)])
        viewer.bones_now = lambda: mesh_viewer.MeshViewer.bones_now(viewer)
        posed = mesh_viewer.MeshViewer._lights_on_joints(viewer)
        self.assertEqual(posed[0]["pos"], [1.0, 0.0, 0.0])

    def test_unresolved_host_joint_keeps_the_static_light(self):
        rig = rdm_skin.SkinRig(["root"], [-1], [list(IDENTITY)], [list(IDENTITY)])
        skin = rdm_skin.CompositeRig([rig])
        light = self._light()
        light["joint"] = {"placement": 1, "name": "missing"}
        logs = []
        mesh_viewer.bind_joint_lights([light], skin, [{"placement": 1}],
                                      log=lambda message, **fields: logs.append((message, fields)))
        self.assertNotIn("follow", light)
        self.assertEqual(logs[0][0], "light joint unresolved")


class PackageAnimationStillAnimatesTests(unittest.TestCase):
    def test_feedback_periods_keep_a_package_animation_alive(self):
        from unittest import mock
        import anno_asset_browser as browser_module

        browser = object.__new__(browser_module.AssetBrowser)
        model = SimpleNamespace(
            skin_parts=[], motion_periods=[2.5],
            skin=SimpleNamespace(rigid=()), _feedback_parts=[object()])
        with mock.patch.object(browser_module, "_dbg", lambda *_a, **_k: None):
            animation = browser._package_animation(model, "a.cfg")
        self.assertIsNotNone(animation)
        self.assertAlmostEqual(animation.duration, 2.5)

    def test_empty_package_has_no_animation(self):
        from unittest import mock
        import anno_asset_browser as browser_module

        browser = object.__new__(browser_module.AssetBrowser)
        model = SimpleNamespace(
            skin_parts=[], motion_periods=[], skin=SimpleNamespace(rigid=()),
            _feedback_parts=[])
        with mock.patch.object(browser_module, "_dbg", lambda *_a, **_k: None):
            self.assertIsNone(browser._package_animation(model, "a.cfg"))


class DefaultSequenceStubTests(unittest.TestCase):
    def test_lightweight_browser_stub_gets_lazy_guid_state(self):
        import anno_asset_browser as browser_module

        class Stub(browser_module.AssetBrowser):
            def __init__(self):
                self.app = SimpleNamespace(game="1800")
                self.entries = {}

        stub = Stub()
        self.assertIsNone(browser_module.AssetBrowser._asset_default_sequence(
            stub, "data/graphics/example/building.cfg"))
        self.assertIsNotNone(stub._asset_guid_lock)
        index, status, _path, _archive = (
            browser_module.AssetBrowser._asset_guid_index_for_game(stub))
        self.assertEqual(index, {})
        self.assertEqual(status, "missing")


if __name__ == "__main__":
    unittest.main()
