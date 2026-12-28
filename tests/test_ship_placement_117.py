"""Anno 117: which hull place each ship module stands on (sub_142e36380)."""
import os
import sys
import unittest
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import ship_placement_117 as placement  # noqa: E402

RULES = {"": placement.Rule(0, "FrontBackAlternating"),
         "Mast": placement.Rule(4, "CenterDistributed"),
         "Rows": placement.Rule(0, "OccupyAll"),
         "Archers": placement.Rule(2, "FrontBackAlternating"),
         "Cosmetic": placement.Rule(-100, "CenterDistributed")}


def standing(takes, *modules):
    return placement.place([set(kinds.split(";")) for kinds in takes], modules, RULES)


class PlacementTests(unittest.TestCase):
    def spread(self, kind, count, places=5):
        kinds, _notes = standing([kind] * places, (kind, (), count))
        return [index for index, here in enumerate(kinds) if here]

    def test_front_and_back_take_turns(self):
        self.assertEqual([self.spread("Archers", count) for count in (1, 2, 3, 4)],
                         [[0], [0, 4], [0, 1, 4], [0, 1, 3, 4]])

    def test_the_middle_comes_first_when_centered(self):
        self.assertEqual([self.spread("Mast", count) for count in (1, 2, 3, 5)],
                         [[2], [0, 3], [0, 2, 3], [0, 1, 2, 3, 4]])
        self.assertEqual([self.spread("Mast", 1, places) for places in (1, 2, 4)], [[0], [0], [1]])

    def test_one_module_may_stand_everywhere(self):
        self.assertEqual(self.spread("Rows", 1), [0, 1, 2, 3, 4])

    def test_a_higher_priority_takes_the_place_first(self):
        kinds, _notes = standing(["Archers;Mast", "Mast"], ("Archers", (), 1), ("Mast", (), 1))
        self.assertEqual(kinds, [["Mast"], []])

    def test_cargo_shows_only_where_nothing_but_oars_stands(self):
        kinds, _notes = standing(["Mast;Cosmetic", "Rows;Cosmetic", "Rows"],
                                 ("Cosmetic", (0, 1, 2), 0), ("Mast", (0,), 0), ("Rows", (), 1))
        self.assertEqual(kinds, [["Mast"], ["Rows", "Cosmetic"], ["Rows"]])

    def test_too_many_modules_are_left_out_together(self):
        kinds, notes = standing(["Archers", "Mast"], ("Archers", (), 2))
        self.assertEqual((kinds, notes), ([[], []], ["Archers: 2 by default, room for 1"]))

    def test_the_rules_come_from_the_game_files(self):
        asset = ET.fromstring(
            "<Asset><Values><ShipModuleConfig><ModulePlacement><Mast><PlacementPriority>4"
            "</PlacementPriority><PlacementType>CenterDistributed</PlacementType></Mast><Archers>"
            "<PlacementPriority>2</PlacementPriority></Archers></ModulePlacement>"
            "</ShipModuleConfig></Values></Asset>")
        properties = ("<P><DefaultContainerValues><ShipModuleConfig><ModulePlacement><PlacementType>"
                      "OccupyAll</PlacementType></ModulePlacement></ShipModuleConfig>"
                      "</DefaultContainerValues></P>")
        found = placement.rules(placement.rules_text(asset), properties)
        self.assertEqual(found, {"": (0, "OccupyAll"), "Mast": (4, "CenterDistributed"),
                                 "Archers": (2, "OccupyAll")})
        self.assertEqual(placement.rules_text(ET.fromstring("<Asset />")), "")


if __name__ == "__main__":
    unittest.main()
