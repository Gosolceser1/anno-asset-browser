"""Tests for session banners in debug_tools and tools/dev/debug_summary.py."""
from __future__ import annotations

import importlib.util
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import debug_tools  # noqa: E402


def _load_debug_summary():
    path = os.path.join(ROOT, "tools", "dev", "debug_summary.py")
    spec = importlib.util.spec_from_file_location("debug_summary", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


debug_summary = _load_debug_summary()


class DebugSummaryTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.saved = (debug_tools.LOG_DIR, debug_tools.LOG_PATH, debug_tools.PROBLEMS_PATH)
        debug_tools.LOG_DIR = self.tmp.name
        debug_tools.LOG_PATH = os.path.join(self.tmp.name, "debug.log")
        debug_tools.PROBLEMS_PATH = os.path.join(self.tmp.name, "problems.log")

    def tearDown(self):
        debug_tools.flush()
        debug_tools.LOG_DIR, debug_tools.LOG_PATH, debug_tools.PROBLEMS_PATH = self.saved
        self.tmp.cleanup()

    def test_start_writes_session_banner_to_problems_log(self):
        debug_tools.start()
        debug_tools.flush()
        with open(debug_tools.PROBLEMS_PATH, "r", encoding="utf-8") as fh:
            text = fh.read()
        self.assertRegex(text, r"^=== \d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2} session=\S+ ===\n$")

    def test_summarize_groups_exceptions_and_filters_latest_session(self):
        problems = debug_tools.PROBLEMS_PATH
        with open(problems, "w", encoding="utf-8") as fh:
            fh.write("=== 2026-12-18 10:00:00 session=old-1 ===\n")
            fh.write("10:00:01.000 ERROR [filter] exception error='Traceback | TypeError: bad args' stage='x'\n")
            fh.write("=== 2026-12-19 12:00:00 session=new-2 ===\n")
            fh.write(
                "12:00:01.000 ERROR [materials] exception error='Traceback | "
                "ModuleNotFoundError: No module named \\'PIL\\'' action='decode' cfg='a.cfg' (asset a.cfg)\n"
            )
            fh.write(
                "12:00:02.000 ERROR [materials] exception error='Traceback | "
                "ModuleNotFoundError: No module named \\'PIL\\'' action='decode' cfg='b.cfg' (asset b.cfg)\n"
            )
            fh.write("12:00:03.000 WARN  [deps] fallback marked unverified orig='x' (asset a.cfg)\n")

        all_res = debug_summary.summarize_problems(problems, latest_session=False)
        self.assertEqual(all_res["sessions"], 2)
        self.assertEqual(all_res["total"], 4)
        self.assertEqual(all_res["errors"], 3)
        self.assertEqual(all_res["warnings"], 1)

        latest = debug_summary.summarize_problems(problems, latest_session=True)
        self.assertTrue(latest["latest_session_only"])
        self.assertEqual(latest["latest_session"]["id"], "new-2")
        self.assertEqual(latest["total"], 3)
        self.assertEqual(latest["errors"], 2)
        self.assertEqual(latest["warnings"], 1)
        sigs = {g["signature"]: g for g in latest["groups"]}
        pil_key = "ERROR [materials] exception -> ModuleNotFoundError: No module named 'PIL'"
        self.assertIn(pil_key, sigs)
        self.assertEqual(sigs[pil_key]["count"], 2)
        self.assertEqual(sigs[pil_key]["assets"], ["a.cfg", "b.cfg"])

    def test_summarize_traces_newest_first(self):
        trace_dir = os.path.join(self.tmp.name, "traces")
        os.makedirs(trace_dir)
        for name, asset, result in [
            ("20261219-100000-a.cfg.txt", "a.cfg", "1 error(s), 0 warning(s), 10 line(s)"),
            ("20261219-110000-b.cfg.txt", "b.cfg", "0 error(s), 2 warning(s), 20 line(s)"),
        ]:
            with open(os.path.join(trace_dir, name), "w", encoding="utf-8") as fh:
                fh.write(f"Asset   : {asset}\nResult  : {result}\n")
        traces = debug_summary.summarize_traces(trace_dir, limit=5)
        self.assertEqual([t["asset"] for t in traces], ["b.cfg", "a.cfg"])
        self.assertEqual(traces[0]["result"], "0 error(s), 2 warning(s), 20 line(s)")

    def test_double_quoted_reason_is_grouped(self):
        with open(debug_tools.PROBLEMS_PATH, "w", encoding="utf-8") as fh:
            fh.write(
                '13:28:15.425 WARN  [effects] effect skipped '
                'reason="another sequence\'s track starts it; sequence 100691457 does not" '
                "cfg='tower.cfg'\n"
            )
        res = debug_summary.summarize_problems(debug_tools.PROBLEMS_PATH)
        self.assertEqual(
            res["groups"][0]["signature"],
            "WARN [effects] effect skipped -> another sequence's track starts it; sequence N does not",
        )

    def test_model_health_does_not_flag_multi_dye_as_player_dye(self):
        from types import SimpleNamespace
        pts = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
        uvs = ((0.0, 0.0), (1.0, 0.0), (0.0, 1.0))
        model = SimpleNamespace(
            triangles=[(pts, uvs, 0), (pts, uvs, 1)],
            triangle_normals=[],
            embedded_textures={},
            material_info={
                0: {"material_name": "unit_skin", "dye_mask_bound": True, "multi_dye": True,
                    "shader_name": "default"},
                1: {"material_name": "sail", "dye_mask_bound": True, "multi_dye": False,
                    "shader_name": "cloth"},
            },
            skin=None,
        )
        health = debug_tools.model_health(model)
        dye_warnings = [w for w in health["warnings"] if w.startswith("PLAYER_DYE:")]
        self.assertEqual(dye_warnings, ["PLAYER_DYE: sail is tinted by the player colour"])


if __name__ == "__main__":
    unittest.main()
