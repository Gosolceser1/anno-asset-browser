"""An audience: one posed figure drawn at each of its places."""
import struct
import sys
import types
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import audience_117  # noqa: E402
import gl_exploded  # noqa: E402
import model_parts  # noqa: E402
import model_places  # noqa: E402
import package_glb  # noqa: E402
import shared_geometry  # noqa: E402

IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
# A quarter turn about the height, twice as large, somewhere in the package.
WORLD = [0.0, 0, -2.0, 0, 0, 2.0, 0, 0, 2.0, 0, 0.0, 0, 5.0, 1.0, -3.0, 1.0]


def row(x, y, z):
    return struct.pack("<12f", 1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z)


def applied(world, point):
    return tuple(sum(world[axis + 4 * k] * value for k, value in enumerate((*point, 1.0)))
                 for axis in range(3))


def places(count, world=IDENTITY, number=0):
    return model_places.Places(
        model_places.stored(b"".join(row(k, 0, 0) for k in range(count))), world, number)


def model(runs, triangles=4):
    return types.SimpleNamespace(
        triangles=[(((0, 0, 0), (1, 0, 0), (0, 1, 0)), None, 0)] * triangles, shared_runs=runs,
        skin=object(), vertex_skin=[((0, 0, 0, 0), (1.0, 0, 0, 0))] * (3 * triangles))


class PlacesTests(unittest.TestCase):
    def test_the_place_comes_before_the_models_own_matrix(self):
        """model_base.fxh: bones, then the place, then the world matrix."""
        point = (0.5, 1.5, -2.0)
        found, = model_places.Places(
            model_places.stored(row(1, 2, 3)), WORLD).moved([applied(WORLD, point)])
        for got, wanted in zip(found, applied(WORLD, (1.5, 3.5, 1.0))):
            self.assertAlmostEqual(got, wanted, 5)

    def test_the_mirror_puts_a_place_on_the_other_side(self):
        turned = struct.pack("<12f", 0, 0, 1, 4, 0, 1, 0, 2, -1, 0, 0, 3)
        plain = model_places.Places(model_places.stored(turned), IDENTITY)
        mirrored = model_places.Places(model_places.stored(turned, mirror=True), IDENTITY)
        (x, y, z), = plain.moved([(1.0, 2.0, 3.0)])
        self.assertEqual(mirrored.moved([(-1.0, 2.0, 3.0)]), [(-x, y, z)])

    def test_each_copy_takes_the_colour_after_its_neighbours(self):
        """model_common.fxh: (random number + place) mod the palette's width."""
        columns = [[[0.1 * k] * 3, [0.2 * k] * 3] for k in range(3)]
        texels = model_places.texels([(places(4, number=2), columns)])
        self.assertEqual([round(texels[k * 20 + 12], 3) for k in range(4)], [0.2, 0.0, 0.1, 0.2])
        self.assertEqual([round(texels[k * 20 + 16], 3) for k in range(4)], [0.4, 0.0, 0.2, 0.4])
        self.assertEqual(texels[15], 1.0)
        self.assertEqual(model_places.texels([(places(1), None)])[15], 0.0)


class SharedGeometryTests(unittest.TestCase):
    def test_a_figure_is_drawn_at_every_place_of_every_copy(self):
        three, two = places(3), places(2)
        made = model([shared_geometry.Run(0, 2, 0, 0, three),
                      shared_geometry.Run(2, 2, 0, 7, two)])
        self.assertEqual(list(shared_geometry.material_shifts(made)[0][::2]), [0, 0, 0, 7, 7])
        self.assertEqual(shared_geometry.material_places(made, 0), [three, two])
        self.assertEqual(shared_geometry.places_by_material(made, (0, 5)),
                         {0: [three, two], 5: []})
        self.assertEqual(gl_exploded._copy_numbers(made.shared_runs, [4, 4, 9, 9]), [4, 4, 4, 9, 9])
        self.assertEqual(gl_exploded._copy_numbers(made.shared_runs, [4, 4, 9, 9], {0: [4, 7, 9]}),
                         [4, 7, 9, 9, 9])

    def test_a_single_figure_with_one_place_is_not_drawn_at_the_origin(self):
        made = model([shared_geometry.Run(0, 4, 0, 0, places(1))])
        self.assertIn(0, shared_geometry.material_shifts(made))
        self.assertEqual(shared_geometry.material_shifts(
            model([shared_geometry.Run(0, 4, 0, 0)])), {})

    def test_the_camera_sees_all_places(self):
        made = model([shared_geometry.Run(0, 4, 0, 0, places(6))])
        points = shared_geometry.copies_bounds(made, [[IDENTITY]])
        self.assertEqual((min(p[0] for p in points), max(p[0] for p in points)), (0.0, 6.0))


    def test_the_exploded_view_measures_a_figure_at_all_its_places(self):
        made = model([shared_geometry.Run(0, 4, 0, 0, places(6))])
        box = model_parts._Posed(made, [IDENTITY]).box((0, 4, None))
        self.assertEqual((box.low[0], box.high[0]), (0.0, 6.0))


