"""XML tab highlighting must not freeze the UI on big package CFGs.

Tester report (117 Garden Temple): switching to the XML tab froze the app.
Tags were added at "1.0+Nc" indices, which Tk resolves by walking N
characters from the top, so a 640 KB CFG took about 3 minutes.
"""
import os
import sys
import time
import tkinter as tk
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module  # noqa: E402


class TextOffsetIndexTests(unittest.TestCase):
    def test_offsets_map_to_line_column(self):
        text = "ab\n\nxé\r\nend"
        to_index = browser_module._text_offset_indexer(text)
        self.assertEqual(to_index(0), "1.0")
        self.assertEqual(to_index(2), "1.2")   # the newline itself
        self.assertEqual(to_index(3), "2.0")   # empty line
        self.assertEqual(to_index(4), "3.0")
        self.assertEqual(to_index(6), "3.2")   # the \r stays a character on its line
        self.assertEqual(to_index(8), "4.0")
        self.assertEqual(to_index(len(text)), "4.3")


class HighlightingInTkTests(unittest.TestCase):
    def setUp(self):
        try:
            self.root = tk.Tk()
        except tk.TclError as exc:
            self.skipTest(f"no Tk display: {exc}")
        self.root.withdraw()
        self.widget = tk.Text(self.root)

    def tearDown(self):
        self.root.destroy()

    def test_tags_land_on_the_same_characters_as_before(self):
        text = '<A x="1">\r\n  <B>é &amp; ü</B>\n\n<!-- c -->\n</A>\n'
        self.widget.insert("1.0", text)
        browser_module._apply_xml_syntax_highlighting(self.widget, text)
        for style, ranges in browser_module._xml_syntax_spans(text).items():
            got = self.widget.tag_ranges(style)
            expected = []
            for start, end in ranges:
                expected += [self.widget.index(f"1.0+{start}c"),
                             self.widget.index(f"1.0+{end}c")]
            self.assertEqual([str(index) for index in got], expected, style)

    def test_large_cfg_highlights_quickly(self):
        block = "<Config><ConfigType>MODEL</ConfigType><Name>part &amp; x</Name></Config>\n"
        text = block * 3000  # ~210 KB, ~33k tag ranges
        self.widget.insert("1.0", text)
        started = time.perf_counter()
        browser_module._apply_xml_syntax_highlighting(self.widget, text)
        self.assertLess(time.perf_counter() - started, 5.0)


if __name__ == "__main__":
    unittest.main()
