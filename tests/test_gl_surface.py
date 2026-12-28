"""The window under the 3D picture: it paints nothing and passes events on."""
import os
import sys
import tkinter as tk
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import gl_surface  # noqa: E402


class SurfaceTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.geometry("200x150+0+0")
        self.canvas = tk.Canvas(self.root, highlightthickness=0, borderwidth=0)
        self.canvas.pack(fill="both", expand=True)
        self.root.update()
        self.surface = gl_surface.over(self.canvas)
        self.root.update()

    def test_it_fills_the_canvas_and_has_no_background(self):
        self.assertEqual((self.surface.winfo_width(), self.surface.winfo_height()),
                         (self.canvas.winfo_width(), self.canvas.winfo_height()))
        self.assertEqual(str(self.surface.cget("background")), "")

    def test_what_happens_on_it_runs_the_bindings_of_the_canvas(self):
        heard = []
        self.canvas.bind("<ButtonPress-1>", lambda event: heard.append((event.x, event.y)))
        self.canvas.bind("<MouseWheel>", lambda event: heard.append(event.delta))
        self.surface.event_generate("<ButtonPress-1>", x=30, y=40)
        self.surface.event_generate("<MouseWheel>", delta=120)
        self.root.update()
        self.assertEqual(heard, [(30, 40), 120])

    def test_the_canvas_hears_of_its_end_but_not_when_it_is_only_removed(self):
        ended = []
        self.canvas.bind("<Destroy>", lambda event: ended.append(
            gl_surface.shows(self.canvas, event.widget)))
        gl_surface.remove(self.surface)
        self.assertEqual(ended, [])
        gl_surface.over(self.canvas)
        self.canvas.destroy()
        self.assertEqual(ended, [True, True])       # OpenGL goes with the first

    def test_whether_the_mouse_is_over_the_picture(self):
        other = tk.Label(self.root)
        self.assertTrue(gl_surface.shows(self.canvas, self.canvas))
        self.assertTrue(gl_surface.shows(self.canvas, self.surface))
        self.assertFalse(gl_surface.shows(self.canvas, other))
        self.assertFalse(gl_surface.shows(self.canvas, None))
        gl_surface.remove(None)


if __name__ == "__main__":
    unittest.main()
