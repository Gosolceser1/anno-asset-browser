"""A lone prop mesh preview takes its materials from the .prp that names it.

User report (1800 agriculture silo decal detail): the RDM has no owning CFG,
so the preview showed its grass cards as opaque earth-textured spikes.
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module  # noqa: E402

FOLDER = "data/dlc10/graphics/buildings/production/silo"
RDM = f"{FOLDER}/rdm/silo_decal_detail01_lod0.rdm"
PRP = f"{FOLDER}/silo_decal_detail01.prp"
OTHER = f"{FOLDER}/silo_fence.prp"
GRASS = "data/graphics/props/grass/grass_diff_0.dds"


def _browser(files, assets):
    browser = object.__new__(browser_module.AssetBrowser)
    browser.archive.replace({path: ("a.rda", path) for path in files}, {}, {})
    browser._read_bytes = lambda archive, entry: files[entry]
    calls = []

    def prop_assets(prp):
        calls.append(prp)
        return assets.get(prp, [])
    browser._prop_assets = prop_assets
    return browser, calls


class OwnerPropForRdmTests(unittest.TestCase):
    def test_finds_the_prop_that_names_the_mesh(self):
        files = {
            RDM: b"",
            OTHER: b"<Prop><MeshFileName>fence.rdm</MeshFileName></Prop>",
            PRP: f"<Prop><MeshFileName>{RDM}</MeshFileName></Prop>".encode(),
        }
        record = {"prop_type": "Decal Detail", "alpha_cutoff": 0.153}
        browser, calls = _browser(files, {PRP: [(RDM, [GRASS], [record])]})
        found = browser._owner_prop_for_rdm(RDM)
        self.assertEqual(found, (PRP, [GRASS], [record]))
        self.assertEqual(calls, [PRP])  # the fence prop is skipped without decoding

    def test_binary_prop_names_in_utf16_are_found(self):
        files = {RDM: b"", PRP: b"\x00\x01" + RDM.rsplit("/", 1)[1].encode("utf-16-le")}
        browser, _calls = _browser(files, {PRP: [(RDM, [], [])]})
        self.assertEqual(browser._owner_prop_for_rdm(RDM)[0], PRP)

    def test_a_prop_in_another_tree_and_another_lod_is_found(self):
        prp = "data/graphics/props/silo_fence.prp"
        files = {RDM: b"", prp: f"<MeshFileName>{RDM}</MeshFileName>".encode()}
        browser, _calls = _browser(files, {prp: [(RDM, [GRASS], [{}])]})
        browser._read_entry = lambda path: files[path].decode()
        self.assertEqual(browser._owner_prop_for_rdm(RDM)[0], prp)
        self.assertEqual(browser._owner_prop_for_rdm(RDM.replace("lod0", "lod2"))[0], prp)

    def test_no_owner_is_none_and_cached(self):
        files = {RDM: b"", OTHER: b"<Prop><MeshFileName>fence.rdm</MeshFileName></Prop>"}
        browser, _calls = _browser(files, {})
        self.assertIsNone(browser._owner_prop_for_rdm(RDM))
        browser._read_bytes = None  # a second lookup must come from the cache
        self.assertIsNone(browser._owner_prop_for_rdm(RDM))


if __name__ == "__main__":
    unittest.main()
