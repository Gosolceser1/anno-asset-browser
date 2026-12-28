"""An asset lists every variation CFG, also those filed under another asset.

1800 Tropical Forest (GUID 103125) has 10 variation CFGs; 9 are shared with
Small Palm Tree, Palm Tree and Philodendron. The list filed each shared CFG
under the first asset naming it, so the forest showed only its bare grass
variation 0.
"""
import os
import sys
import unittest
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as ab

BASE = "data/graphics/buildings/ornamental/park/"
FOREST_0 = BASE + "park_1x1_01.cfg"
SHARED_16 = BASE + "park_1x1_16.cfg"


def _record(guid, name, variation):
    return {"guid": guid, "name": name, "template": "OrnamentalBuilding",
            "variation": variation}


INDEX = {
    FOREST_0: [_record("103125", "park_1x1_tropicalforest", 0)],
    SHARED_16: [_record("102817", "park_1x1_smallpalmtree", 0),
                _record("103125", "park_1x1_tropicalforest", 1)],
}


class SharedVariationTests(unittest.TestCase):
    def test_forest_gains_its_shared_variation(self):
        self.assertEqual(ab.shared_variation_cfgs(INDEX, FOREST_0, [FOREST_0]),
                         [(1, SHARED_16)])

    def test_palm_tree_lists_nothing_extra(self):
        # Small Palm Tree's record is its own variation 0; it owns no other CFG.
        self.assertEqual(ab.shared_variation_cfgs(INDEX, SHARED_16, [SHARED_16]), [])

    def test_a_117_copy_gains_the_rows_of_its_source(self):
        copy = FOREST_0.replace("data/", "shared/", 1)
        self.assertEqual(ab.shared_variation_cfgs(INDEX, copy, [copy], "117"), [(1, SHARED_16)])
        listed = [copy, SHARED_16.replace("data/", "shared/", 1)]
        self.assertEqual(ab.shared_variation_cfgs(INDEX, copy, listed, "117"), [])
        self.assertEqual(ab.shared_variation_cfgs(INDEX, copy, [copy], "1800"), [])

    def test_alias_row_opens_and_extracts_the_real_cfg(self):
        alias = ab.variation_alias(FOREST_0, SHARED_16)
        self.assertEqual(ab.alias_target(alias), SHARED_16)
        self.assertEqual(ab.alias_target(SHARED_16), SHARED_16)

        browser = object.__new__(ab.AssetBrowser)
        browser.paths = [FOREST_0, alias, SHARED_16]
        browser._group_leads = [FOREST_0, SHARED_16]
        browser._group_members = {FOREST_0.lower(): [FOREST_0, alias],
                                  SHARED_16.lower(): [SHARED_16]}
        browser._member_of = {alias.lower(): FOREST_0.lower()}
        browser._variation_aliases = {alias.lower(): 1}
        browser._game_identity = {
            SHARED_16.lower(): ("", "OrnamentalBuilding", "park_1x1_smallpalmtree",
                                "Small Palm Tree", "Ornamental Building", 0)}
        browser.app = SimpleNamespace(game="1800")
        self.assertEqual(browser._path_at(1), SHARED_16)
        self.assertEqual(browser._listed_files(), [FOREST_0, SHARED_16])
        row = browser._format_list_row(alias)
        self.assertTrue(row.startswith("   ↳ "), row)
        self.assertIn("variation 1", row)
        self.assertIn("also Small Palm Tree", row)
        # The palm tree's own row is still its lead row, not a member.
        self.assertNotIn("↳", browser._format_list_row(SHARED_16))


if __name__ == "__main__":
    unittest.main()
