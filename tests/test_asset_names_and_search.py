import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser

CANAL = "data/cdlc05/graphics/buildings/ornamental/canal/rdm/"


class SearchMatchesShownNames(unittest.TestCase):
    def matches(self, query, path, game="1800"):
        return browser.asset_query_matcher(query, game)(path.lower())

    def test_display_spellings_find_the_file(self):
        path = CANAL + "irrigation_channel_3way_bassin_02_lod3.rdm"
        for query in ("3way bassin [LOD3]", "Irrigation channel 3way bassin 02",
                      "CDLC 5", "ornamental / canal", "bassin 3way",
                      "graphics/buildings", "canal*bassin*", "*.rdm"):
            self.assertTrue(self.matches(query, path), query)
        self.assertFalse(self.matches("short bassin", path))

    def test_windows_style_pasted_path(self):
        path = "data/base/graphics/roman/units/ships/modules/ship_hull_slots_03.cfg"
        query = r"data\base\graphics\roman\units\ships\modules\ship_hull_slots_03.cfg"
        self.assertIn("\\", query)
        self.assertTrue(self.matches(query, path, "117"))

    def test_joined_words_answer_to_display_spelling(self):
        self.assertTrue(self.matches("third-party", "data/3rdparty/x.cfg"))
        self.assertTrue(self.matches("pirate outpost", "data/x/pirateoutpost_01.cfg", "117"))

    def test_empty_query_matches_everything(self):
        self.assertIsNone(browser.asset_query_matcher("  ", "1800"))


class ListRowsFitTheirWidth(unittest.TestCase):
    def test_sibling_rows_stay_distinct_when_narrow(self):
        names = ["irrigation_channel_3way_bassin_02_lod3.rdm",
                 "irrigation_channel_short_bassin_01_lod1.rdm",
                 "irrigation_channel_short_bassin_02_lod1.rdm"]
        rows = [browser.format_asset_list_row(CANAL + n, game="1800", max_chars=30)[:30]
                for n in names]
        self.assertEqual(len(set(rows)), 3, rows)
        self.assertIn("[LOD3]", rows[0])

    def test_raw_paths_keep_the_filename_end(self):
        row = browser.format_asset_list_row(
            CANAL + "irrigation_channel_3way_bassin_02_lod3.rdm", raw=True, max_chars=30)
        self.assertEqual(len(row), 30)
        self.assertTrue(row.startswith("…"))
        self.assertTrue(row.endswith("bassin_02_lod3.rdm"))

    def test_lod_followed_by_role_word(self):
        name = browser.format_asset_display_name(
            CANAL + "irrigation_channel_3way_01_lod0_cutout.rdm", game="1800")
        self.assertEqual(name, "Irrigation channel 3way 01 cutout")


class FolderNamedAssets(unittest.TestCase):
    def test_parts_join_the_cfg_their_folder_is_named_after(self):
        base = "data/base/graphics/celtic/buildings/institution/institution_01/"
        leads, members = browser.group_asset_paths(sorted([
            base + "institution_01.cfg", base + "institution_01.ifo",
            base + "rdm/institution_01_main_lod0.rdm",
            base + "rdm/institution_01_platform_lod0.rdm",
            base + "maps/groundplane_diff_0.dds"]))
        self.assertEqual(leads, [base + "institution_01.cfg"])
        self.assertEqual(len(members[leads[0].lower()]), 5)


