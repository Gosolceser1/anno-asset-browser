"""Static checks that keep the Windows and Linux launchers in step.

Nothing here runs a shell script; the tests read the files and compare them.
"""
import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WINDOWS_MENU = ROOT / "scripts" / "windows" / "console-menu.cmd"
LINUX_MENU = ROOT / "scripts" / "linux" / "console-menu.sh"
WINDOWS_PRESETS = ROOT / "presets" / "windows"
LINUX_PRESETS = ROOT / "presets" / "linux"

# One Linux preset per Windows preset, doing the same action.
PRESET_TWINS = {
    "Check Blender files.cmd": "check-blender.sh",
    "Check archives.cmd": "check-archives.sh",
    "Extract Anno 117.cmd": "extract-anno-117.sh",
    "Extract Anno 1800.cmd": "extract-anno-1800.sh",
    "Extract all Blender assets.cmd": "extract-all-blender.sh",
    "Extract for Blender.cmd": "extract-blender.sh",
    "Extract patch changes.cmd": "extract-patch-changes.sh",
    "Extract this game.cmd": "extract-this-game.sh",
    "Find an asset.cmd": "find-asset.sh",
    "Inspect a path.cmd": "inspect-path.sh",
    "Show load order.cmd": "show-order.sh",
    "Show overwrites.cmd": "show-overwrites.sh",
    "Show profiles.cmd": "show-profiles.sh",
    "Show sizes.cmd": "show-sizes.sh",
    "Verify extraction.cmd": "verify-extraction.sh",
}

# Menu entries that run something other than a preset, on both platforms.
INLINE_ACTIONS = {"0": "gui", "4": "dry-run", "13": "readme"}


def _text(path: Path) -> str:
    return path.read_bytes().decode("utf-8")


def _windows_menu_actions() -> dict[str, str]:
    """Menu number -> preset file name (or an INLINE_ACTIONS label)."""
    actions = {}
    pattern = re.compile(r'^if /i "%pick%"=="(\d+)" \( (.*) \)$')
    for line in _text(WINDOWS_MENU).splitlines():
        match = pattern.match(line)
        if not match:
            continue
        number, body = match.groups()
        preset = re.search(r'presets\\windows\\([^"]+\.cmd)"', body)
        if preset:
            actions[number] = preset.group(1)
        elif "anno-rda-gui.cmd" in body:
            actions[number] = "gui"
        elif "--dry-run" in body:
            actions[number] = "dry-run"
        elif "README.md" in body:
            actions[number] = "readme"
        else:
            actions[number] = body
    return actions


def _linux_menu_actions() -> dict[str, str]:
    """Menu number -> preset file name (or an INLINE_ACTIONS label)."""
    actions = {}
    pattern = re.compile(r"^\s+(\d+)\) (.*);;$")
    main_loop = _text(LINUX_MENU).split("while :; do")[1]
    for line in main_loop.splitlines():
        match = pattern.match(line)
        if not match:
            continue
        number, body = match.groups()
        preset = re.search(r"\bpreset ([\w.-]+\.sh)\b", body)
        if preset:
            actions[number] = preset.group(1)
        elif "anno-rda-gui.sh" in body:
            actions[number] = "gui"
        elif "--dry-run" in body:
            actions[number] = "dry-run"
        elif "open_readme" in body:
            actions[number] = "readme"
        else:
            actions[number] = body
    return actions


def _menu_labels(text: str) -> dict[str, str]:
    """Menu number -> the label printed for it."""
    labels = {}
    for line in text.splitlines():
        line = re.sub(r"^echo ", "", line)
        match = re.match(r"^\s+(\d+)\s{3}(\S.*?)\s*$", line)
        if match:
            labels[match.group(1)] = match.group(2)
    return labels


