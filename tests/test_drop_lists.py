"""Drop-down lists drawn like the app's menus."""
import os
import sys
import tkinter as tk
import unittest
from tkinter import ttk
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_asset_browser  # noqa: E402
import drop_lists  # noqa: E402
import popup_menu  # noqa: E402


class Matching(unittest.TestCase):
    FOLDERS = ("(all folders)", "data/airship", "data/airship/maps", "data/church/maps")

    def test_every_typed_word_must_fit(self):
        self.assertEqual(drop_lists.matching(self.FOLDERS, "Maps air"), ("data/airship/maps",))
        self.assertEqual(drop_lists.matching(self.FOLDERS, "data\\church"), ("data/church/maps",))

    def test_all_when_nothing_is_typed_or_fits_or_one_is_named(self):
        for typed in ("", "zzz", "(all folders)", "data/airship"):
            self.assertEqual(drop_lists.matching(self.FOLDERS, typed), self.FOLDERS)

    def test_profile_notes_are_short(self):
        notes = drop_lists.profile_notes({"b": SimpleNamespace(description="Editing: .cfg, .rdm")})
        self.assertEqual(notes, {"b": "Editing"})


class Lists(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        style = ttk.Style(self.root)
        style.theme_use("clam")
        drop_lists.install(self.root)
        drop_lists.style_arrow(self.root, style, 14, "#ffffff", "#eeeeee", "#888888")
        self.value = tk.StringVar(self.root, "Beta")
        self.box = ttk.Combobox(self.root, values=("Alpha", "Beta", "Gamma"),
                                textvariable=self.value, state="readonly")
        self.box.pack()
        self.root.update()
        self.addCleanup(lambda: popup_menu._open and popup_menu._open.close())

    def click(self):
        self.box.event_generate("<Button-1>", x=self.box.winfo_width() - 5, y=5)
        return popup_menu._open

    def test_a_click_opens_it_on_the_choice_in_use(self):
        """Tk opens it inside a procedure, where names of variables are its own."""
        menu = self.click()
        self.assertEqual([row.label for row in menu.rows], ["Alpha", "Beta", "Gamma"])
        self.assertEqual([row.mark for row in menu.rows], ["", "●", ""])
        self.assertEqual(menu.at, 1)
        self.assertGreaterEqual(menu.canvas.winfo_reqwidth(), self.box.winfo_width())

    def test_a_pick_sets_the_value_and_tells_the_app(self):
        told = []
        self.box.bind("<<ComboboxSelected>>", lambda _event: told.append(self.value.get()))
        menu = self.click()
        menu.choose(2)
        menu.use(menu)
        self.root.update()
        self.assertEqual((told, self.box.instate(["pressed"])), (["Gamma"], False))

    def test_the_wheel_leaves_the_choice(self):
        for box in (self.box, ttk.Spinbox(self.root, from_=0, to=9)):
            box.pack()
            box.set("Beta" if box is self.box else 4)
            self.root.update()
            before = box.get()
            box.event_generate("<MouseWheel>", delta=-120)
            self.assertEqual(box.get(), before)

    def test_a_letter_opens_it_there_and_chooses_nothing(self):
        event = SimpleNamespace(widget=self.box, state=0, keysym="g", char="g")
        drop_lists._key(event)
        self.assertEqual((popup_menu._open.at, self.value.get()), (2, "Beta"))
        popup_menu._open.close()
        event.state = 4             # Ctrl+G is a shortcut
        drop_lists._key(event)
        self.assertIsNone(popup_menu._open)

    def test_disabled_and_empty_ones_stay_shut(self):
        self.box.state(["disabled"])
        self.assertIsNone(self.click())
        self.box.state(["!disabled"])
        self.box["values"] = ()
        self.assertIsNone(self.click())

    def test_a_typed_one_shows_what_fits_and_then_has_all_again(self):
        self.box.configure(state="normal")
        self.value.set("mm")
        self.root.tk.call(drop_lists.POST, self.box)
        self.assertEqual(self.box["values"], ("Gamma",))
        self.root.update()
        self.root.tk.call("ttk::combobox::Unpost", self.box)
        self.root.update()
        self.assertEqual(self.box["values"], ("Alpha", "Beta", "Gamma"))


class FolderFilter(unittest.TestCase):
    def test_a_part_of_a_folder_name_is_enough(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.folder_var = mock.Mock(get=lambda: "airship")
        browser.all_rows = [("a", "x.rda", SimpleNamespace(path=path)) for path in (
            "data/vehicles/airship/a.cfg", "data/church/airship.cfg")]
        browser._populate = mock.Mock()
        browser._apply_folder()
        rows, _count = browser._populate.call_args.args
        self.assertEqual([row[2].path for row in rows], ["data/vehicles/airship/a.cfg"])


if __name__ == "__main__":
    unittest.main()
