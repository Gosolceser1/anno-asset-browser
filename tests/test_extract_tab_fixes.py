"""Extract / Tools / Log tab fixes: CLI text, filters, per-game presets, game detection."""
import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core  # noqa: E402
import anno_rda_gui as g  # noqa: E402


class ShellCommandTests(unittest.TestCase):
    ARGS = ["--game", "117", "--game-dir", r"C:\Program Files (x86)\Anno 117",
            "--out", r"C:\Users\O'Neil\out", "--progress", "json", "--progress-files"]

    def test_progress_protocol_flags_are_left_out(self):
        text = g.shell_command(self.ARGS)
        self.assertNotIn("--progress", text)
        self.assertIn("--out", text)

    def test_windows_command_uses_native_quoting_and_console_python(self):
        with mock.patch.object(g.os, "name", "nt"), \
                mock.patch.object(g.sys, "executable", r"C:\Py\pythonw.exe"), \
                mock.patch.object(g.os.path, "isfile", return_value=True):
            text = g.shell_command(self.ARGS)
        self.assertTrue(text.startswith(r"C:\Py\python.exe "), text)
        self.assertIn('"C:\\Program Files (x86)\\Anno 117"', text)
        self.assertIn(r"C:\Users\O'Neil\out", text)  # list2cmdline leaves ' alone
        self.assertNotIn("'\"'\"'", text)
        self.assertEqual(subprocess.list2cmdline([g.TOOL]), text.split(" ", 2)[1])


class ExtensionFilterTests(unittest.TestCase):
    def test_space_semicolon_and_comma_separators(self):
        self.assertEqual(core._extension_set("dds cfg;.RDM, ifo"), {"dds", "cfg", "rdm", "ifo"})

    def test_selection_with_space_separated_extensions_matches(self):
        sel = core.Selection([], [], "dds cfg", "png;tga", None, None, [], [])
        self.assertEqual(sel.ext, {"dds", "cfg"})
        self.assertEqual(sel.skip_ext, {"png", "tga"})


class InspectPresetTests(unittest.TestCase):
    def test_each_game_has_its_own_export_paths(self):
        self.assertEqual(g.INSPECT_PRESETS["117"][0][1], "data/base/config/export/assets.xml")
        self.assertEqual(g.INSPECT_PRESETS["1800"][0][1],
                         "data/config/export/main/asset/assets.xml")
        self.assertEqual([label for label, _ in g.INSPECT_PRESETS["117"]],
                         [label for label, _ in g.INSPECT_PRESETS["1800"]])


class TypedGameTests(unittest.TestCase):
    def test_explicit_game_is_trusted_when_the_folder_cannot_be_identified(self):
        with tempfile.TemporaryDirectory() as root:
            os.makedirs(os.path.join(root, "maindata"))
            with mock.patch.object(core.Install, "_guess_game",
                                   side_effect=core.ExtractError("unknown layout")):
                install = core.Install.detect("1800", root)
                self.assertEqual(install.game, "1800")
                with self.assertRaises(core.ExtractError):
                    core.Install.detect(None, root)


if __name__ == "__main__":
    unittest.main()
