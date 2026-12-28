import importlib.util
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HELPER = os.path.join(
    ROOT, "tools", "blender-addons", "io_annocfg", "tool_paths.py")
SPEC = importlib.util.spec_from_file_location("anno_addon_tool_paths", HELPER)
tool_paths = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(tool_paths)


class AddonToolPathTests(unittest.TestCase):
    def test_discovers_project_bundled_tool_from_environment(self):
        with tempfile.TemporaryDirectory() as folder:
            tools = Path(folder) / "tools"
            tools.mkdir()
            executable = tools / "rdm4-bin.exe"
            executable.touch()

            with mock.patch.dict(os.environ, {"ANNO_RDA_EXTRACT_DIR": folder}):
                result = tool_paths.find_tool_path(
                    "", ("RDM4",), ("rdm4-bin.exe", "rdm4-bin"), HELPER)

        self.assertEqual(Path(result), executable.resolve())

    def test_prefers_tools_bin_over_the_flat_tools_folder(self):
        with tempfile.TemporaryDirectory() as folder:
            flat = Path(folder) / "tools" / "texconv.exe"
            bundled = Path(folder) / "tools" / "bin" / "texconv.exe"
            bundled.parent.mkdir(parents=True)
            flat.parent.mkdir(parents=True, exist_ok=True)
            flat.touch()
            bundled.touch()

            with mock.patch.dict(os.environ, {"ANNO_RDA_EXTRACT_DIR": folder}):
                result = tool_paths.find_tool_path(
                    "", ("TEXCONV",), ("texconv.exe",), HELPER)

        self.assertEqual(Path(result), bundled.resolve())

    def test_valid_configured_path_takes_precedence(self):
        with tempfile.TemporaryDirectory() as folder:
            configured = Path(folder) / "custom-texconv.exe"
            bundled = Path(folder) / "tools" / "texconv.exe"
            bundled.parent.mkdir()
            configured.touch()
            bundled.touch()

            with mock.patch.dict(os.environ, {"ANNO_RDA_EXTRACT_DIR": folder}):
                result = tool_paths.find_tool_path(
                    str(configured), ("TEXCONV",), ("texconv.exe",), HELPER)

        self.assertEqual(Path(result), configured.resolve())

    def test_discovers_filedbreader_from_anno_vscode_extension(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder)
            executable = (
                home / ".vscode" / "extensions" / "publisher.anno-tools"
                / "external" / "FileDBReader" / "FileDBReader.exe")
            executable.parent.mkdir(parents=True)
            executable.touch()

            with (
                mock.patch.object(tool_paths.Path, "home", return_value=home),
                mock.patch.dict(os.environ, {
                    "ANNO_RDA_EXTRACT_DIR": "",
                    "FILEDB_READER": "",
                    "FILEDBREADER": "",
                }),
            ):
                result = tool_paths.find_tool_path(
                    r"C:\tools\FileDBReader.exe",
                    ("FILEDB_READER", "FILEDBREADER"),
                    ("FileDBReader.exe", "FileDBReader"),
                    HELPER)

        self.assertEqual(Path(result), executable.resolve())

    def test_default_cfg_cache_uses_the_user_cache_root(self):
        with tempfile.TemporaryDirectory() as folder:
            with mock.patch.dict(os.environ, {"LOCALAPPDATA": folder}):
                result = tool_paths.default_cfg_cache_path()

        self.assertEqual(
            Path(result), Path(folder) / "anno-rda-extract" / "cfg-cache")


if __name__ == "__main__":
    unittest.main()
