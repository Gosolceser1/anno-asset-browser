"""Best-effort fallbacks must leave a trace in the log (or tell the user)."""
import io
import os
import pickle
import sys
import tarfile
import tempfile
import threading
import tkinter as tk
import types
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import blender_preview_utils
import blender_setup
from anno_asset_browser import AssetBrowser


class _Status:
    def __init__(self):
        self.value = ""

    def set(self, value):
        self.value = value

    def get(self):
        return self.value


class _FakeText(tk.Text):
    """Passes isinstance(child, tk.Text) without a Tk root."""

    def __init__(self):  # noqa: D401 - no Tk widget is created
        pass

    def configure(self, **_kwargs):
        pass


def _messages(dbg_mock):
    return [call.args[1] for call in dbg_mock.call_args_list]


class ApplyThemeTests(unittest.TestCase):
    def test_xml_highlighting_failure_is_logged_and_theming_continues(self):
        browser = object.__new__(AssetBrowser)
        browser.mesh_viewer = None
        browser.app = SimpleNamespace(theme="dark")
        browser.gallery = SimpleNamespace(winfo_children=lambda: [_FakeText()])
        browser._text_preview_kind = "xml"
        browser._text_preview_source = "<a/>"
        colors = {"panel": "#111", "bg": "#000", "fg": "#fff", "log_bg": "#222",
                  "accent": "#0af", "accent_fg": "#000", "border": "#333"}
        failure = RuntimeError("highlighter broke")
        with mock.patch.object(browser_module, "_apply_xml_syntax_highlighting",
                               side_effect=failure), \
                mock.patch.object(browser_module, "_dbg_exception") as dbg_exception:
            browser.apply_theme(colors)
        dbg_exception.assert_called_once()
        self.assertEqual(dbg_exception.call_args.args[:2], ("theme", failure))


class OpenBlenderProjectManifestTests(unittest.TestCase):
    def _browser(self):
        browser = object.__new__(AssetBrowser)
        browser.app = SimpleNamespace(game="1800")
        browser.status_var = _Status()
        return browser

    def test_corrupt_manifest_is_logged_and_shown_to_user(self):
        with tempfile.TemporaryDirectory() as folder:
            stem = os.path.join(folder, "house")
            manifest = stem + ".anno-project.json"
            Path(manifest).write_text("{not json", encoding="utf-8")
            browser = self._browser()
            with mock.patch.object(browser_module, "_dbg") as dbg:
                browser.open_blender_project(manifest)
        self.assertIn("project manifest unreadable; opening without it", _messages(dbg))
        self.assertIn("the Blender project was not found", browser.status_var.value)
        self.assertIn("house.anno-project.json is unreadable", browser.status_var.value)

    def test_non_object_manifest_counts_as_unreadable(self):
        with tempfile.TemporaryDirectory() as folder:
            stem = os.path.join(folder, "house")
            Path(stem + ".anno-project.json").write_text("[1, 2]", encoding="utf-8")
            Path(stem + ".blend").write_bytes(b"BLENDER")
            browser = self._browser()
            browser.preview_token = 0
            browser._new_preview_trace = mock.Mock()
            browser._set_preview_title = mock.Mock()
            with mock.patch.object(browser_module, "_dbg") as dbg:
                browser.open_blender_project(stem + ".blend")
        self.assertIn("project manifest unreadable; opening without it", _messages(dbg))
        self.assertIn("no preview GLB yet", browser.status_var.value)
        self.assertIn("is unreadable (ValueError)", browser.status_var.value)

    def test_missing_manifest_is_silent(self):
        with tempfile.TemporaryDirectory() as folder:
            blend = os.path.join(folder, "house.blend")
            browser = self._browser()
            with mock.patch.object(browser_module, "_dbg") as dbg:
                browser.open_blender_project(blend)
        self.assertNotIn("project manifest unreadable; opening without it", _messages(dbg))
        self.assertNotIn("unreadable", browser.status_var.value)


class AssetGuidCacheTests(unittest.TestCase):
    def test_corrupt_registry_cache_logs_rejection_before_rebuild(self):
        with tempfile.TemporaryDirectory() as folder:
            cache_path = os.path.join(folder, "guid.pickle")
            Path(cache_path).write_bytes(b"not a pickle")
            registry = browser_module.ASSET_REGISTRY_PATHS["1800"]
            browser = object.__new__(AssetBrowser)
            browser.app = SimpleNamespace(game="1800")
            browser._asset_cache_fingerprint = "fp"
            browser._asset_guid_lock = threading.Lock()
            browser._asset_guid_index = None
            browser._asset_guid_index_fingerprint = ""
            browser.entries = {registry.lower(): ("data.rda", SimpleNamespace(raw_size=1, mtime=2))}
            browser._asset_guid_cache_path = lambda _key: cache_path
            browser._read_bytes = mock.Mock(side_effect=OSError("stop after cache"))
            with mock.patch.object(browser_module, "_dbg") as dbg, \
                    mock.patch.object(browser_module, "_dbg_exception"):
                result = browser._asset_guid_index_for_game(trace_id="t")
        self.assertEqual(result[1], "error")
        rejected = [call for call in dbg.call_args_list
                    if call.args[1] == "asset registry cache rejected"]
        self.assertEqual(len(rejected), 1)
        self.assertIn("UnpicklingError", rejected[0].kwargs["error"])

    def test_stale_registry_cache_key_logs_rejection(self):
        with tempfile.TemporaryDirectory() as folder:
            cache_path = os.path.join(folder, "guid.pickle")
            Path(cache_path).write_bytes(pickle.dumps({"key": "old", "index": {}}))
            registry = browser_module.ASSET_REGISTRY_PATHS["1800"]
            browser = object.__new__(AssetBrowser)
            browser.app = SimpleNamespace(game="1800")
            browser._asset_cache_fingerprint = "fp"
            browser._asset_guid_lock = threading.Lock()
            browser._asset_guid_index = None
            browser._asset_guid_index_fingerprint = ""
            browser.entries = {registry.lower(): ("data.rda", SimpleNamespace(raw_size=1, mtime=2))}
            browser._asset_guid_cache_path = lambda _key: cache_path
            browser._read_bytes = mock.Mock(side_effect=OSError("stop after cache"))
            with mock.patch.object(browser_module, "_dbg") as dbg, \
                    mock.patch.object(browser_module, "_dbg_exception"):
                browser._asset_guid_index_for_game(trace_id="t")
        self.assertIn("asset registry cache rejected", _messages(dbg))


