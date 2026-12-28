"""The viewer's redraw loop must not keep the GPU busy when nobody is looking.

Tester report (Anno 117 Garden Temple): fans stayed loud while the model sat
untouched.  Water ripples re-rendered the whole scene 20 times a second forever,
and the loop kept rendering on hidden tabs.
"""
import sys
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

try:
    import mesh_viewer
except Exception:  # noqa: BLE001 - viewer needs Pillow/Tk
    mesh_viewer = None


class _Flag:
    def __init__(self, value):
        self.value = value

    def get(self):
        return self.value


class _Canvas:
    def __init__(self, viewable=True):
        self.viewable = viewable

    def winfo_viewable(self):
        return 1 if self.viewable else 0


class _Top:
    def __init__(self, state="normal"):
        self._state = state

    def state(self):
        return self._state


def _viewer(*, viewable=True, top_state="normal", idle=0.0):
    viewer = object.__new__(mesh_viewer.MeshViewer)
    viewer.__dict__.update(
        _destroyed=False, _gl=object(), animation=None, play=_Flag(True),
        _anim_after=None, canvas=_Canvas(viewable),
        _last_input=time.perf_counter() - idle, _anim_time=0.0,
        _anim_start=time.perf_counter() - idle,
        model=type("M", (), {"material_info": {"w": {"shader_name": "Liquid"}}})())
    viewer.renders = 0
    viewer.scheduled = []
    viewer.winfo_toplevel = lambda: _Top(top_state)
    viewer._render_fast = lambda: setattr(viewer, "renders", viewer.renders + 1)

    def after(ms, func):
        viewer.scheduled.append(ms)
        return f"after#{len(viewer.scheduled)}"
    viewer.after = after
    return viewer


