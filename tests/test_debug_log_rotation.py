import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
import debug_tools


class DebugLogRotationTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.saved = (debug_tools.LOG_DIR, debug_tools.LOG_PATH,
                      debug_tools.ROTATE_BYTES, debug_tools._WRITES)
        debug_tools.LOG_DIR = os.path.join(self.tmp.name, "logs")
        debug_tools.LOG_PATH = os.path.join(debug_tools.LOG_DIR, "debug.log")

    def tearDown(self):
        (debug_tools.LOG_DIR, debug_tools.LOG_PATH,
         debug_tools.ROTATE_BYTES, debug_tools._WRITES) = self.saved
        self.tmp.cleanup()

    def test_first_write_creates_missing_log_folder(self):
        debug_tools.log("t", "hello")
        debug_tools.flush()  # lines are written in batches
        self.assertTrue(os.path.isfile(debug_tools.LOG_PATH))

    def test_long_session_rotates_and_keeps_two_backups(self):
        debug_tools.ROTATE_BYTES = 2000
        debug_tools._WRITES = 0
        for i in range(3000):
            debug_tools.log("t", "line", n=i)
        debug_tools.flush()
        self.assertTrue(os.path.isfile(debug_tools.LOG_PATH + ".1"))
        self.assertTrue(os.path.isfile(debug_tools.LOG_PATH + ".2"))
        self.assertLess(os.path.getsize(debug_tools.LOG_PATH), 1000 * 200)


class ScriptLogDirTests(unittest.TestCase):
    """Only the app writes the user's log; scripts that borrow its code do not."""

    def folder(self, command):
        with mock.patch.object(sys, "argv", [command]), \
                mock.patch.dict(os.environ):
            os.environ.pop("ANNO_RDA_LOG_DIR", None)
            return os.path.relpath(debug_tools._log_dir(), debug_tools.ROOT).replace("\\", "/")

    def test_the_app_and_its_helpers_keep_the_app_log(self):
        for command in (os.path.join(debug_tools.ROOT, "app", "anno_rda_gui.py"),
                        "-c", "blender.exe", ""):
            self.assertEqual(self.folder(command), "logs", command)

    def test_other_scripts_get_the_tools_log(self):
        for command in (os.path.join(tempfile.gettempdir(), "npc_close.py"), "-"):
            self.assertEqual(self.folder(command), "logs/tools", command)


TOOLS_PATHS = os.path.join(os.path.dirname(__file__), "..", "tools", "project_paths.py")


@unittest.skipUnless(os.path.exists(TOOLS_PATHS),
                     "developer tools are not part of this copy (user-test bundle)")
class ToolsLogDirTests(unittest.TestCase):
    def test_tools_scripts_log_outside_the_app_log(self):
        sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
        saved = os.environ.pop("ANNO_RDA_LOG_DIR", None)
        try:
            sys.modules.pop("project_paths", None)
            import project_paths  # noqa: F401
            self.assertTrue(os.environ["ANNO_RDA_LOG_DIR"].replace("\\", "/")
                            .endswith("logs/tools"))
        finally:
            if saved is None:
                os.environ.pop("ANNO_RDA_LOG_DIR", None)
            else:
                os.environ["ANNO_RDA_LOG_DIR"] = saved


if __name__ == "__main__":
    unittest.main()