class ConsoleMenuParityTests(unittest.TestCase):
    def test_both_menus_offer_the_same_numbers(self):
        windows = _windows_menu_actions()
        linux = _linux_menu_actions()
        self.assertEqual(sorted(windows, key=int), [str(n) for n in range(16)])
        self.assertEqual(sorted(linux, key=int), sorted(windows, key=int))

    def test_each_number_runs_the_same_action(self):
        windows = _windows_menu_actions()
        linux = _linux_menu_actions()
        for number, windows_action in windows.items():
            with self.subTest(number=number):
                expected = PRESET_TWINS.get(windows_action, windows_action)
                self.assertEqual(linux[number], expected)

    def test_only_the_known_entries_are_inline(self):
        for actions in (_windows_menu_actions(), _linux_menu_actions()):
            inline = {n: a for n, a in actions.items()
                      if not a.endswith((".cmd", ".sh"))}
            self.assertEqual(inline, INLINE_ACTIONS)

    def test_both_menus_print_the_same_labels(self):
        windows = _menu_labels(_text(WINDOWS_MENU).split(":blankpick")[0])
        main_loop = _text(LINUX_MENU).split("while :; do")[1]
        linux = _menu_labels(main_loop.split("Choose: ")[0])
        self.assertEqual(sorted(windows, key=int), [str(n) for n in range(16)])
        self.assertEqual(linux, windows)


class PresetParityTests(unittest.TestCase):
    def test_every_windows_preset_has_a_linux_twin(self):
        windows = sorted(p.name for p in WINDOWS_PRESETS.glob("*.cmd"))
        linux = sorted(p.name for p in LINUX_PRESETS.glob("*.sh"))
        self.assertEqual(windows, sorted(PRESET_TWINS))
        self.assertEqual(linux, sorted(PRESET_TWINS.values()))

    def test_verify_presets_write_a_report_and_use_the_manifest(self):
        windows = _text(WINDOWS_PRESETS / "Verify extraction.cmd")
        linux = _text(LINUX_PRESETS / "verify-extraction.sh")
        for text in (windows, linux):
            self.assertIn("--report", text)
            self.assertIn("--manifest", text)


class LineEndingTests(unittest.TestCase):
    def _shell_scripts(self):
        return [ROOT / "launcher.sh", *sorted((ROOT / "scripts" / "linux").glob("*.sh")),
                *sorted(LINUX_PRESETS.glob("*.sh"))]

    def _batch_files(self):
        return [ROOT / "launcher.cmd", ROOT / "anno-rda-gui.cmd",
                *sorted((ROOT / "scripts" / "windows").glob("*.cmd")),
                *sorted(WINDOWS_PRESETS.glob("*.cmd"))]

    def test_shell_scripts_have_no_carriage_returns(self):
        for path in self._shell_scripts():
            with self.subTest(path=path.name):
                self.assertNotIn(b"\r", path.read_bytes())

    def test_batch_files_use_crlf_throughout(self):
        for path in self._batch_files():
            with self.subTest(path=path.name):
                data = path.read_bytes()
                self.assertEqual(data.count(b"\n"), data.count(b"\r\n"))


class ExitCodeTests(unittest.TestCase):
    def test_windows_presets_pass_the_cli_exit_code_on(self):
        for path in sorted(WINDOWS_PRESETS.glob("*.cmd")):
            text = _text(path)
            if "rda-extract.cmd" not in text:
                continue
            with self.subTest(path=path.name):
                self.assertIn('set "RC=%errorlevel%"', text)
                self.assertTrue(text.rstrip().endswith("exit /b %RC%"))

    def test_linux_presets_pass_the_cli_exit_code_on(self):
        for path in sorted(LINUX_PRESETS.glob("*.sh")):
            text = _text(path)
            if "rda-extract.sh" not in text:
                continue
            with self.subTest(path=path.name):
                runs_last = re.search(r'^exec "\$ROOT/scripts/linux/rda-extract\.sh"',
                                      text, re.MULTILINE)
                returns_rc = text.rstrip().endswith('exit "$rc"')
                self.assertTrue(runs_last or returns_rc)


class InterpreterOrderTests(unittest.TestCase):
    def test_gui_and_cli_launchers_prefer_the_same_python(self):
        gui = _text(ROOT / "anno-rda-gui.cmd")
        cli = _text(ROOT / "scripts" / "windows" / "rda-extract.cmd")
        for text in (gui, cli):
            self.assertIn("find-python.cmd", text)
            self.assertEqual(re.findall(r"where (\w+)", text), [])

    def test_a_python_is_run_before_it_is_trusted(self):
        """"py" without a Python and the Store's "python" exist on many PCs."""
        finder = _text(ROOT / "scripts" / "windows" / "find-python.cmd")
        self.assertLess(finder.index('py -3 -c "%PYTEST%"'), finder.index("where python"))
        self.assertIn('%1 -c "%PYTEST%"', finder)
        self.assertIn("(3, 10)", finder)


if __name__ == "__main__":
    unittest.main()
