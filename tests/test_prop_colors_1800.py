"""Anno 1800's props take one of the colours their .prp lists."""
import sys
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import cfg_text  # noqa: E402
import engine_runtime  # noqa: E402
import game_lighting  # noqa: E402
import plant_wind_1800  # noqa: E402
import prop_colors_1800 as props  # noqa: E402
import shader_sources  # noqa: E402

UNPACK = """
	color.r = ((packed >> 16) & 0xff) / 127.5;	// Note
	color.g = ((packed >>  8) & 0xff) / 127.5;
	color.b = ((packed >>  0) & 0xff) / 127.5;
"""


def prop(colors):
    return ET.fromstring(cfg_text.expand_anno_xml_closers(
        f"<Prop><Type>Plant</>\n<Colors>{colors}</>\n</>"))


class Exe:
    """What the instructions of Anno1800.exe hold."""
    def immediate(self, address, form, size, name):
        return {0x141D82CAC: 0x88888889, 0x141D82CC0: 3, 0x141D8367E: 0xFC}[address]

    def rip_float(self, address, form, name):
        return {0x141D834CD: 255.0, 0x141D835E0: 0.5}[address]


def installed(reader):
    return mock.patch.multiple(engine_runtime, open_reader=lambda *_: reader,
                               installed_root=lambda *_: "")


def shaders():
    constant = shader_sources.source_number
    return (mock.patch.object(shader_sources, "source_number",
                              lambda game, path, pattern, name: constant(
                                  game, path, pattern, name, read=lambda _path: UNPACK)),
            mock.patch.object(game_lighting, "gamma_value", lambda game: 2.2))


class PaletteTest(unittest.TestCase):
    def test_the_file_lists_its_colours(self):
        self.assertEqual(props.palette(prop(
            "<Count>2</>\n<Color0.r>0.5</>\n<Color0.g>0.25</>\n<Color0.b>1.0</>\n"
            "<Color1.g>0.75</>\n<Color7.r>0.1</>")), ((0.5, 0.25, 1.0), (1.0, 0.75, 1.0)))

    def test_most_props_have_none(self):
        self.assertEqual(props.palette(prop("<Count>0</>")), ())
        self.assertEqual(props.palette(ET.fromstring("<Prop/>")), ())


class NumbersTest(unittest.TestCase):
    def test_a_prop_gets_one_of_fifteen_numbers(self):
        with installed(Exe()):
            self.assertEqual(props.numbers(), 15)
        # 0x141d82c70 as it is compiled keeps the remainder of the division.
        for roll in range(0x8000):
            self.assertEqual((roll // 15 + roll) & 0xF, roll % 15)

    def test_the_shader_gets_the_packed_colour(self):
        source, gamma = shaders()
        with installed(Exe()), source, gamma:
            (red, green, blue), = props.shader_colors([(1.0, 0.6, 1.0)])
        self.assertAlmostEqual(red, (128 / 127.5) ** 2.2)
        self.assertAlmostEqual(green, (77 / 127.5) ** 2.2)
        self.assertAlmostEqual(blue, (128 / 127.5) ** 2.2)
        with installed(Exe()), source, gamma:
            (_red, _green, blue), = props.shader_colors([(1.0, 0.6, 0.6)])
        self.assertAlmostEqual(blue, (76 / 127.5) ** 2.2)      # 77 without its last bits

    def test_an_unreadable_game_leaves_the_texture_as_it_is(self):
        reader = mock.Mock()
        reader.immediate.return_value = reader.rip_float.return_value = None
        source, gamma = shaders()
        material, info = {}, {}
        with installed(reader), source, gamma:
            self.assertIsNone(props.numbers())
            props.note(material, info, [(0.5, 0.5, 0.5)])
            self.assertEqual(props.for_instances("1800", "a.cfg", [("a.rdm", "a.cfg")]), {})
        self.assertNotIn("propColors", info)


class ChoiceTest(unittest.TestCase):
    def document(self):
        info = {}
        material = {"extras": {"annoRda": info},
                    "pbrMetallicRoughness": {"baseColorFactor": [0.5, 1.0, 1.0, 0.8]}}
        with mock.patch.object(props, "shader_colors",
                               return_value=[(0.2, 0.4, 0.6), (0.4, 0.5, 0.1)]):
            props.note(material, info, [(0, 0, 0)] * 2)
        return {"materials": [material],
                "meshes": [{"primitives": [{"material": 0}]}],
                "nodes": [{"mesh": 0}, {"mesh": 0}, {"mesh": 0}]}

    def factor(self, document, node):
        primitive, = document["meshes"][document["nodes"][node]["mesh"]]["primitives"]
        return document["materials"][primitive["material"]]["pbrMetallicRoughness"][
            "baseColorFactor"]

    def test_each_placed_prop_takes_its_own_colour(self):
        document = self.document()
        self.assertEqual(props.choose_placed(document, [(0, 4), (1, 7), (2, 14)]), 1)
        self.assertEqual([self.factor(document, node) for node in range(3)],
                         [[0.1, 0.4, 0.6, 0.8], [0.2, 0.5, 0.1, 0.8], [0.1, 0.4, 0.6, 0.8]])

    def test_a_prop_shown_on_its_own_can_be_placed_after(self):
        document = self.document()
        with installed(Exe()):
            props.choose(document["materials"], "a.prp", "a.rdm")
        props.choose_placed(document, [(0, 1), (1, 1), (2, 1)])
        self.assertEqual(self.factor(document, 0), [0.2, 0.5, 0.1, 0.8])

    def test_anno_117_props_take_no_number(self):
        with installed(Exe()):
            self.assertEqual(props.for_instances("117", "a.cfg", [("a.rdm", "a.cfg")]), {})
            self.assertEqual(len(props.for_instances("1800", "a.cfg", [("a.rdm", "a.cfg")])), 1)


class GrassTest(unittest.TestCase):
    def leaf_masks(self, effect):
        model = type("Model", (), {"mirror_x": False})()
        plant_wind_1800.note_triangles(
            model, settings={"effect": effect, "colorBoost": 0.0}, triangle_start=0,
            corners=(0, 1, 2), positions=[(0, 0, 0)] * 3, attributes=[(0.0, 0, 0, 0)] * 3,
            matrix=[1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])
        floats, = model.plant_wind.values()
        return floats[3]

    def test_grass_is_coloured_whole_and_a_trunk_is_not(self):
        self.assertEqual((self.leaf_masks("grass"), self.leaf_masks("plant")), (1.0, 0.0))


if __name__ == "__main__":
    unittest.main()