@unittest.skipIf(mesh_viewer is None, "mesh_viewer needs Pillow and Tk")
class ViewerIdleLoopTests(unittest.TestCase):
    def test_floating_pieces_keep_one_loop_running_however_often_a_frame_asks(self):
        viewer = _viewer()
        viewer.model = type("M", (), {"material_info": {}})()
        viewer.exploded = type("E", (), {"hangs": True})()
        viewer._add_play_button = lambda: None
        viewer._render_fast = viewer._schedule_anim         # as ExplodedTool.after_frame asks
        for ticks in range(1, 6):
            viewer._animation_tick()
            self.assertEqual(len(viewer.scheduled), ticks)

    def test_the_mouse_is_answered_at_the_pace_of_the_screen_and_not_twice(self):
        pace, viewer = mesh_viewer.screen_pace.frame_ms(), _viewer()
        self.assertTrue(4.0 <= pace <= 8.0)
        viewer._drag_after = None
        viewer._schedule_drag_render()          # nothing was drawn lately: at once
        self.assertEqual(viewer.scheduled, [mesh_viewer.MIN_TICK_GAP_MS])
        viewer._run_drag_render()
        self.assertEqual(viewer.renders, 1)
        viewer._schedule_drag_render()
        viewer._drawn_at = viewer._drag_asked + 1.0     # an animation drew meanwhile
        viewer._run_drag_render()
        self.assertEqual(viewer.renders, 1)
        viewer._schedule_drag_render()          # just drawn: a frame later, not 16 ms
        self.assertGreater(viewer.scheduled[-1], 3)

    def test_a_picture_in_between_does_not_stop_the_turntable(self):
        viewer = _viewer()
        viewer._drag_after = None

        def draw():                     # as the turntable does, after each of its pictures
            viewer._drawn_at = time.perf_counter()
            viewer.renders += 1
            viewer._schedule_drag_render()

        viewer._render_fast = draw
        viewer._schedule_drag_render()
        viewer._render_fast()           # a switch of the menu draws at once
        for renders in range(2, 5):
            viewer._run_drag_render()
            self.assertEqual((viewer.renders, len(viewer.scheduled)), (renders, renders))

    def test_a_movement_goes_on_when_the_screen_wants_its_next_picture(self):
        viewer, told = _viewer(), []
        pace = SimpleNamespace(begin=lambda: told.append("begin"), end=lambda: told.append("end"),
                               wait_ms=lambda shortest: 9)
        viewer._gl = SimpleNamespace(gl=SimpleNamespace(pace=pace))
        viewer._has_floating_pieces = lambda: True
        viewer._render_fast = lambda: told.append("drawn")
        viewer._animation_tick()
        self.assertEqual((told, viewer.scheduled), (["begin", "drawn", "end"], [9]))
        viewer._drag_after = None
        viewer._schedule_drag_render()          # the mouse, while it plays: that one goes first
        self.assertEqual(viewer.scheduled, [9, 10])
        viewer._render_fast = mock.Mock(side_effect=ZeroDivisionError)
        with self.assertRaises(ZeroDivisionError):
            viewer._run_drag_render()
        self.assertEqual(told[3:], ["begin", "end"])

    def test_the_switch_of_the_v_sync_is_for_the_next_model_too(self):
        viewer, was = _viewer(), mesh_viewer.MeshViewer.v_synced
        self.addCleanup(setattr, mesh_viewer.MeshViewer, "v_synced", was)
        viewer.v_sync, viewer._gl = _Flag(False), mock.Mock()
        viewer._on_v_sync()
        viewer._gl.gl.v_sync.assert_called_once_with(False)
        self.assertIs(mesh_viewer.MeshViewer.v_synced, False)

    def test_water_ripples_while_the_user_is_active(self):
        viewer = _viewer(idle=1.0)
        viewer._animation_tick()
        self.assertEqual(viewer.renders, 1)
        self.assertEqual(viewer.scheduled, [50])

    def test_a_view_that_missed_its_first_draw_draws_when_it_shows(self):
        for renderer, failed, asks in ((None, False, 1), (object(), False, 1), (None, True, 0)):
            viewer = _viewer()
            viewer._gl, viewer._gl_failed, viewer._drag_after = renderer, failed, None
            viewer._on_expose()
            viewer._on_expose()
            self.assertEqual(len(viewer.scheduled), asks)

    def test_water_stops_after_idle_and_restarts_on_input(self):
        viewer = _viewer(idle=mesh_viewer.WATER_IDLE_SECONDS + 1.0)
        viewer._animation_tick()
        self.assertEqual(viewer.renders, 0)
        self.assertEqual(viewer.scheduled, [])
        self.assertIsNone(viewer._anim_after)
        viewer._note_input()
        self.assertEqual(len(viewer.scheduled), 1)
        self.assertLessEqual(viewer.scheduled[0], mesh_viewer.screen_pace.LONGEST_MS)

    def test_hidden_viewer_only_polls(self):
        for kwargs in ({"viewable": False}, {"top_state": "iconic"}):
            with self.subTest(**kwargs):
                viewer = _viewer(**kwargs)
                viewer._animation_tick()
                self.assertEqual(viewer.renders, 0)
                self.assertEqual(viewer.scheduled, [mesh_viewer.HIDDEN_POLL_MS])

    def _plant_viewer(self, idle):
        viewer = _viewer(idle=idle)
        viewer.model = type("M", (), {"material_info": {}, "plant_wind": {0: ()}})()
        viewer._anim_start = time.perf_counter() - 5.0
        viewer._anim_time = 0.0
        return viewer

    def test_plants_sway_while_the_user_is_active(self):
        # 1800 plant wind is ambient like water: it advances the clock it
        # reads (effect_seconds) and renders on the animation frame grid.
        viewer = self._plant_viewer(idle=1.0)
        viewer._animation_tick()
        self.assertEqual(viewer.renders, 1)
        self.assertEqual(len(viewer.scheduled), 1)
        self.assertGreater(viewer._anim_time, 4.0)

    def test_plants_stop_after_idle(self):
        # Nearly every 1800 package has vegetation: without the idle stop the
        # GPU redrew every scene ~30 times a second forever (fans loud).
        viewer = self._plant_viewer(idle=mesh_viewer.WATER_IDLE_SECONDS + 1.0)
        viewer._animation_tick()
        self.assertEqual(viewer.renders, 0)
        self.assertEqual(viewer.scheduled, [])

    def test_plants_resume_where_they_stopped(self):
        viewer = self._plant_viewer(idle=mesh_viewer.WATER_IDLE_SECONDS + 1.0)
        viewer._anim_time = 7.0
        viewer._anim_start = time.perf_counter() - 300.0  # long idle
        viewer._note_input()
        viewer._last_input = time.perf_counter()
        viewer._anim_after = None
        viewer._animation_tick()
        self.assertAlmostEqual(viewer._anim_time, 7.0, delta=0.5)

    def test_paused_hidden_viewer_does_not_poll(self):
        viewer = _viewer(viewable=False)
        viewer.play = _Flag(False)
        viewer._animation_tick()
        self.assertEqual(viewer.scheduled, [])


if __name__ == "__main__":
    unittest.main()
