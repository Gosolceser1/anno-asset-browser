import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser as A  # noqa: E402
import game_archive  # noqa: E402


class TriageRuleTests(unittest.TestCase):
    def test_compiled_texture_twin(self):
        twin = game_archive.is_compiled_texture_twin
        self.assertTrue(twin("data/x/maps/wall_norm.psd", "data/x/maps/wall_norm_0.dds"))
        self.assertTrue(twin("Data/X/Maps/Wall.TGA", "data/x/maps/wall_0.dds"))
        # another folder is a real guess, still flagged
        self.assertFalse(twin("data/x/maps/wall_norm.psd", "data/y/maps/wall_norm_0.dds"))
        self.assertFalse(twin("data/x/a.cfg", "data/x/a_0.dds"))

    def test_prp_types_have_shader_names(self):
        import glb_materials
        expected = {
            "simplepbr": "prop_simple_pbr.fx",
            "plant": "prop_plant.fx",
            "grass": "prop_grass.fx",
            "pebble": "prop_pebble.fx",
            "arctic": "prop_simple_pbr.fx",
            "decal": "prop_decal.fx",
            "terrain": "prop_terrain.fx",
            "decal detail": "prop_decal_detail.fx",
            "impostor": "prop_impostor.fx",
        }
        from gl_viewer import SHADER_KINDS
        for prop_type, fx in expected.items():
            name, actual_fx, path = glb_materials.prop_shader("1800", prop_type)
            self.assertEqual(actual_fx, fx)
            self.assertTrue(name.startswith("prop_") and fx.startswith("prop_"))
            self.assertIn(fx, path.lower())
            self.assertNotIn(name, SHADER_KINDS)



class FolderIndexTests(unittest.TestCase):
    def _browser(self, keys):
        browser = A.AssetBrowser.__new__(A.AssetBrowser)
        browser.entries = {key: ("a.rda", None) for key in keys}
        return browser

    def test_keys_under_matches_prefix_scan(self):
        keys = ["data/a/b/x.cfg", "data/a/c/y.cfg", "data/a/b/maps/t_diff_0.dds",
                "data/ab/z.cfg", "data/a/b/x.rdm"]
        browser = self._browser(keys)
        for root in ("data/a", "data/a/b", "data", "data/ab", "nope"):
            for suffix in (".cfg", ".dds"):
                expected = [k for k in keys if k.startswith(root + "/") and k.endswith(suffix)]
                self.assertEqual(browser._keys_under(root, suffix), expected, (root, suffix))

    def test_index_rebuilds_when_entries_change(self):
        browser = self._browser(["data/a/x.cfg"])
        self.assertEqual(browser._cfgs_under("data/a"), ["data/a/x.cfg"])
        browser.entries["data/a/y.cfg"] = ("a.rda", None)
        self.assertEqual(sorted(browser._cfgs_under("data/a")), ["data/a/x.cfg", "data/a/y.cfg"])


if __name__ == "__main__":
    unittest.main()
