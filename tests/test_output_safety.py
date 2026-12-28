import os
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract


class OutputSafetyTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = self.temp.name
        self.game = os.path.join(self.root, "game")
        os.makedirs(self.game)

    def test_allows_output_outside_install(self):
        output = os.path.join(self.root, "extracted")
        result = anno_rda_extract.ensure_output_outside_install(output, self.game)

        self.assertEqual(os.path.normcase(result), os.path.normcase(os.path.abspath(output)))

    def test_rejects_output_inside_install(self):
        output = os.path.join(self.game, "extracted")

        with self.assertRaises(anno_rda_extract.ExtractError):
            anno_rda_extract.ensure_output_outside_install(output, self.game)

    def test_rejects_output_that_contains_install(self):
        with self.assertRaises(anno_rda_extract.ExtractError):
            anno_rda_extract.ensure_output_outside_install(self.root, self.game)

    def test_safe_join_rejects_traversal_and_absolute_paths(self):
        with self.assertRaises(anno_rda_extract.Corrupt):
            anno_rda_extract.safe_join(os.path.join(self.root, "output"), "../game/file")

        with self.assertRaises(anno_rda_extract.Corrupt):
            anno_rda_extract.safe_join(os.path.join(self.root, "output"), self.game)

    def test_partial_output_cleanup_failure_is_reported_with_target_path(self):
        target = os.path.join(self.root, "partial.bin")
        with open(target, "wb") as fh:
            fh.write(b"partial")
        extractor = object.__new__(anno_rda_extract.Extractor)

        with mock.patch.object(
                anno_rda_extract.os, "remove",
                side_effect=PermissionError("file is locked")):
            detail = extractor._drop_partial(target, existed=False)

        self.assertIn(target, detail)
        self.assertIn("file is locked", detail)
        self.assertTrue(os.path.isfile(target))

    def test_partial_cleanup_never_removes_an_existing_target(self):
        target = os.path.join(self.root, "existing.bin")
        with open(target, "wb") as fh:
            fh.write(b"original")
        extractor = object.__new__(anno_rda_extract.Extractor)

        detail = extractor._drop_partial(target, existed=True)

        self.assertEqual(detail, "")
        with open(target, "rb") as fh:
            self.assertEqual(fh.read(), b"original")

    def _extractor(self, dry_run=False):
        extractor = object.__new__(anno_rda_extract.Extractor)
        extractor.read_only_root = self.game
        extractor.dry_run = dry_run
        extractor._real_folders = {}
        return extractor

    def test_each_output_folder_is_followed_once(self):
        folder = os.path.join(self.root, "out")
        os.makedirs(folder)
        for dry_run in (False, True):
            extractor = self._extractor(dry_run)
            extractor._outside_install(os.path.join(folder, "first.cfg"))
            with mock.patch.object(anno_rda_extract, "ensure_output_outside_install",
                                   side_effect=AssertionError("followed again")):
                result = extractor._outside_install(os.path.join(folder, "second.cfg"))
            self.assertEqual(
                os.path.normcase(result),
                os.path.normcase(os.path.join(os.path.realpath(folder), "second.cfg")))

    def test_files_in_the_install_are_refused_every_time(self):
        extractor = self._extractor()
        for name in ("one.cfg", "two.cfg"):
            with self.assertRaises(anno_rda_extract.ExtractError):
                extractor._outside_install(os.path.join(self.game, name))

    def test_folder_holding_the_install_is_never_remembered(self):
        extractor = self._extractor()
        extractor._outside_install(os.path.join(self.root, "file.cfg"))
        with self.assertRaises(anno_rda_extract.ExtractError):
            extractor._outside_install(self.game)

    def test_link_into_the_install_is_refused_in_a_known_folder(self):
        folder = os.path.join(self.root, "out")
        os.makedirs(folder)
        extractor = self._extractor()
        extractor._outside_install(os.path.join(folder, "first.cfg"))
        link = os.path.join(folder, "link.cfg")
        inside = os.path.join(self.game, "original.cfg")
        with mock.patch.object(anno_rda_extract.os.path, "islink",
                               side_effect=lambda path: path == link), \
                mock.patch.object(anno_rda_extract.os.path, "realpath",
                                  side_effect=lambda path: inside if path == link else path):
            with self.assertRaises(anno_rda_extract.ExtractError):
                extractor._outside_install(link)


if __name__ == "__main__":
    unittest.main()
