import os
import re
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import package_debug
sys.path.insert(0, os.path.join(ROOT, "tests"))
from test_package_debug import _Browser  # noqa: E402


class NanScaleAnomalyTests(unittest.TestCase):
    def test_nan_scale_is_flagged_as_anomaly(self):
        nan = float("nan")

        class B(_Browser):
            def _collect_cfg_package_nodes(self, cfg_path, include_props=True,
                                           trace_id=""):
                return [("data/example/rdm/model.rdm", cfg_path,
                         [nan, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0,
                          0, 0, 0, 1], (), ())]

        report = package_debug.build_report(B(), "data/example/building.cfg")
        self.assertEqual(len(report["placement_anomalies"]), 1)


class SubprocessDecodeTests(unittest.TestCase):
    FILES = ("app/anno_asset_browser.py", "app/anno_rda_extract.py",
             "app/blender_setup.py", "tools/audits/audit_rdm_categories.py")

    def test_text_mode_subprocess_calls_tolerate_non_utf8_output(self):
        # Without errors="replace" a non-UTF-8 byte from texconv/rdm4/
        # FileDBReader/Blender kills subprocess' reader thread on Windows and
        # stdout/stderr silently become None.
        for rel in self.FILES:
            if not os.path.exists(os.path.join(ROOT, rel)):
                continue  # developer tools are left out of the user-test bundle
            with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
                text = fh.read()
            for match in re.finditer(r"text=True,[^\n]*", text):
                window = text[match.start():match.start() + 200]
                self.assertIn('errors="replace"', window, f"{rel}: {match.group(0)}")


if __name__ == "__main__":
    unittest.main()
