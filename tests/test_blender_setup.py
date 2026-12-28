import hashlib
import io
import os
import sys
import tempfile
import tarfile
import unittest
import zipfile
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import blender_setup
import anno_asset_browser


class BlenderSetupTests(unittest.TestCase):
    def test_older_blender_is_never_modified(self):
        with tempfile.TemporaryDirectory() as folder:
            blender = Path(folder) / "Blender 4.1" / "blender.exe"
            blender.parent.mkdir(parents=True)
            blender.write_bytes(b"test executable")
            target = Path(folder) / "profile" / "io_annocfg"
            messages = []
            with mock.patch.object(
                    blender_setup, "target_addon_dir", return_value=str(target)):
                ok, status = blender_setup.ensure(
                    str(blender), str(Path(folder) / "app"),
                    log=messages.append)
            self.assertFalse(ok)
            self.assertIn("older than the bundled add-on", status)
            self.assertFalse(target.exists())
            self.assertTrue(any("left unchanged" in line for line in messages))

    def test_ensure_refreshes_addon_paths_and_enables_without_factory_reset(self):
        with tempfile.TemporaryDirectory() as folder:
            blender = Path(folder) / "Blender 5.3" / "blender.exe"
            blender.parent.mkdir(parents=True)
            blender.write_bytes(b"test executable")
            source = Path(folder) / "tools" / "blender-addons" / "io_annocfg"
            source.mkdir(parents=True)
            (source / "__init__.py").write_text("bl_info = {}", encoding="utf-8")
            (source / "tool_paths.py").write_text(
                "def find_tool_path(*args): return ''\n", encoding="utf-8")
            target = Path(folder) / "profile" / "io_annocfg"
            messages = []
            completed = SimpleNamespace(
                returncode=0,
                stdout=(
                    "ANNO_ADDON_TOOL_PATH path_to_rdm4 rdm4-bin.exe\n"
                    "ANNO_ADDON_RDA_FOLDER not configured\n"
                    "ANNO_ADDON_PREFS_SAVE_RESULT {'FINISHED'}\n"
                    "ANNO_ADDON_ENABLED (True, True)\n"),
                stderr="",
            )

            with (
                mock.patch.object(
                    blender_setup, "addon_source", return_value=str(source)),
                mock.patch.object(
                    blender_setup, "target_addon_dir", return_value=str(target)),
                mock.patch.object(
                    blender_setup.subprocess, "run", return_value=completed) as run,
            ):
                ok, status = blender_setup.ensure(
                    str(blender), str(Path(folder) / "app"), log=messages.append)

            self.assertTrue(ok)
            self.assertEqual(status, "installed and enabled")
            command = run.call_args.args[0]
            self.assertIn("--background", command)
            self.assertNotIn("--factory-startup", command)
            script = command[-1]
            self.assertIn("find_tool_path", script)
            self.assertIn("ANNO_ADDON_TOOL_PATH", script)
            self.assertIn("path_to_rda_folder", script)
            self.assertTrue((target / "__init__.py").is_file())
            self.assertIn(
                "ANNO_ADDON_TOOL_PATH path_to_rdm4 rdm4-bin.exe", messages)
            self.assertIn("ANNO_ADDON_RDA_FOLDER not configured", messages)

    def test_platform_architecture_is_detected_from_runtime(self):
        with mock.patch.object(blender_setup.platform, "machine", return_value="AMD64"):
            self.assertEqual(blender_setup._windows_architecture(), "x64")
        with mock.patch.object(blender_setup.platform, "machine", return_value="aarch64"):
            self.assertEqual(blender_setup._linux_architecture(), "arm64")

    def test_linux_finder_discovers_the_managed_user_install(self):
        with tempfile.TemporaryDirectory() as folder:
            blender = Path(folder) / ".local" / "opt" / "anno-rda-extractor" / "Blender 5.3.0" / "blender"
            blender.parent.mkdir(parents=True)
            blender.write_bytes(b"test executable")

            def find_pattern(pattern):
                return [str(blender)] if "anno-rda-extractor" in pattern else []

            with (
                mock.patch.object(anno_asset_browser.sys, "platform", "linux"),
                mock.patch.object(
                    anno_asset_browser.os.path, "expanduser",
                    side_effect=lambda path: folder if path == "~" else path),
                mock.patch.object(anno_asset_browser.glob, "glob", side_effect=find_pattern),
                mock.patch.object(anno_asset_browser.shutil, "which", return_value=""),
                mock.patch.dict(os.environ, {"BLENDER": ""}),
            ):
                detected = anno_asset_browser.find_blender()

            self.assertEqual(detected, os.path.abspath(str(blender)))

    def test_startup_addon_status_does_not_probe_blender(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "source" / "io_annocfg"
            source.mkdir(parents=True)

            with (
                mock.patch.object(blender_setup, "addon_source", return_value=str(source)),
                mock.patch.object(blender_setup, "config_root", return_value=folder),
                mock.patch.object(blender_setup, "blender_version") as version_probe,
            ):
                status, target = blender_setup.addon_status(
                    os.path.join(folder, "custom", "blender.exe"), "app", probe=False)

            self.assertEqual(status, "unknown")
            self.assertEqual(target, "")
            version_probe.assert_not_called()

    def test_addon_status_detects_stale_files_and_ignores_python_cache(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "source" / "io_annocfg"
            target = Path(folder) / "profile" / "io_annocfg"
            source.mkdir(parents=True)
            target.mkdir(parents=True)
            source_file = source / "__init__.py"
            target_file = target / "__init__.py"
            source_file.write_text("bl_info = {'version': (1,)}", encoding="utf-8")
            target_file.write_text("bl_info = {'version': (1,)}", encoding="utf-8")

            with (
                mock.patch.object(blender_setup, "addon_source", return_value=str(source)),
                mock.patch.object(blender_setup, "target_addon_dir", return_value=str(target)),
            ):
                status, _ = blender_setup.addon_status("blender", "app")
                self.assertEqual(status, "current")

                cache = target / "__pycache__"
                cache.mkdir()
                (cache / "__init__.cpython-315.pyc").write_bytes(b"ignored")
                status, _ = blender_setup.addon_status("blender", "app")
                self.assertEqual(status, "current")

                target_file.write_text("bl_info = {'version': (2,)}", encoding="utf-8")
                status, _ = blender_setup.addon_status("blender", "app")
                self.assertEqual(status, "outdated")

    def test_ensure_current_only_reinstalls_when_needed_or_forced(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "source" / "io_annocfg"
            target = Path(folder) / "profile" / "io_annocfg"
            source.mkdir(parents=True)
            target.mkdir(parents=True)
            source_file = source / "__init__.py"
            target_file = target / "__init__.py"
            source_file.write_text("same", encoding="utf-8")
            target_file.write_text("same", encoding="utf-8")

            with (
                mock.patch.object(blender_setup, "addon_source", return_value=str(source)),
                mock.patch.object(blender_setup, "target_addon_dir", return_value=str(target)),
                mock.patch.object(
                    blender_setup, "ensure", return_value=(True, "installed and enabled")) as install,
            ):
                result = blender_setup.ensure_current("blender", "app")
                self.assertEqual(result, (True, "already up to date"))
                install.assert_not_called()

                target_file.write_text("old", encoding="utf-8")
                result = blender_setup.ensure_current("blender", "app")
                self.assertEqual(result, (True, "installed and enabled"))
                install.assert_called_once_with("blender", "app", log=None)

                install.reset_mock()
                target_file.write_text("same", encoding="utf-8")
                result = blender_setup.ensure_current("blender", "app", force=True)
                self.assertEqual(result, (True, "installed and enabled"))
                install.assert_called_once_with("blender", "app", log=None)

    def test_latest_release_selection_uses_official_stable_zip_and_checksum(self):
        root = blender_setup.OFFICIAL_RELEASE_ROOT
        pages = {
            root: b'<a href="Blender5.3/">5.3</a><a href="Blender5.2/">5.2</a>',
            root + "Blender5.3/": (
                b'<a href="blender-5.3.0-windows-x64.zip">x</a>'
                b'<a href="blender-5.3.1-windows-x64.zip">x</a>'
                b'<a href="blender-5.4.0-alpha-windows-x64.zip">alpha</a>'),
            root + "Blender5.3/blender-5.3.1.sha256": (
                b"0123456789abcdef0123456789abcdef"
                b"0123456789abcdef0123456789abcdef  "
                b"blender-5.3.1-windows-x64.zip\n"),
        }

        release = blender_setup.latest_windows_release(
            "x64", fetcher=lambda url: pages[url])

        self.assertEqual(release["version"], "5.3.1")
        self.assertEqual(release["filename"], "blender-5.3.1-windows-x64.zip")
        self.assertEqual(release["architecture"], "x64")
        self.assertEqual(release["sha256"], "0123456789abcdef" * 4)
        self.assertTrue(release["url"].startswith(root + "Blender5.3/"))

    def test_latest_linux_release_selection_uses_official_tarball_and_checksum(self):
        root = blender_setup.OFFICIAL_RELEASE_ROOT
        pages = {
            root: b'<a href="Blender5.3/">5.3</a>',
            root + "Blender5.3/": (
                b'<a href="blender-5.3.0-linux-x64.tar.xz">x</a>'
                b'<a href="blender-5.3.1-linux-x64.tar.xz">x</a>'),
            root + "Blender5.3/blender-5.3.1.sha256": (
                b"abcdef0123456789abcdef0123456789"
                b"abcdef0123456789abcdef0123456789  "
                b"blender-5.3.1-linux-x64.tar.xz\n"),
        }

        release = blender_setup.latest_linux_release(
            "x86_64", fetcher=lambda url: pages[url])

        self.assertEqual(release["version"], "5.3.1")
        self.assertEqual(release["filename"], "blender-5.3.1-linux-x64.tar.xz")
        self.assertEqual(release["platform"], "linux")
        self.assertEqual(release["sha256"], "abcdef0123456789" * 4)

    def test_download_checks_official_sha256_before_accepting_archive(self):
        payload = b"small test archive"

        class FakeResponse:
            headers = {"Content-Length": str(len(payload))}

            def __init__(self, final_url):
                self.stream = io.BytesIO(payload)
                self.final_url = final_url

            def __enter__(self):
                return self

            def __exit__(self, *_args):
                return False

            def geturl(self):
                return self.final_url

            def read(self, size=-1):
                return self.stream.read(size)

        release = {
            "version": "5.3.0",
            "filename": "blender-5.3.0-windows-x64.zip",
            "url": "https://download.blender.org/release/Blender5.3/"
                   "blender-5.3.0-windows-x64.zip",
            "sha256": hashlib.sha256(payload).hexdigest(),
        }
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / release["filename"]
            with mock.patch.object(
                    blender_setup, "urlopen",
                    return_value=FakeResponse(release["url"])):
                blender_setup._download_official_archive(release, str(target))
            self.assertEqual(target.read_bytes(), payload)

            release["sha256"] = "0" * 64
            with mock.patch.object(
                    blender_setup, "urlopen",
                    return_value=FakeResponse(release["url"])):
                with self.assertRaisesRegex(
                        blender_setup.BlenderInstallError, "SHA-256"):
                    blender_setup._download_official_archive(
                        release, str(Path(folder) / "bad.zip"))

    def test_zip_extraction_rejects_traversal_and_installs_under_user_root(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_path = Path(folder) / "blender.zip"
            with zipfile.ZipFile(archive_path, "w") as archive:
                archive.writestr(
                    "blender-5.3.0-windows-x64/blender.exe", b"executable")
                archive.writestr(
                    "blender-5.3.0-windows-x64/data/runtime.dat", b"runtime")
                archive.writestr("../outside.txt", b"not allowed")

            with self.assertRaisesRegex(
                    blender_setup.BlenderInstallError, "unsafe path"):
                blender_setup._extract_blender_zip(
                    str(archive_path), str(Path(folder) / "extract"))
            self.assertFalse((Path(folder) / "outside.txt").exists())

    def test_tarball_extraction_rejects_traversal_and_escaping_symlinks(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_path = Path(folder) / "blender.tar.xz"
            with tarfile.open(archive_path, "w:xz") as archive:
                executable = tarfile.TarInfo("blender-5.3.0-linux-x64/blender")
                executable.mode = 0o755
                executable.size = 4
                archive.addfile(executable, io.BytesIO(b"exec"))

                traversal = tarfile.TarInfo("../outside.txt")
                traversal.size = 4
                archive.addfile(traversal, io.BytesIO(b"nope"))

            with self.assertRaisesRegex(
                    blender_setup.BlenderInstallError, "unsafe path"):
                blender_setup._extract_blender_tar_xz(
                    str(archive_path), str(Path(folder) / "extract"))
            self.assertFalse((Path(folder) / "outside.txt").exists())

            with tarfile.open(archive_path, "w:xz") as archive:
                executable = tarfile.TarInfo("blender-5.3.0-linux-x64/blender")
                executable.mode = 0o755
                executable.size = 4
                archive.addfile(executable, io.BytesIO(b"exec"))

                link = tarfile.TarInfo("blender-5.3.0-linux-x64/lib/escape")
                link.type = tarfile.SYMTYPE
                link.linkname = "../../../../outside"
                archive.addfile(link)

            with self.assertRaisesRegex(
                    blender_setup.BlenderInstallError, "escaping symbolic link"):
                blender_setup._extract_blender_tar_xz(
                    str(archive_path), str(Path(folder) / "extract"))

    def test_latest_windows_install_extracts_to_versioned_user_directory(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_path = Path(folder) / "fixture.zip"
            with zipfile.ZipFile(archive_path, "w") as archive:
                archive.writestr(
                    "blender-5.3.0-windows-x64/blender.exe", b"executable")
                archive.writestr(
                    "blender-5.3.0-windows-x64/data/runtime.dat", b"runtime")
            release = {
                "version": "5.3.0",
                "filename": "blender-5.3.0-windows-x64.zip",
                "url": "https://download.blender.org/release/Blender5.3/"
                       "blender-5.3.0-windows-x64.zip",
                "sha256": "0" * 64,
                "architecture": "x64",
            }

            def fake_download(_release, destination, **_kwargs):
                Path(destination).write_bytes(archive_path.read_bytes())

            with (
                mock.patch.object(blender_setup.sys, "platform", "win32"),
                mock.patch.object(
                    blender_setup, "windows_blender_install_root",
                    return_value=os.path.join(folder, "Programs", "Blender Foundation")),
                mock.patch.object(
                    blender_setup, "latest_windows_release", return_value=release),
                mock.patch.object(
                    blender_setup, "_download_official_archive", side_effect=fake_download),
            ):
                executable, version = blender_setup.install_latest_windows()

            self.assertEqual(version, "5.3.0")
            self.assertTrue(os.path.isfile(executable))
            self.assertEqual(os.path.basename(os.path.dirname(executable)), "Blender 5.3.0")
            self.assertTrue(os.path.isfile(
                os.path.join(os.path.dirname(executable), "data", "runtime.dat")))
            self.assertEqual(
                os.listdir(os.path.join(folder, "Programs", "Blender Foundation")),
                ["Blender 5.3.0"])

    def test_latest_linux_install_extracts_to_versioned_user_directory(self):
        with tempfile.TemporaryDirectory() as folder:
            archive_path = Path(folder) / "fixture.tar.xz"
            with tarfile.open(archive_path, "w:xz") as archive:
                executable_data = b"executable"
                executable = tarfile.TarInfo("blender-5.3.0-linux-x64/blender")
                executable.mode = 0o755
                executable.size = len(executable_data)
                archive.addfile(executable, io.BytesIO(executable_data))
                runtime_data = b"runtime"
                runtime = tarfile.TarInfo(
                    "blender-5.3.0-linux-x64/5.3/python/lib/runtime.dat")
                runtime.mode = 0o644
                runtime.size = len(runtime_data)
                archive.addfile(runtime, io.BytesIO(runtime_data))
            release = {
                "version": "5.3.0",
                "filename": "blender-5.3.0-linux-x64.tar.xz",
                "url": "https://download.blender.org/release/Blender5.3/"
                       "blender-5.3.0-linux-x64.tar.xz",
                "sha256": "0" * 64,
                "architecture": "x64",
                "platform": "linux",
            }

            def fake_download(_release, destination, **_kwargs):
                Path(destination).write_bytes(archive_path.read_bytes())

            with (
                mock.patch.object(blender_setup.sys, "platform", "linux"),
                mock.patch.object(
                    blender_setup, "linux_blender_install_root",
                    return_value=os.path.join(folder, ".local", "opt", "anno-rda-extractor")),
                mock.patch.object(
                    blender_setup, "latest_linux_release", return_value=release),
                mock.patch.object(
                    blender_setup, "_download_official_archive", side_effect=fake_download),
            ):
                executable, version = blender_setup.install_latest()

            self.assertEqual(version, "5.3.0")
            self.assertTrue(os.path.isfile(executable))
            self.assertTrue(os.access(executable, os.X_OK))
            install_dir = os.path.dirname(executable)
            self.assertEqual(os.path.basename(install_dir), "Blender 5.3.0")
            self.assertTrue(os.path.isfile(
                os.path.join(install_dir, "5.3", "python", "lib", "runtime.dat")))
            self.assertEqual(
                os.listdir(os.path.join(folder, ".local", "opt", "anno-rda-extractor")),
                ["Blender 5.3.0"])

    def test_existing_addon_removal_failure_is_reported_with_target_context(self):
        with tempfile.TemporaryDirectory() as folder:
            blender = Path(folder) / "blender.exe"
            blender.write_bytes(b"placeholder")
            source = Path(folder) / "source-addon"
            source.mkdir()
            (source / "__init__.py").write_text("bl_info = {}", encoding="utf-8")
            target = Path(folder) / "profile" / "io_annocfg"
            target.mkdir(parents=True)
            existing = target / "__init__.py"
            existing.write_text("existing addon", encoding="utf-8")
            messages = []

            with (
                mock.patch.object(blender_setup, "addon_source", return_value=str(source)),
                mock.patch.object(blender_setup, "target_addon_dir", return_value=str(target)),
                mock.patch.object(
                    blender_setup.shutil, "rmtree",
                    side_effect=PermissionError("profile is locked"),
                ),
            ):
                ok, message = blender_setup.ensure(
                    str(blender), str(Path(folder) / "app"), log=messages.append)

            self.assertFalse(ok)
            self.assertIn(str(target), message)
            self.assertIn("profile is locked", message)
            self.assertEqual(messages, [message])
            self.assertEqual(existing.read_text(encoding="utf-8"), "existing addon")


if __name__ == "__main__":
    unittest.main()
