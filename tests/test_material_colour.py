"""cDiffuseColor and cEmissiveColor reach the viewer as each game's shaders get them."""
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import glb_materials
import material_colour
import package_glb

COLOUR = (0.87, 0.5, 1.0)
GAMMA = {"117": 2.0, "1800": 3.0}  # test numbers, unlike the games' own, one per game


def per_game():
    return mock.patch.object(material_colour.game_lighting, "gamma_value", side_effect=GAMMA.get)


def patched(game, **fields):
    record = {"name": "m", "shader": 8, "enabled": "1", "color": COLOUR, "cutout": False,
              "diffuse": "", "diffuse_requested": "", **fields}
    doc = {"asset": {"version": "2.0"}, "materials": [{}], "meshes": [], "buffers": [{"byteLength": 0}]}
    doc, _binary = glb_materials.patch_glb_document(doc, b"", [record], game=game)
    return doc["materials"][0]


class MaterialColourTests(unittest.TestCase):
    def assertColour(self, got, expected):
        for a, b in zip(got, expected):
            self.assertAlmostEqual(a, b, places=5)

    def test_model_colour_uses_its_own_games_exponent(self):
        for game, gamma in GAMMA.items():
            with self.subTest(game=game), per_game():
                factor = patched(game)["pbrMetallicRoughness"]["baseColorFactor"]
                self.assertColour(factor[:3], [c ** gamma for c in COLOUR])
                self.assertEqual(factor[3], 1.0)

    def test_switched_off_diffuse_halves_after_the_conversion(self):
        for game, gamma in GAMMA.items():
            with self.subTest(game=game), per_game():
                factor = patched(game, enabled="0")["pbrMetallicRoughness"]["baseColorFactor"]
                self.assertColour(factor[:3], [0.5 * c ** gamma for c in COLOUR])

    def test_ground_decal_colour(self):
        block = "".join(f"<cDiffuseColor.{c}>{v}</cDiffuseColor.{c}>" for c, v in zip("rgb", COLOUR))
        for game, gamma in GAMMA.items():
            with self.subTest(game=game), per_game():
                spec = package_glb.decal_spec("a.cfg", block, game=game)
                self.assertColour(spec["color"], [c ** gamma for c in COLOUR])

    def test_colour_above_one_is_not_clamped(self):
        with per_game():
            self.assertColour(material_colour.linear("117", (2.0, 0.0, 1.0)), (4.0, 0.0, 1.0))

    def test_as_written_undoes_linear(self):
        for game in GAMMA:
            with self.subTest(game=game), per_game():
                self.assertColour(material_colour.as_written(
                    game, material_colour.linear(game, COLOUR)), COLOUR)

    def test_unreadable_exponent_leaves_the_file_value(self):
        with mock.patch.object(material_colour.game_lighting, "gamma_value", return_value=None):
            self.assertEqual(material_colour.linear("117", COLOUR), COLOUR)
            self.assertEqual(material_colour.as_written("1800", COLOUR), COLOUR)


if __name__ == "__main__":
    unittest.main()
