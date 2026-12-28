"""Unpacking whole lists of corners gives what one corner at a time would."""
import random
import sys
import unittest
from array import array
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import columns  # noqa: E402
import kept_corners  # noqa: E402
import mesh_corners  # noqa: E402
import mesh_viewer  # noqa: E402

MATRIX = [0.0, 2.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0, 3.0, -2.0, 1.0, 1.0]


def one_by_one(indices, vertices, turned):
    found, left_out = [], 0
    for at in range(0, len(indices) - 2, 3):
        a, b, c = indices[at:at + 3]
        if max(a, b, c) >= vertices:
            left_out += 1
            continue
        found += (a, c, b) if turned else (a, b, c)
    return found, left_out


class CornerTests(unittest.TestCase):
    def setUp(self):
        self.chance = random.Random(3)

    def test_triangles_are_those_of_a_loop(self):
        for length, highest in ((0, 5), (2, 5), (30, 9), (31, 9), (32, 14), (300, 11)):
            indices = array("H", [self.chance.randrange(highest) for _index in range(length)])
            as_shipped = list(indices)
            for turned in (False, True):
                corners, left_out = mesh_corners.in_turn(indices, 10, turned)
                self.assertEqual((list(corners), left_out), one_by_one(as_shipped, 10, turned))
            self.assertEqual(list(indices), as_shipped)

    def test_a_triangle_past_the_values_has_none(self):
        values = list("abcde")
        a, b, c = [0, 1, 4], [1, 2, 5], [2, 3, 0]
        self.assertEqual(list(mesh_corners.by_triangle(values, a, b, c)),
                         [("a", "b", "c"), ("b", "c", "d"), None])
        self.assertEqual(list(mesh_corners.by_triangle([], a, b, c)), [None] * 3)

    def test_points_and_normals_move_as_one_would(self):
        rows = [tuple(self.chance.uniform(-2, 2) for _axis in range(3)) for _row in range(50)]
        rows.append((0.0, 0.0, 0.0))
        for times in (1, columns.FEW):
            axes = columns.of_rows(rows * times)
            for change, one in ((mesh_corners.placed, mesh_viewer._mat_vec),
                                (mesh_corners.turned, mesh_viewer._normal_to_world)):
                moved = list(zip(*change(MATRIX, axes)))
                self.assertEqual(len(moved), len(rows) * times)
                for found, row in zip(moved, rows):
                    for number, wanted in zip(found, one(MATRIX, row)):
                        self.assertAlmostEqual(number, wanted, places=5)


class MarkTests(unittest.TestCase):
    def test_equal_bytes_of_two_files_have_one_mark(self):
        accessor = {"bufferView": 0, "componentType": 5126, "type": "VEC3", "count": 1}
        first = kept_corners.Marks([accessor], [{"byteOffset": 0, "byteLength": 4}], b"abcdxy")
        moved = kept_corners.Marks([accessor], [{"byteOffset": 2, "byteLength": 4}], b"xyabcd")
        other = kept_corners.Marks([accessor], [{"byteOffset": 0, "byteLength": 4}], b"abceef")
        self.assertEqual(first.of(0), moved.of(0))
        self.assertNotEqual(first.of(0), other.of(0))

    def test_another_layout_of_the_same_bytes_has_another(self):
        view = [{"byteLength": 4}]
        marks = {kept_corners.Marks([{"bufferView": 0, "count": 1, "type": "VEC2",
                                      "componentType": component}], view, b"abcd").of(0)
                 for component in (5121, 5123)}
        self.assertEqual(len(marks), 2)


if __name__ == "__main__":
    unittest.main()
