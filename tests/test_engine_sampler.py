"""Engine sampler state read from the installed executable / shipped defines."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import engine_sampler  # noqa: E402
import gl_viewer  # noqa: E402


class EngineSamplerTests(unittest.TestCase):
    def test_117_installed_static_sampler_table_is_8x(self):
        value = engine_sampler.max_anisotropy("117")
        self.assertEqual(value, 8.0)

    def test_unknown_game_reports_not_found(self):
        self.assertIsNone(engine_sampler.max_anisotropy("2070"))

    def test_viewer_reads_1800_from_defines_and_117_from_exe(self):
        class Viewer:
            pass

        viewer = Viewer()
        viewer.engine_files = (
            "1800",
            lambda path: "#define MAX_ANISOTROPY 8\n"
            if path.endswith("defines.fxh") else "")
        self.assertEqual(gl_viewer.engine_max_anisotropy(viewer), 8.0)
        viewer.engine_files = ("117", lambda path: "")
        self.assertEqual(gl_viewer.engine_max_anisotropy(viewer), 8.0)


if __name__ == "__main__":
    unittest.main()
