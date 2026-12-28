import math
import os
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer
from exploded_tool import ExplodedTool
from studio_lighting import ShadingState
import mesh_viewer
import speed_line


class MeshViewerControlTests(unittest.TestCase):
    def _viewer(self):
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.exploded = ExplodedTool(viewer)
        viewer._destroyed = False
        viewer.zoom = 1.0
        viewer.wireframe = SimpleNamespace(value=False)

        def get_wireframe():
            return viewer.wireframe.value

        def set_wireframe(value):
            viewer.wireframe.value = value

        viewer.wireframe.get = get_wireframe
        viewer.wireframe.set = set_wireframe
        viewer._schedule_drag_render = mock.Mock()
        viewer._schedule_settle = mock.Mock()
        viewer._on_wireframe = mock.Mock()
        viewer.reset = mock.Mock()
        return viewer

    def test_zoom_buttons_apply_same_bounded_steps_as_wheel(self):
        viewer = self._viewer()

        viewer.zoom_in()
        self.assertAlmostEqual(viewer.zoom, 1.12)
        viewer.zoom_out()
        self.assertAlmostEqual(viewer.zoom, 0.9968)
        self.assertEqual(viewer._schedule_drag_render.call_count, 2)
        self.assertEqual(viewer._schedule_settle.call_count, 2)

        viewer.zoom = 149.9
        viewer.zoom_in()
        self.assertEqual(viewer.zoom, 150.0)
        viewer.zoom = 0.0101
        viewer.zoom_out()
        self.assertEqual(viewer.zoom, 0.01)

    def test_camera_can_come_close_to_the_model(self):
        # It stopped at 1.15 x the radius, so zoom past ~2.7x changed nothing.
        self.assertAlmostEqual(mesh_viewer.camera_distance(10.0, 1.0), 31.0)
        self.assertAlmostEqual(mesh_viewer.camera_distance(10.0, 10.0), 3.1)
        self.assertAlmostEqual(mesh_viewer.camera_distance(10.0, 150.0), 31.0 / 150.0)
        # Zoomed all the way out it stands 310 radii off (fireworks).
        self.assertAlmostEqual(mesh_viewer.camera_distance(10.0, mesh_viewer.MIN_ZOOM), 3100.0)
        self.assertLess(mesh_viewer.camera_distance(10.0, 20.0),
                        mesh_viewer.camera_distance(10.0, 10.0))

    def _screen(self, viewer, point):
        """Canvas pixel of a world point through gl_viewer's own camera."""
        renderer = SimpleNamespace(gl=SimpleNamespace(client_size=lambda: (800, 600)))
        proj, view, _scale = gl_viewer.GLMeshRenderer._camera(renderer, viewer)
        mvp = gl_viewer._mat_mul(proj, view)
        x, y, z = point
        clip = [mvp[r] * x + mvp[4 + r] * y + mvp[8 + r] * z + mvp[12 + r] for r in range(4)]
        return (400 + 400 * clip[0] / clip[3], 300 - 300 * clip[1] / clip[3])

    def test_wheel_zoom_keeps_the_point_under_the_cursor(self):
        for perspective in (True, False):
            viewer = self._viewer()
            viewer.perspective = SimpleNamespace(get=lambda value=perspective: value)
            viewer.canvas = SimpleNamespace(winfo_width=lambda: 800, winfo_height=lambda: 600)
            viewer.yaw = viewer.pitch = 0.0
            viewer.center, viewer.radius, viewer.pan = [1.0, 2.0, 3.0], 10.0, [15.0, -8.0]
            # A point at the orbit centre's depth, off to the side.
            point = (4.0, 0.5, 3.0)
            before = self._screen(viewer, point)
            for event in (SimpleNamespace(num=4, x=before[0], y=before[1]),
                          SimpleNamespace(num=5, x=before[0], y=before[1])):
                viewer._wheel(event)
                after = self._screen(viewer, point)
                self.assertAlmostEqual(after[0], before[0], places=6)
                self.assertAlmostEqual(after[1], before[1], places=6)

    def test_zoom_buttons_still_zoom_on_the_centre(self):
        viewer = self._viewer()
        viewer.pan = [12.0, 3.0]
        viewer.zoom_in()
        self.assertEqual(viewer.pan, [12.0, 3.0])

    def test_blender_style_home_zoom_and_wireframe_shortcuts(self):
        viewer = self._viewer()

        self.assertEqual(viewer._key(SimpleNamespace(keysym="Home")), "break")
        viewer.reset.assert_called_once_with()
        self.assertEqual(viewer._key(SimpleNamespace(keysym="KP_Add")), "break")
        self.assertEqual(viewer._key(SimpleNamespace(keysym="KP_Subtract")), "break")
        self.assertEqual(viewer._key(SimpleNamespace(keysym="w")), "break")
        self.assertTrue(viewer.wireframe.get())
        viewer._on_wireframe.assert_called_once_with()
        viewer.shading_mode = SimpleNamespace(value="material")
        viewer.shading_mode.get = lambda: viewer.shading_mode.value
        viewer.shading_mode.set = lambda v: setattr(viewer.shading_mode, "value", v)
        viewer.studio_world = SimpleNamespace(value="Forest")
        viewer.studio_world.get = lambda: viewer.studio_world.value
        viewer.studio_world.set = lambda v: setattr(viewer.studio_world, "value", v)
        viewer.shading = ShadingState(mode="material")
        viewer.render = mock.Mock()
        self.assertEqual(viewer._key(SimpleNamespace(keysym="r")), "break")
        self.assertEqual(viewer.shading_mode.get(), "rendered")
        self.assertEqual((viewer.studio_world.get(), viewer.shading.studio_world), ("Game", "Forest"))
        viewer.render.assert_called_once_with()
        self.assertIsNone(viewer._key(SimpleNamespace(keysym="a")))

    def test_initial_fit_uses_the_viewport_aspect_ratio(self):
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.exploded = ExplodedTool(viewer)
        viewer.model = SimpleNamespace(
            triangles=[(((-10.0, -1.0, 0.0), (10.0, 1.0, 0.0), (0.0, 0.0, 0.0)), None, 0)])
        viewer.yaw = 0.0
        viewer.pitch = 0.0
        viewer.canvas = SimpleNamespace(
            winfo_width=lambda: 1600,
            winfo_height=lambda: 800,
        )
        viewer.render = mock.Mock()
        viewer._fit()

        self.assertAlmostEqual(viewer._base_zoom, 2.1572242)
        self.assertEqual(viewer.zoom, viewer._base_zoom)
        self.assertTrue(viewer._initial_fit_done)
        self.assertEqual(viewer._last_fit_size, (1600, 800))

    def test_initial_fit_includes_extreme_vertices_in_large_meshes(self):
        points = [
            (49.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (51.0, 0.0, 0.0),
            (100.0, 0.0, 0.0),
        ]
        points.extend([(50.0, 0.0, 0.0)] * (3_003 - len(points)))
        triangles = [
            (tuple(points[index:index + 3]), None, 0)
            for index in range(0, len(points), 3)
        ]
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.exploded = ExplodedTool(viewer)
        viewer.model = SimpleNamespace(triangles=triangles)
        viewer.yaw = 0.0
        viewer.pitch = 0.0
        viewer.canvas = SimpleNamespace(
            winfo_width=lambda: 1600,
            winfo_height=lambda: 800,
        )
        viewer.render = mock.Mock()

        viewer._fit()

        self.assertAlmostEqual(viewer.center[0], 50.0)
        self.assertAlmostEqual(viewer.radius, 50.0)
        self.assertAlmostEqual(viewer._base_zoom, 2.1572242)

    def test_first_real_canvas_size_refits_but_user_resizes_keep_camera(self):
        viewer = self._viewer()
        viewer.canvas = SimpleNamespace(
            winfo_width=lambda: 1500,
            winfo_height=lambda: 900,
        )
        viewer._initial_fit_done = False
        viewer._has_interacted = False
        viewer._fit = mock.Mock()
        viewer._render_fast = mock.Mock()

        viewer._on_configure()

        viewer._fit.assert_called_once_with()
        viewer._render_fast.assert_not_called()
        viewer._initial_fit_done = True
        viewer._has_interacted = True
        viewer._last_fit_size = (1500, 900)
        viewer._fit.reset_mock()
        viewer._on_configure()
        viewer._fit.assert_not_called()
        viewer._render_fast.assert_called_once_with()

    def test_gpu_initialization_shows_status_until_first_frame(self):
        class FakeInfo:
            text = ""

            def configure(self, **kwargs):
                self.text = kwargs.get("text", self.text)

        class FakeRenderer:
            gl = SimpleNamespace(v_sync=lambda on: None)

            driver_info = {"renderer": "test"}

            def __init__(self, _canvas):
                self.status_during_init = ""
                self.material_maps = None

            def upload(self, _model):
                pass

            def set_textures(self, _textures):
                pass

            def set_material_maps(self, maps, surfaces=None):
                self.material_maps = (maps, surfaces)

            def render(self, viewer, **how):
                self.status_during_init = viewer.info_label.text
                self.first = how

        module = SimpleNamespace(
            GLMeshRenderer=FakeRenderer,
            _hex_rgb=lambda _value: (0.0, 0.0, 0.0),
        )
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.exploded = ExplodedTool(viewer)
        viewer._destroyed = False
        viewer._gl = None
        viewer._gl_failed = False
        viewer._gpu_stats = {"backend": "not initialized", "frames": 0}
        viewer._render_token = 0
        viewer._hit_map = None
        viewer._settle_after = None
        viewer._zbuf_queue = mesh_viewer.queue.Queue()
        viewer.canvas = SimpleNamespace(winfo_ismapped=lambda: 1)
        viewer.info_label = FakeInfo()
        viewer.model = SimpleNamespace(triangles=[object()], materials={0})
        viewer._textures = {}
        viewer._material_maps = {}
        viewer._material_surfaces = {}
        viewer.colors = {"bg": "#000000"}
        viewer.wireframe = SimpleNamespace(get=lambda: False)
        viewer.post_fx = SimpleNamespace(get=lambda: True)
        viewer.update_idletasks = mock.Mock()
        viewer.after_cancel = mock.Mock()
        viewer.exploded = mock.Mock(**{"lines.return_value": ((), (), (), ())})
        for name in ("slicing", "ifo_overlay", "_turn_ropes", "_schedule_anim", "play"):
            setattr(viewer, name, mock.Mock())
        viewer.speed_line = speed_line.SpeedLine(viewer)
        viewer.is_night, viewer._pose_key = (lambda: False), (lambda _seconds: None)
        viewer.ground_grid = mesh_viewer.ground_grid.Choice({"ground_grid": "Off"})
        viewer.animation, viewer._anim_time, viewer._speed = None, 0.0, lambda: 1.0
        viewer.lighting_now = lambda: "the light of the game"
        viewer.shading = SimpleNamespace(scene_lights={"rendered": True}, settings="the settings")
        viewer.shading_mode = SimpleNamespace(get=lambda: "rendered")
        viewer.studio_world = SimpleNamespace(get=lambda: "City")

        with patch.dict(sys.modules, {"gl_viewer": module}), \
                patch.object(mesh_viewer, "_debug_tools", None), \
                patch.object(mesh_viewer.gl_surface, "over", side_effect=lambda canvas: canvas):
            viewer._render_fast()

        self.assertIn("preparing OpenGL", viewer._gl.status_during_init)
        self.assertIn("OpenGL", viewer.info_label.text)
        self.assertEqual(viewer._gpu_stats["backend"], "OpenGL")
        # The first picture has the look of all others: else it flashes.
        self.assertEqual(viewer._gl.game_lighting, "the light of the game")
        self.assertEqual({key: viewer._gl.first[key] for key in (
            "rendered", "world", "scene_lights", "settings", "post")},
            {"rendered": True, "world": "city", "scene_lights": True,
             "settings": "the settings", "post": True})

    def _camera_viewer(self):
        viewer = self._viewer()
        viewer.yaw, viewer.pitch = 0.5, 0.2
        viewer.selected_material = None
        viewer.perspective = SimpleNamespace(value=True)
        viewer.perspective.get = lambda: viewer.perspective.value
        viewer.perspective.set = lambda v: setattr(viewer.perspective, "value", v)
        viewer._on_projection = mock.Mock()
        viewer.render = mock.Mock()
        viewer._render_token = 0
        viewer._hit_map = None
        return viewer

    def test_numpad_keys_snap_to_blender_axis_views(self):
        viewer = self._camera_viewer()
        front = math.pi
        cases = (("KP_1", 0, front, 0.0), ("KP_End", 0, front, 0.0),
                 ("KP_1", 4, 0.0, 0.0), ("KP_3", 0, front + math.pi / 2, 0.0),
                 ("KP_3", 4, front - math.pi / 2, 0.0),
                 ("KP_7", 0, front, math.pi / 2), ("7", 4, front, -math.pi / 2))
        for keysym, state, yaw, pitch in cases:
            with self.subTest(keysym=keysym, state=state):
                self.assertEqual(
                    viewer._key(SimpleNamespace(keysym=keysym, state=state)), "break")
                self.assertAlmostEqual(viewer.yaw, yaw)
                self.assertAlmostEqual(viewer.pitch, pitch)

    def test_numpad_five_toggles_projection_and_orbit_steps_clamp(self):
        viewer = self._camera_viewer()
        viewer._key(SimpleNamespace(keysym="KP_5", state=0))
        self.assertFalse(viewer.perspective.get())
        viewer._on_projection.assert_called_once_with()
        viewer.pitch = 1.5
        viewer._key(SimpleNamespace(keysym="KP_2", state=0))
        self.assertAlmostEqual(viewer.pitch, mesh_viewer.PITCH_LIMIT)
        yaw = viewer.yaw
        viewer._key(SimpleNamespace(keysym="KP_4", state=0))
        self.assertAlmostEqual(viewer.yaw, yaw + mesh_viewer.ORBIT_STEP)

    def test_frame_selected_fits_material_but_keeps_scene_extent(self):
        viewer = self._camera_viewer()
        viewer.model = SimpleNamespace(triangles=[
            (((0, 0, 0), (10, 0, 0), (0, 10, 0)), None, 1),
            (((4, 4, 4), (5, 4, 4), (4, 5, 4)), None, 2),
        ])
        viewer._loop_poses = mock.Mock(return_value=None)
        viewer._fit_to_canvas = mock.Mock()
        viewer._fit()
        self.assertEqual(viewer.scene_radius, 5.0)
        viewer.selected_material = 2
        viewer._key(SimpleNamespace(keysym="KP_Decimal", state=0))
        self.assertEqual(viewer.center, [4.5, 4.5, 4.0])
        self.assertAlmostEqual(viewer.radius, 0.5)
        self.assertEqual(viewer.scene_radius, 5.0)
        self.assertEqual(viewer.pan, [0.0, 0.0])

    def test_frame_selected_without_selection_resets(self):
        viewer = self._camera_viewer()
        viewer.model = SimpleNamespace(triangles=[])
        viewer.frame_selected()
        viewer.reset.assert_called_once_with()

    def test_save_render_writes_png_from_last_software_frame(self):
        viewer = self._camera_viewer()
        viewer._gl = None
        viewer._last_image = mesh_viewer.Image.new("RGB", (4, 3), (10, 20, 30))
        viewer.model = SimpleNamespace(source_path="x/workshop_07.glb")
        viewer._hint_label = None
        saved = []
        viewer.on_saved = saved.append
        with tempfile.TemporaryDirectory() as folder:
            path = viewer.save_render(folder=folder)
            self.assertEqual(saved, [path])
            self.assertTrue(path.name.startswith("workshop_07_"))
            with mesh_viewer.Image.open(path) as image:
                self.assertEqual(image.size, (4, 3))

    def test_save_render_reports_unwritable_folder(self):
        viewer = self._camera_viewer()
        viewer._gl = None
        viewer._last_image = mesh_viewer.Image.new("RGB", (2, 2))
        viewer.model = SimpleNamespace(source_path="a.glb")
        viewer._hint_label = None
        with tempfile.TemporaryDirectory() as folder:
            blocker = os.path.join(folder, "file")
            open(blocker, "w").close()
            self.assertIsNone(viewer.save_render(folder=os.path.join(blocker, "sub")))

    def test_save_render_without_frame_saves_nothing(self):
        viewer = self._camera_viewer()
        viewer._gl = None
        viewer._last_image = None
        viewer._hint_label = None
        self.assertIsNone(viewer.save_render(folder="unused"))


class SceneReachTests(unittest.TestCase):
    def test_reach_covers_scene_when_selection_is_framed(self):
        viewer = SimpleNamespace(center=(3.0, 4.0, 0.0), radius=0.5,
                                 scene_center=(0.0, 0.0, 0.0), scene_radius=2.0)
        self.assertAlmostEqual(gl_viewer._scene_reach(viewer), 7.0)

    def test_reach_falls_back_to_radius_without_scene_extent(self):
        viewer = SimpleNamespace(center=(0, 0, 0), radius=2.5)
        self.assertEqual(gl_viewer._scene_reach(viewer), 2.5)


if __name__ == "__main__":
    unittest.main()


class TkVariableRetireTests(unittest.TestCase):
    def test_every_viewer_tk_variable_is_retired_on_destroy(self):
        """A Tk variable left out of _TK_VARIABLE_ATTRS can be freed on a
        worker thread (seen: the timeline scrub DoubleVar), which Tcl forbids."""
        import inspect
        import re
        source = inspect.getsource(mesh_viewer.MeshViewer)
        created = set(re.findall(r"self\.(\w+)\s*=\s*tk\.\w*Var\(", source))
        self.assertIn("_scrub_var", created)
        missing = created - set(mesh_viewer.MeshViewer._TK_VARIABLE_ATTRS)
        self.assertEqual(missing, set())


class BonePaletteLimitTests(unittest.TestCase):
    def test_package_rig_limit_matches_gpu_palette(self):
        """A stale 256 cap froze crowds (117 music_hall_crowd: 417 joints)."""
        self.assertEqual(mesh_viewer.GlbModel.PACKAGE_BONE_LIMIT,
                         gl_viewer.BONE_TEXTURE_LIMIT)