class ShipHullGrouping(unittest.TestCase):
    BASE = "data/base/graphics/roman/units/ships/modules/"
    DLC = "data/dlc03/graphics/egypt/units/ships/ship_01/"

    def test_physics_mesh_joins_its_cfg(self):
        leads, members = browser.group_asset_paths(sorted([
            self.BASE + "ship_hull_slots_03.cfg", self.BASE + "ship_hull_slots_03.ifo",
            self.BASE + "physics/rdm/ship_hull_slots_03.rdm",
            self.BASE + "physics/rdm/ship_hull_slots_03_lod1.rdm",
            self.DLC + "ship_hull_slots_03.cfg", self.DLC + "ship_hull_slots_03.ifo"]))
        self.assertEqual(len(leads), 2)
        base = next(lead for lead in leads if lead.startswith(self.BASE))
        self.assertEqual(len(members[base.lower()]), 4)

    def test_same_name_in_two_folders_reads_differently(self):
        paths = [folder + "ship_hull_slots_03.cfg" for folder in (self.BASE, self.DLC)]
        labels = browser.clash_labels(paths)
        self.assertEqual([labels[p.lower()] for p in paths], ["Base", "DLC 3"])
        rows = [browser.format_asset_list_row(p, game="117", max_chars=34,
                                              label=labels[p.lower()])[:34] for p in paths]
        self.assertTrue(rows[0].startswith("CFG  Base · Ship hull"), rows)
        self.assertTrue(rows[1].startswith("CFG  DLC 3 · Ship hull"), rows)
        self.assertEqual(browser.clash_labels([paths[0]]), {})


if __name__ == "__main__":
    unittest.main()


from types import SimpleNamespace


class _FakeListbox:
    def __init__(self):
        self.rows = []
        self.selected = ()

    def delete(self, *_):
        self.rows = []

    def insert(self, _where, *rows):
        self.rows.extend(rows)

    def curselection(self):
        return self.selected

    def selection_clear(self, *_):
        self.selected = ()

    def selection_set(self, index):
        self.selected = (index,)

    def index(self, _which):
        return 0

    def activate(self, *_):
        pass

    def see(self, *_):
        pass

    def yview(self):
        return (0.0, 1.0)

    def yview_moveto(self, *_):
        pass

    def configure(self, **_):
        pass


FILES = sorted([
    CANAL.replace("rdm/", "") + "irrigation_channel_3way_01.cfg",
    CANAL.replace("rdm/", "") + "irrigation_channel_3way_01.ifo",
    CANAL + "irrigation_channel_3way_01_lod0.rdm",
    CANAL + "irrigation_channel_3way_01_lod1.rdm",
    CANAL + "irrigation_channel_3way_01_lod0_cutout.rdm",
    CANAL + "irrigation_channel_3way_bassin_02_lod0.rdm",
    CANAL + "irrigation_channel_3way_bassin_02_lod1.rdm",
    CANAL.replace("rdm/", "") + "maps/irrigation_channel_3way_01_diff_0.dds",
])


class AssetGrouping(unittest.TestCase):
    def test_lods_cutout_cfg_ifo_and_maps_form_one_asset(self):
        leads, members = browser.group_asset_paths(FILES)
        self.assertEqual(len(leads), 2)
        self.assertTrue(leads[0].endswith("irrigation_channel_3way_01.cfg"))
        self.assertEqual(len(members[leads[0].lower()]), 6)
        self.assertEqual(browser.asset_group_summary(members[leads[0].lower()]),
                         "CFG RDM×3 IFO DDS")
        self.assertTrue(leads[1].endswith("bassin_02_lod0.rdm"))

    def make(self):
        b = object.__new__(browser.AssetBrowser)
        b.listbox = _FakeListbox()
        b.group_assets_var = SimpleNamespace(get=lambda: True)
        b.raw_paths_var = SimpleNamespace(get=lambda: False)
        b.app = SimpleNamespace(game="1800")
        b._populate_gen = 0
        b._expanded_groups = set()
        b.count_label = mock.Mock()
        b.status_var = mock.Mock()
        b.more_button = mock.Mock()
        b.after = lambda *_a, **_k: None
        rows = [(f.lower(), "data.rda", SimpleNamespace(path=f)) for f in FILES]
        b._populate(rows, len(rows))
        b.listbox.rows = [b._format_list_row(p) for p in b.paths]
        return b

    def test_collapsed_row_extracts_every_file(self):
        b = self.make()
        self.assertEqual(len(b.paths), 2)
        self.assertTrue(b.listbox.rows[0].startswith("▸ CFG"))
        self.assertIn("(6)", b.listbox.rows[0])
        b.listbox.selected = (0,)
        self.assertEqual(len(b._selection()), 6)

    def test_expand_shows_members_and_selects_single_files(self):
        b = self.make()
        lead = b.paths[0].lower()
        self.assertTrue(b._toggle_group(lead))
        self.assertEqual(len(b.paths), 7)
        rows = [b._format_list_row(p) for p in b.paths]
        self.assertTrue(rows[0].startswith("▾"))
        self.assertTrue(all(r.startswith("   ↳") for r in rows[1:6]))
        b.listbox.selected = (2,)
        self.assertEqual(b._selection(), [b.paths[2]])
        b.listbox.selected = (0,)
        self.assertEqual(b._selection(), [b.paths[0]])
        self.assertTrue(b._toggle_group(lead))
        self.assertEqual(len(b.paths), 2)

    def test_grouping_off_is_the_flat_list(self):
        b = self.make()
        b.group_assets_var = SimpleNamespace(get=lambda: False)
        b._regroup()
        self.assertEqual(len(b.paths), len(FILES))
        self.assertEqual(b._group_members, {})


