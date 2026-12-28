import math
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer


class ProjectionTests(unittest.TestCase):
    def test_perspective_matrix_has_a_w_divide(self):
        matrix = gl_viewer._perspective(math.pi / 2, 1.0, 0.1, 100.0)
        self.assertAlmostEqual(matrix[0], 1.0)
        self.assertAlmostEqual(matrix[5], 1.0)
        self.assertAlmostEqual(matrix[11], -1.0)
        self.assertLess(matrix[14], 0.0)

    def test_orthographic_matrix_remains_available(self):
        matrix = gl_viewer._ortho(-1, 1, -1, 1, 0.1, 10.0)
        self.assertAlmostEqual(matrix[0], 1.0)
        self.assertEqual(matrix[11], 0.0)


if __name__ == "__main__":
    unittest.main()
