"""The random number a placed model takes its colours and lit windows from."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import model_random  # noqa: E402

COLUMNS = [[[column / 10.0] * 3] for column in range(5)]


def merged(*materials):
    """One mesh with every material, placed three times."""
    return {"materials": [{"extras": {"annoRda": dict(info)}} for info in materials],
            "meshes": [{"primitives": [{"material": index, "attributes": {"POSITION": 7}}
                                       for index in range(len(materials))]}],
            "nodes": [{"children": [1]}, {"mesh": 0}, {"children": [3]}, {"mesh": 0},
                      {"children": [5]}, {"mesh": 0}]}


def shown(document, node, name):
    primitive = document["meshes"][document["nodes"][node]["mesh"]]["primitives"][0]
    return document["materials"][primitive["material"]]["extras"]["annoRda"].get(name)


class ChoiceTest(unittest.TestCase):
    def test_each_placed_model_takes_its_own_column(self):
        document = merged({"multiDyeColumns": COLUMNS})
        copies = model_random.choose_placed(document, [(0, 1), (2, 7), (4, 3)])
        self.assertEqual([shown(document, node, "multiDyeColors") for node in (1, 3, 5)],
                         [COLUMNS[1], COLUMNS[2], COLUMNS[3]])
        self.assertEqual(copies, 2)
        self.assertEqual({mesh["primitives"][0]["attributes"]["POSITION"]
                          for mesh in document["meshes"]}, {7})

    def test_equal_choices_share_one_material(self):
        document = merged({"multiDyeColumns": COLUMNS})
        self.assertEqual(model_random.choose_placed(document, [(0, 1), (2, 6), (4, 1)]), 0)
        self.assertEqual(shown(document, 5, "multiDyeColors"), COLUMNS[1])

    def test_lit_windows_take_one_of_three_groups(self):
        document = merged({"nightGlowTexture": 4})
        model_random.choose_placed(document, [(0, 0), (2, 5), (4, 7)])
        self.assertEqual([shown(document, node, "nightGlowChannel") for node in (1, 3, 5)],
                         [0, 2, 1])

    def test_other_materials_stay_shared(self):
        document = merged({"parallax": 1})
        self.assertEqual(model_random.choose_placed(document, [(0, 0), (2, 5), (4, 7)]), 0)
        self.assertEqual(len(document["meshes"]), 1)

    def test_no_number_chooses_nothing(self):
        document = merged({"multiDyeColumns": COLUMNS})
        model_random.choose_placed(document, [(0, None)])
        self.assertIsNone(shown(document, 1, "multiDyeColors"))

    def test_a_rebuilt_object_keeps_its_numbers(self):
        rows = [[(f"a_lod{level}.rdm", "b.cfg", None, None, ())] * 40 for level in (0, 0, 2)]
        with mock.patch.object(model_random, "count", return_value=8):
            first, again, coarse = (
                model_random.for_instances("117", "x.cfg", row) for row in rows)
        self.assertEqual(again, first)
        self.assertEqual(coarse, first)
        self.assertGreater(len(set(first.values())), 1)


class PeopleTest(unittest.TestCase):
    def test_a_person_keeps_its_number_whoever_else_is_there(self):
        row = [("a_lod0.rdm", "b.cfg", None, None, ())] * 3
        with mock.patch.object(model_random, "count", return_value=2 ** 32):
            everybody = model_random.for_instances(
                "117", "p.cfg", row, people={1: (0, 0, 0), 2: (0, 0, 1), 3: (0, 1, 0)})
            fewer = model_random.for_instances(
                "117", "p.cfg", row[1:], people={1: (0, 0, 1), 2: (0, 1, 0)})
        self.assertEqual([fewer[1], fewer[2]], [everybody[2], everybody[3]])


class LoneModelTest(unittest.TestCase):
    def test_a_mesh_on_its_own_keeps_its_number(self):
        with mock.patch.object(model_random, "count", return_value=2 ** 32):
            first = model_random.for_model("117", "X.cfg", "a_lod0.rdm")
            self.assertEqual(model_random.for_model("117", "x.cfg", "A_lod3.rdm"), first)
            self.assertNotEqual(model_random.for_model("117", "x.cfg", "b_lod0.rdm"), first)


class PropVariationTest(unittest.TestCase):
    def setUp(self):
        self.rolls = model_random.PropVariations("x.cfg")
        if not self.rolls._percent:
            self.skipTest("needs the installed Anno 1800")

    def picked(self, number, probability, props):
        with mock.patch.object(model_random, "scrambled", return_value=number):
            return self.rolls.pick("a.cfg", probability, props)

    def test_one_number_decides_whether_and_which(self):
        self.assertEqual(self.picked(1234529, 30, 11), 1234529 % 11)
        self.assertIsNone(self.picked(1234530, 30, 11))
        self.assertIsNone(self.picked(0, 0, 11))

    def test_a_container_without_a_probability_takes_the_games_default(self):
        self.assertEqual(self.picked(99, None, 7), 99 % 7)

    def test_a_person_rolls_the_same_whoever_else_is_there(self):
        def rolled(person):
            self.rolls.person = person
            return [self.rolls.pick("hat.cfg", 80, 50) for _container in range(9)]

        rolled((0, 1, 0))
        second = rolled((0, 1, 1))
        self.rolls.restart()
        self.assertEqual(rolled((0, 1, 1)), second)

    def test_containers_roll_apart_and_a_rebuild_keeps_them(self):
        first = [self.rolls.pick("a.cfg", 50, 9) for _container in range(60)]
        again = model_random.PropVariations("x.cfg")
        self.assertEqual([again.pick("a.cfg", 50, 9) for _container in range(60)], first)
        self.assertGreater(len(set(first)), 2)


class EngineTest(unittest.TestCase):
    def test_each_game_has_its_own_count(self):
        for game, wanted in (("1800", 3), ("117", 8)):
            with self.subTest(game=game):
                found = model_random.count(game)
                if found is None:
                    self.skipTest(f"needs the installed Anno {game}")
                self.assertEqual(found, wanted)


if __name__ == "__main__":
    unittest.main()