class PathQueryIsExactTests(unittest.TestCase):
    def test_full_path_does_not_match_sibling_cultures(self):
        from anno_asset_browser import asset_query_matcher
        m = asset_query_matcher(
            "roman" + chr(92) + "buildings/production/construction/timber" + chr(92) + "construction_timber.cfg")
        base = "data/base/graphics/"
        self.assertTrue(m(base + "roman/buildings/production/construction/timber/construction_timber.cfg"))
        self.assertTrue(m("shared/base/graphics/roman/buildings/production/construction/timber/construction_timber.cfg"))
        self.assertFalse(m(base + "roman_celtic/buildings/production/construction/timber/construction_timber.cfg"))
        self.assertFalse(m("data/dlc03/graphics/roman_egypt/buildings/production/construction/timber/construction_timber.cfg"))
        self.assertFalse(m(base + "roman/buildings/production/construction/timber/celtic_production_bridge.cfg"))


class GameTemplateIdentityTests(unittest.TestCase):
    TEMPLATES = b"""<Templates><Group><Name>Objects</Name><Group><Name>Buildings</Name>
      <Group><Name>Factories</Name><Template><Name>Production</Name></Template></Group>
    </Group></Group><Group><Name>Editor</Name><Template><Name>Prop</Name></Template></Group>
    </Templates>"""

    def test_categories_follow_group_nesting(self):
        from anno_asset_browser import template_categories_from_xml
        cats = template_categories_from_xml(self.TEMPLATES)
        self.assertEqual(cats["Production"], "Objects / Buildings / Factories")
        self.assertEqual(cats["Prop"], "Editor")

    def test_identity_covers_shared_copy_and_labels(self):
        from anno_asset_browser import (game_identity_map, game_identity_label,
                                        template_categories_from_xml)
        cats = template_categories_from_xml(self.TEMPLATES)
        cfg = "data/base/graphics/roman_celtic/buildings/production/construction/timber/construction_timber.cfg"
        ident = game_identity_map(
            {cfg: [{"template": "Production",
                    "name": "Production Construction Roman Celtic Timber"}]}, cats)
        self.assertEqual(ident[cfg][0], "Objects / Buildings / Factories")
        self.assertIn("shared/" + cfg[5:], ident)
        self.assertEqual(game_identity_label(ident[cfg]),
                         "Production Construction Roman Celtic Timber · Production")

    def test_in_game_text_names_the_row(self):
        from anno_asset_browser import (game_identity_map, game_identity_label,
                                        game_texts_from_xml, template_categories_from_xml)
        texts = game_texts_from_xml(
            b"<TextExport><Texts><Text><LineId>-1</LineId><Text>Sawmill</Text></Text>"
            b"<Text><LineId>-2</LineId><Text>Refinery</Text></Text></Texts></TextExport>")
        cfg = "data/base/graphics/roman/buildings/production/construction/timber/construction_timber.cfg"
        ident = game_identity_map(
            {cfg: [{"template": "Production", "name": "Production Construction Roman Timber",
                    "text_id": "-1", "category_id": "-2", "guid": "3089"}]},
            template_categories_from_xml(self.TEMPLATES), texts)
        self.assertEqual(game_identity_label(ident[cfg]), "Sawmill · Refinery")

    def test_1800_texts_are_keyed_by_guid(self):
        # 1800's texts_english.xml has <GUID> where 117 has <LineId>; reading
        # only LineId left every 1800 row without its in-game name.
        from anno_asset_browser import game_identity_map, game_texts_from_xml
        texts = game_texts_from_xml(
            b"<TextExport><Texts><Text>\r\n<GUID>24921</GUID>\r\n<Text>Tree-Top</Text></Text>"
            b"<Text><LineId>-5</LineId><Text>Roman</Text></Text></Texts></TextExport>")
        self.assertEqual(texts, {"24921": "Tree-Top", "-5": "Roman"})
        cfg = "data/cdlc12/graphics/buildings/ornamental/elevated_path/elevated_path_end_v01.cfg"
        ident = game_identity_map(
            {cfg: [{"template": "OrnamentalBuilding", "name": "CDLC12 Elevated Path System",
                    "guid": "24921"}]}, {}, texts)
        self.assertEqual(ident[cfg][3], "Tree-Top")

    def test_search_finds_cfg_by_game_name(self):
        from anno_asset_browser import asset_query_matcher
        low = "data/base/graphics/roman_celtic/buildings/production/construction/timber/construction_timber.cfg"
        text = low + " objects / buildings / factories production production construction roman celtic timber"
        m = asset_query_matcher("celtic timber factories")
        self.assertFalse(m(low))
        self.assertTrue(m(text))


