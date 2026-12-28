import os
import struct
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module


def rdm_with_names(*names):
    header = bytearray(struct.pack(
        "<10I", 0, 0, 0, len(names), 0, 0, 0, 0, 0, 40))
    header[0:3] = b"RDM"
    tail = bytearray()
    for name in names:
        raw = name.encode("ascii")
        tail += struct.pack("<II", len(raw), 1) + raw + b"\x00" * 56
    return bytes(header + tail)


class RdmMaterialNameTests(unittest.TestCase):
    def test_short_material_names_are_parsed_in_slot_order(self):
        data = rdm_with_names("Wall", "Roof", "Props", "Wood")

        names = browser_module.AssetBrowser._rdm_material_names(data)

        self.assertEqual(names, ["Wall", "Roof", "Props", "Wood"])

    def test_non_rdm_and_short_input_returns_no_names(self):
        self.assertEqual(
            browser_module.AssetBrowser._rdm_material_names(b""), [])
        self.assertEqual(
            browser_module.AssetBrowser._rdm_material_names(b"GLB" + b"\0" * 80), [])

    def test_local_diffuses_keep_material_slots_and_match_names(self):
        root = "data/base/graphics/celtic/buildings/production/marsh/aurochs"
        rdm = root + "/rdm/auroch_farm_v2.rdm"
        entries = {
            rdm: ("a.rda", object()),
            root + "/maps/wall_diff_0.dds": object(),
            root + "/maps/roof_diff_0.dds": object(),
            root + "/maps/t_marsh_auroch01_props_diff_0.dds": object(),
            "data/base/graphics/roman/buildings/production/field/wheat/maps/props_diff_0.dds":
                object(),
            "data/base/graphics/celtic/other/maps/wood_diff_0.dds": object(),
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = entries

        resolved = browser._local_material_diffuses(
            rdm, ["Wall", "Roof", "Props", "Wood"])

        self.assertEqual(resolved, [
            root + "/maps/wall_diff_0.dds",
            root + "/maps/roof_diff_0.dds",
            root + "/maps/t_marsh_auroch01_props_diff_0.dds",
            "",
        ])

    def test_name_diffuses_use_only_rdm_material_records_and_local_tree(self):
        root = "data/base/graphics/celtic/buildings/production/marsh/aurochs"
        rdm = root + "/rdm/auroch_farm_v2.rdm"
        data = rdm_with_names("Wall", "Props")
        entries = {
            rdm: ("a.rda", object()),
            root + "/maps/wall_diff_0.dds": object(),
            root + "/maps/props_diff_0.dds": object(),
            "data/base/graphics/roman/buildings/production/field/wheat/maps/props_diff_0.dds":
                object(),
        }
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = entries
        browser._read_bytes = lambda _archive, _entry: data

        resolved = browser._diffuses_by_material_name(rdm)

        self.assertEqual(resolved, [
            root + "/maps/wall_diff_0.dds",
            root + "/maps/props_diff_0.dds",
        ])


class CfgReferenceTests(unittest.TestCase):
    def test_reference_requires_the_actual_model_name(self):
        cfg = (
            "<Config><ConfigType>MODEL</ConfigType>"
            "<FileName>data/base/other/rdm/other_model_lod0.rdm</FileName></Config>"
        )
        self.assertFalse(
            browser_module.AssetBrowser._cfg_mentions_rdm(
                "data/base/other/other.cfg", cfg,
                "data/base/other/rdm/target_model_lod0.rdm"))
        self.assertTrue(
            browser_module.AssetBrowser._cfg_mentions_rdm(
                "data/base/other/other.cfg", cfg,
                "data/base/other/rdm/other_model_lod0.rdm"))

    def test_other_lod_of_the_same_model_counts_as_mention(self):
        cfg = (
            "<Config><ConfigType>MODEL</ConfigType>"
            "<FileName>data/base/other/rdm/target_model_lod1.rdm</FileName></Config>"
        )
        self.assertTrue(
            browser_module.AssetBrowser._cfg_mentions_rdm(
                "data/base/other/other.cfg", cfg,
                "data/base/other/rdm/target_model_lod0.rdm"))

    def test_fbx_companion_counts_as_reference(self):
        cfg = "<FileName>data/base/other/rdm/target_model.fbx</FileName>"
        self.assertTrue(
            browser_module.AssetBrowser._cfg_mentions_rdm(
                "data/base/other/other.cfg", cfg,
                "data/base/other/rdm/target_model_lod0.rdm"))


if __name__ == "__main__":
    unittest.main()
