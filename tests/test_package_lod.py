import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

from anno_asset_browser import AssetBrowser


def _browser(paths, choice=None):
    browser = object.__new__(AssetBrowser)
    browser.entries = {path.lower(): ("a.rda", None) for path in paths}
    browser._package_lod_choice = choice
    return browser


class LodVariantTests(unittest.TestCase):
    def test_exact_level_and_nearest_fallback(self):
        browser = _browser([f"data/x/rdm/a_lod{n}.rdm" for n in (0, 1, 3)])
        self.assertEqual(browser._lod_variant("data/x/rdm/a_lod0.rdm", 3),
                         ("data/x/rdm/a_lod3.rdm", (0, 1, 3)))
        # lod2 is missing: 1 and 3 are equally near, the more detailed wins.
        self.assertEqual(browser._lod_variant("data/x/rdm/a_lod0.rdm", 2)[0],
                         "data/x/rdm/a_lod1.rdm")
        self.assertEqual(browser._lod_variant("data/x/rdm/a_lod0.rdm", None)[0],
                         "data/x/rdm/a_lod0.rdm")

    def test_path_without_lod_is_kept(self):
        browser = _browser(["data/x/plain.rdm"])
        self.assertEqual(browser._lod_variant("data/x/plain.rdm", 2), ("data/x/plain.rdm", ()))

    def test_apply_swaps_parts_but_not_decals(self):
        browser = _browser(["d/a_lod0.rdm", "d/a_lod2.rdm", "d/b_lod0.rdm"])
        instances = [("d/a_lod0.rdm", "o.cfg", None, (), ()),
                     ("d/b_lod0.rdm", "o.cfg", None, (), ()),
                     ("__decal__:1", "o.cfg", None, (), ())]
        result, levels = browser._apply_package_lod(instances, 2, "o.cfg")
        self.assertEqual([r[0] for r in result],
                         ["d/a_lod2.rdm", "d/b_lod0.rdm", "__decal__:1"])
        self.assertEqual(levels, (0, 2))

    def test_choice_applies_only_to_its_package(self):
        browser = _browser([], choice=("data/a.cfg", 2))
        self.assertEqual(browser._package_lod_for("DATA/A.cfg"), 2)
        self.assertIsNone(browser._package_lod_for("data/b.cfg"))


if __name__ == "__main__":
    unittest.main()
