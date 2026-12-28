"""The lines about LODs and textures on the card of a clicked part."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import clicked_facts  # noqa: E402
import exploded_card  # noqa: E402
import texture_facts  # noqa: E402

MODEL = "data/graphics/lodge/rdm/lodge_lod0.rdm"


def picture(wide, high):
    made = object.__new__(texture_facts.ShippedPicture)
    made.__dict__.update(size=(wide, high))
    return made


def wall(**more):
    """A wall of 2 by 2 tiles that shows half of its texture each way."""
    points = (0, 0, 0), (2, 0, 0), (0, 2, 0), (2, 2, 0)
    uv = (0, 0), (0.5, 0), (0, 0.5), (0.5, 0.5)
    corners = (0, 1, 2), (1, 3, 2)
    return SimpleNamespace(
        triangles=[(tuple(points[i] for i in t), tuple(uv[i] for i in t), 1) for t in corners],
        part_runs=[(0, 2, None)], embedded_textures={1: picture(1024, 1024)},
        material_info={1: {"model_path": MODEL}}, **more)


class TextureFactsTests(unittest.TestCase):
    def test_pixels_along_a_tile(self):
        self.assertAlmostEqual(texture_facts.density(wall(), 1), 256.0)

    def test_a_mesh_that_its_joint_makes_larger_is_coarser(self):
        twice = [2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 1.0]
        model = wall(vertex_skin=[((0,), (1.0,))] * 6)
        self.assertAlmostEqual(texture_facts.density(model, 1, [twice]), 128.0)
        self.assertIsNone(texture_facts.density(model, 1, [[0.0] * 16]))

    def test_a_converted_picture_has_no_size_of_the_game(self):
        model = wall()
        model.embedded_textures = {1: mock.Mock(width=64, height=64)}
        self.assertIsNone(texture_facts.size(model, 1))
        self.assertIsNone(texture_facts.density(model, 1))

    def test_the_card_says_it(self):
        said = {line.label: line for group in clicked_facts.groups(wall(), 1, levels=(0, 1, 3))
                for line in group}
        self.assertEqual(said["LODs"].text, "3 files: 0, 1, 3")
        self.assertEqual(said["LODs"].copied.splitlines()[2],
                         "data/graphics/lodge/rdm/lodge_lod3.rdm")
        self.assertEqual(said["Texture size"].text, "1024 × 1024")
        self.assertEqual(said["Sharpness"].text, "256 pixels per tile")

    def test_a_long_list_of_textures_is_last_and_short(self):
        names = [f"wall_{number}" for number in range(7)]
        self.assertEqual(clicked_facts._some(names).splitlines(), [*names[:4], "and 3 more"])
        self.assertEqual(clicked_facts._some(names[:5]).splitlines(), names[:5])
        model = wall()
        model.material_info[1]["diffuse_path"] = "data/wall_diff.psd"
        self.assertEqual([line.label for line in clicked_facts.groups(model, 1)[-1]], ["Textures"])

    def test_a_low_picture_has_a_list_in_one_line(self):
        lines = ("Model", "a.rdm"), exploded_card.GAP, clicked_facts.Line(
            "Textures", "a\nb\nc\nd\nand 3 more", "\n".join("abcdefg"))
        brief = list(exploded_card._in_brief(lines))
        self.assertEqual(brief[:2], list(lines[:2]))
        self.assertEqual(brief[2], ("Textures", "a and 6 more", "\n".join("abcdefg")))

    def test_a_file_without_levels_says_nothing(self):
        labels = [line.label for line in clicked_facts.lines(wall(), 1)]
        self.assertNotIn("LODs", labels)


if __name__ == "__main__":
    unittest.main()
