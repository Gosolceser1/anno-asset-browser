"""The package walk counts diffuse textures the game does not ship.

1800 aqua_farm_module_colony01_01: the walkway material names a test_data/
texture that is not in the game, and the game samples zeros there. The status bar used to say "0 missing".
"""
import os
import sys
import unittest
from unittest.mock import patch

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

CFG = "data/a/farm.cfg"
TEXT = """<Config><Models><Config><ConfigType>MODEL</ConfigType>
<FileName>data/a/field.rdm</FileName>
<Materials>
<Config><ConfigType>MATERIAL</ConfigType><Name>wood</Name><DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>
<cModelDiffTex>data/a/maps/wood_diff.psd</cModelDiffTex></Config>
<Config><ConfigType>MATERIAL</ConfigType><Name>dark</Name><DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>
<cModelDiffTex>test_data/dummy/diff_1024.psd</cModelDiffTex></Config>
<Config><ConfigType>MATERIAL</ConfigType><Name>water</Name><DIFFUSE_ENABLED>0</DIFFUSE_ENABLED>
<cModelDiffTex>data/a/maps/not_shipped_either.png</cModelDiffTex></Config>
</Materials></Config></Models></Config>"""
SHIPPED = {"data/a/field.rdm", "data/a/maps/wood_diff_0.dds"}


class UnshippedTextureTests(unittest.TestCase):
    def _walk(self):
        import anno_asset_browser as browser_module
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {path: ("x.rda", object()) for path in SHIPPED}
        browser._read_entry = lambda path: TEXT if path == CFG else ""

        def pick(target, ext, with_confidence=False):
            stem = target.rsplit(".", 1)[0]
            found = next((p for p in (target, stem + "_0.dds") if p in SHIPPED), "")
            return (found, "") if with_confidence else found
        browser._pick_ref = pick
        browser._dep_reports = {}
        browser._sequence_choice = None
        with patch.object(browser_module, "_dbg"):
            browser._collect_cfg_package_nodes(CFG)
        return browser

    def test_only_the_enabled_unshipped_diffuse_is_counted(self):
        browser = self._walk()
        self.assertEqual(browser._last_dep_counts["missing_textures"], 1)
        rows = [row for row in browser._last_dep_trace if row[0] == "texture"]
        self.assertEqual([row[1] for row in rows], ["test_data/dummy/diff_1024.psd"])
        self.assertIn("material 'dark'", rows[0][3])
        self.assertIn("zeros", rows[0][3])
        # Meshes are still all found: the mesh count is unchanged.
        self.assertEqual(browser._last_dep_counts["missing"], 0)

    def test_a_ground_plane_without_its_picture_is_not_drawn(self):
        # 117 granite_blocks: its ground was a white sheet.
        plane = ("<Config><ConfigType>DECAL</ConfigType><Materials><Config>"
                 "<ConfigType>MATERIAL</ConfigType><ShaderID>1</ShaderID>"
                 "<DIFFUSE_ENABLED>1</DIFFUSE_ENABLED><cModelDiffTex>{}</cModelDiffTex>"
                 "</Config></Materials><Type>Terrain</Type><Extents.x>2</Extents.x>"
                 "<Extents.y>1</Extents.y><Extents.z>2</Extents.z></Config>")
        for picture, planes in (("data/a/maps/wood_diff.psd", 1),
                                ("data/a/maps/ground_diff.psd", 0)):
            text = TEXT.replace("</Models>", "</Models><Decals>" + plane.format(picture)
                                + "</Decals>")
            with patch(__name__ + ".TEXT", text):
                browser = self._walk()
            self.assertEqual(len(browser._package_decal_specs), planes)
            self.assertEqual(browser._last_dep_counts["missing_textures"], 2 - planes)


if __name__ == "__main__":
    unittest.main()
