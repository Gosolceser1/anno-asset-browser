"""The owner CFG of a lone RDM can live outside the mesh's folder tree."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser  # noqa: E402

MESH = "data/base/graphics/roman/buildings/public/sanctuary/rdm/sanctuary_temple_01.rdm"
KIT = "data/base/graphics/library/modular_level_kits/caeso_island/sanctuary_temple_01.cfg"
NAMESAKE = "data/base/graphics/other/sanctuary_temple_01.cfg"


class FakeBrowser:
    _owner_cfg_for_rdm = browser.AssetBrowser._owner_cfg_for_rdm
    _owner_cfg_for_rdm_uncached = browser.AssetBrowser._owner_cfg_for_rdm_uncached
    _owner_cfg_by_name = browser.AssetBrowser._owner_cfg_by_name
    _cfgs_named = browser.AssetBrowser._cfgs_named
    _cfgs_under = browser.AssetBrowser._cfgs_under
    _keys_under = browser.AssetBrowser._keys_under
    _folder_keys = browser.AssetBrowser._folder_keys
    _owner_cfg_by_reference = browser.AssetBrowser._owner_cfg_by_reference
    _cfg_reference_index = browser.AssetBrowser._cfg_reference_index

    def __init__(self, texts):
        self.texts = texts
        self.entries = {key: ("archive", key) for key in texts}
        self.entries[MESH] = ("archive", MESH)

    def _read_entry(self, key):
        return self.texts[key]


class OwnerCfgByNameTests(unittest.TestCase):
    def test_finds_a_level_kit_cfg_that_names_the_full_mesh_path(self):
        fake = FakeBrowser({
            NAMESAKE: "<FileName>data/other/sanctuary_temple_01.fbx</FileName>",
            KIT: "<FileName>" + MESH.replace(".rdm", ".fbx") + "</FileName>",
            "shared/" + KIT: "<FileName>" + MESH.replace(".rdm", ".fbx") + "</FileName>",
        })
        self.assertEqual(fake._owner_cfg_for_rdm(MESH), KIT)

    def test_a_namesake_that_names_another_mesh_is_not_the_owner(self):
        fake = FakeBrowser({NAMESAKE: "<FileName>data/other/sanctuary_temple_01.fbx</FileName>"})
        self.assertEqual(fake._owner_cfg_for_rdm(MESH), "")

    def test_a_differently_named_cfg_that_names_the_mesh_is_found(self):
        well = "data/dlc03/graphics/egypt/buildings/production/pasture/camels/rdm/well_water_02.rdm"
        props = "data/dlc03/graphics/library/props/building/well/well_egypt_01.cfg"
        fake = FakeBrowser({props: "<FileName>" + well.replace(".rdm", "_lod1.rdm") + "</FileName>"})
        fake.entries[well] = ("archive", well)
        self.assertEqual(fake._owner_cfg_for_rdm(well), props)

    def test_shared_animation_clips_get_no_reference_owner(self):
        clip = "data/base/graphics/library/animations/lean/work/work_slice_meat_01.rdm"
        unit = "data/base/graphics/celtic/units/wreck_guy_01.cfg"
        fake = FakeBrowser({unit: "<FileName>" + clip + "</FileName>"})
        fake.entries[clip] = ("archive", clip)
        self.assertEqual(fake._owner_cfg_for_rdm(clip), "")


if __name__ == "__main__":
    unittest.main()
