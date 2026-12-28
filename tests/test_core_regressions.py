import glob
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


class ArchivePatchClassificationTests(unittest.TestCase):
    def test_patch_archive_names(self):
        self.assertTrue(core.is_patch_archive("zz_patchfiles_300.rda"))
        self.assertTrue(core.is_patch_archive("data10.rda"))
        self.assertTrue(core.is_patch_archive(r"C:\game\maindata\DATA12.RDA"))
        self.assertFalse(core.is_patch_archive("data0.rda"))
        self.assertFalse(core.is_patch_archive("graphics_celtic.rda"))

    def test_changed_paths_include_patch_only_additions(self):
        winner = {
            "data/base/patched.bin": ("zz_patchfiles_300.rda", None),
            "data/base/normal.bin": ("graphics_data.rda", None),
            "data/base/replaced.bin": ("zz_patchfiles_300.rda", None),
        }
        first = {
            "data/base/patched.bin": "zz_patchfiles_300.rda",
            "data/base/normal.bin": "graphics_data.rda",
            "data/base/replaced.bin": "graphics_data.rda",
        }

        changed = core.changed_paths(winner, first)

        self.assertEqual(
            sorted(changed), ["data/base/patched.bin", "data/base/replaced.bin"])
        self.assertEqual(
            core.changed_paths(winner, first, ["graphics*"]), [])
        self.assertEqual(
            sorted(core.changed_paths(winner, first, ["zz_patchfiles*"])),
            ["data/base/patched.bin", "data/base/replaced.bin"])


class IndexArchiveFilterTests(unittest.TestCase):
    def test_expected_index_respects_archive_selection(self):
        class FakeIndex:
            def archive_files(self):
                return ["graphics_a.rda", "zz_patchfiles_300.rda"]

            def records(self):
                return [
                    ("data/a.bin", 0, 0, 0, 10, 10, 0, None),
                    ("data/b.bin", 1, 0, 0, 20, 20, 0, None),
                ]

        class FakeInstall:
            index = FakeIndex()

        selection = core.Selection(
            include=[], exclude=[], ext=None, skip_ext=None,
            min_size=None, max_size=None, archives=["graphics_a.rda"],
            skip_archives=[])

        expected = core.expected_index(FakeInstall(), selection, lambda _m: None)

        self.assertEqual(list(expected), ["data/a.bin"])
        self.assertEqual(expected["data/a.bin"], ("data/a.bin", 10))


class AtomicWriteTests(unittest.TestCase):
    def test_failed_copy_keeps_the_previous_file(self):
        class FailingReader:
            calls = 0

            def read_at(self, _off, _size):
                self.calls += 1
                if self.calls > 1:
                    raise core.Corrupt("simulated read failure")
                return b"xxxx"

        extractor = object.__new__(core.Extractor)
        extractor.chunk = 1024
        entry = core.Entry("data/base/file.bin", 0, 10, 10, 0, False)
        with tempfile.TemporaryDirectory() as folder:
            target = os.path.join(folder, "file.bin")
            with open(target, "wb") as fh:
                fh.write(b"GOOD")
            with self.assertRaises(core.Corrupt):
                extractor._copy_to(FailingReader(), entry, target)
            with open(target, "rb") as fh:
                self.assertEqual(fh.read(), b"GOOD")
            self.assertEqual(glob.glob(target + ".*.tmp"), [])

    def test_successful_copy_replaces_the_target(self):
        class Reader:
            def read_at(self, _off, size):
                return b"y" * size

        extractor = object.__new__(core.Extractor)
        extractor.chunk = 1024
        entry = core.Entry("data/base/file.bin", 0, 4, 4, 0, False)
        with tempfile.TemporaryDirectory() as folder:
            target = os.path.join(folder, "file.bin")
            with open(target, "wb") as fh:
                fh.write(b"OLD")
            extractor._copy_to(Reader(), entry, target)
            with open(target, "rb") as fh:
                self.assertEqual(fh.read(), b"yyyy")


class BlenderRefResolutionTests(unittest.TestCase):
    def test_metadata_path_is_not_mistaken_for_data_root(self):
        self.assertEqual(
            list(core._blender_refs("metadata/thing.rdm")), [])
        self.assertEqual(
            list(core._blender_refs("data/base/thing.rdm")),
            [("data/base/thing.rdm", "rdm")])

    def test_authoring_relative_path_keeps_the_virtual_root(self):
        self.assertEqual(
            core._resolve_blender_ref(
                "shared/base/x.cfg",
                "../../../Projects2/Anno117/data/base/graphics/x.rdm"),
            "data/base/graphics/x.rdm")

    def test_drive_absolute_path_keeps_the_virtual_root(self):
        self.assertEqual(
            core._resolve_blender_ref(
                "data/base/x.cfg",
                "D:/data/Anno117/data/base/graphics/x.rdm"),
            "data/base/graphics/x.rdm")

    def test_normal_relative_path_stays_relative_to_the_cfg(self):
        self.assertEqual(
            core._resolve_blender_ref(
                "data/base/thing/thing.cfg", "rdm/model_lod0.rdm"),
            "data/base/thing/rdm/model_lod0.rdm")


if __name__ == "__main__":
    unittest.main()
