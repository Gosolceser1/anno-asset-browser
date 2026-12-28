"""The bar under the 3D view in one row or two (bar_rows)."""
import os
import sys
import tkinter as tk
import unittest
from tkinter import ttk

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import bar_rows  # noqa: E402


class BarRowsTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.attributes("-alpha", 0.0)
        self.root.pack_propagate(False)
        self.bar = ttk.Frame(self.root, padding=(8, 4))
        self.bar.pack(fill="x")
        self.rows = bar_rows.BarRows(self.bar)
        self.tools = tk.Frame(self.bar, width=300, height=30)
        self.pickers = ttk.Frame(self.bar)
        self.box = ttk.Combobox(self.pickers, width=34)
        self.box.pack()
        self.line = tk.Canvas(self.bar, width=60, height=20, highlightthickness=0)
        self.time = tk.Frame(self.bar, width=100, height=20)
        self.play = tk.Frame(self.bar, width=40, height=30)
        self.rows.put("tools", self.tools)
        self.rows.put("pickers", self.pickers)
        self.rows.narrows(self.box)
        self.rows.put("time", self.time)
        self.rows.put("line", self.line)
        self.rows.put("play", self.play)

    def wide(self, width):
        self.root.geometry(f"{width}x120+0+0")
        for _ in range(4):
            self.root.update()

    def test_rows_go_by_the_room(self):
        self.assertEqual(bar_rows.rows_for(1000, 40, 100, 300, 300, 220), 1)
        self.assertEqual(bar_rows.rows_for(980, 40, 100, 300, 300, 220), 2)

    def test_the_position_bar_stays_long_enough_to_aim_at(self):
        for width in (1600, 700, 1600):
            self.wide(width)
            self.assertGreaterEqual(self.line.winfo_width(), bar_rows.LINE_ROOM)
            self.assertEqual(self.rows.rows, 1 if width == 1600 else 2)
        self.assertEqual(self.pickers.winfo_y() // 20, self.tools.winfo_y() // 20)

    def test_in_two_rows_the_line_reaches_the_time(self):
        self.wide(700)
        end = self.line.winfo_x() + self.line.winfo_width()
        self.assertEqual(end + bar_rows.GAP, self.time.winfo_x())
        self.assertGreater(self.tools.winfo_y(), self.line.winfo_y())

    def test_the_picker_gives_way_before_a_menu_is_cut_off(self):
        self.wide(480)
        self.assertLess(int(self.box.cget("width")), 34)
        self.assertLessEqual(self.pickers.winfo_x() + self.pickers.winfo_width(),
                             self.tools.winfo_x())
        self.wide(1600)
        self.assertEqual(int(self.box.cget("width")), 34)


if __name__ == "__main__":
    unittest.main()
