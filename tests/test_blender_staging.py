import os
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module


class BlenderStagingTests(unittest.TestCase):
    def _browser(self, texts, game="117"):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.entries = {path.lower(): ("a.rda", object()) for path in texts}
        browser.app = SimpleNamespace(game=game)
        browser.filedb = ""
        browser._basename_index = None
        browser._pick_cache = {}
        browser._pick_resolution = {}
        browser._read_bytes = lambda _archive, _entry: b""
        browser._read_entry = lambda path: texts.get(path.lower(), "")

        def read_bytes(archive, entry):
            for path, pair in browser.entries.items():
                if pair == (archive, entry):
                    return texts[path].encode("utf-8")
            return b""

        browser._read_bytes = read_bytes
        return browser

    def test_117_staging_uses_the_baked_shared_cfg(self):
        data_cfg = "data/base/graphics/celtic/buildings/example/building.cfg"
        shared_cfg = "shared/base/graphics/celtic/buildings/example/building.cfg"
        data_rdm = "data/base/graphics/celtic/buildings/example/rdm/data_only.rdm"
        shared_rdm = "shared/base/graphics/celtic/buildings/example/rdm/baked_lod0.rdm"
        texts = {
            data_cfg: (
                "<Config><ConfigType>MAIN</ConfigType><Models>"
                "<Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{data_rdm}</FileName></Config></Models></Config>"),
            shared_cfg: (
                "<Config><ConfigType>MAIN</ConfigType><Models>"
                "<Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{shared_rdm}</FileName></Config></Models></Config>"),
            data_rdm: "data",
            shared_rdm: "shared",
        }
        browser = self._browser(texts)
        with tempfile.TemporaryDirectory() as folder:
            staged_cfg, written = browser._stage_cfg_bundle_for_blender(
                data_cfg, folder, quality="high")
            self.assertTrue(staged_cfg.replace("\\", "/").endswith(
                "/shared/base/graphics/celtic/buildings/example/building.cfg"))
            self.assertGreaterEqual(written, 2)
            self.assertTrue(os.path.isfile(staged_cfg))
            staged_rdms = []
            for dirpath, _dirnames, filenames in os.walk(folder):
                for name in filenames:
                    if name.endswith(".rdm"):
                        staged_rdms.append(os.path.relpath(
                            os.path.join(dirpath, name), folder).replace("\\", "/"))
            self.assertTrue(any(path.endswith("baked_lod0.rdm") for path in staged_rdms))
            self.assertFalse(any(path.endswith("data_only.rdm") for path in staged_rdms))

    def test_1800_staging_keeps_the_requested_data_cfg(self):
        data_cfg = "data/graphics/buildings/example/building.cfg"
        data_rdm = "data/graphics/buildings/example/rdm/model_lod0.rdm"
        texts = {
            data_cfg: (
                "<Config><ConfigType>MAIN</ConfigType><Models>"
                "<Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{data_rdm}</FileName></Config></Models></Config>"),
            data_rdm: "model",
        }
        browser = self._browser(texts, game="1800")
        with tempfile.TemporaryDirectory() as folder:
            staged_cfg, written = browser._stage_cfg_bundle_for_blender(
                data_cfg, folder, quality="high")
            self.assertTrue(staged_cfg.replace("\\", "/").endswith(
                "/data/graphics/buildings/example/building.cfg"))
            self.assertGreaterEqual(written, 2)
            self.assertTrue(os.path.isfile(staged_cfg))

    def test_unresolved_reference_is_reported_in_the_bundle(self):
        root = "data/base/graphics/example/building.cfg"
        texts = {
            root: (
                "<Config><ConfigType>MAIN</ConfigType><Files>"
                "<Config><ConfigType>FILE</ConfigType>"
                "<FileName>data/base/graphics/example/absent.cfg</FileName>"
                "</Config></Files></Config>"),
        }
        browser = self._browser(texts)
        with tempfile.TemporaryDirectory() as folder:
            _staged_cfg, _written = browser._stage_cfg_bundle_for_blender(
                root, folder, quality="high")
            report = os.path.join(folder, "_staging_missing.txt")
            self.assertTrue(os.path.isfile(report))
            with open(report, encoding="utf-8") as fh:
                text = fh.read()
            self.assertIn("data/base/graphics/example/absent.cfg", text)

    def _report(self, folder):
        with open(os.path.join(folder, "_staging_missing.txt"), encoding="utf-8") as fh:
            return fh.read()

    def test_unreadable_child_cfg_is_reported_not_dropped(self):
        root = "data/base/graphics/example/building.cfg"
        child = "data/base/graphics/example/child.cfg"
        texts = {
            root: ("<Config><ConfigType>MAIN</ConfigType><Files>"
                   "<Config><ConfigType>FILE</ConfigType>"
                   f"<FileName>{child}</FileName></Config></Files></Config>"),
            child: "<Config/>",
        }
        browser = self._browser(texts)

        def read_entry(path):
            if path.lower() == child:
                raise OSError("archive entry is corrupt")
            return texts.get(path.lower(), "")

        browser._read_entry = read_entry
        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(browser_module, "_dbg_exception"),
        ):
            browser._stage_cfg_bundle_for_blender(root, folder, quality="high")
            report = self._report(folder)
        self.assertIn(child, report)
        self.assertIn("failed (read cfg to scan its references: OSError", report)

    def test_binary_prp_without_filedb_reader_is_reported(self):
        root = "data/base/graphics/example/building.cfg"
        texts = {
            root: "<Config><ConfigType>MAIN</ConfigType></Config>",
            root[:-4] + ".prp": "\x01binary filedb",
        }
        browser = self._browser(texts)
        with (
            tempfile.TemporaryDirectory() as folder,
            mock.patch.object(browser_module, "find_filedb", return_value=""),
            mock.patch.object(browser_module, "_dbg"),
        ):
            browser._stage_cfg_bundle_for_blender(root, folder, quality="high")
            report = self._report(folder)
        self.assertIn(root[:-4] + ".prp", report)
        self.assertIn("binary prp not decoded: FileDBReader not found", report)

    def test_relocated_child_cfg_is_staged_at_the_referenced_path(self):
        root = "data/base/graphics/celtic/buildings/example/building.cfg"
        legacy_child = "data/graphics/props/grass/decal_grass_single_01.cfg"
        actual_child = "data/base/graphics/library/props/grass/decal_grass_single_01.cfg"
        actual_rdm = "data/base/graphics/library/props/grass/rdm/decal_lod0.rdm"
        texts = {
            root: (
                "<Config><ConfigType>MAIN</ConfigType><Files>"
                "<Config><ConfigType>FILE</ConfigType>"
                f"<FileName>{legacy_child}</FileName></Config></Files>"
                "<Particles><Config><ConfigType>PARTICLE</ConfigType>"
                f"<FileName>{actual_rdm[:-4]}.rdp</FileName></Config></Particles>"
                "</Config>"),
            actual_child: (
                "<Config><ConfigType>MAIN</ConfigType><Models>"
                "<Config><ConfigType>MODEL</ConfigType>"
                f"<FileName>{actual_rdm}</FileName></Config></Models></Config>"),
            actual_rdm: "model",
            actual_rdm[:-4] + ".rdp": "particle",
            actual_child[:-4] + ".xml": "<feedback/>",
        }
        browser = self._browser(texts)
        browser._pick_ref = lambda target, ext, with_confidence=False: (
            actual_child if target == legacy_child else None)
        with tempfile.TemporaryDirectory() as folder:
            staged_cfg, written = browser._stage_cfg_bundle_for_blender(
                root, folder, quality="high")
            self.assertTrue(staged_cfg)
            staged = []
            for dirpath, _dirnames, filenames in os.walk(folder):
                for name in filenames:
                    staged.append(os.path.relpath(
                        os.path.join(dirpath, name), folder).replace("\\", "/"))
            self.assertIn(actual_rdm, staged)
            self.assertIn(actual_rdm[:-4] + ".rdp", staged)
            self.assertIn(actual_child[:-4] + ".xml", staged)
            self.assertIn(legacy_child, staged)
            self.assertGreaterEqual(written, 4)


if __name__ == "__main__":
    unittest.main()
