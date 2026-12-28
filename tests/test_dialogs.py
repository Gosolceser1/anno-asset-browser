"""Question boxes and the report window."""
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_rda_gui  # noqa: E402
import ask  # noqa: E402
import report_dialog  # noqa: E402
import text_find  # noqa: E402


class Broken(unittest.TestCase):
    def test_a_long_path_breaks_behind_a_slash(self):
        self.assertEqual(ask.broken("Into: C:\\Games\\Anno\\117\\out", len, 13),
                         "Into: C:\\Games\\\nAnno\\117\\out")

    def test_what_fits_stays(self):
        self.assertEqual(ask.broken("a b/c\nd", len, 3), "a b/c\nd")


class Space(unittest.TestCase):
    def test_free_space_names_the_drive(self):
        with mock.patch.object(anno_rda_gui.shutil, "disk_usage",
                               return_value=SimpleNamespace(free=3 * 1024 ** 3)) as usage:
            self.assertIn("3.0 GiB free", anno_rda_gui._free_space("no/such/folder"))
        self.assertNotIn("such", usage.call_args.args[0])

    def test_unknown_space_says_nothing(self):
        with mock.patch.object(anno_rda_gui.shutil, "disk_usage", side_effect=OSError):
            self.assertEqual(anno_rda_gui._free_space("x"), "")


class Windows(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.root.colors = {"bg": "#111111", "fg": "#eeeeee", "soft": "#999999"}

    def windows(self):
        return [w for w in self.root.winfo_children() if isinstance(w, tk.Toplevel)]

    def test_nothing_typed_is_nothing_to_find(self):
        seen = []

        def act():
            window, = self.windows()
            entry = next(w for w in window.winfo_children() if w.winfo_class() == "TEntry")
            find = window.winfo_children()[-1].winfo_children()[0]
            seen.append(find.instate(["disabled"]))
            entry.insert(0, "oak")
            seen.append(find.instate(["disabled"]))
            find.invoke()

        self.root.after(50, act)
        self.assertEqual(ask.text(self.root, "Name", button="Find"), "oak")
        self.assertEqual(seen, [True, False])

    def test_the_keyboard_goes_back(self):
        entry = tk.Entry(self.root)
        entry.pack()
        entry.focus_force()
        self.root.update()
        with mock.patch.object(self.root, "focus_get", return_value=entry), \
                mock.patch.object(entry, "focus_set") as back:
            self.root.after(50, lambda: self.windows()[0].destroy())
            ask.tell(self.root, "Done")
        back.assert_called_once_with()

    def test_a_report_can_be_searched(self):
        window = report_dialog.show_report(self.root, "R", "OK\n\nmodel a\nmodel b", files=("x.txt",))
        find = next(w for w in window.winfo_children() if isinstance(w, text_find.FindBar))
        find.query.set("MODEL")
        find.step(1)
        self.assertEqual(find.count.cget("text"), "1 of 2")

    def test_only_a_verdict_is_green_or_yellow(self):
        for verdict, tag in ((True, "warn"), (False, "title")):
            window = report_dialog.show_report(self.root, "R", "3 changes", verdict=verdict)
            body = next(w for w in window.winfo_children() if w.winfo_class() == "Frame"
                        and any(c.winfo_class() == "Text" for c in w.winfo_children()))
            view = next(c for c in body.winfo_children() if c.winfo_class() == "Text")
            self.assertEqual(view.tag_names("1.0"), (tag,))


if __name__ == "__main__":
    unittest.main()
