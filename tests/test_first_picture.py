"""What the loading thread works out for the viewer (first_picture)."""
import os
import sys
import unittest
from array import array
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import first_picture  # noqa: E402
import gl_viewer  # noqa: E402
import ground_control  # noqa: E402
import mesh_viewer  # noqa: E402


def still_model():
    uv = ((0.0, 0.25), (1.0, 0.0), (0.0, 1.0))
    return SimpleNamespace(
        triangles=[(((0, 0, 0), (4, 0, 0), (0, 2, 0)), uv, 5),
                   (((0, -1, 0), (4, 0, 0), (0, 2, 6)), uv, 3),
                   (((0, 0, 1), (4, 0, 1), (0, 2, 1)), None, 5)],
        triangle_normals=[None] * 3, skin=None, vertex_skin=[], ground={"depth": 3.0},
        corner_grounds=array("f", [0.0] * 9), effect_box=None)


def viewer_of(model, **more):
    viewer = object.__new__(mesh_viewer.MeshViewer)
    viewer.model = model
    viewer.yaw, viewer.pitch = mesh_viewer.FIRST_YAW, mesh_viewer.FIRST_PITCH
    viewer.animation_timing = {}
    vars(viewer).update(more)
    return viewer


class FirstPictureTests(unittest.TestCase):
    def test_the_viewer_finds_what_it_would_work_out(self):
        ready, plain = still_model(), still_model()
        first_picture.prepare(ready, failed=lambda step, exc: self.fail(f"{step}: {exc}"))
        want = viewer_of(plain).whole_extent()
        with mock.patch.object(mesh_viewer, "extent", side_effect=AssertionError):
            self.assertEqual(viewer_of(ready).whole_extent(), want)
        with mock.patch.object(ground_control, "_kept_depth", side_effect=AssertionError):
            self.assertEqual(ground_control.reach_of(ready), 1.0)
        self.assertEqual(ground_control.reach_of(plain), 1.0)
        self.assertEqual(ready.uv_bounds, mesh_viewer.uv_bounds(plain.triangles))

    @staticmethod
    def walking_model(step):
        model = still_model()
        far = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 50.0, 0, 0, 1.0]
        model.vertex_skin = [((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 9
        model.skin = SimpleNamespace(sample=lambda *_args, **_more: [far])
        model.step_feedback_actors = step
        return model, SimpleNamespace(is_package=True, duration=2.0, parts={})

    def test_a_model_that_moves_is_measured_where_it_goes(self):
        seen = []
        model, clips = self.walking_model(
            lambda _elapsed, _parts, eye, day: seen.append((eye, day)))
        first_picture.prepare(model, clips, failed=lambda step, exc: self.fail(f"{step}: {exc}"))
        self.assertEqual(model.known_extent[1][0][0], 50.0)
        self.assertEqual(seen, [(None, 1.0)] * 4)

    def test_who_walks_past_does_not_move_the_camera(self):
        model, clips = self.walking_model(lambda *_args: None)
        still = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
        far = [*still[:12], 50.0, 0, 0, 1.0]
        model.vertex_skin = ([((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 6
                             + [((1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 3)
        model.skin = SimpleNamespace(sample=lambda *_args, **_more: [still, far],
                                     actor_slots=frozenset({1}))
        viewer = viewer_of(model, animation=clips, _loop_seconds=lambda: 2.0,
                           _pose_at=lambda _time: [still, far], is_night=lambda: False)
        _low, high, *_reach = viewer.whole_extent()
        self.assertEqual(high[0], 54.0)             # of everything
        self.assertEqual(viewer._outline.middle[0], 2.0)    # of the building

    def test_a_pose_that_fails_leaves_the_measuring_to_the_viewer(self):
        def step(*_args):
            raise ValueError
        told = []
        model, clips = self.walking_model(step)
        first_picture.prepare(model, clips, failed=lambda name, _exc: told.append(name))
        self.assertIsNone(model.known_extent)
        self.assertEqual(told, ["camera"])

    def test_another_look_is_measured_anew(self):
        model = still_model()
        first_picture.prepare(model)
        first = viewer_of(model).whole_extent()
        self.assertNotEqual(viewer_of(model, yaw=0.0).whole_extent(), first)

    def test_a_size_from_the_camera_is_not_kept(self):
        model = still_model()
        model.unit_sized = True
        viewer_of(model, _gl=object()).whole_extent()
        self.assertFalse(hasattr(model, "known_extent"))

    def test_the_kept_measure_is_not_that_of_an_object_the_camera_sizes(self):
        """Anno 1800 draws its people 1.3 times their size: their heads were cut off."""
        model = still_model()
        first_picture.prepare(model)
        model.known_extent = model.known_extent[0], "modelled size", None
        self.assertEqual(viewer_of(model, _gl=object()).whole_extent(), "modelled size")
        model._object_size = object()
        self.assertEqual(viewer_of(model, _gl=None).whole_extent(), "modelled size")
        self.assertNotEqual(viewer_of(model, _gl=object()).whole_extent(), "modelled size")

    def test_an_object_the_camera_sizes_is_framed_again_with_a_picture(self):
        fitted = []
        more = {"_fit": lambda draw=True: fitted.append(draw), "_has_interacted": False}
        model = still_model()
        viewer_of(model, _gl=object(), **more)._fit_sized()
        model._object_size = object()
        viewer_of(model, _gl=None, **more)._fit_sized()
        viewer_of(model, _gl=object(), **{**more, "_has_interacted": True})._fit_sized()
        self.assertEqual(fitted, [])
        viewer_of(model, _gl=object(), **more)._fit_sized()
        self.assertEqual(fitted, [False, False])

    def test_the_corners_lie_by_material(self):
        model = still_model()
        model.material_alpha = {3: "BLEND"}
        data = gl_viewer.upload_data(model)
        self.assertEqual([(block["material"], block["start"], block["count"])
                          for block in data.blocks], [(3, 0, 3), (5, 3, 6)])
        self.assertEqual(data.corners[:3].tolist(), [0.0, -1.0, 0.0])
        self.assertEqual(len(data.corners), 9 * 8)
        self.assertEqual(data.blocks[0]["centroid"][0], 4 / 3)
        # Only what is drawn by its distance needs its middle.
        self.assertIsNone(data.blocks[1]["centroid"])

    def test_a_step_that_fails_is_told_and_the_others_go_on(self):
        model, told = still_model(), []
        with mock.patch.object(mesh_viewer, "uv_bounds", side_effect=ValueError):
            first_picture.prepare(model, failed=lambda step, _exc: told.append(step))
        self.assertEqual(told, ["texture bounds"])
        self.assertIsNotNone(model.upload_data)

    def test_nothing_is_done_for_a_model_nobody_waits_for(self):
        model = still_model()
        first_picture.prepare(model, cancelled=lambda: True)
        self.assertFalse(hasattr(model, "uv_bounds"))


if __name__ == "__main__":
    unittest.main()
