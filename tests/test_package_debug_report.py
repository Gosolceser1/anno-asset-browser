"""Debug report wording/grouping, the report window's line tags, the clearer
non-mesh skip status, and the skinned-shader grid guard."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import package_debug  # noqa: E402
import report_dialog  # noqa: E402

LAMP = "data/graphics/props/lights/street_lamp_01.cfg"


def _report(**extra):
    report = {"cfg": "x.cfg", "placements": 3, "unique_models": 2,
              "sections": {}, "counts": {}, "scene": {"lights": 4}}
    report.update(extra)
    return report


class ReportFormatTests(unittest.TestCase):
    def test_repeated_skips_collapse_to_one_counted_row(self):
        status = "SKIPPED as mesh: light-only CFG; its light is drawn as a scene marker"
        rows = [{"kind": "file/prop", "target": LAMP, "status": status}] * 4
        text = package_debug.format_report(_report(skipped=rows))
        self.assertEqual(text.count(LAMP), 1)
        self.assertIn(f"{LAMP} ×4", text)
        self.assertIn("not an error", text)

    def test_verdict_is_ok_without_problems_and_names_them_otherwise(self):
        self.assertTrue(package_debug.format_report(_report()).startswith("OK"))
        missing = [{"kind": "model", "target": "a.rdm", "status": "MISSING"}]
        text = package_debug.format_report(_report(missing=missing))
        self.assertTrue(text.startswith("NEEDS A LOOK: 1 unresolved/missing"))

    def test_hidden_parts_get_their_own_section(self):
        hidden = [{"kind": "model", "target": "hull.rdm",
                   "status": "HIDDEN by sequence: VISIBILITY 4"}]
        text = package_debug.format_report(_report(hidden=hidden))
        self.assertIn("Hidden by the playing sequence: 1", text)
        self.assertNotIn("Skipped", text)


class SceneScanErrorTests(unittest.TestCase):
    def test_failed_light_scan_is_reported_not_shown_as_zero_lights(self):
        text = package_debug.format_report(
            _report(scene={"lights": 0, "particles": 0, "error": "OSError: boom"}))
        self.assertTrue(text.startswith("NEEDS A LOOK: light/particle scan failed"))
        self.assertIn("scan FAILED: OSError: boom", text)


FEEDBACK_ANCHOR = """<Config><ConfigType>MAIN</ConfigType><Sequences>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>0</SequenceID></Config>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1005</SequenceID></Config>
</Sequences></Config>"""


class EmptyPackageReasonTests(unittest.TestCase):
    def test_sequence_only_cfg_is_nothing_to_draw(self):
        # 1800 colony01_3rdparty04_01_fb_09.cfg: showed "Mesh preview failed".
        reason = package_debug.empty_package_reason(FEEDBACK_ANCHOR)
        self.assertTrue(reason.startswith("Nothing to draw"))
        self.assertIn("2 sequences", reason)

    def test_cfg_with_models_is_not_explained_away(self):
        text = ("<Config><Models><Config><ConfigType>MODEL</ConfigType>"
                "<FileName>a.rdm</FileName></Config></Models></Config>")
        self.assertEqual(package_debug.empty_package_reason(text), "")


class LineTagTests(unittest.TestCase):
    def test_tags(self):
        self.assertEqual(report_dialog.line_tag(0, "OK: fine"), "ok")
        self.assertEqual(report_dialog.line_tag(0, "NEEDS A LOOK: x"), "warn")
        self.assertEqual(report_dialog.line_tag(9, "Skipped/limited entries: 4", ""), "title")
        self.assertEqual(report_dialog.line_tag(3, "Placements: 34", "CFG: x"), "")
        self.assertEqual(report_dialog.line_tag(4, "  (not an error)"), "note")
        self.assertEqual(report_dialog.line_tag(5, "  file/prop: a.cfg"), "")


class SourceGuardTests(unittest.TestCase):
    def _read(self, name):
        with open(os.path.join(ROOT, "app", name), encoding="utf-8") as fh:
            return fh.read()

    def test_lights_cfg_status_says_why(self):
        source = self._read("anno_asset_browser.py")
        self.assertNotIn("SKIPPED non-mesh reference", source)
        self.assertIn("light-only CFG; its light is drawn as a scene marker", source)

    def test_overlay_grid_zeroes_skin_weights_before_drawing(self):
        # A disabled a_weights attribute reads (0,0,0,1): on a skinned model
        # the grid followed joint 1 up to roof height.
        source = self._read("gl_viewer.py")
        draw = source.index("gl.glBindVertexArray(self._overlay_vao)\n        #")
        zero = source.index("gl.glVertexAttrib4f(3, 0.0, 0.0, 0.0, 0.0)")
        lines = source.index("gl.glDrawArrays(GL_LINES, start, count)")
        self.assertLess(draw, zero)
        self.assertLess(zero, lines)


if __name__ == "__main__":
    unittest.main()
