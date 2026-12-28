import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser


class OwnerCfgTests(unittest.TestCase):
    def _browser(self, texts):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.entries = {path.lower(): ("a.rda", object()) for path in texts}
        browser._read_entry = lambda path: texts.get(path.lower(), "")
        return browser

    def test_direct_reference_finds_the_cfg(self):
        rdm = "data/graphics/buildings/example/rdm/thing_lod0.rdm"
        cfg = "data/graphics/buildings/example/thing.cfg"
        browser = self._browser({
            cfg: f"<FileName>{rdm}</FileName>",
        })
        self.assertEqual(browser._owner_cfg_for_rdm(rdm), cfg)

    def test_single_cfg_in_the_asset_folder_is_the_fallback(self):
        rdm = "data/graphics/buildings/example/rdm/thing_lod0.rdm"
        cfg = "data/graphics/buildings/example/thing.cfg"
        browser = self._browser({cfg: "<Config/>"})
        self.assertEqual(browser._owner_cfg_for_rdm(rdm), cfg)


if __name__ == "__main__":
    unittest.main()
