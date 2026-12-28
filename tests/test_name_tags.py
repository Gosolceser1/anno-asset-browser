"""The names of the exploded view as pictures, and what a mouse finds there."""
import os
import sys
import tkinter as tk
import unittest
from tkinter import font
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import exploded_hover  # noqa: E402
import exploded_labels  # noqa: E402
import name_tag  # noqa: E402

INK, PAPER = "#ff8000", "#102030"


class PictureTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.font = font.nametofont("TkDefaultFont", root=self.root)

    def test_it_is_as_large_as_a_label_and_shows_text_on_its_colour(self):
        tag = name_tag.Tag("roof", self.font, INK, PAPER)
        label = tk.Label(self.root, text="roof", font=self.font, bd=0, padx=4, pady=1,
                         highlightthickness=0)
        self.assertEqual(tag.size, (label.winfo_reqwidth(), label.winfo_reqheight()))
        pixels = tag.pixels
        self.assertEqual(len(pixels), 4 * tag.width * tag.height)
        self.assertEqual(pixels[:3], bytes((0x30, 0x20, 0x10)))
        self.assertGreater(len({pixels[at:at + 3] for at in range(0, len(pixels), 4)}), 1)

    def test_the_same_name_is_drawn_once_until_the_theme_changes(self):
        self.root.colors, self.root._label_style = {"fg": "white", "bg": "black"}, "TLabel"
        labels = exploded_labels.PartLabels(self.root, None)
        tag = labels._tag("roof")
        self.assertIs(labels._tag("roof"), tag)
        self.assertIsNot(labels._tag("roof", True), tag)
        self.root.colors = {"fg": "black", "bg": "white"}
        self.assertIsNot(labels._tag("roof"), tag)


class MouseTests(unittest.TestCase):
    def setUp(self):
        self.chosen = []
        self.labels = exploded_labels.PartLabels(None, self.chosen.append)
        self.labels._next = {(2, None): (SimpleNamespace(width=40, height=10, text="roof"),
                                         (100, 50))}

    def test_a_press_on_a_name_opens_its_part_once(self):
        self.assertFalse(self.labels.pressed(99, 55, 9000))
        self.assertFalse(self.labels.pressed(140, 55, 9000))
        self.assertTrue(self.labels.pressed(100, 50, 9000))
        self.assertTrue(self.labels.pressed(100, 50, 9100))     # the rest of a double click
        self.assertEqual(self.chosen, [(2, None)])

    def test_the_mouse_shows_that_a_name_can_be_clicked(self):
        looks, drawn = [], []
        viewer = SimpleNamespace(
            explosion=SimpleNamespace(target=1.0),
            after=lambda *_: None, after_cancel=lambda _: None,
            show_exploded=SimpleNamespace(get=lambda: True),
            show_part_names=SimpleNamespace(get=lambda: True),
            canvas=SimpleNamespace(configure=lambda cursor: looks.append(cursor)),
            _schedule_drag_render=lambda: drawn.append(1))
        hover = exploded_hover.Hover(viewer, None, None, self.labels.at)
        hover.moved(SimpleNamespace(x=110, y=55, state=0))
        self.assertEqual((hover.over, looks), ((2, None), ["hand2"]))
        hover.moved(SimpleNamespace(x=10, y=55, state=0))
        self.assertEqual(looks, ["hand2", ""])
        hover.moved(SimpleNamespace(x=110, y=55, state=0x100))  # turning the camera over it
        self.assertEqual(looks, ["hand2", ""])


if __name__ == "__main__":
    unittest.main()
