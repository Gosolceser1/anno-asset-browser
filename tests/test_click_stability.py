"""Clicking a part in the viewer neither turns the camera nor resizes the view."""
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402,F401

import mesh_viewer  # noqa: E402
import one_line_label  # noqa: E402
from exploded_tool import ExplodedTool  # noqa: E402
from slice_tool import SliceTool  # noqa: E402


class FitTextTest(unittest.TestCase):
    measure = staticmethod(len)  # one unit per character

    def test_text_that_fits_is_kept(self):
        self.assertEqual(one_line_label.fit_text("short", 10, self.measure), "short")
        self.assertEqual(one_line_label.fit_text("anything long", None, self.measure),
                         "anything long")

    def test_long_text_is_cut_with_an_ellipsis_within_the_width(self):
        text = "selected ground · RDM group 2 → CFG material 2 (LOD 0)"
        shown = one_line_label.fit_text(text, 20, self.measure)
        self.assertTrue(shown.endswith(one_line_label.ELLIPSIS))
        self.assertLessEqual(len(shown), 20)
        self.assertTrue(text.startswith(shown[:-1]))

    def test_newlines_never_reach_the_label(self):
        self.assertEqual(one_line_label.OneLineLabel._one_line("a\nb  c"), "a b c")

    def test_a_width_following_label_asks_for_the_same_width_whatever_its_text(self):
        import tkinter as tk
        try:
            root = tk.Tk()
        except tk.TclError:
            self.skipTest("no display")
        try:
            root.withdraw()
            label = one_line_label.OneLineLabel(root, text="ready")
            label.follow_width()
            label.pack()
            root.update_idletasks()
            short = label.winfo_reqwidth()
            label.configure(text="selected ground · RDM group 2 → CFG material 2 " * 4)
            root.update_idletasks()
            self.assertEqual(label.winfo_reqwidth(), short)
            self.assertTrue(label.cget("text").startswith("selected ground"))
            full = ("selected ground · RDM group 2 → CFG material 2 " * 4).strip()
            self.assertEqual(label.cget("text"), full)
            self.assertEqual(label["text"], full)
            label.pack_forget()
            label.place(x=0, y=0, width=120, height=20)
            root.update()
            shown = str(label.tk.call(label._w, "cget", "-text"))
            self.assertTrue(shown.endswith(one_line_label.ELLIPSIS), shown)
            font = label._font()
            self.assertLessEqual(font.measure(shown) + label._chrome_width(font), 120)
        finally:
            root.destroy()


class Event:
    def __init__(self, x, y, num=1, state=0):
        self.x, self.y, self.num, self.state = x, y, num, state


def viewer():
    view = mesh_viewer.MeshViewer.__new__(mesh_viewer.MeshViewer)
    view.yaw, view.pitch, view.pan = 0.5, 0.3, [0.0, 0.0]
    view._scene_drag = None
    view._gl = None
    view.exploded = ExplodedTool(view)
    view.slicing = SliceTool(view)
    view._last_input = 0.0
    view.canvas = types.SimpleNamespace(focus_set=lambda: None)
    view.wireframe = types.SimpleNamespace(get=lambda: True)
    view.clicks = []
    view._click = lambda x, y: view.clicks.append((x, y))
    view._schedule_drag_render = lambda: None
    view._schedule_settle = lambda *_a: None
    return view


class ClickSlopTest(unittest.TestCase):
    def test_a_jittery_click_selects_without_turning_the_camera(self):
        view = viewer()
        view._press(Event(100, 100))
        view._drag(Event(102, 101))
        view._drag(Event(101, 103))
        view._release(Event(101, 103))
        self.assertEqual((view.yaw, view.pitch), (0.5, 0.3))
        self.assertEqual(view.clicks, [(101, 103)])

    def test_a_real_drag_orbits_from_the_press_point_and_does_not_select(self):
        view = viewer()
        view._press(Event(100, 100))
        view._drag(Event(110, 100))
        view._release(Event(110, 100))
        self.assertAlmostEqual(view.yaw, 0.5 - 10 * 0.012)
        self.assertEqual(view.clicks, [])

    def test_a_quick_second_click_selects_and_keeps_the_camera(self):
        view = viewer()
        view.reset = lambda: self.fail("double-click must not reset the camera")
        view._press(Event(100, 100))
        view._release(Event(100, 100))
        view._press(Event(100, 100))  # what <Double-Button-1> now calls
        view._release(Event(100, 100))
        self.assertEqual(view.clicks, [(100, 100), (100, 100)])
        self.assertEqual((view.yaw, view.pitch), (0.5, 0.3))

    def test_a_drag_may_begin_on_a_name_and_only_a_click_opens_it(self):
        view, opened = viewer(), []
        view.exploded.pressed_name = lambda event: opened.append((event.x, event.y)) or True
        view._press(Event(100, 100))
        view._drag(Event(110, 100))
        view._release(Event(110, 100))
        self.assertAlmostEqual(view.yaw, 0.5 - 10 * 0.012)
        self.assertEqual(opened, [])
        view._press(Event(100, 100))
        view._release(Event(101, 100))
        self.assertEqual((opened, view.clicks), ([(101, 100)], []))

    def test_double_click_is_bound_to_press_not_reset(self):
        import inspect
        source = inspect.getsource(mesh_viewer.MeshViewer)
        self.assertIn('bind("<Double-Button-1>", self._press_again)', source)


if __name__ == "__main__":
    unittest.main()
