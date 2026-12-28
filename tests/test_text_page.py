"""Line numbers, colours, links and the menu of a text on show."""
import os
import sys
import tkinter as tk
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import anno_asset_browser  # noqa: E402
import popup_menu  # noqa: E402
import text_page  # noqa: E402
import xml_indent  # noqa: E402

COLORS = {"fg": "#ffffff", "log_bg": "#000000"}


class Colours(unittest.TestCase):
    def words(self, path, text):
        return {tag: [text[a:b] for a, b in spans]
                for tag, spans in text_page.code_spans(path, text).items()}

    def test_a_shader(self):
        found = self.words("a.fx", '#include "b.fxh" // "no"\nstatic float ifx; /* if */ if')
        self.assertEqual(found, {
            "xml_declaration": ["#include"], "xml_string": ['"b.fxh"'],
            "xml_comment": ['// "no"', "/* if */"], "xml_value": ["static", "if"]})

    def test_a_script(self):
        found = self.words("a.lua", "local a = '--' --[[ two\nlines ]] end")
        self.assertEqual(found, {"xml_value": ["local", "end"], "xml_string": ["'--'"],
                                 "xml_comment": ["--[[ two\nlines ]]"]})

    def test_other_files_have_none(self):
        self.assertIsNone(text_page.code_spans("a.txt", "if"))


class Names(unittest.TestCase):
    def test_the_name_under_the_pointer(self):
        for line, wanted in (("<File>data/x/my model.cfg</File>", "data/x/my model.cfg"),
                             ('#include "../a/b.fxh"', "../a/b.fxh"),
                             ("  Picked: data/x/y_0.dds [ok]", "data/x/y_0.dds")):
            first, last = text_page.named_file(line, line.index(wanted) + 2)
            self.assertEqual(line[first:last], wanted)

    def test_numbers_and_tags_are_none(self):
        self.assertIsNone(text_page.named_file("<a>1.000000</a>", 5))
        self.assertIsNone(text_page.named_file("<File>data/x.cfg</File>", 2))

    def test_only_a_sure_file_is_meant(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        shipped = ("data/fx/a.fx", "data/inc/b.fxh", "data/c_0.dds")
        entries = {path: ("x.rda", SimpleNamespace(path=path)) for path in shipped}
        browser._pick_ref = mock.Mock(side_effect=lambda name, *_a, **_k: {
            "data/c.psd": ("data/c_0.dds", ""), "data/d.psd": ("data/c_0.dds", "basename"),
        }.get(name, ("", "")))
        with mock.patch.object(anno_asset_browser.AssetBrowser, "entries", entries, create=True):
            found = [browser._named_file(name, "data/fx/a.fx") for name in (
                "..\\inc\\b.fxh", "data/c.psd", "data/d.psd", "data/fx/a.fx", "zz.xml")]
        self.assertEqual(found, ["data/inc/b.fxh", "data/c_0.dds", "", "", ""])


class Page(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(str(exc))
        self.addCleanup(self.root.destroy)
        self.text = tk.Text(self.root, width=20, height=6, wrap="word", font="TkFixedFont")
        self.numbers = text_page.LineNumbers(self.root, self.text, COLORS)
        self.numbers.pack(side="left", fill="y")
        self.text.pack(side="left")
        self.gone, self.copied = [], []
        self.links = text_page.Links(self.text, COLORS, {"data/a.cfg": "data/A.cfg"}.get,
                                     self.gone.append, self.copied.append)

    def shown(self, text):
        self.text.insert("1.0", text)
        self.root.update()
        self.numbers.draw()
        return [self.numbers.itemcget(item, "text") for item in self.numbers.find_all()]

    def test_a_wrapped_line_has_one_number(self):
        self.assertEqual(self.shown("one two three four five six\nb\nc"), ["1", "2", "3"])

    def test_numbers_follow_the_text(self):
        self.shown("\n".join("x" * 400))
        self.text.yview(300)
        self.root.update()
        self.numbers.draw()
        self.assertEqual(self.numbers.itemcget(self.numbers.find_all()[0], "text"), "301")

    def test_a_click_opens_and_a_drag_does_not(self):
        self.shown("<F>data/a.cfg")
        x, y, *_ = self.text.bbox("1.6")
        for end, wanted in ((x + 40, []), (x + 1, ["data/A.cfg"])):
            self.text.event_generate("<ButtonPress-1>", x=x + 1, y=y + 3)
            self.text.event_generate("<ButtonRelease-1>", x=end, y=y + 3)
            self.root.update()
            self.assertEqual(self.gone, wanted)

    def test_the_name_is_underlined_under_the_pointer(self):
        self.shown("<F>data/a.cfg")
        x, y, *_ = self.text.bbox("1.6")
        self.text.event_generate("<Motion>", x=x + 1, y=y + 3)
        self.assertEqual([str(i) for i in self.text.tag_ranges("link")], ["1.3", "1.13"])
        self.text.event_generate("<Motion>", x=2, y=y + 3)
        self.assertEqual(self.text.tag_ranges("link"), ())

    def test_menu(self):
        self.shown("abc")
        rows = popup_menu.rows_of(self.links.menu(""))
        self.assertEqual([(r.label, r.usable) for r in rows],
                         [("Copy", False), ("Copy all of the text", True)])
        menu = self.links.menu("data/A.cfg")
        self.assertEqual(menu.entrycget(0, "label"), "Open A.cfg")
        menu.invoke("end")
        self.assertEqual(self.copied, ["abc"])


class Indent(unittest.TestCase):
    def test_a_tag_closed_without_its_name(self):
        self.assertEqual(xml_indent.indented("<P><T>a</>\r\n<M><C>1</></></>"),
                         "<P>\n  <T>a</>\n  <M>\n    <C>1</>\n  </>\n</>")


if __name__ == "__main__":
    unittest.main()
