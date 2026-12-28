"""Traceability contract for every debugger and the shared trace capture."""
import importlib.util
import os
import sys
import tempfile
import types
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import anim_debug  # noqa: E402
import debug_tools  # noqa: E402
import package_debug  # noqa: E402
import package_motion  # noqa: E402
from test_package_debug import _Browser  # noqa: E402


def _load_debug_summary():
    path = os.path.join(ROOT, "tools", "dev", "debug_summary.py")
    spec = importlib.util.spec_from_file_location("debug_summary", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


class TraceCaptureTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.saved = (
            debug_tools.LOG_DIR, debug_tools.LOG_PATH,
            debug_tools.PROBLEMS_PATH, debug_tools.TRACE_DIR,
            debug_tools._CAPTURE,
        )
        debug_tools.LOG_DIR = self.tmp.name
        debug_tools.LOG_PATH = os.path.join(self.tmp.name, "debug.log")
        debug_tools.PROBLEMS_PATH = os.path.join(self.tmp.name, "problems.log")
        debug_tools.TRACE_DIR = os.path.join(self.tmp.name, "traces")
        debug_tools._CAPTURE = None

    def tearDown(self):
        debug_tools.flush()
        (debug_tools.LOG_DIR, debug_tools.LOG_PATH, debug_tools.PROBLEMS_PATH,
         debug_tools.TRACE_DIR, debug_tools._CAPTURE) = self.saved
        self.tmp.cleanup()

    def test_capture_header_and_lines_carry_trace_id(self):
        debug_tools.begin_capture("data/x.cfg", trace="trace-123",
                                  action="package-debug", cfg="data/x.cfg")
        self.assertEqual(debug_tools.capture_trace_id(), "trace-123")
        debug_tools.log("unit", "hello", value=1)
        path = debug_tools.write_capture()
        self.assertTrue(os.path.isfile(path))
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        for expected in ("Asset   : data/x.cfg", "Trace   : trace-123",
                         "Session :", "Duration:", "Result  :",
                         "== PROBLEMS", "== TIMELINE",
                         "trace_id='trace-123'"):
            self.assertIn(expected, text)
        self.assertEqual(debug_tools.write_capture(), "")

    def test_update_capture_attaches_late_metadata(self):
        debug_tools.begin_capture("data/x.cfg", trace="trace-456")
        debug_tools.update_capture(issues=3, report_text="x.txt")
        debug_tools.log("unit", "hello")
        with open(debug_tools.write_capture(), encoding="utf-8") as fh:
            text = fh.read()
        self.assertIn("issues  : 3", text)
        self.assertIn("report_text: x.txt", text)


class DebuggerTraceSchemaTests(unittest.TestCase):
    def test_package_debug_report_has_trace_sources_and_coded_issues(self):
        report = package_debug.build_report(
            _Browser(), "data/example/building.cfg", trace_id="trace-pkg")
        self.assertEqual(report["schema"], 1)
        self.assertEqual(report["debugger"], "package")
        self.assertEqual(report["trace_id"], "trace-pkg")
        self.assertIn("generated_at", report)
        self.assertGreaterEqual(report["duration_ms"], 0.0)
        self.assertTrue(report["sources"])
        codes = [issue["code"] for issue in report["issues"]]
        self.assertIn("PACKAGE_UNBOUND_TEXTURE", codes)
        self.assertIn("PACKAGE_SCENE_SCAN_FAILED", codes)
        text = package_debug.format_report(report)
        self.assertIn("Trace: trace-pkg", text)
        self.assertIn("Sources:", text)
        self.assertIn("Issues: 2", text)

    def test_anim_debug_report_has_trace_and_coded_issue(self):
        browser = types.SimpleNamespace(
            _feedback_document=lambda _cfg, _trace="": None)
        report = anim_debug.build(browser, "data/x.cfg", trace_id="trace-anim")
        self.assertEqual(report["schema"], 1)
        self.assertEqual(report["debugger"], "animation")
        self.assertEqual(report["trace_id"], "trace-anim")
        self.assertTrue(report["sources"])
        self.assertEqual(report["issues"][0]["code"], "ANIM_NO_FC")
        self.assertIn("severity", report["issues"][0])
        self.assertIn("Trace: trace-anim", anim_debug.format_text(report))

    def test_motion_debug_report_has_trace_sources_and_coded_issue(self):
        cfg = """<Config><Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/a/body.rdm</FileName>
<Animations><Config><ConfigType>ANIMATION</ConfigType><FileName>data/a/walk.rdm</FileName></Config></Animations>
</Config></Models><Sequences><Config><ConfigType>SEQUENCE</ConfigType><SequenceID>3000</SequenceID>
<Tracks><Config><TrackElements><TrackElement><ModelID>0</ModelID><AnimationID>0</AnimationID>
<StartTime>0</StartTime><EndTime>1000</EndTime></TrackElement></TrackElements></Config></Tracks></Config></Sequences></Config>"""
        browser = types.SimpleNamespace(
            entries={}, _read_entry=lambda _path: cfg,
            _cfg_model_rows=lambda _cfg, _text: [("model", "data/a/body.rdm", None)],
            _picked_sequence=lambda: None,
            _sequence_name_tables=lambda: ({}, {}),
            _asset_default_sequence=lambda _cfg, _trace="": None,
            _collect_cfg_package_nodes=lambda *a, **k: [],
            _feedback_actor_cfgs=lambda *a, **k: [])
        report = package_motion.build(
            browser, "x.cfg", {"placement_rows": [{"owner": "x.cfg", "rdm": "data/a/body.rdm"}]},
            trace_id="trace-motion")
        self.assertEqual(report["schema"], 1)
        self.assertEqual(report["debugger"], "motion")
        self.assertEqual(report["trace_id"], "trace-motion")
        self.assertTrue(report["sources"])
        self.assertEqual(report["issues"][0]["code"], "MOTION_MISSING_CLIP")
        self.assertIn("Trace: trace-motion", package_motion.format_text(report))


class TraceSummaryTests(unittest.TestCase):
    def test_summarize_traces_reads_trace_metadata(self):
        module = _load_debug_summary()
        with tempfile.TemporaryDirectory() as folder:
            with open(os.path.join(folder, "20261219-120000-x.cfg.txt"),
                      "w", encoding="utf-8") as fh:
                fh.write(
                    "Asset   : x.cfg\n"
                    "Trace   : trace-789\n"
                    "Session : s-1\n"
                    "Started : 2026-12-19 12:00:00\n"
                    "Duration: 12.5 ms\n"
                    "Result  : 0 error(s), 0 warning(s), 3 line(s)\n")
            rows = module.summarize_traces(folder, limit=5)
        self.assertEqual(rows[0]["trace_id"], "trace-789")
        self.assertEqual(rows[0]["duration"], "12.5 ms")
        self.assertEqual(rows[0]["started"], "2026-12-19 12:00:00")
        self.assertEqual(rows[0]["result"], "0 error(s), 0 warning(s), 3 line(s)")


if __name__ == "__main__":
    unittest.main()
