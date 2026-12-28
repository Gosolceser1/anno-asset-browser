import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract


class InstallDetectionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.maindata = os.path.join(self.temp.name, "maindata")
        os.makedirs(self.maindata)

    def test_index_markers_identify_117_and_1800(self):
        marker_117 = os.path.join(self.maindata, "file_h.db")
        with open(marker_117, "wb"):
            pass
        self.assertEqual(anno_rda_extract.Install._guess_game(self.maindata), "117")

        os.remove(marker_117)
        with open(os.path.join(self.maindata, "file.db"), "wb"):
            pass
        self.assertEqual(anno_rda_extract.Install._guess_game(self.maindata), "1800")

    def test_v20_archive_identifies_2070(self):
        with open(os.path.join(self.maindata, "legacy.rda"), "wb") as fh:
            fh.write(anno_rda_extract.V20_MAGIC)

        self.assertEqual(anno_rda_extract.Install._guess_game(self.maindata), "2070")

    def test_v22_archive_requires_explicit_game_selection(self):
        with open(os.path.join(self.maindata, "modern.rda"), "wb") as fh:
            fh.write(anno_rda_extract.V22_MAGIC)

        with self.assertRaisesRegex(anno_rda_extract.ExtractError, "cannot distinguish"):
            anno_rda_extract.Install._guess_game(self.maindata)

        with self.assertRaisesRegex(anno_rda_extract.ExtractError, "cannot distinguish"):
            anno_rda_extract.Install.detect(None, self.temp.name)

    def test_explicit_game_must_match_the_game_dir(self):
        with open(os.path.join(self.maindata, "file.db"), "wb"):
            pass
        with self.assertRaisesRegex(anno_rda_extract.ExtractError,
                                    "does not match"):
            anno_rda_extract.Install.detect("117", self.temp.name)
        self.assertEqual(
            anno_rda_extract.Install.detect("1800", self.temp.name).game, "1800")

    def test_unrecognized_empty_maindata_is_not_mislabeled_as_117(self):
        with self.assertRaisesRegex(anno_rda_extract.ExtractError, "could not identify"):
            anno_rda_extract.Install._guess_game(self.maindata)


if __name__ == "__main__":
    unittest.main()
