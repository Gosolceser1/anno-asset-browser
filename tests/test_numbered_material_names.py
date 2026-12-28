"""Max-style copy names (Roof3, Wood2) still find their folder's diffuse maps."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser  # noqa: E402

FOLDER = "data/base/graphics/celtic/buildings/production/marsh/aurochs/"


class FakeBrowser:
    _local_material_diffuses = browser.AssetBrowser._local_material_diffuses
    _numbered_material_diffuse = staticmethod(browser.AssetBrowser._numbered_material_diffuse)
    _keys_under = browser.AssetBrowser._keys_under
    _folder_keys = browser.AssetBrowser._folder_keys

    def __init__(self, keys):
        self.entries = {key: ("archive", key) for key in keys}


class NumberedMaterialNameTests(unittest.TestCase):
    def test_copy_suffix_falls_back_to_the_plain_name(self):
        fake = FakeBrowser([FOLDER + "maps/roof_diff_0.dds", FOLDER + "maps/wood_diff_0.dds",
                            FOLDER + "maps/wall_diff_0.dds"])
        got = fake._local_material_diffuses(
            FOLDER + "rdm/celtic_auroch_ranch_module_01.rdm",
            ["Material #729", "Roof3", "Wall2", "Wood3"])
        self.assertEqual(got, ["", FOLDER + "maps/roof_diff_0.dds",
                               FOLDER + "maps/wall_diff_0.dds", FOLDER + "maps/wood_diff_0.dds"])

    def test_an_exact_name_still_wins(self):
        fake = FakeBrowser([FOLDER + "maps/roof_diff_0.dds", FOLDER + "maps/roof3_diff_0.dds"])
        got = fake._local_material_diffuses(FOLDER + "rdm/x.rdm", ["Roof3"])
        self.assertEqual(got, [FOLDER + "maps/roof3_diff_0.dds"])


if __name__ == "__main__":
    unittest.main()
