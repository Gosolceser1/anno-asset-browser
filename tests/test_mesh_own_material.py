"""A mesh no .cfg and no .prp names takes its textures from its own file.

User report (1800 rose field meshes production_colony02_24_field_01/02): drawn
as plain white cards, although the .rdm itself names the texture.
"""
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module  # noqa: E402
import mesh_own_material as own  # noqa: E402
import rdm_mesh  # noqa: E402

MESH = "data/dlc06/field/rdm/field_01_lod0.rdm"
RAW = "data/graphics/props/maps/veg_diff.psd"
DDS = "data/graphics/props/maps/veg_diff_0.dds"
CARD, RIGID = ("card layout",), ("rigid layout",)


def rdm(textures, layout=CARD):
    return rdm_mesh.Rdm(
        meshes=[rdm_mesh.RdmMesh(name="", positions=[], format=layout)],
        materials=[f"slot {i}" for i in range(len(textures))],
        skeleton=None, skinned=False, textures=textures)


def record(cutoff, texture=RAW):
    return {"diffuse_requested": texture, "alpha_cutoff": cutoff}


class FindTests(unittest.TestCase):
    def setUp(self):
        self.layouts = {"a.rdm": RIGID, "b.rdm": CARD}
        self.props = {
            "data/dlc06/field/near.prp": [("a.rdm", (), [record(0.5)])],
            "data/other/far.prp": [("b.rdm", (), [record(0.9, "else.psd"), record(0.3)])],
        }
        self.shipped = own.Shipped(
            entries=dict.fromkeys([*self.layouts, *self.props, DDS]),
            read=lambda path: path, resolve=lambda raw: DDS if raw == RAW else "",
            prop_assets=self.props.get, cfg_records=lambda cfg, mesh: [],
            pick_mesh=lambda name: name)
        patcher = mock.patch.object(
            own.rdm_mesh, "parse", lambda path: rdm([], self.layouts[path]))
        patcher.start()
        self.addCleanup(patcher.stop)

    def find(self, textures, users=None, **kw):
        return own.find(MESH, rdm(textures, **kw),
                        {RAW[:-4]: list(self.props)} if users is None else users, self.shipped)

    def test_material_with_the_same_vertex_layout_wins_over_a_nearer_one(self):
        found = self.find([RAW])
        self.assertEqual(found.donors, ["data/other/far.prp"])
        self.assertEqual(found.records[0]["alpha_cutoff"], 0.3)
        self.assertEqual((found.diffuses, found.records[0]["diffuse"]), ([DDS], DDS))
        self.assertIn("far.prp", found.note)

    def test_nearest_material_when_no_layout_matches(self):
        found = self.find([RAW], layout=("unknown",))
        self.assertEqual(found.donors, ["data/dlc06/field/near.prp"])

    def test_texture_alone_when_no_shipped_material_uses_it(self):
        found = self.find([RAW], users={})
        self.assertEqual((found.diffuses, found.donors), ([DDS], [""]))
        self.assertIn("no shipped material", found.note)

    def test_slot_without_texture_keeps_its_place_and_a_whole_record(self):
        found = self.find(["", RAW])
        self.assertEqual(found.diffuses, ["", DDS])
        self.assertIn("shader", found.records[0])

    def test_a_texture_spelled_another_way_finds_the_same_material(self):
        self.shipped = own.Shipped(**{**vars(self.shipped), "resolve": lambda raw: DDS})
        self.assertEqual(self.find(["s:/artist/veg_diff.tga"]).donors, ["data/other/far.prp"])

    def test_nothing_shipped_is_none(self):
        self.assertIsNone(self.find(["d:/artist/checker.jpg", ""]))

    def test_texture_users_reads_props_and_models_but_not_shared_twins(self):
        files = {
            "a.prp": b"<cPropDiffuseTex>Data\\X_diff.psd</>",
            "b.cfg": b"<cModelDiffTex> data/x_diff.psd </cModelDiffTex>",
            "shared/b.cfg": b"<cModelDiffTex>data/x_diff.psd</cModelDiffTex>",
            "c.xml": b"<cModelDiffTex>data/x_diff.psd</cModelDiffTex>",
        }
        self.assertEqual(own.texture_users(files, files.get),
                         {"data/x_diff": ["a.prp", "b.cfg"]})


class LoneMeshTests(unittest.TestCase):
    def browser(self, cfg_text):
        files = {MESH: b"", "data/dlc06/field/field.cfg": cfg_text, DDS: b""}
        browser = object.__new__(browser_module.AssetBrowser)
        browser.archive.replace({path: ("a.rda", path) for path in files}, {}, {})
        browser._read_bytes = lambda _archive, entry: files[entry]
        browser._read_entry = lambda path: files[path].decode()
        return browser

    def test_a_cfg_that_names_the_mesh_dresses_it(self):
        browser = self.browser(
            b"<FileName>data/dlc06/field/rdm/field_01.fbx</FileName>")
        self.assertIsNone(browser._lone_mesh_materials(MESH, rdm([RAW])))

    def test_a_cfg_that_only_shares_the_folder_does_not(self):
        browser = self.browser(
            b"<FileName>data/dlc06/field/rdm/field_01_decal.rdm</FileName>")
        found = browser._lone_mesh_materials(MESH, rdm([RAW]), "data/dlc06/field/field.cfg")
        self.assertEqual(found[1], [DDS])

    def test_moved_texture_is_found_only_when_its_name_is_unique(self):
        browser = self.browser(b"")
        resolve = browser._shipped_materials().resolve
        self.assertEqual(resolve("s:/artist/veg_diff.tga"), DDS)
        browser.archive.replace(
            {path: ("a.rda", path) for path in (DDS, "data/elsewhere/veg_diff_0.dds")}, {}, {})
        self.assertEqual(browser._shipped_materials().resolve("s:/artist/veg_diff.tga"), "")


if __name__ == "__main__":
    unittest.main()
