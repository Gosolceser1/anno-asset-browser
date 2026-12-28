"""The ropes of cloth: strips that face the camera, by each game's cloth.fx."""
import math
import os
import sys
import types
import unittest
from array import array
from unittest import mock

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cloth_ropes  # noqa: E402
import shader_sources  # noqa: E402
import viewer_cloth  # noqa: E402

# Made-up numbers of the shipped kind.
RULES = cloth_ropes.Numbers(1.0, 0.005, 0.5, 0.5, 0.6)
LOOK = cloth_ropes.Look((0.0, 0.0, 10.0), 0.4, 800.0)
SHADER = """
	// sizeFactor = lerp(sizeFactor, 9.0, 9.0);
	sizeFactor = lerp(sizeFactor, 0.006, 0.25);
	float LINE_WIDTH = 2;
	float3 stretchWS = 0.75 * lineDirWS;
	normalWS[0] = normalize(lerp(vecNormal,  vecUp, 0.5));
	normalWS[1] = normalize(lerp(vecNormal, -vecUp, 0.5));
"""


class StripTests(unittest.TestCase):
    def test_it_is_half_a_pixel_and_half_a_fixed_width(self):
        points = [p for p, _n in cloth_ropes.strip((0, 0, 0), (1, 0, 0), LOOK, RULES)]
        thick = (10 * 0.4 / 800 + 0.005) / 2
        self.assertAlmostEqual(math.dist(points[0], points[1]), 2 * thick)
        self.assertAlmostEqual(points[0][0], -0.5 * thick)      # a bit longer at both ends
        self.assertAlmostEqual(points[2][0], 1 + 0.5 * thick)
        self.assertEqual({round(p[2], 9) for p in points}, {0.0})       # facing +z

    def test_its_edges_look_round(self):
        look = LOOK._replace(eye=(3.0, 4.0, 10.0))
        points = cloth_ropes.strip((0, 0, 0), (1, 0, 0), look, RULES)
        one, other = points[0][1], points[1][1]
        self.assertAlmostEqual(math.hypot(*one), 1.0)
        self.assertEqual(one, points[2][1])
        self.assertLess(one[1] * other[1] + one[2] * other[2], 1.0 - 1e-3)
        self.assertAlmostEqual(one[0], 0.0)

    def test_an_edge_without_length_has_no_area(self):
        points = [p for p, _n in cloth_ropes.strip((1, 1, 1), (1, 1, 1), LOOK, RULES)]
        self.assertEqual(points, [(1.0, 1.0, 1.0)] * 4)


class MergedCornerTests(unittest.TestCase):
    def test_a_corner_can_merge_onto_one_only_the_rope_draws(self):
        """sunsail_shape06 of 117: its cloth and its ropes are two materials of one mesh."""
        points = [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 1.1, 0), (0, 3, 0)]
        plain, merges, keeps = (0, 0, 0, 0), (0, 0, 1, 0), (0, 0, 128 / 255, 0)
        shown = types.SimpleNamespace(
            cloth_parts=[], triangles=[], triangle_normals=[], skin=None, vertex_skin=[],
            corner_grounds=[], part_runs=[], mirror_x=False)
        for material, corners in enumerate(([0, 1, 2], [2, 3, 4])):
            shown.triangles.append((tuple(points[v] for v in corners),
                                    tuple((v / 10, 0.5) for v in corners), material))
            shown.triangle_normals.append(None)
            viewer_cloth.note_part(
                shown, material=material, sim={"game": "1800"}, triangle_start=material,
                corners=corners, positions=points, normals=None, indices=corners,
                colours=[plain, plain, merges, keeps, keeps], own_positions=points,
                matrix=(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1))
        with mock.patch.object(viewer_cloth.cloth_1800, "edge_limits", return_value=()):
            viewer_cloth.refine_parts(shown)
        drawn, uvs, _material = shown.triangles[0]
        self.assertEqual(set(drawn), {tuple(array("f", points[at])) for at in (0, 1, 3)})
        self.assertIn((0.3, 0.5), uvs)


class NumberTests(unittest.TestCase):
    def numbers(self, text):
        with mock.patch.object(shader_sources, "source_text", return_value=text), \
                mock.patch.object(shader_sources, "_CONSTANT_CACHE", {}):
            return cloth_ropes.numbers("117")

    def test_they_are_read_from_the_shader(self):
        self.assertEqual(self.numbers(SHADER), (2.0, 0.006, 0.25, 0.75, 0.5))

    def test_a_missing_one_draws_no_rope(self):
        self.assertIsNone(self.numbers(SHADER.replace("LINE_WIDTH", "WIDTH")))


class ViewerTests(unittest.TestCase):
    def test_the_viewer_turns_the_ropes_to_its_camera(self):
        import tempfile

        import cloth_1800
        import mesh_viewer
        import test_cloth_1800
        import viewer_cloth
        for limits in ((), (0.3,)):
            with tempfile.TemporaryDirectory() as folder, \
                    mock.patch.object(cloth_1800, "edge_limits", return_value=limits), \
                    mock.patch.object(cloth_ropes, "numbers", return_value=RULES):
                path = os.path.join(folder, "line.glb")
                test_cloth_1800.cloth_glb(path, materials=2, rope=True)
                model = mesh_viewer.GlbModel(path)
                sheet, line = model.cloth_parts
                self.assertEqual((len(sheet["ropes"]), len(line["ropes"])),
                                 (0, 2 if not limits else 4))
                player = viewer_cloth.ClothPlayer(model)
                self.assertTrue(player.has_ropes)
                counts = [len(part["corners"]) for part in (sheet, line)]
                player.place(model, [{"material": 0, "start": 0, "count": counts[0]},
                                     {"material": 1, "start": counts[0], "count": counts[1]}])
                (first, floats), = player.face(LOOK)
                corners = 6 * len(line["ropes"])
                self.assertEqual((first, len(floats)), (sum(counts) - corners, corners * 8))
                edges = [floats[i:i + 3] for i in range(0, 16, 8)]
                self.assertGreater(math.dist(*edges), 0.004)
                self.assertEqual(player.face(LOOK), [])         # nothing moved
                self.assertTrue(player.face(LOOK._replace(eye=(0.0, 5.0, 9.0))))


if __name__ == "__main__":
    unittest.main()
