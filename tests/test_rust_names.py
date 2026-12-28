"""rust/files groups the files of a list by asset as Python does."""
import random
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser  # noqa: E402
import rust_library  # noqa: E402
import rust_names  # noqa: E402

FOLDERS = ("data", "shared", "Data", "rdm", "maps", "lod4", "lod_1", "lod12", "church", "tex", "",
           "mapsold", ".x", "a.b")
STEMS = ("church", "pbr_church", "Church_lod1", "", ".", "..x", "lod2", "x-lod-3", "x_diff", "x")
ENDINGS = ("", "_lod0", "-lod_1", "_cutout", "_diff", "_diffx", "_ao", "_7", "-12", "_", "lod3",
           "_emissive", "_norm_0")
KINDS = (".cfg", ".rdm", ".RDM", ".dds", ".xml", "", ".", ".tar.fc", ".prp", ".ifo")


def _paths(chance):
    return ["/".join([*chance.choices(FOLDERS, k=chance.randrange(5)),
                      chance.choice(STEMS) + "".join(chance.choices(ENDINGS, k=3))
                      + chance.choice(KINDS)])
            for _ in range(chance.randrange(1, 60))]


@unittest.skipIf(rust_library.load("files", rust_names.VERSION) is None, "no Rust library")
class SameAnswerTests(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.dict(browser._GROUP_KEYS, clear=True)
        patch.start()
        self.addCleanup(patch.stop)

    def _python(self, paths):
        with mock.patch.object(rust_names, "groups", return_value=None):
            return browser.group_asset_paths(paths)

    def test_the_groups_and_keys_are_those_of_python(self):
        chance = random.Random(4)
        for _ in range(1500):
            paths = _paths(chance)
            browser._GROUP_KEYS.clear()
            found = browser.group_asset_paths(paths)
            self.assertEqual(browser._GROUP_KEYS,
                             {path: browser._asset_group_key(path) for path in paths})
            self.assertEqual(found, self._python(paths))
            self.assertEqual(list(found[1]), list(self._python(paths)[1]))

    def test_a_path_it_cannot_do_is_left_to_python(self):
        paths = ["data/a/häuser.cfg", "data/a/rdm/häuser_lod0.rdm"]
        self.assertIsNone(rust_names.groups(paths, ("rdm",), ("diff",), ("cfg",)))
        self.assertIsNone(rust_names.groups(["a\\b.cfg"], ("rdm",), ("diff",), ("cfg",)))
        self.assertEqual(browser.group_asset_paths(paths), self._python(paths))


class WithoutItTests(unittest.TestCase):
    def test_python_does_the_work_without_the_library(self):
        with mock.patch.object(rust_library, "load", return_value=None):
            self.assertIsNone(rust_names.groups(["a.cfg"], (), (), ()))
            self.assertEqual(browser.group_asset_paths(["x/a.cfg", "x/rdm/a_lod0.rdm"])[0],
                             ["x/a.cfg"])


if __name__ == "__main__":
    unittest.main()
