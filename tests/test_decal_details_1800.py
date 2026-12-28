"""Ground grass of Anno 1800 decals: <cfg>_decal_detailNN.prp.

User report (sugar cane farm): "why ground ... looks flat". The game stands a
pre-built grass mesh on every ground decal with HasDetails; the viewer only
painted the decal.
"""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import decal_details_1800 as details  # noqa: E402
import plant_wind_1800 as wind  # noqa: E402

CFG = "data/x/farm/farm.cfg"
IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def decal(kind="Terrain", has=1, empty=0, extra=""):
    return (f"<ConfigType>DECAL</ConfigType><Type>{kind}</Type><HasDetails>{has}</HasDetails>"
            f"<DetailMeshEmpty>{empty}</DetailMeshEmpty><Extents.x>4</Extents.x>{extra}")


class PathTest(unittest.TestCase):
    def path(self, block, index=0):
        with mock.patch.object(details, "_name_format",
                               return_value="{}_decal_detail{:0>2}"):
            return details.prop_path(CFG, block, index)

    def test_named_by_the_decals_place_from_one(self):
        self.assertEqual(self.path(decal()), "data/x/farm/farm_decal_detail01.prp")
        self.assertEqual(self.path(decal(), 11), "data/x/farm/farm_decal_detail12.prp")

    def test_only_ground_decals_with_a_filled_mesh(self):
        for block in (decal(has=0), decal(empty=1), decal("Projected"),
                      decal("Terrain-Baked"), "<ConfigType>DECAL</ConfigType>"):
            self.assertEqual(self.path(block), "")

    def test_unread_name_places_nothing(self):
        with mock.patch.object(details, "_name_format", return_value=None):
            self.assertEqual(details.prop_path(CFG, decal(), 0), "")

    def test_stands_on_the_ground_without_the_extents(self):
        matrix = details.placement(decal(
            extra="<Position.x>2</Position.x><Position.y>3</Position.y>"))
        self.assertEqual(matrix[12:15], [2.0, 0.0, 0.0])
        self.assertAlmostEqual(matrix[0], 1.0)


class TintTest(unittest.TestCase):
    def corner(self, tint):
        model = type("Model", (), {})()
        wind.note_triangles(
            model, settings={"effect": "decal detail", "vertexTint": tint},
            triangle_start=0, corners=[0, 0, 0], positions=[(0.0, 0.5, 0.0)],
            attributes=[(0.1, 0.2, 0.3, 1.0)], matrix=IDENTITY)
        return model.plant_wind[0][:wind.FLOATS_PER_CORNER]

    def test_vertex_colour_is_stored_blue_first(self):
        corner = self.corner(2.0)
        for got, want in zip(corner[8:11], (0.6, 0.4, 0.2)):
            self.assertAlmostEqual(got, want)
        self.assertEqual(corner[3], 1.0)

    def test_unread_tint_leaves_the_texture(self):
        self.assertEqual(self.corner(None)[8:11], (1.0, 1.0, 1.0))


if __name__ == "__main__":
    unittest.main()
