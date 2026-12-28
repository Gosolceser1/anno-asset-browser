"""logs/blender-check keeps .blend files only for the newest round-trip runs."""
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import anno_asset_browser as ab  # noqa: E402


def _make_run(base, name, blend_bytes=10):
    run = os.path.join(base, name)
    os.makedirs(os.path.join(run, "blends"))
    with open(os.path.join(run, "blends", "a.blend"), "wb") as fh:
        fh.write(b"x" * blend_bytes)
    with open(os.path.join(run, "summary.md"), "w") as fh:
        fh.write("report")
    return run


class PruneTests(unittest.TestCase):
    def test_old_runs_lose_only_their_blends(self):
        with tempfile.TemporaryDirectory() as root:
            base = os.path.join(root, "logs", "blender-check")
            names = ["20261207-195741-117", "20261207-200002-117",
                     "20261207-201514-1800", "20261208-090000-117"]
            runs = [_make_run(base, n) for n in names]
            os.makedirs(os.path.join(base, "my-notes", "blends"))  # not a stamped run
            with mock.patch.object(ab, "ROOT", root):
                freed = ab._prune_blender_check_blends(base, keep=3)
            self.assertEqual(freed, 10)
            self.assertFalse(os.path.isdir(os.path.join(runs[0], "blends")))
            self.assertTrue(os.path.isfile(os.path.join(runs[0], "summary.md")))
            for run in runs[1:]:
                self.assertTrue(os.path.isfile(os.path.join(run, "blends", "a.blend")))
            self.assertTrue(os.path.isdir(os.path.join(base, "my-notes", "blends")))

    def test_custom_report_folder_is_never_pruned(self):
        with tempfile.TemporaryDirectory() as root:
            elsewhere = os.path.join(root, "my-reports")
            run = _make_run(elsewhere, "20200101-000000-117")
            for n in ("20261207-195741-117", "20261207-200002-117", "20261208-090000-117"):
                _make_run(elsewhere, n)
            with mock.patch.object(ab, "ROOT", root):
                self.assertEqual(ab._prune_blender_check_blends(elsewhere, keep=3), 0)
            self.assertTrue(os.path.isfile(os.path.join(run, "blends", "a.blend")))


if __name__ == "__main__":
    unittest.main()