class AnimationFallbackTests(unittest.TestCase):
    def test_unreadable_mesh_candidate_is_logged_once(self):
        browser = object.__new__(AssetBrowser)
        key = "data/graphics/props/windmill_wing.rdm"
        browser.entries = {key: ("data.rda", object())}
        browser._pick_rig_matched = lambda ordered, _tracks: ordered[0] if ordered else ""
        browser._read_bytes = mock.Mock(side_effect=OSError("truncated"))
        with mock.patch.object(browser_module, "_rdm_kind", lambda _data: 0), \
                mock.patch.object(browser_module, "_dbg") as dbg:
            self.assertEqual(browser._global_mesh_by_record("windmill_wing"), "")
        unreadable = [call for call in dbg.call_args_list
                      if call.args[1] == "shared animation mesh candidate unreadable"]
        self.assertEqual(len(unreadable), 1)
        self.assertEqual(unreadable[0].kwargs["mesh"], key)


class BlenderOutputFolderTests(unittest.TestCase):
    def test_tcl_error_reading_output_folder_uses_default(self):
        def broken_get():
            raise tk.TclError("application has been destroyed")

        browser = object.__new__(AssetBrowser)
        browser.app = SimpleNamespace(game="1800", out_var=SimpleNamespace(get=broken_get))
        with mock.patch.object(browser_module, "_dbg") as dbg:
            path = browser._blender_save_path("house.cfg")
        self.assertIn(os.path.join("Documents", "AnnoRDA", "blender", "1800"), path)
        self.assertIn("output folder unavailable; using default", _messages(dbg))


class _NoAlphaApiMaterial:
    """Neither surface_render_method nor blend_method/alpha_threshold."""

    __slots__ = ("node_tree", "name", "_data")

    def __init__(self):
        principled = SimpleNamespace(type="BSDF_PRINCIPLED", inputs={
            "Alpha": SimpleNamespace(links=[], default_value=0.0),
            "Base Color": SimpleNamespace(links=[], default_value=0.0)})
        links = mock.Mock()
        self.node_tree = types.SimpleNamespace(nodes=[principled], links=links)
        self.name = "glass"
        self._data = {"annoRda": {"alphaMode": "BLEND"}}

    def get(self, key, default=None):
        return self._data.get(key, default)


class PreviewAlphaWarningTests(unittest.TestCase):
    def test_unsettable_alpha_api_warns_on_stderr(self):
        stderr = io.StringIO()
        with mock.patch.object(sys, "stderr", stderr):
            mode = blender_preview_utils.configure_anno_material_alpha(_NoAlphaApiMaterial())
        self.assertEqual(mode, "BLEND")
        self.assertIn("PREVIEW_ALPHA_WARNING", stderr.getvalue())
        self.assertIn("'glass'", stderr.getvalue())


class TarballChmodTests(unittest.TestCase):
    def _archive(self, folder):
        archive_path = Path(folder) / "blender.tar.xz"
        with tarfile.open(archive_path, "w:xz") as archive:
            for name, data in (("blender", b"exec"), ("lib/python", b"py")):
                info = tarfile.TarInfo(f"blender-5.3.0-linux-x64/{name}")
                info.mode = 0o755
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
        return archive_path

    def test_failed_chmod_is_reported_through_progress(self):
        stages = []
        real_chmod = os.chmod

        def chmod(path, mode):
            if str(path).endswith("python"):
                raise PermissionError(1, "Operation not permitted")
            real_chmod(path, mode)

        with tempfile.TemporaryDirectory() as folder:
            archive_path = self._archive(folder)
            with mock.patch.object(blender_setup.os, "chmod", chmod), \
                    mock.patch.object(blender_setup.os, "access", return_value=True):
                blender_setup._extract_blender_tar_xz(
                    str(archive_path), str(Path(folder) / "extract"),
                    progress=lambda stage, *_: stages.append(stage))
        self.assertIn("permissions could not be set on 1 file(s)", stages[-1])
        self.assertIn("lib/python", stages[-1])

    def test_non_executable_blender_binary_fails_install(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_path = self._archive(folder)
            with mock.patch.object(blender_setup.os, "chmod",
                                   side_effect=PermissionError(1, "Operation not permitted")), \
                    mock.patch.object(blender_setup.os, "access", return_value=False):
                with self.assertRaisesRegex(blender_setup.BlenderInstallError,
                                            "could not be made executable"):
                    blender_setup._extract_blender_tar_xz(
                        str(archive_path), str(Path(folder) / "extract"))


if __name__ == "__main__":
    unittest.main()
