import os
import sys
import tempfile
import threading
import time
import unittest
from collections import OrderedDict
from concurrent.futures import ThreadPoolExecutor
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import glb_io


class CacheLifecycleTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = self.temp.name
        self.debug_tools = mock.patch.object(browser_module, "debug_tools", None)
        self.debug_tools.start()
        self.addCleanup(self.debug_tools.stop)

    def _browser_with_memory_caches(self, fingerprint="archives-v1"):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._asset_cache_fingerprint = fingerprint
        browser.preview_token = 0
        browser.model_cache = {"render": object()}
        browser._prop_asset_cache = {"assets": object()}
        browser._prop_mesh_status = {"status": object()}
        browser._dep_reports = {"cfg": {"missing": 1}}
        browser._last_dep_trace = [("cfg", "path", 1, "resolved")]
        browser._last_dep_counts = {"missing": 1}
        browser._basename_index = {"model.rdm": ["model.rdm"]}
        browser._pick_cache = {"reference": "old"}
        browser.material_map = {"old": ("cfg", "texture")}
        browser._package_mesh_cache = OrderedDict({"mesh": (object(), 900)})
        browser._package_mesh_cache_bytes = 900
        browser._package_mesh_cache_lock = threading.Lock()
        browser._material_index_lock = threading.Lock()
        return browser

    def test_8k_textures_up_to_85m_pixels_decode_without_hitting_cap(self):
        from PIL import Image
        import io as _io

        buf = _io.BytesIO()
        # 8192x8192 = 67.1M pixels (50 Anno 117 maps: ceremonial_ground, gambling_house_01,
        # food_wine, theatre_01, volcano, world_map) previously failed the 40M cap.
        Image.new("RGB", (8192, 8192), (80, 110, 90)).save(buf, format="PNG", compress_level=1)
        decoded = browser_module.decode_image(buf.getvalue(), (256, 256), suffix=".png")
        self.assertEqual(decoded.size, (256, 256))
        self.assertEqual(getattr(decoded, "anno_source", None), (8192, 8192))

    def test_archive_fingerprint_changes_with_archive_metadata(self):
        archive = os.path.join(self.folder, "data0.rda")
        with open(archive, "wb") as fh:
            fh.write(b"one")
        install = SimpleNamespace(root=self.folder)
        ref = SimpleNamespace(name="data0.rda", path=archive)

        first = browser_module._cache_key(install, [ref], "117")
        with open(archive, "ab") as fh:
            fh.write(b"two")
        second = browser_module._cache_key(install, [ref], "117")

        self.assertTrue(first)
        self.assertNotEqual(first, second)

    def test_scan_done_uses_passed_fingerprint_without_redetecting_install(self):
        browser = self._browser_with_memory_caches(fingerprint="")
        browser.archive = mock.Mock()
        browser._set_asset_cache_fingerprint = mock.Mock()
        browser.scan_button = mock.Mock()
        browser._limit_type_presets = mock.Mock()
        browser._filter_loaded = mock.Mock()
        browser.app = SimpleNamespace(game="1800", install_path="C:/Anno117")
        refuse = mock.Mock(side_effect=AssertionError("must not re-detect install"))

        with mock.patch.object(browser_module.core.Install, "detect", refuse):
            browser._scan_done({}, {}, [], fingerprint="fp-117-abc")

        browser._set_asset_cache_fingerprint.assert_called_once_with("fp-117-abc")

    def test_archive_fingerprint_disables_cache_when_a_source_is_missing(self):
        install = SimpleNamespace(root=self.folder)
        ref = SimpleNamespace(name="missing.rda", path=os.path.join(self.folder, "missing.rda"))

        self.assertEqual(browser_module._cache_key(install, [ref], "117"), "")

    def test_auxiliary_disk_cache_prunes_oldest_index_or_material_file(self):
        paths = []
        for name, stamp in (("old.pkl", 1), ("middle.json", 2), ("new.pkl", 3)):
            path = os.path.join(self.folder, name)
            with open(path, "wb") as fh:
                fh.write(b"1234")
            os.utime(path, ns=(stamp * 1_000_000_000, stamp * 1_000_000_000))
            paths.append(path)
        unrelated = os.path.join(self.folder, "cache-error.txt")
        with open(unrelated, "w", encoding="utf-8") as fh:
            fh.write("diagnostic")

        with mock.patch.object(browser_module, "ARCHIVE_INDEX_CACHE_LIMIT", 8):
            browser_module._trim_archive_index_cache(self.folder)

        self.assertFalse(os.path.exists(paths[0]))
        self.assertTrue(os.path.exists(paths[1]))
        self.assertTrue(os.path.exists(paths[2]))
        self.assertTrue(os.path.exists(unrelated))
        self.assertEqual(sum(os.path.getsize(path) for path in paths if os.path.exists(path)), 8)

    def test_memory_mesh_cache_evicts_least_recently_used_models(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._package_mesh_cache = OrderedDict()
        browser._package_mesh_cache_bytes = 0
        browser._package_mesh_cache_lock = threading.Lock()
        model = SimpleNamespace(triangles=[None], embedded_textures={})
        first_key = ("archive-fingerprint", "cfg/first.cfg", "props")
        second_key = ("archive-fingerprint", "cfg/second.cfg", "props")
        third_key = ("archive-fingerprint", "cfg/third.cfg", "props")

        with mock.patch.object(browser_module, "PACKAGE_MESH_CACHE_LIMIT", 1800):
            browser._package_mesh_cache_put(first_key, model)
            browser._package_mesh_cache_put(second_key, model)
            self.assertIs(browser._package_mesh_cache_get(first_key), model)
            browser._package_mesh_cache_put(third_key, model)

        self.assertIn(first_key, browser._package_mesh_cache)
        self.assertNotIn(second_key, browser._package_mesh_cache)
        self.assertIn(third_key, browser._package_mesh_cache)
        self.assertEqual(browser._package_mesh_cache_bytes, 1800)

    def test_memory_mesh_cache_counts_what_a_shipped_picture_holds(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._package_mesh_cache = OrderedDict()
        browser._package_mesh_cache_bytes = 0
        browser._package_mesh_cache_lock = threading.Lock()
        picture = SimpleNamespace(width=512, height=512, stored_bytes=1234)
        model = SimpleNamespace(triangles=[], embedded_textures={0: picture, 1: picture})
        browser._package_mesh_cache_put(("archive", "cfg/a.cfg", "props"), model)
        self.assertEqual(browser._package_mesh_cache_bytes, 1234)

    def test_asset_memory_cache_invalidation_clears_all_asset_derived_state(self):
        browser = self._browser_with_memory_caches()
        import glb_materials
        glb_materials._digests[1] = (b"x", "d")
        glb_materials._digests_size[0] = 1

        browser._clear_asset_memory_caches("test")

        self.assertEqual(len(glb_materials._digests), 0)
        self.assertEqual(glb_materials._digests_size[0], 0)
        for name in ("model_cache", "_prop_asset_cache", "_prop_mesh_status",
                     "_dep_reports"):
            self.assertEqual(getattr(browser, name), {})
        self.assertEqual(browser._last_dep_trace, [])
        self.assertEqual(browser._last_dep_counts, {})
        self.assertIsNone(browser._basename_index)
        self.assertEqual(browser._pick_cache, {})
        self.assertIsNone(browser.material_map)
        self.assertEqual(browser._package_mesh_cache, {})
        self.assertEqual(browser._package_mesh_cache_bytes, 0)

    def test_archive_fingerprint_change_clears_render_and_dependency_caches(self):
        browser = self._browser_with_memory_caches()

        browser._set_asset_cache_fingerprint("archives-v2")

        self.assertEqual(browser.model_cache, {})
        self.assertEqual(browser._prop_asset_cache, {})
        self.assertEqual(browser._dep_reports, {})
        self.assertEqual(browser._package_mesh_cache, {})
        self.assertEqual(browser._package_mesh_cache_bytes, 0)
        self.assertEqual(browser.preview_token, 1)

    def test_unchanged_archive_fingerprint_keeps_memory_cache(self):
        browser = self._browser_with_memory_caches()

        browser._set_asset_cache_fingerprint("archives-v1")

        self.assertEqual(len(browser.model_cache), 1)
        self.assertEqual(len(browser._package_mesh_cache), 1)
        self.assertEqual(browser.preview_token, 0)

    def test_browser_invalidation_advances_preview_and_scan_generations(self):
        browser = self._browser_with_memory_caches()
        browser.preview_token = 4
        browser._scan_gen = 9
        browser.scanning = True
        browser.loaded = True
        browser.scanned = True
        browser.readers = {}
        browser._read_lock = threading.Lock()
        browser.winner = {"old": object()}
        browser.all_rows = [object()]
        browser.rows = [object()]
        browser.paths = ["old"]
        browser.entries = {"old": object()}
        browser.listbox = mock.Mock()
        browser.scan_button = mock.Mock()
        browser.count_label = mock.Mock()
        browser._clear_preview_bar = mock.Mock()
        browser._show_welcome = mock.Mock()

        browser.invalidate()

        self.assertEqual(browser.preview_token, 5)
        self.assertEqual(browser._scan_gen, 10)
        self.assertFalse(browser.scanning)
        self.assertFalse(browser.loaded)
        self.assertFalse(browser.scanned)
        self.assertEqual(browser.entries, {})
        self.assertEqual(browser.winner, {})
        self.assertEqual(browser.model_cache, {})

    def test_material_index_disk_cache_is_scoped_to_archive_fingerprint(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._asset_cache_fingerprint = "archives-v1"

        with mock.patch.object(browser_module, "_cache_folder", return_value=self.folder):
            first = browser._material_index_cache_path()
            browser._asset_cache_fingerprint = "archives-v2"
            second = browser._material_index_cache_path()

        self.assertNotEqual(first, second)
        self.assertIn("material-index-v2-archives-v1.json", first)
        self.assertIn("material-index-v2-archives-v2.json", second)

    def test_material_index_is_built_once_and_reused(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser._material_index_lock = threading.Lock()
        browser.material_map = None
        browser.entries = {"data/base/example.cfg": object()}
        browser._material_index_cache_path = lambda: ""
        reads = []
        read_lock = threading.Lock()

        def read_entry(path):
            with read_lock:
                reads.append(path)
            time.sleep(0.02)
            return ("<Materials><Config><Name>leaf</Name>"
                    "<cModelDiffTex>maps/leaf.dds</cModelDiffTex></Config></Materials>")

        browser._read_entry = read_entry
        start = threading.Barrier(6)

        def lookup():
            start.wait()
            return browser._material_index()

        with ThreadPoolExecutor(max_workers=5) as pool:
            futures = [pool.submit(lookup) for _ in range(5)]
            start.wait()
            results = [future.result() for future in futures]

        self.assertEqual(len(results), 5)
        self.assertTrue(all(result is results[0] for result in results))
        self.assertEqual(results[0]["leaf"], ("data/base/example.cfg", "maps/leaf.dds"))
        self.assertEqual(reads, ["data/base/example.cfg"])


if __name__ == "__main__":
    unittest.main()
