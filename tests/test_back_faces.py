"""Walls without thickness do not flicker (back_faces)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import back_faces  # noqa: E402
import gl_viewer  # noqa: E402


class BackFaceTests(unittest.TestCase):
    def test_both_kinds_of_models_set_their_back_faces_back(self):
        for source in (gl_viewer._VERTEX_SHADER, gl_viewer._SKINNED_VERTEX_SHADER):
            self.assertEqual(source.count("vec4 set_back("), 1)
            self.assertIn("gl_Position = set_back(", source)

    def test_it_is_more_than_the_rounding_of_the_depth_and_very_little(self):
        self.assertGreater(back_faces.FURTHER, 8 * 2.0 ** -23)
        self.assertLess(back_faces.FURTHER, 1e-5)


if __name__ == "__main__":
    unittest.main()
