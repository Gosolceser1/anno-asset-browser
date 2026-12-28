import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


class ProjectLayoutTests(unittest.TestCase):
    def test_root_entry_points_exist(self):
        for name in (
                "README.md",
                "launcher.cmd",
                "launcher.sh",
                "anno-rda-gui.cmd",
                "scripts/windows/rda-extract.cmd",
                "scripts/windows/console-menu.cmd",
                "scripts/linux/rda-extract.sh",
                "scripts/linux/console-menu.sh",
                "scripts/linux/anno-rda-gui.sh",
                "tools/bin/rdm4-bin.exe",
                "tools/bin/texconv.exe"):
            with self.subTest(name=name):
                self.assertTrue((ROOT / name).is_file(), name)

    def test_start_here_offers_gui_and_console(self):
        cmd = (ROOT / "launcher.cmd").read_text(encoding="utf-8")
        sh = (ROOT / "launcher.sh").read_text(encoding="utf-8")
        self.assertIn("anno-rda-gui.cmd", cmd)
        self.assertIn("scripts\\windows\\console-menu.cmd", cmd)
        self.assertIn("--gui", cmd)
        self.assertIn("--console", cmd)
        self.assertIn("scripts/linux/anno-rda-gui.sh", sh)
        self.assertIn("scripts/linux/console-menu.sh", sh)
        self.assertIn("--gui", sh)
        self.assertIn("--console", sh)

    def test_windows_presets_use_the_scripted_launcher(self):
        for preset in (ROOT / "presets" / "windows").glob("*.cmd"):
            text = preset.read_text(encoding="utf-8")
            if "%ROOT%" not in text:
                continue
            self.assertIn(
                "%ROOT%\\scripts\\windows\\rda-extract.cmd", text, preset.name)

    def test_blender_is_never_downloaded_or_profile_installed_implicitly(self):
        gui = (ROOT / "app" / "anno_rda_gui.py").read_text(encoding="utf-8")
        browser = (ROOT / "app" / "anno_asset_browser.py").read_text(
            encoding="utf-8")
        setup = (ROOT / "app" / "blender_setup.py").read_text(encoding="utf-8")
        self.assertNotIn("install_latest(", gui)
        self.assertIn("BLENDER_USER_SCRIPTS", browser)
        self.assertIn("--factory-startup", browser)
        self.assertIn("MIN_ADDON_BLENDER", setup)


if __name__ == "__main__":
    unittest.main()

