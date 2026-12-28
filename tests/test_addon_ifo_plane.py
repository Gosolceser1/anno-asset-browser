"""IfoPlane export keeps shipped BuildBlocker corners (anno_objects.py needs Blender,
so only the two pure helpers are compiled out of the class)."""
import ast
import os
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ANNO_OBJECTS = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg", "anno_objects.py")
HELPERS = ("SOURCE_TOLERANCE", "_snap_half", "_source_text")


def load_ifo_plane():
    with open(ANNO_OBJECTS, encoding="utf-8") as fh:
        tree = ast.parse(fh.read())
    plane = next(node for node in tree.body
                 if isinstance(node, ast.ClassDef) and node.name == "IfoPlane")
    body = [node for node in plane.body
            if (isinstance(node, ast.FunctionDef) and node.name in HELPERS)
            or (isinstance(node, ast.Assign) and node.targets[0].id in HELPERS)]
    stub = ast.parse("class IfoPlane:\n    pass\n").body[0]
    stub.body = body
    namespace = {}
    exec(compile(ast.fix_missing_locations(ast.Module([stub], [])), ANNO_OBJECTS, "exec"),
         namespace)
    return namespace["IfoPlane"]


class IfoPlaneExportTests(unittest.TestCase):
    def setUp(self):
        self.plane = load_ifo_plane()

    def test_snap_keeps_quarter_tile_blocker_from_collapsing(self):
        # round() sends +-0.25 to 0 (half to even): a 0.5 x 0.5 blocker became a point.
        self.assertEqual(self.plane._snap_half(0.25), 0.5)
        self.assertEqual(self.plane._snap_half(-0.25), -0.5)
        self.assertEqual(self.plane._snap_half(1.74), 1.5)
        self.assertEqual(self.plane._snap_half(-2.0), -2.0)

    def test_unmoved_corner_exports_its_source_text(self):
        self.assertEqual(self.plane._source_text(["0.25", "-0.6523"], 0, 0.25), "0.25")
        self.assertEqual(self.plane._source_text(["0.25", "-0.6523"], 1, -0.65230001), "-0.6523")

    def test_moved_or_missing_corner_has_no_source_text(self):
        self.assertIsNone(self.plane._source_text(["0.25", "0.25"], 0, 0.75))
        self.assertIsNone(self.plane._source_text([], 0, 0.25))
        self.assertIsNone(self.plane._source_text(["", "x"], 1, 0.0))

    def test_left_out_coordinate_stays_left_out_until_moved(self):
        # 117 lavender_field_diag_x0xx ships <Position /> (a corner at 0,0).
        self.assertEqual(self.plane._source_text(["", ""], 0, 0.0), "")
        self.assertIsNone(self.plane._source_text(["", ""], 1, 0.5))


if __name__ == "__main__":
    unittest.main()
