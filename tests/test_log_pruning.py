"""Stamped log artefacts (blender-check runs, diagnostics reports) stay bounded."""
import io
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import anno_asset_browser as ab  # noqa: E402
import debug_tools  # noqa: E402


def _run_names(count):
    return [f"20261207-{100000 + i:06d}-117" for i in range(count)]


class StaleNamesTests(unittest.TestCase):
    def test_keeps_newest_and_ignores_non_matching(self):
        names = ["notes", "20261207-100002-117", "20261207-100000-1800",
                 "20261207-100001-117", "summary.md"]
        stale = debug_tools.stale_names(names, debug_tools.BLENDER_CHECK_RUN_NAME, 2)
        self.assertEqual(stale, ["20261207-100000-1800"])

    def test_keep_zero_returns_all_matching(self):
        names = ["diagnostics-20261207-100000.txt", "debug.log"]
        self.assertEqual(debug_tools.stale_names(names, debug_tools.DIAGNOSTICS_NAME, 0),
                         ["diagnostics-20261207-100000.txt"])


class PruneStampedTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        debug_tools.flush()  # queued lines belong to the real log
        self.saved = (debug_tools.LOG_DIR, debug_tools.LOG_PATH, debug_tools.PROBLEMS_PATH)
        debug_tools.LOG_DIR = os.path.join(self.tmp.name, "logs")
        debug_tools.LOG_PATH = os.path.join(debug_tools.LOG_DIR, "debug.log")
        debug_tools.PROBLEMS_PATH = os.path.join(debug_tools.LOG_DIR, "problems.log")
        os.makedirs(debug_tools.LOG_DIR)

    def tearDown(self):
        debug_tools.flush()
        debug_tools.LOG_DIR, debug_tools.LOG_PATH, debug_tools.PROBLEMS_PATH = self.saved

    def _log_text(self):
        debug_tools.flush()  # lines are written in batches
        with open(debug_tools.LOG_PATH, encoding="utf-8") as fh:
            return fh.read()

    def test_old_run_folders_removed_others_untouched(self):
        base = os.path.join(debug_tools.LOG_DIR, "blender-check")
        names = _run_names(12)
        for name in names:
            os.makedirs(os.path.join(base, name))
        os.makedirs(os.path.join(base, "my-notes"))
        with open(os.path.join(base, "20200101-000000-117"), "w") as fh:
            fh.write("a file named like a run is not a run folder")
        removed = debug_tools.prune_stamped(
            base, debug_tools.BLENDER_CHECK_RUN_NAME, 10, "dir")
        self.assertEqual(sorted(os.path.basename(p) for p in removed), names[:2])
        left = set(os.listdir(base))
        self.assertEqual(left, set(names[2:]) | {"my-notes", "20200101-000000-117"})
        self.assertIn("old log entries removed", self._log_text())

    def test_removal_failure_is_logged_and_others_continue(self):
        base = os.path.join(debug_tools.LOG_DIR, "blender-check")
        names = _run_names(3)
        for name in names:
            os.makedirs(os.path.join(base, name))
        real_rmtree = debug_tools.shutil.rmtree

        def flaky(path, *args, **kwargs):
            if os.path.basename(path) == names[0]:
                raise PermissionError("locked")
            return real_rmtree(path, *args, **kwargs)

        with mock.patch.object(debug_tools.shutil, "rmtree", flaky):
            removed = debug_tools.prune_stamped(
                base, debug_tools.BLENDER_CHECK_RUN_NAME, 1, "dir")
        self.assertEqual([os.path.basename(p) for p in removed], [names[1]])
        self.assertTrue(os.path.isdir(os.path.join(base, names[0])))
        text = self._log_text()
        self.assertIn("could not remove old log entry", text)
        self.assertIn("locked", text)

    def test_diagnostics_reports_are_pruned(self):
        for i in range(debug_tools.DIAGNOSTICS_KEEP + 3):
            path = os.path.join(debug_tools.LOG_DIR, f"diagnostics-20200101-{i:06d}.txt")
            with open(path, "w") as fh:
                fh.write("old")
        keep_other = os.path.join(debug_tools.LOG_DIR, "diagnostics-notes.txt")
        with open(keep_other, "w") as fh:
            fh.write("not a stamped report")
        target = debug_tools.report()
        reports = [n for n in os.listdir(debug_tools.LOG_DIR)
                   if debug_tools.DIAGNOSTICS_NAME.match(n)]
        self.assertEqual(len(reports), debug_tools.DIAGNOSTICS_KEEP)
        self.assertIn(os.path.basename(target), reports)
        self.assertNotIn("diagnostics-20200101-000000.txt", reports)
        self.assertTrue(os.path.isfile(keep_other))


class BlenderCheckRunPruneTests(unittest.TestCase):
    def test_browser_prune_removes_whole_old_runs_only_in_default_base(self):
        with tempfile.TemporaryDirectory() as root:
            base = os.path.join(root, "logs", "blender-check")
            names = _run_names(debug_tools.BLENDER_CHECK_KEEP_RUNS + 2)
            for name in names:
                os.makedirs(os.path.join(base, name, "blends"))
            with mock.patch.object(ab, "ROOT", root), \
                    mock.patch.object(debug_tools, "log"):
                ab._prune_blender_check_blends(base)
            self.assertEqual(sorted(os.listdir(base)), names[2:])

            elsewhere = os.path.join(root, "my-reports")
            for name in names:
                os.makedirs(os.path.join(elsewhere, name))
            with mock.patch.object(ab, "ROOT", root), \
                    mock.patch.object(debug_tools, "log"):
                ab._prune_blender_check_blends(elsewhere)
            self.assertEqual(sorted(os.listdir(elsewhere)), names)


class StderrNoteTests(unittest.TestCase):
    def test_rotation_failure_noted_once_on_stderr(self):
        saved_path = debug_tools.LOG_PATH
        debug_tools._NOTED.discard("rotate")
        with tempfile.TemporaryDirectory() as tmp:
            debug_tools.LOG_PATH = os.path.join(tmp, "debug.log")
            with open(debug_tools.LOG_PATH, "w") as fh:
                fh.write("x" * 100)
            err = io.StringIO()
            try:
                with mock.patch.object(debug_tools.os, "replace",
                                       side_effect=PermissionError("in use")), \
                        mock.patch.object(sys, "stderr", err):
                    debug_tools._rotate_if_large(10)
                    debug_tools._rotate_if_large(10)
            finally:
                debug_tools.LOG_PATH = saved_path
                debug_tools._NOTED.discard("rotate")
        self.assertEqual(err.getvalue().count("debug log rotation failed"), 1)
        self.assertIn("in use", err.getvalue())


if __name__ == "__main__":
    unittest.main()
