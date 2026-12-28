import importlib.util
import io
import os
import sys
import tempfile
import types
import unittest
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UTILS = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "utils.py")


def load_utils():
    """utils.py imports Blender modules; run just strip_invalid_brackets."""
    import ast
    import re
    with open(UTILS, encoding="utf-8") as fh:
        tree = ast.parse(fh.read())
    wanted = ("read_xml_text", "strip_invalid_brackets", "expand_short_closers")
    funcs = [node for node in tree.body
             if (isinstance(node, ast.FunctionDef) and node.name in wanted)
             or (isinstance(node, ast.Assign) and any(
                 getattr(target, "id", "") == "_SHORT_CLOSER_TOKENS" for target in node.targets))]
    namespace = {"re": re}
    exec(compile(ast.Module(funcs, []), UTILS, "exec"), namespace)
    return types.SimpleNamespace(strip_invalid_brackets=namespace["strip_invalid_brackets"],
                                 expand_short_closers=namespace["expand_short_closers"])


class ShortClosers(unittest.TestCase):
    """Anno's ``</>`` closes the open element (237 shipped 117 IFOs, 2,334 in
    1800); expat rejects it, which aborted the Blender CFG + IFO import."""

    IFO = ("<Info>\r\n  <BoundingBox>\r\n    <Name>BoundingBox</>\r\n    <Position>\r\n"
           "      <xf>-1.5E-06</>\r\n      <yf>0.99</>\r\n      <zf>0</>\r\n    </>\r\n"
           "  </BoundingBox>\r\n  <Empty/>\r\n</Info>")

    def test_shipped_ifo_form_parses(self):
        utils = load_utils()
        with tempfile.NamedTemporaryFile("w", suffix=".ifo", delete=False, encoding="utf-8") as fh:
            fh.write(self.IFO)
        self.addCleanup(os.remove, fh.name)
        root = ET.parse(io.StringIO(utils.strip_invalid_brackets(fh.name))).getroot()
        box = root.find("BoundingBox")
        self.assertEqual(box.find("Name").text, "BoundingBox")
        self.assertEqual(box.find("Position/yf").text, "0.99")
        self.assertIsNotNone(root.find("Empty"))

    def test_matches_the_app_expander(self):
        sys.path.insert(0, os.path.join(ROOT, "app"))
        import cfg_text
        utils = load_utils()
        for text in (self.IFO, "<A><B>1</></A>", "<A></>", "</>", "<A><B/></>"):
            self.assertEqual(utils.expand_short_closers(text), cfg_text.expand_anno_xml_closers(text))

    def test_unbalanced_text_is_left_alone(self):
        self.assertEqual(load_utils().expand_short_closers("<A></></>"), "<A></></>")


class StripKeepsEntities(unittest.TestCase):
    def test_default_material_cfg_still_parses(self):
        utils = load_utils()
        xml = ("<Config><Name>&lt;Default Material&gt;</Name>"
               "<Path>a;b</Path><Amp>&amp;&#38;&#x26;</Amp></Config>")
        with tempfile.NamedTemporaryFile("w", suffix=".cfg", delete=False,
                                         encoding="utf-8") as fh:
            fh.write(xml)
        self.addCleanup(os.remove, fh.name)
        stripped = utils.strip_invalid_brackets(fh.name)
        root = ET.parse(io.StringIO(stripped)).getroot()
        self.assertEqual(root.find("Name").text, "<Default Material>")
        self.assertEqual(root.find("Path").text, "ab")
        self.assertEqual(root.find("Amp").text, "&&&")


    def test_windows_1252_byte_does_not_abort(self):
        utils = load_utils()
        with tempfile.NamedTemporaryFile("wb", suffix=".cfg", delete=False) as fh:
            fh.write(b"<Config><Name>angle 90\xb0</Name></Config>")
        self.addCleanup(os.remove, fh.name)
        root = ET.parse(io.StringIO(utils.strip_invalid_brackets(fh.name))).getroot()
        self.assertEqual(root.find("Name").text, "angle 90\u00b0")


if __name__ == "__main__":
    unittest.main()