class EqualFiguresTests(unittest.TestCase):
    KEYS = [package_glb.instance_key("man.rdm", f"stand_{n}.cfg", (), ()) for n in range(3)]
    PEOPLE = [("man.rdm", f"stand_{n}.cfg", IDENTITY, (), ()) for n in range(3)]

    def parsed(self, *payloads):
        return {key: ({"materials": [{"extras": {"annoRda": {
            "cfgPath": key[1], "multiDyeColors": [[number] * 3], "multiDyeColumns": [[[1] * 3]],
        }}}]}, (payload,)) for number, (key, payload) in enumerate(zip(self.KEYS, payloads))}

    def test_the_same_person_of_two_stands_is_kept_once(self):
        found = package_glb._same_figures(
            self.parsed(b"a", b"a", b"b"), self.PEOPLE, {1: b"x", 2: b"y", 3: b"z"}, None)
        self.assertEqual(found, {self.KEYS[1]: self.KEYS[0]})

    def test_only_what_is_drawn_at_places_is_looked_at(self):
        parsed = self.parsed(b"a", b"a", b"a")
        self.assertEqual(package_glb._same_figures(parsed, self.PEOPLE, None, None), {})
        self.assertEqual(package_glb._same_figures(parsed, self.PEOPLE, {1: b"x"}, None), {})


class Audience117Tests(unittest.TestCase):
    ASSET = """<Asset><Stands>
      <Item><CfgPools>
        <Item><MinBuildingRank>1</MinBuildingRank><CfgFiles><Item>
          <FilePath>data/a/few.cfg</FilePath></Item></CfgFiles></Item>
        <Item><MinBuildingRank>4</MinBuildingRank><CfgFiles><Item>
          <FilePath>data/a/Full.cfg</FilePath></Item></CfgFiles></Item>
      </CfgPools><DummyPlacements>
        <Item><DummyName>seat_1</DummyName></Item><Item><DummyName>gone</DummyName></Item>
      </DummyPlacements></Item></Stands></Asset>"""
    IFO = """<Info><Dummy><Position><xf>1.5</xf><yf>0</yf><zf>-2</zf></Position>
      <Rotation><xf>0</xf><yf>0</yf><zf>0</zf><wf>1</wf></Rotation>
      <Extents><xf>1</xf><yf>1</yf><zf>1</zf></Extents><Name>seat_1</Name></Dummy></Info>"""

    def test_the_full_house_is_the_pool_of_the_highest_rank(self):
        found = audience_117.stands(ET.fromstring(self.ASSET))
        seated, missing = audience_117.full_house(self.IFO, found)
        (cfg, block, dummy), = seated
        self.assertEqual((cfg, dummy, missing), ("data/a/full.cfg", "seat_1", ["gone"]))
        self.assertEqual(package_glb.orient_matrix(block)[12:15], [1.5, 0.0, -2.0])

    def test_other_assets_have_no_stands(self):
        self.assertEqual(audience_117.stands(ET.fromstring("<Asset><Values/></Asset>")), ())

    def test_places_are_read_per_model_entry_and_odd_colours_are_counted(self):
        tree = [("Config", [("Models", [
            ("Config", [("EntityTransforms", row(1, 0, 0) * 2),
                        ("EntityColors", b"\x80\x80\x80\xff\x10\x80\x80\xff")]),
            ("Config", [("ConfigType", b"")])])])]
        with mock.patch.object(audience_117.filedb_tree, "parse", return_value=tree):
            self.assertEqual(audience_117.places(b"x"), ([row(1, 0, 0) * 2, b""], 1))


if __name__ == "__main__":
    unittest.main()
