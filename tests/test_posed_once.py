"""A picture that plays poses its people once, also while the exploded view moves the camera."""
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import mesh_viewer  # noqa: E402


class PosedOnceTests(unittest.TestCase):
    def posed_for(self, key, plays=True, posed=(2.0, False, 0.1, 0.2, 7, 1.0, 0, 0, 3.0)):
        viewer = types.SimpleNamespace(play=types.SimpleNamespace(get=lambda: plays))
        if posed is not None:
            viewer._posed_key = posed
        return mesh_viewer.MeshViewer._posed_for(viewer, key)

    def test_a_camera_that_only_moved_on_needs_no_second_pose(self):
        self.assertTrue(self.posed_for((2.0, False, 0.1, 0.2, 7, 1.0, 5, 0, 4.0)))

    def test_everything_else_does(self):
        for key in ((2.1, False, 0.1, 0.2, 7), (2.0, True, 0.1, 0.2, 7),
                    (2.0, False, 0.3, 0.2, 7), (2.0, False, 0.1, 0.3, 7),
                    (2.0, False, 0.1, 0.2, 8)):
            self.assertFalse(self.posed_for((*key, 1.0, 0, 0, 3.0)), key)

    def test_a_standing_picture_is_exact(self):
        self.assertFalse(self.posed_for((2.0, False, 0.1, 0.2, 7, 1.0, 5, 0, 4.0), plays=False))

    def test_nothing_was_posed_yet(self):
        self.assertFalse(self.posed_for((2.0, False, 0.1, 0.2, 7), posed=None))


if __name__ == "__main__":
    unittest.main()