class CollapsibleSectionTests(unittest.TestCase):
    def _browser(self):
        from anno_asset_browser import AssetBrowser
        b = AssetBrowser.__new__(AssetBrowser)
        b._game_identity = {
            "a/sawmill.cfg": ("", "Production", "", "Sawmill", "Refinery", 0),
            "a/farm.cfg": ("", "Farm", "", "Barley Farm", "Arable Farm", 0),
        }
        b._expanded_groups = set()
        b._group_members = {}
        return b

    def test_unnamed_files_come_after_named_matches(self):
        b = self._browser()
        b._game_identity["a/oak.cfg"] = ("", "Prop", "", "Oak Tree", "Trees", 2)
        b.search_var = mock.Mock(get=lambda: "tree")
        self.assertEqual(b._rank_leads(["a/tree.rdm", "a/oak.cfg"], b._game_identity),
                         ["a/oak.cfg", "a/tree.rdm"])
        b.search_var = mock.Mock(get=lambda: "tree 02")
        self.assertEqual(b._rank_leads(["a/oak.cfg", "a/tree_02.rdm"], b._game_identity),
                         ["a/tree_02.rdm", "a/oak.cfg"])

    def test_collapsed_sections_show_only_headers(self):
        from anno_asset_browser import LIST_HEADER_PREFIX
        b = self._browser()
        leads = ["a/farm.cfg", "a/sawmill.cfg", "a/x.dds"]
        b._collapsed_sections = {"Arable Farm", "Refinery", "Other files"}
        view = b._grouped_view(leads)
        self.assertEqual(len(view), 3)
        self.assertTrue(all(p.startswith(LIST_HEADER_PREFIX) for p in view))
        self.assertEqual(sum(len(v) for v in b._sections.values()), 3)
        b._collapsed_sections = {"Other files"}
        view = b._grouped_view(leads)
        self.assertIn("a/farm.cfg", view)
        self.assertNotIn("a/x.dds", view)
        self.assertTrue(b._format_list_row(view[0]).startswith("▾ Arable Farm"))


class SharedCfgGuidLookupTests(unittest.TestCase):
    def test_shared_cfg_finds_data_registry_entry(self):
        from anno_asset_browser import AssetBrowser
        b = AssetBrowser.__new__(AssetBrowser)
        b._game_id = lambda: "117"
        rec = {"guid": "1", "name": "Usekh"}
        b._asset_guid_index_for_game = lambda **_kw: (
            {"data/dlc03/x/fashion.cfg": [rec]}, "ready", "assets.xml", "config.rda")
        found, status, *_ = b._asset_guid_metadata_for_cfgs(["shared/dlc03/x/fashion.cfg"])
        self.assertEqual(status, "ready")
        self.assertEqual(found["shared/dlc03/x/fashion.cfg"], [rec])
