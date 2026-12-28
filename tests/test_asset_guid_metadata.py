import os
import sys
import threading
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module


class AssetGuidMetadataTests(unittest.TestCase):
    def test_117_variation_links_guid_to_cfg_and_preserves_variation_index(self):
        cfg = "data/base/graphics/example/institution.cfg"
        xml = f"""<Assets><Asset>
          <Template>CityInstitutionBuilding_Marsh</Template>
          <Values><Standard><GUID>30769</GUID>
            <Name>Institution Roman Celtic Fire</Name></Standard>
            <Object><Variations>
              <Item><Filename>data/base/graphics/example/other.cfg</Filename></Item>
              <Item><Filename>{cfg}</Filename></Item>
            </Variations></Object>
          </Values>
        </Asset></Assets>""".encode()

        index, stats = browser_module._asset_guid_index_from_xml(
            xml, {cfg, "data/base/graphics/example/other.cfg"})

        record = index[cfg][0]
        self.assertEqual(record["guid"], "30769")
        self.assertEqual(record["name"], "Institution Roman Celtic Fire")
        self.assertEqual(record["template"], "CityInstitutionBuilding_Marsh")
        self.assertEqual(record["variation"], 1)
        self.assertTrue(record["field"].endswith("variations/item/filename"))
        self.assertEqual(stats["assets_with_guid"], 1)

    def test_1800_street_cfg_link_exposes_other_modder_ids_separately(self):
        cfg = "data/cdlc05/graphics/canal/crossing.cfg"
        xml = f"""<Assets><Asset>
          <Template>Street</Template>
          <Values><Standard><GUID>451</GUID>
            <Name>- Crossing Canal-Street</Name></Standard>
            <Street><Cfg>{cfg}</Cfg><LineID>52591</LineID>
              <PickingAsset>601933</PickingAsset></Street>
          </Values>
        </Asset></Assets>""".encode()

        index, _stats = browser_module._asset_guid_index_from_xml(xml, {cfg})

        record = index[cfg][0]
        self.assertEqual(record["guid"], "451")
        self.assertEqual(record["name"], "- Crossing Canal-Street")
        self.assertEqual(record["template"], "Street")
        self.assertIsNone(record["variation"])
        self.assertEqual(record["line_id"], "52591")
        self.assertEqual(record["picking_asset"], "601933")

    def test_unmatched_cfg_is_not_given_a_guessed_guid(self):
        cfg = "data/base/graphics/example/not_registered.cfg"
        xml = b"""<Assets><Asset><Values><Standard>
          <GUID>123456</GUID><Name>Some other object</Name>
        </Standard></Values></Asset></Assets>"""

        index, _stats = browser_module._asset_guid_index_from_xml(xml, {cfg})

        self.assertNotIn(cfg, index)

    def test_preview_summary_exposes_root_asset_identity(self):
        cfg = "data/base/graphics/example/building.cfg"
        browser = object.__new__(browser_module.AssetBrowser)
        browser.current_cfg_path = cfg
        browser._dep_reports = {
            cfg: {"instances": 2, "unique": 1, "missing": 0, "unsupported": 0},
        }
        browser._asset_guid_index = {
            cfg: [{
                "guid": "30769",
                "name": "Institution Roman Celtic Fire",
                "template": "CityInstitutionBuilding_Marsh",
                "variation": 1,
            }],
        }
        model = type("FakeModel", (), {"triangles": [object()]})()

        summary = browser._mesh_preview_summary(cfg, model, {})

        self.assertEqual(len(summary.splitlines()), 3)
        self.assertIn("Complete package", summary)
        self.assertIn("deps 2 parts / 1 unique", summary)
        self.assertIn("Asset identity", summary)
        self.assertIn("GUID 30769", summary)
        self.assertIn("Institution Roman Celtic Fire", summary)
        self.assertIn("variation 1", summary)

    def test_asset_browser_uses_game_specific_registry_and_caches_lookup(self):
        cfg = "data/base/graphics/example/building.cfg"
        registry_path = "data/base/config/export/assets.xml"
        xml = f"""<Assets><Asset><Template>Building</Template>
          <Values><Standard><GUID>456</GUID><Name>Example</Name></Standard>
            <Object><Variations><Item><Filename>{cfg}</Filename></Item></Variations></Object>
          </Values></Asset></Assets>""".encode()
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game="117")
        browser.entries = {
            registry_path: ("config.rda", object()),
            cfg: ("graphics.rda", object()),
        }
        browser._asset_cache_fingerprint = "game-fingerprint"
        browser._asset_guid_disk_cache = False
        browser._asset_guid_index = None
        browser._asset_guid_index_fingerprint = ""
        browser._asset_guid_index_status = ""
        browser._asset_guid_registry_archive = ""
        browser._asset_guid_registry_path = ""
        browser._asset_guid_lock = threading.Lock()
        browser._read_bytes = mock.Mock(return_value=xml)

        with mock.patch.object(browser_module, "_dbg"):
            index, status, path, archive = browser._asset_guid_index_for_game()
            cached, cached_status, _cached_path, _cached_archive = (
                browser._asset_guid_index_for_game())

        self.assertEqual(status, "ready")
        self.assertEqual(path, registry_path)
        self.assertEqual(archive, "config.rda")
        self.assertEqual(index[cfg][0]["guid"], "456")
        self.assertIs(cached, index)
        self.assertEqual(cached_status, "ready")
        browser._read_bytes.assert_called_once_with(
            "config.rda", browser.entries[registry_path][1])

    def test_asset_guid_details_distinguish_guid_lineid_and_pickingasset(self):
        cfg = "data/graphics/streets/crossing.cfg"
        lines = browser_module.AssetBrowser._asset_guid_text_lines(
            {cfg},
            {cfg: [{
                "guid": "451",
                "name": "- Crossing Canal-Street",
                "template": "Street",
                "line_id": "52591",
                "picking_asset": "601933",
                "field": "asset/values/street/cfg",
                "variation": None,
            }]},
            "ready",
            "data/config/export/main/asset/assets.xml",
            "data33.rda",
        )
        text = "\n".join(lines)

        self.assertIn("GUID=451", text)
        self.assertIn("LineID=52591", text)
        self.assertIn("PickingAsset=601933", text)
        self.assertIn("winner archive: data33.rda", text)
        self.assertNotIn("Variation=", text)


if __name__ == "__main__":
    unittest.main()
