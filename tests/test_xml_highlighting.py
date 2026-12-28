import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module


class XmlSyntaxHighlightingTests(unittest.TestCase):
    def test_highlights_xml_tokens_without_changing_source(self):
        source = (
            '<?xml version="1.0"?>\n'
            '<ConfigType enabled="1">\n'
            '  <Name>Institution &amp; Fire</Name>\n'
            '  <!-- keep <this> as comment text -->\n'
            '  <Raw><![CDATA[<not-a-real-tag>]]></Raw>\n'
            '  </>\n'
            '</ConfigType>\n'
        )
        spans = browser_module._xml_syntax_spans(source)

        def marked(style):
            return [source[start:end] for start, end in spans.get(style, [])]

        self.assertIn('<?xml version="1.0"?>', marked("xml_declaration"))
        self.assertIn("ConfigType", marked("xml_tag"))
        self.assertIn("enabled", marked("xml_attribute"))
        self.assertIn('"1"', marked("xml_string"))
        self.assertIn("&amp;", marked("xml_entity"))
        self.assertIn("Institution", marked("xml_value"))
        self.assertIn("<!-- keep <this> as comment text -->", marked("xml_comment"))
        self.assertIn("<![CDATA[<not-a-real-tag>]]>", marked("xml_cdata"))
        self.assertIn("</>", marked("xml_punctuation"))

    def test_handles_unclosed_comment_and_xml_tag(self):
        source = "<Config><Name>unterminated<!-- comment"
        spans = browser_module._xml_syntax_spans(source)

        comments = [source[start:end] for start, end in spans.get("xml_comment", [])]
        tags = [source[start:end] for start, end in spans.get("xml_tag", [])]

        self.assertEqual(comments, ["<!-- comment"])
        self.assertIn("Config", tags)
        self.assertIn("Name", tags)
        self.assertEqual(source, "<Config><Name>unterminated<!-- comment")

    def test_tk_tag_ranges_are_applied_in_bounded_batches(self):
        source = "<Config enabled=\"1\"><Name>Test</Name></Config>"
        calls = []
        widget = SimpleNamespace(
            _w=".text",
            tk=SimpleNamespace(call=lambda *args: calls.append(args)),
            tag_configure=mock.Mock(),
        )

        range_count = browser_module._apply_xml_syntax_highlighting(
            widget, source, dark=False)

        self.assertGreater(range_count, 0)
        widget.tag_configure.assert_any_call("xml_tag", foreground="#0550ae")
        self.assertTrue(calls)
        self.assertTrue(all(call[1:3] == ("tag", "add") for call in calls))
        self.assertEqual(source, "<Config enabled=\"1\"><Name>Test</Name></Config>")


if __name__ == "__main__":
    unittest.main()
