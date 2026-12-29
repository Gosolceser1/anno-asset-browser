"""Tests for session banners and the health of a model in debug_tools."""
from __future__ import annotations

import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import debug_tools  # noqa: E402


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
