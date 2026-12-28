"""117 shared/ copies and LOD4 maps fold into their asset's list row."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser  # noqa: E402

KIT = "data/base/graphics/library/modular_level_kits/"


class AssetListFoldingTests(unittest.TestCase):
    def test_shared_copy_and_lod4_maps_join_the_data_cfg(self):
        files = sorted([
            KIT + "caeso_island/sanctuary_temple_01.cfg",
            KIT + "caeso_island/maps/lod4/pbr_sanctuary_temple_01_lod4_diff_0.dds",
            KIT + "caeso_island/rdm/sanctuary_temple_01_lod4.rdm",
            "shared/" + KIT[len("data/"):] + "caeso_island/sanctuary_temple_01.cfg",
        ])
        leads, members = browser.group_asset_paths(files)
        self.assertEqual(leads, [KIT + "caeso_island/sanctuary_temple_01.cfg"])
        self.assertEqual(len(members[leads[0].lower()]), 4)

    def test_same_named_kit_cfgs_are_labelled_by_island(self):
        paths = [KIT + "caeso_island/sanctuary_temple_01.cfg",
                 KIT + "diana_island/sanctuary_temple_01.cfg"]
        labels = browser.clash_labels(paths)
        self.assertEqual([labels[p] for p in paths], ["Caeso island", "Diana island"])
        row = browser.format_asset_list_row(paths[0], game="117", label=labels[paths[0]])
        self.assertEqual(row.lower().count("caeso island"), 1, row)

    def test_a_lone_shared_twin_gets_no_label(self):
        paths = [KIT + "caeso_island/sanctuary_temple_01.cfg",
                 "shared/base/graphics/library/modular_level_kits/caeso_island/sanctuary_temple_01.cfg"]
        self.assertEqual(browser.clash_labels(paths), {})


if __name__ == "__main__":
    unittest.main()
