import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import external_tools  # noqa: E402

TOOL_ENV_VARS = ("TEXCONV", "RDM4")


class ExternalToolLookupTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = self.temp.name
        self.home = os.path.join(self.root, "home")
        os.makedirs(self.home)
        patches = [
            mock.patch.object(external_tools, "PROJECT_ROOT", self.root),
            mock.patch.dict(os.environ, {}, clear=False),
            mock.patch.object(external_tools.shutil, "which", return_value=None),
            mock.patch.object(external_tools.os.path, "expanduser",
                              side_effect=lambda p: p.replace("~", self.home, 1)),
        ]
        for patch in patches:
            patch.start()
            self.addCleanup(patch.stop)
        for name in TOOL_ENV_VARS:
            os.environ.pop(name, None)

    def touch(self, *parts):
        path = os.path.join(self.root, *parts)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb"):
            pass
        return path

    def test_tool_dirs_prefers_bin_layout(self):
        self.assertEqual(external_tools.tool_dirs(), (
            os.path.join(self.root, "tools", "bin"), os.path.join(self.root, "tools")))

    def test_nothing_found_returns_empty_string(self):
        for finder in (external_tools.find_texconv, external_tools.find_rdm4,
                       external_tools.find_filedb):
            with self.subTest(finder=finder.__name__):
                self.assertEqual(finder(""), "")

    def test_texconv_search_order(self):
        flat_ext = self.touch("tools", "texconv.exe")
        self.assertEqual(external_tools.find_texconv(), flat_ext)
        self.touch("tools", "bin", "texconv")
        # Every ".exe" name is tried (bin, then flat) before any bare name.
        self.assertEqual(external_tools.find_texconv(), flat_ext)
        bin_ext = self.touch("tools", "bin", "texconv.exe")
        self.assertEqual(external_tools.find_texconv(), bin_ext)
        env_tool = self.touch("env", "texconv.exe")
        os.environ["TEXCONV"] = env_tool
        self.assertEqual(external_tools.find_texconv(), env_tool)
        explicit = self.touch("explicit", "texconv.exe")
        self.assertEqual(external_tools.find_texconv(explicit), explicit)

    def test_missing_explicit_path_falls_through(self):
        bundled = self.touch("tools", "bin", "texconv.exe")
        missing = os.path.join(self.root, "nope", "texconv.exe")
        self.assertEqual(external_tools.find_texconv(missing), bundled)

    def test_relative_hit_is_made_absolute(self):
        self.touch("rel", "texconv.exe")
        old_cwd = os.getcwd()
        os.chdir(self.root)
        self.addCleanup(os.chdir, old_cwd)
        result = external_tools.find_texconv(os.path.join("rel", "texconv.exe"))
        self.assertTrue(os.path.isabs(result))
        self.assertEqual(os.path.normcase(result), os.path.normcase(
            os.path.join(self.root, "rel", "texconv.exe")))

    def test_path_fallback_is_absolute_and_ordered(self):
        def which(name):
            return {"rdm4": "rdm4", "rdm4-bin": None}.get(name)

        external_tools.shutil.which.side_effect = which
        self.assertEqual(external_tools.find_rdm4(), os.path.abspath("rdm4"))

    def test_rdm4_prefers_bundled_over_editor_extension(self):
        ext_old = os.path.join(self.home, ".vscode", "extensions", "a-1", "external",
                               "rdm4-bin.exe")
        ext_new = os.path.join(self.home, ".vscode", "extensions", "a-2", "external",
                               "rdm4-bin.exe")
        for path in (ext_old, ext_new):
            os.makedirs(os.path.dirname(path))
            open(path, "wb").close()
        self.assertEqual(external_tools.find_rdm4(), ext_new)
        bundled = self.touch("tools", "rdm4")
        self.assertEqual(external_tools.find_rdm4(), bundled)

    def test_filedb_checks_vscode_before_cursor(self):
        cursor = os.path.join(self.home, ".cursor", "extensions", "z", "external",
                              "FileDBReader", "FileDBReader.exe")
        vscode = os.path.join(self.home, ".vscode", "extensions", "a", "external",
                              "FileDBReader", "FileDBReader.exe")
        for path in (cursor, vscode):
            os.makedirs(os.path.dirname(path))
            open(path, "wb").close()
        self.assertEqual(external_tools.find_filedb(), vscode)


class NoWindowFlagsTests(unittest.TestCase):
    def test_windows_uses_create_no_window(self):
        with mock.patch.object(external_tools.os, "name", "nt"), \
                mock.patch.object(subprocess, "CREATE_NO_WINDOW", 0x08000000, create=True):
            self.assertEqual(external_tools.no_window_flags(), 0x08000000)

    def test_other_platforms_use_zero(self):
        with mock.patch.object(external_tools.os, "name", "posix"):
            self.assertEqual(external_tools.no_window_flags(), 0)


class CallerWiringTests(unittest.TestCase):
    def test_app_modules_share_one_implementation(self):
        import anno_asset_browser
        import anno_rda_extract
        import blender_setup
        self.assertIs(anno_asset_browser.find_texconv, external_tools.find_texconv)
        self.assertIs(anno_asset_browser.find_rdm4, external_tools.find_rdm4)
        self.assertIs(anno_asset_browser.find_filedb, external_tools.find_filedb)
        self.assertIs(anno_rda_extract.find_texconv, external_tools.find_texconv)
        self.assertIs(blender_setup.no_window_flags, external_tools.no_window_flags)

    def test_not_shadowed_by_blender_addon_module(self):
        self.assertEqual(
            os.path.normcase(os.path.dirname(os.path.abspath(external_tools.__file__))),
            os.path.normcase(os.path.join(ROOT, "app")))


if __name__ == "__main__":
    unittest.main()
