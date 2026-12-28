import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import project_diff  # noqa: E402


class FakeModel:
    def __init__(self, names, tris):
        self.material_names = dict(enumerate(names))
        self.material_info = {}
        self.triangles = tris


def tri(x, material):
    return (((x, 0.0, 0.0), (x + 1.0, 0.0, 0.0), (x, 1.0, 0.0)), None, material)


class ProjectDiffTests(unittest.TestCase):
    def test_rename_is_not_a_loss(self):
        orig = FakeModel(["pbr_egypt_marketplace_props_ba961aa3_0"], [tri(0, 0), tri(2, 0)])
        edit = FakeModel(["egypt_marketplace_props"], [tri(0, 0), tri(2, 0)])
        d = project_diff.diff_models(orig, edit)
        self.assertEqual([r["status"] for r in d["rows"]], ["renamed"])
        self.assertEqual(d["lost"], 0)

    def test_rename_found_by_geometry(self):
        # decal comes back under a generic name it shares with a new cube
        orig = FakeModel(["Anno decal", "wall"], [tri(0, 0), tri(5, 1)])
        edit = FakeModel(["Unnamed Material", "wall"], [tri(0, 0), tri(5, 1), tri(9, 0)])
        d = project_diff.diff_models(orig, edit)
        rows = {r["name"]: r for r in d["rows"]}
        self.assertEqual(rows["Anno decal"]["status"], "renamed")
        self.assertEqual(rows["Unnamed Material"]["status"], "new")
        self.assertEqual(rows["Unnamed Material"]["edited"], 1)

    def test_blender_suffix_folded(self):
        orig = FakeModel(["wall"], [tri(0, 0)])
        edit = FakeModel(["wall.001"], [tri(0, 0)])
        d = project_diff.diff_models(orig, edit)
        self.assertEqual(d["rows"][0]["status"], "same")

    def test_lost_faces_attributed_to_original_material(self):
        orig = FakeModel(["wine", "tower"], [tri(0, 0), tri(0, 0), tri(5, 1)])
        edit = FakeModel(["wine", "tower"], [tri(0, 0), tri(5, 1), tri(9, 1)])
        d = project_diff.diff_models(orig, edit)
        self.assertEqual(d["lost"], 1)
        self.assertEqual(d["added"], 1)
        self.assertEqual(d["lost_by_material"], [("wine", 1)])
        self.assertEqual(d["duplicates_merged"], 1)
        rows = {r["name"]: r for r in d["rows"]}
        self.assertEqual(rows["wine"]["delta"], -1)
        self.assertEqual(rows["tower"]["status"], "changed")
        self.assertTrue(any("wine: 1" in line for line in project_diff.summary_lines(d)))


if __name__ == "__main__":
    unittest.main()
