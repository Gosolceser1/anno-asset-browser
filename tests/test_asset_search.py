"""Assets search: GUIDs, spelling variants, relevance, whole assets by name."""
import os
import re
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser as browser_module  # noqa: E402
import asset_search  # noqa: E402

FOUNTAIN = "data/graphics/buildings/ornamental/seasonpass/s02_fountain_elephant_2x3_01.cfg"


class GuidTests(unittest.TestCase):
    def test_guid_query_accepts_plain_and_prefixed_numbers(self):
        self.assertEqual(asset_search.guid_query("118239"), "118239")
        self.assertEqual(asset_search.guid_query(" GUID: 118239 "), "118239")
        self.assertEqual(asset_search.guid_query("01"), "")  # too short: a LOD/variant number
        self.assertEqual(asset_search.guid_query("2x3"), "")

    def test_every_guid_of_a_cfg_finds_it_and_117_cfgs_also_under_shared(self):
        index = {FOUNTAIN: [{"guid": "118239"}, {"guid": "118240"}]}
        paths = asset_search.guid_paths(index)
        self.assertEqual(paths["118239"], [FOUNTAIN, "shared/" + FOUNTAIN[5:]])
        self.assertIn(FOUNTAIN, paths["118240"])


class SpellingTests(unittest.TestCase):
    def test_british_and_american_spellings_match_each_other(self):
        theater = browser_module.asset_query_matcher("stage theater", "1800")
        self.assertTrue(theater("data/cdlc16/graphics/stage_theatre/stage_theatre.cfg"))
        theatre = browser_module.asset_query_matcher("theatre", "1800")
        self.assertTrue(theatre("data/x/movie_theater_01.cfg"))

    def test_plain_words_still_need_every_token(self):
        matcher = browser_module.asset_query_matcher("silo corn", "1800")
        self.assertFalse(matcher("data/x/silo_grain.cfg"))


class RelevanceTests(unittest.TestCase):
    def test_exact_name_beats_phrase_beats_scattered_words(self):
        query = "3rd party 02 ship"
        exact = "data/graphics/buildings/3rd_party/3rd_party_02_ship/3rd_party_02_ship.cfg"
        scattered = "data/dlc01/3rd_party_06_shipwrecks/02/3rd_party_03_shipwreck.cfg"
        self.assertEqual(asset_search.relevance(query, exact), asset_search.EXACT)
        self.assertEqual(asset_search.relevance(query, scattered), asset_search.TOKENS)
        self.assertEqual(asset_search.relevance("fountain elephant", FOUNTAIN),
                         asset_search.PHRASE)

    def test_in_game_name_counts_with_either_spelling(self):
        ident = ("", "OrnamentalBuilding", "CDLC16 Stage Theater", "Stage Theater", "", 1)
        self.assertEqual(asset_search.relevance(
            "stage theatre", "data/cdlc16/x/stage_theatre.cfg", ident), asset_search.EXACT)


class NamedAssetExpansionTests(unittest.TestCase):
    def test_name_match_brings_the_assets_meshes_and_maps_but_not_neighbours(self):
        folder = "data/cdlc16/graphics/buildings/ornaments/stage_theatre/"
        paths = [folder + "stage_theatre.cfg", folder + "rdm/stage_theatre_lod0.rdm",
                 folder + "maps/stage_theatre_diff_0.dds", folder + "stage_theatre.ifo",
                 folder + "other_prop.cfg", "data/graphics/x/stage_theatre_lod0.rdm"]
        winner = {path: ("data30.rda", types.SimpleNamespace(path=path)) for path in paths}
        rows = [(paths[0], "data30.rda", winner[paths[0]][1])]
        extra = browser_module.AssetBrowser._files_of_named_assets(
            {paths[0]}, rows, winner, "", set(), False, re.compile("x^"))
        self.assertEqual(sorted(entry.path for _k, _a, entry in extra),
                         sorted(paths[1:4]))

    def test_type_filter_still_applies_to_the_added_files(self):
        folder = "data/x/tree/"
        paths = [folder + "tree.cfg", folder + "rdm/tree_lod0.rdm", folder + "maps/tree_diff.dds"]
        winner = {path: ("a.rda", types.SimpleNamespace(path=path)) for path in paths}
        extra = browser_module.AssetBrowser._files_of_named_assets(
            {paths[0]}, [], winner, "", {"rdm"}, False, re.compile("x^"))
        self.assertEqual([entry.path for _k, _a, entry in extra], [paths[1]])


class _Var:
    def __init__(self, value):
        self.value = value

    def get(self):
        return self.value


class SearchAsYouTypeTests(unittest.TestCase):
    def browser(self, query):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.search_var = _Var(query)
        browser.loaded = True
        browser.scheduled = []
        browser.filtered = 0
        browser.after = lambda delay, callback: browser.scheduled.append((delay, callback)) or "id"
        browser.after_cancel = lambda _id: None
        browser._filter_loaded = lambda: setattr(browser, "filtered", browser.filtered + 1)
        return browser

    def test_typing_waits_for_a_pause_and_ignores_arrow_keys(self):
        browser = self.browser("silo")
        browser._search_typed(types.SimpleNamespace(keysym="Down"))
        self.assertEqual(browser.scheduled, [])
        browser._search_typed(types.SimpleNamespace(keysym="o"))
        self.assertEqual(browser.scheduled[0][0], browser_module.SEARCH_TYPING_DELAY_MS)

    def test_settled_search_runs_once_per_new_query(self):
        browser = self.browser("Silo")
        browser._search_settled()
        self.assertEqual(browser.filtered, 1)
        browser._last_filter_query = "silo"  # what _filter_loaded records
        browser._search_settled()
        self.assertEqual(browser.filtered, 1)

    def test_nothing_runs_before_the_index_is_loaded(self):
        browser = self.browser("silo")
        browser.loaded = False
        browser._search_settled()
        self.assertEqual(browser.filtered, 0)


if __name__ == "__main__":
    unittest.main()
