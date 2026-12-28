"""Install and enable the bundled Anno cfg Blender add-on automatically."""
from __future__ import annotations

import hashlib
import os
import platform
import posixpath
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import Request, urlopen

from external_tools import no_window_flags


def addon_source(app_dir):
    return os.path.join(os.path.dirname(app_dir), "tools", "blender-addons", "io_annocfg")


def blender_version(blender):
    try:
        result = subprocess.run([blender, "--version"], capture_output=True, text=True, errors="replace",
                                timeout=30, creationflags=no_window_flags())
    except (OSError, subprocess.SubprocessError):
        return ""
    match = re.search(r"Blender\s+(\d+)\.(\d+)", result.stdout or "")
    return f"{match.group(1)}.{match.group(2)}" if match else ""


def config_root():
    if sys.platform.startswith("win"):
        base = os.environ.get("APPDATA")
        return os.path.join(base, "Blender Foundation", "Blender") if base else ""
    if sys.platform == "darwin":
        return os.path.expanduser("~/Library/Application Support/Blender")
    return os.path.expanduser("~/.config/blender")


def version_from_path(blender):
    match = re.search(r"Blender\s*(\d+)\.(\d+)", blender or "", re.IGNORECASE)
    return f"{match.group(1)}.{match.group(2)}" if match else ""


def version_tuple(version):
    match = re.match(r"\s*(\d+)\.(\d+)", version or "")
    return (int(match.group(1)), int(match.group(2))) if match else ()


# The bundled add-on declares Blender 4.2 as its minimum. An older installed
# Blender is left completely untouched; the app neither upgrades it nor installs
# the add-on into it.
MIN_ADDON_BLENDER = (4, 2)


def target_addon_dir(blender, probe=False):
    version = version_from_path(blender) or (blender_version(blender) if probe else "")
    root = config_root()
    if not version or not root:
        return ""
    return os.path.join(root, version, "scripts", "addons", "io_annocfg")


def is_installed(blender, probe=False):
    target = target_addon_dir(blender, probe)
    return bool(target and os.path.isfile(os.path.join(target, "__init__.py")))


def addon_fingerprint(folder):
    """Hash installable add-on files; ignore Python bytecode and cache folders."""
    if not os.path.isdir(folder):
        return ""
    digest = hashlib.sha256()
    try:
        for root, dirs, files in os.walk(folder):
            dirs[:] = sorted(name for name in dirs if name != "__pycache__")
            for name in sorted(files):
                if name.endswith(".pyc"):
                    continue
                path = os.path.join(root, name)
                relative = os.path.relpath(path, folder).replace(os.sep, "/")
                digest.update(relative.encode("utf-8", "surrogatepass"))
                digest.update(b"\0")
                with open(path, "rb") as fh:
                    for chunk in iter(lambda: fh.read(1024 * 1024), b""):
                        digest.update(chunk)
    except OSError:
        return ""
    return digest.hexdigest()


def addon_status(blender, app_dir, probe=False):
    """Return (status, target): current/outdated/not-installed/unknown/unreadable.

    With probe=False this never launches Blender; a version is inferred from its
    install path so the GUI can show update status during normal startup.
    """
    source = addon_source(app_dir)
    target = target_addon_dir(blender, probe=probe)
    if not os.path.isdir(source):
        return "source-missing", target
    if not target:
        return "unknown", target
    if not os.path.isfile(os.path.join(target, "__init__.py")):
        return "not-installed", target
    source_hash = addon_fingerprint(source)
    installed_hash = addon_fingerprint(target)
    if not source_hash or not installed_hash:
        return "unreadable", target
    return ("current" if source_hash == installed_hash else "outdated"), target


def _copy_tree(source, target):
    if os.path.isdir(target):
        shutil.rmtree(target)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copytree(source, target,
                    ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))


def ensure(blender, app_dir, log=None, rda_folder=""):
    """Copy the add-on into the detected Blender profile and enable it."""
    if not blender or not os.path.isfile(blender):
        return False, "Blender not found"
    # A path without a version (e.g. a plain "blender.exe") must still be
    # probed, or an old Blender would silently receive the 4.2+ add-on.
    detected = version_from_path(blender) or blender_version(blender)
    if detected and version_tuple(detected) < MIN_ADDON_BLENDER:
        message = (
            f"Blender {detected} is older than the bundled add-on's minimum "
            f"{MIN_ADDON_BLENDER[0]}.{MIN_ADDON_BLENDER[1]}; it was left unchanged. "
            "Use an existing supported Blender or update Blender yourself.")
        if log:
            log(message)
        return False, message
    source = addon_source(app_dir)
    if not os.path.isdir(source):
        return False, "bundled Anno add-on missing"
    target = target_addon_dir(blender, probe=True)
    if not target:
        message = f"could not determine Blender profile path for {blender}"
        if log:
            log(message)
        return False, message
    try:
        _copy_tree(source, target)
        if log:
            log(f"Installed Anno add-on for Blender {blender_version(blender)}")
    except OSError as exc:
        message = f"could not install add-on to {target}: {exc}"
        if log:
            log(message)
        return False, message

    code = (
        "import addon_utils, bpy, json, os\n"
        "addon_utils.enable('io_annocfg', default_set=True)\n"
        "import io_annocfg\n"
        "from io_annocfg.tool_paths import find_tool_path\n"
        "prefs = bpy.context.preferences.addons['io_annocfg'].preferences\n"
        "tool_specs = (\n"
        " ('path_to_rdm4', ('RDM4',), ('rdm4-bin.exe', 'rdm4-bin', 'rdm4')),\n"
        " ('path_to_texconv', ('TEXCONV',), ('texconv.exe', 'texconv')),\n"
        " ('path_to_filedb_reader', ('FILEDB_READER', 'FILEDBREADER'),"
        " ('FileDBReader.exe', 'FileDBReader')),\n"
        ")\n"
        "for attr, env_names, exe_names in tool_specs:\n"
        " current = getattr(prefs, attr, '')\n"
        " resolved = find_tool_path(current, env_names, exe_names, io_annocfg.__file__)\n"
        " if resolved != current:\n"
        "  setattr(prefs, attr, resolved)\n"
        " print('ANNO_ADDON_TOOL_PATH', attr, resolved or 'unavailable')\n"
        "default_rda = os.environ.get('ANNO_RDA_DEFAULT_FOLDER', '').strip()\n"
        "cur_rda = (getattr(prefs, 'path_to_rda_folder', '') or '').strip()\n"
        "if default_rda and (not cur_rda or not os.path.isdir(cur_rda)):\n"
        " try:\n"
        "  os.makedirs(default_rda, exist_ok=True)\n"
        " except OSError:\n"
        "  pass\n"
        " prefs.path_to_rda_folder = default_rda\n"
        "print('ANNO_ADDON_TOOL_PREFS', json.dumps({attr: getattr(prefs, attr, '')"
        " for attr, _env, _exe in tool_specs}))\n"
        "print('ANNO_ADDON_RDA_FOLDER', prefs.path_to_rda_folder or 'not configured')\n"
        "print('ANNO_ADDON_PREFS_SAVE_RESULT', bpy.ops.wm.save_userpref())\n"
        "print('ANNO_ADDON_ENABLED', addon_utils.check('io_annocfg'))\n"
    )
    env = os.environ.copy()
    project_root = os.path.dirname(os.path.abspath(app_dir))
    tools_dir = os.path.join(project_root, "tools")
    env["ANNO_RDA_EXTRACT_DIR"] = project_root
    if rda_folder:
        env["ANNO_RDA_DEFAULT_FOLDER"] = os.path.abspath(rda_folder)
    tool_dirs = [os.path.join(tools_dir, "bin"), tools_dir]
    env["PATH"] = os.pathsep.join(
        folder for folder in tool_dirs if os.path.isdir(folder)
    ) + os.pathsep + env.get("PATH", "")
    try:
        result = subprocess.run([blender, "--background",
                                 "--python-expr", code],
                                capture_output=True, text=True, errors="replace", timeout=120, env=env,
                                creationflags=no_window_flags())
    except (OSError, subprocess.SubprocessError) as exc:
        message = f"Blender add-on enable failed for {blender}: {exc}"
        if log:
            log(message)
        return False, message
    output = (result.stdout or "") + (result.stderr or "")
    if ("ANNO_ADDON_ENABLED (True, True)" in output
            and "ANNO_ADDON_PREFS_SAVE_RESULT {'FINISHED'}" in output):
        if log:
            for line in output.splitlines():
                if line.startswith((
                        "ANNO_ADDON_TOOL_PATH", "ANNO_ADDON_TOOL_PREFS",
                        "ANNO_ADDON_RDA_FOLDER", "ANNO_ADDON_PREFS_SAVE_RESULT")):
                    log(line)
            log("Anno add-on enabled and verified")
        return True, "installed and enabled"
    tail = "\n".join(line for line in output.splitlines() if line.strip())[-400:]
    message = f"add-on did not verify in Blender {blender}: {tail}"
    if log:
        log(message)
    return False, message


def ensure_current(blender, app_dir, log=None, force=False, rda_folder=""):
    """Install/enable the bundled add-on if its installed files are stale.

    It is intended for explicit Blender actions. A version probe is used only
    when the executable path does not identify its Blender profile.
    """
    status, _target = addon_status(blender, app_dir, probe=True)
    if status == "current" and not force:
        return True, "already up to date"
    if rda_folder:
        return ensure(blender, app_dir, log=log, rda_folder=rda_folder)
    return ensure(blender, app_dir, log=log)


OFFICIAL_RELEASE_ROOT = "https://download.blender.org/release/"
_MAX_INDEX_BYTES = 4 * 1024 * 1024
_MAX_DOWNLOAD_BYTES = 2 * 1024 * 1024 * 1024
_MAX_UNPACKED_BYTES = 8 * 1024 * 1024 * 1024
_DOWNLOAD_CHUNK_SIZE = 1024 * 1024


class BlenderInstallError(RuntimeError):
    """Raised when an official Blender release cannot be safely installed."""


class BlenderInstallCancelled(BlenderInstallError):
    """Raised when the user cancels the Blender download or extraction."""


def _notify_progress(progress, stage, current=0, total=0):
    if progress is not None:
        progress(stage, current, total)


def _check_cancel(cancel_event):
    if cancel_event is not None and cancel_event.is_set():
        raise BlenderInstallCancelled("Blender installation cancelled")


def _is_official_release_url(url):
    parsed = urlsplit(url)
    return parsed.scheme == "https" and parsed.hostname == "download.blender.org"


def _fetch_official_bytes(
        url, *, max_bytes=_MAX_INDEX_BYTES, timeout=45, cancel_event=None):
    if not _is_official_release_url(url):
        raise BlenderInstallError("Refusing non-official Blender download URL")
    request = Request(url, headers={"User-Agent": "Anno-RDA-Extractor Blender setup"})
    for attempt in range(2):
        _check_cancel(cancel_event)
        try:
            with urlopen(request, timeout=timeout) as response:
                final_url = response.geturl()
                if not _is_official_release_url(final_url):
                    raise BlenderInstallError(
                        "Blender download redirected to a non-official host")
                length = response.headers.get("Content-Length")
                if length and int(length) > max_bytes:
                    raise BlenderInstallError(
                        "Blender release metadata is unexpectedly large")
                chunks = []
                received = 0
                while received <= max_bytes:
                    _check_cancel(cancel_event)
                    chunk = response.read(min(64 * 1024, max_bytes + 1 - received))
                    if not chunk:
                        break
                    chunks.append(chunk)
                    received += len(chunk)
                if received > max_bytes:
                    raise BlenderInstallError(
                        "Blender release metadata is unexpectedly large")
                return b"".join(chunks)
        except BlenderInstallError:
            raise
        except (OSError, ValueError) as exc:
            retryable = not isinstance(exc, HTTPError) or exc.code in (
                408, 425, 429, 500, 502, 503, 504)
            if attempt == 0 and retryable:
                _check_cancel(cancel_event)
                time.sleep(0.5)
                continue
            raise BlenderInstallError(
                f"Could not read official Blender metadata: {exc}") from exc
    raise BlenderInstallError("Could not read official Blender metadata")


def _parse_release_branches(index_html):
    if isinstance(index_html, bytes):
        index_html = index_html.decode("utf-8", "replace")
    branches = {}
    pattern = re.compile(
        r"""href\s*=\s*["']?Blender(\d+)\.(\d+)/["']?""", re.IGNORECASE)
    for major, minor in pattern.findall(index_html):
        branch = f"Blender{major}.{minor}"
        branches[(int(major), int(minor))] = branch
    return [branches[key] for key in sorted(branches, reverse=True)]


def _windows_architecture(architecture=None):
    machine = (architecture or platform.machine() or "").lower()
    if machine in ("amd64", "x86_64", "x64"):
        return "x64"
    if machine in ("arm64", "aarch64"):
        return "arm64"
    raise BlenderInstallError(
        f"Automatic Blender installation is not supported on Windows architecture {machine or '?'}")


def _parse_release_archive(index_html, archive_suffix):
    if isinstance(index_html, bytes):
        index_html = index_html.decode("utf-8", "replace")
    hrefs = re.findall(r"""href\s*=\s*["']([^"']+)["']""", index_html, re.IGNORECASE)
    pattern = re.compile(
        rf"blender-(\d+)\.(\d+)\.(\d+)-{re.escape(archive_suffix)}",
        re.IGNORECASE,
    )
    releases = []
    for href in hrefs:
        name = href.rsplit("/", 1)[-1]
        match = pattern.fullmatch(name)
        if match:
            version = tuple(int(part) for part in match.groups())
            releases.append((version, name))
    return max(releases, default=None)


def _parse_release_zip(index_html, architecture):
    return _parse_release_archive(index_html, f"windows-{architecture}.zip")


def _parse_release_tar_xz(index_html, architecture):
    return _parse_release_archive(index_html, f"linux-{architecture}.tar.xz")


def _sha256_from_manifest(manifest, filename):
    if isinstance(manifest, bytes):
        manifest = manifest.decode("ascii", "replace")
    for line in manifest.splitlines():
        fields = line.strip().split()
        if len(fields) >= 2 and fields[-1].lstrip("*") == filename:
            if re.fullmatch(r"[a-fA-F0-9]{64}", fields[0]):
                return fields[0].lower()
            raise BlenderInstallError("Official Blender SHA-256 entry is malformed")
    raise BlenderInstallError(f"Official Blender checksum is missing for {filename}")


def _linux_architecture(architecture=None):
    machine = (architecture or platform.machine() or "").lower()
    if machine in ("amd64", "x86_64", "x64"):
        return "x64"
    if machine in ("arm64", "aarch64"):
        return "arm64"
    raise BlenderInstallError(
        f"Automatic Blender installation is not supported on Linux architecture {machine or '?'}")


def latest_release(
        platform_name, architecture=None, *, progress=None, fetcher=None,
        cancel_event=None):
    """Resolve the latest stable official package and its SHA-256 checksum."""
    platform_name = (platform_name or "").lower()
    if platform_name == "windows":
        arch = _windows_architecture(architecture)
        archive_suffix = f"windows-{arch}.zip"
        parse_archive = _parse_release_zip
    elif platform_name == "linux":
        arch = _linux_architecture(architecture)
        archive_suffix = f"linux-{arch}.tar.xz"
        parse_archive = _parse_release_tar_xz
    else:
        raise BlenderInstallError(f"Automatic Blender installation is not supported on {platform_name or '?'}")

    fetch = fetcher or (
        lambda url: _fetch_official_bytes(url, cancel_event=cancel_event))
    _notify_progress(progress, "Checking Blender's official stable releases…")
    try:
        _check_cancel(cancel_event)
        root_html = fetch(OFFICIAL_RELEASE_ROOT)
        branches = _parse_release_branches(root_html)
        for branch in branches:
            _check_cancel(cancel_event)
            _notify_progress(progress, f"Checking stable Blender branch {branch}…")
            page_url = f"{OFFICIAL_RELEASE_ROOT}{branch}/"
            page = fetch(page_url)
            release = parse_archive(page, arch)
            if release is None:
                continue
            version_parts, filename = release
            version = ".".join(str(part) for part in version_parts)
            branch_major_minor = tuple(
                int(part) for part in branch[len("Blender"):].split("."))
            if version_parts[:2] != branch_major_minor:
                continue
            manifest_name = f"blender-{version}.sha256"
            _check_cancel(cancel_event)
            manifest = fetch(f"{page_url}{manifest_name}")
            checksum = _sha256_from_manifest(manifest, filename)
            return {
                "version": version,
                "filename": filename,
                "url": f"{page_url}{filename}",
                "sha256": checksum,
                "architecture": arch,
                "platform": platform_name,
            }
    except BlenderInstallError:
        raise
    except Exception as exc:  # noqa: BLE001
        raise BlenderInstallError(f"Could not identify the latest official Blender build: {exc}") from exc
    raise BlenderInstallError(
        f"No stable {platform_name} {arch} Blender archive was listed by the official release server")


def latest_windows_release(
        architecture=None, *, progress=None, fetcher=None, cancel_event=None):
    """Resolve the latest stable Windows ZIP and its official SHA-256 checksum."""
    return latest_release(
        "windows", architecture, progress=progress, fetcher=fetcher,
        cancel_event=cancel_event)


def latest_linux_release(
        architecture=None, *, progress=None, fetcher=None, cancel_event=None):
    """Resolve the latest stable Linux tarball and its official SHA-256 checksum."""
    return latest_release(
        "linux", architecture, progress=progress, fetcher=fetcher,
        cancel_event=cancel_event)


def _download_official_archive(release, destination, *, progress=None, cancel_event=None):
    url = release.get("url", "")
    filename = release.get("filename", "")
    expected_hash = release.get("sha256", "")
    if not _is_official_release_url(url):
        raise BlenderInstallError("Refusing non-official Blender download URL")
    if not re.fullmatch(
            r"blender-\d+\.\d+\.\d+-(?:windows-(?:x64|arm64)\.zip|linux-(?:x64|arm64)\.tar\.xz)",
            filename):
        raise BlenderInstallError("Official Blender archive filename was not recognized")
    if not re.fullmatch(r"[a-fA-F0-9]{64}", expected_hash):
        raise BlenderInstallError("Official Blender archive checksum was not recognized")

    request = Request(url, headers={"User-Agent": "Anno-RDA-Extractor Blender setup"})
    digest = hashlib.sha256()
    received = 0
    try:
        with urlopen(request, timeout=60) as response:
            if not _is_official_release_url(response.geturl()):
                raise BlenderInstallError("Blender download redirected to a non-official host")
            raw_length = response.headers.get("Content-Length")
            total = int(raw_length) if raw_length else 0
            if total < 0 or total > _MAX_DOWNLOAD_BYTES:
                raise BlenderInstallError("Blender archive size is outside the allowed limit")
            with open(destination, "wb") as output:
                while True:
                    _check_cancel(cancel_event)
                    chunk = response.read(_DOWNLOAD_CHUNK_SIZE)
                    if not chunk:
                        break
                    received += len(chunk)
                    if received > _MAX_DOWNLOAD_BYTES:
                        raise BlenderInstallError("Blender archive exceeded the allowed download size")
                    digest.update(chunk)
                    output.write(chunk)
                    _notify_progress(
                        progress, f"Downloading Blender {release['version']}…", received, total)
    except BlenderInstallError:
        raise
    except (OSError, ValueError) as exc:
        raise BlenderInstallError(f"Blender download failed: {exc}") from exc
    if total and received != total:
        raise BlenderInstallError(
            f"Blender download was incomplete ({received} of {total} bytes)")
    if digest.hexdigest().lower() != expected_hash.lower():
        raise BlenderInstallError("Blender archive failed its official SHA-256 check")
    _notify_progress(progress, "Blender download verified; preparing installation…", 1, 1)


def _safe_archive_parts(filename, label):
    normalized = filename.replace("\\", "/")
    if normalized.startswith("/") or re.match(r"^[A-Za-z]:", normalized):
        raise BlenderInstallError(f"Blender {label} contains an absolute path")
    parts = tuple(part for part in normalized.split("/") if part not in ("", "."))
    if not parts or ".." in parts:
        raise BlenderInstallError(f"Blender {label} contains an unsafe path")
    return parts


def _safe_zip_parts(filename):
    return _safe_archive_parts(filename, "ZIP")


def _extract_blender_zip(archive_path, destination, *, progress=None, cancel_event=None):
    try:
        archive = zipfile.ZipFile(archive_path)
    except (OSError, zipfile.BadZipFile) as exc:
        raise BlenderInstallError(f"Blender ZIP could not be opened: {exc}") from exc

    with archive:
        infos = archive.infolist()
        if not infos or len(infos) > 100_000:
            raise BlenderInstallError("Blender ZIP has an invalid file count")
        normalized = []
        total_size = 0
        seen = set()
        executable_paths = []
        for info in infos:
            parts = _safe_zip_parts(info.filename)
            mode = info.external_attr >> 16
            if stat.S_ISLNK(mode):
                raise BlenderInstallError("Blender ZIP contains a symbolic link")
            path_key = tuple(part.casefold() for part in parts)
            if path_key in seen:
                raise BlenderInstallError("Blender ZIP contains duplicate file paths")
            seen.add(path_key)
            if not info.is_dir():
                total_size += info.file_size
                if total_size > _MAX_UNPACKED_BYTES:
                    raise BlenderInstallError("Blender ZIP expands beyond the allowed size")
                if parts[-1].lower() == "blender.exe":
                    executable_paths.append(parts)
            normalized.append((info, parts))
        if len(executable_paths) != 1:
            raise BlenderInstallError("Blender ZIP does not contain one unambiguous blender.exe")

        executable_parts = executable_paths[0]
        prefix = executable_parts[:-1]
        if any(parts[:len(prefix)] != prefix for info, parts in normalized):
            raise BlenderInstallError("Blender ZIP contains files outside its application folder")
        os.makedirs(destination, exist_ok=True)
        if shutil.disk_usage(destination).free < total_size + 32 * 1024 * 1024:
            raise BlenderInstallError(
                "Not enough free disk space to extract the Blender ZIP safely")
        extracted = 0
        last_reported = 0
        for info, parts in normalized:
            _check_cancel(cancel_event)
            relative = parts[len(prefix):]
            if not relative:
                continue
            target = os.path.abspath(os.path.join(destination, *relative))
            if os.path.commonpath((os.path.abspath(destination), target)) != os.path.abspath(destination):
                raise BlenderInstallError("Blender ZIP contains a path outside the install folder")
            if info.is_dir():
                os.makedirs(target, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(target), exist_ok=True)
            member_size = 0
            with archive.open(info, "r") as source, open(target, "xb") as output:
                while True:
                    _check_cancel(cancel_event)
                    chunk = source.read(_DOWNLOAD_CHUNK_SIZE)
                    if not chunk:
                        break
                    member_size += len(chunk)
                    extracted += len(chunk)
                    if extracted > _MAX_UNPACKED_BYTES:
                        raise BlenderInstallError("Blender ZIP expanded beyond the allowed size")
                    output.write(chunk)
                    if extracted - last_reported >= 32 * 1024 * 1024:
                        _notify_progress(
                            progress, "Extracting Blender…", extracted, total_size)
                        last_reported = extracted
            if member_size != info.file_size:
                raise BlenderInstallError("Blender ZIP contains a truncated or corrupt file")

        executable = os.path.join(destination, "blender.exe")
        if not os.path.isfile(executable):
            raise BlenderInstallError("Extracted Blender executable was not found")
        _notify_progress(progress, "Blender files extracted", total_size, total_size)
        return destination


def _extract_blender_tar_xz(archive_path, destination, *, progress=None, cancel_event=None):
    try:
        archive = tarfile.open(archive_path, mode="r:xz")
    except (OSError, tarfile.TarError) as exc:
        raise BlenderInstallError(f"Blender tarball could not be opened: {exc}") from exc

    with archive:
        members = archive.getmembers()
        if not members or len(members) > 100_000:
            raise BlenderInstallError("Blender tarball has an invalid file count")
        normalized = []
        executable_paths = []
        total_size = 0
        seen = set()
        for member in members:
            parts = _safe_archive_parts(member.name, "tarball")
            key = tuple(part.casefold() for part in parts)
            if key in seen:
                raise BlenderInstallError("Blender tarball contains duplicate paths")
            seen.add(key)
            if not (member.isdir() or member.isfile() or member.issym() or member.islnk()):
                raise BlenderInstallError("Blender tarball contains an unsupported file type")
            if member.isfile():
                total_size += member.size
                if total_size > _MAX_UNPACKED_BYTES:
                    raise BlenderInstallError("Blender tarball expands beyond the allowed size")
                if parts[-1] == "blender":
                    executable_paths.append(parts)
            normalized.append((member, parts))
        if len(executable_paths) != 1:
            raise BlenderInstallError("Blender tarball does not contain one unambiguous blender executable")

        executable_parts = executable_paths[0]
        prefix = executable_parts[:-1]
        if any(parts[:len(prefix)] != prefix for _member, parts in normalized):
            raise BlenderInstallError("Blender tarball contains files outside its application folder")
        os.makedirs(destination, exist_ok=True)
        if shutil.disk_usage(destination).free < total_size + 32 * 1024 * 1024:
            raise BlenderInstallError(
                "Not enough free disk space to extract the Blender tarball safely")

        deferred_links = []
        chmod_failures = []
        extracted = 0
        last_reported = 0
        for member, parts in normalized:
            _check_cancel(cancel_event)
            relative = parts[len(prefix):]
            if not relative:
                continue
            target = os.path.abspath(os.path.join(destination, *relative))
            if os.path.commonpath((os.path.abspath(destination), target)) != os.path.abspath(destination):
                raise BlenderInstallError("Blender tarball contains a path outside the install folder")
            if member.isdir():
                os.makedirs(target, exist_ok=True)
                continue
            if member.issym() or member.islnk():
                deferred_links.append((member, relative))
                continue
            os.makedirs(os.path.dirname(target), exist_ok=True)
            source = archive.extractfile(member)
            if source is None:
                raise BlenderInstallError(f"Could not read Blender tarball member {member.name}")
            member_size = 0
            with source, open(target, "xb") as output:
                while True:
                    _check_cancel(cancel_event)
                    chunk = source.read(_DOWNLOAD_CHUNK_SIZE)
                    if not chunk:
                        break
                    member_size += len(chunk)
                    extracted += len(chunk)
                    if extracted > _MAX_UNPACKED_BYTES:
                        raise BlenderInstallError("Blender tarball expanded beyond the allowed size")
                    output.write(chunk)
                    if extracted - last_reported >= 32 * 1024 * 1024:
                        _notify_progress(
                            progress, "Extracting Blender…", extracted, total_size)
                        last_reported = extracted
            if member_size != member.size:
                raise BlenderInstallError("Blender tarball contains a truncated or corrupt file")
            try:
                os.chmod(target, member.mode & 0o777)
            except OSError as exc:
                # The main executable is re-checked below; other files (bundled
                # Python, helper binaries) are reported in the final progress stage.
                chmod_failures.append(f"{'/'.join(relative)} ({exc.strerror or exc})")

        for member, relative in deferred_links:
            if not member.islnk():
                continue
            _check_cancel(cancel_event)
            target = os.path.abspath(os.path.join(destination, *relative))
            os.makedirs(os.path.dirname(target), exist_ok=True)
            link_parts = _safe_archive_parts(member.linkname, "tarball")
            if link_parts[:len(prefix)] != prefix:
                raise BlenderInstallError("Blender tarball contains an external hard link")
            linked_relative = link_parts[len(prefix):]
            if not linked_relative:
                raise BlenderInstallError("Blender tarball contains an invalid hard link")
            source = os.path.abspath(os.path.join(destination, *linked_relative))
            if os.path.commonpath((os.path.abspath(destination), source)) != os.path.abspath(destination):
                raise BlenderInstallError("Blender tarball contains an escaping hard link")
            os.link(source, target)

        for member, relative in deferred_links:
            if not member.issym():
                continue
            _check_cancel(cancel_event)
            target = os.path.abspath(os.path.join(destination, *relative))
            os.makedirs(os.path.dirname(target), exist_ok=True)
            linkname = member.linkname.replace("\\", "/")
            if linkname.startswith("/") or re.match(r"^[A-Za-z]:", linkname):
                raise BlenderInstallError("Blender tarball contains an absolute symbolic link")
            resolved = posixpath.normpath(
                posixpath.join(posixpath.dirname("/".join(relative)), linkname))
            if resolved == ".." or resolved.startswith("../") or resolved.startswith("/"):
                raise BlenderInstallError("Blender tarball contains an escaping symbolic link")
            os.symlink(linkname, target)

        executable = os.path.join(destination, "blender")
        if not os.path.isfile(executable):
            raise BlenderInstallError("Extracted Blender executable was not found")
        if not os.access(executable, os.X_OK):
            try:
                os.chmod(executable, os.stat(executable).st_mode | stat.S_IXUSR)
            except OSError as exc:
                raise BlenderInstallError(
                    f"Extracted Blender executable could not be made executable: {exc}") from exc
        if chmod_failures:
            _notify_progress(
                progress,
                f"Blender files extracted, but permissions could not be set on "
                f"{len(chmod_failures)} file(s), e.g. {chmod_failures[0]}",
                total_size, total_size)
        else:
            _notify_progress(progress, "Blender files extracted", total_size, total_size)
        return destination


def windows_blender_install_root():
    if not sys.platform.startswith("win"):
        raise BlenderInstallError("Automatic Blender installation is currently Windows-only")
    local_app_data = os.environ.get("LOCALAPPDATA")
    if not local_app_data:
        local_app_data = os.path.join(os.path.expanduser("~"), "AppData", "Local")
    return os.path.join(local_app_data, "Programs", "Blender Foundation")


def linux_blender_install_root():
    if not sys.platform.startswith("linux"):
        raise BlenderInstallError("Linux Blender install directory requested on a non-Linux system")
    return os.path.join(
        os.path.expanduser("~"), ".local", "opt", "anno-rda-extractor")


def _install_release(release, install_root, executable_name, *,
                     progress=None, cancel_event=None):
    _check_cancel(cancel_event)
    os.makedirs(install_root, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".anno-blender-", dir=install_root) as temporary:
        archive_path = os.path.join(temporary, release["filename"])
        _download_official_archive(
            release, archive_path, progress=progress, cancel_event=cancel_event)
        _check_cancel(cancel_event)
        extract_dir = os.path.join(temporary, "extracted")
        _notify_progress(progress, f"Extracting Blender {release['version']}…", 0, 0)
        if release["filename"].endswith(".zip"):
            _extract_blender_zip(
                archive_path, extract_dir, progress=progress, cancel_event=cancel_event)
        elif release["filename"].endswith(".tar.xz"):
            _extract_blender_tar_xz(
                archive_path, extract_dir, progress=progress, cancel_event=cancel_event)
        else:
            raise BlenderInstallError("Official Blender archive type was not recognized")
        _check_cancel(cancel_event)

        base_name = f"Blender {release['version']}"
        target = os.path.join(install_root, base_name)
        suffix = 1
        while os.path.exists(target):
            suffix += 1
            target = os.path.join(
                install_root, f"{base_name} (Anno RDA Extractor {suffix})")
        os.replace(extract_dir, target)
        executable = os.path.join(target, executable_name)
        if not os.path.isfile(executable):
            raise BlenderInstallError("Installed Blender executable is missing")
        _notify_progress(progress, f"Installed Blender {release['version']}", 1, 1)
        return executable, release["version"]


def install_latest_windows(*, progress=None, cancel_event=None, architecture=None):
    """Download, verify, and install the latest official stable Windows ZIP per-user."""
    if not sys.platform.startswith("win"):
        raise BlenderInstallError("Windows Blender installation requested on a non-Windows system")
    release = latest_windows_release(
        architecture, progress=progress, cancel_event=cancel_event)
    return _install_release(
        release, windows_blender_install_root(), "blender.exe",
        progress=progress, cancel_event=cancel_event)


def install_latest_linux(*, progress=None, cancel_event=None, architecture=None):
    """Download, verify, and install the latest official stable Linux tarball per-user."""
    if not sys.platform.startswith("linux"):
        raise BlenderInstallError("Linux Blender installation requested on a non-Linux system")
    release = latest_linux_release(
        architecture, progress=progress, cancel_event=cancel_event)
    return _install_release(
        release, linux_blender_install_root(), "blender",
        progress=progress, cancel_event=cancel_event)


def install_latest(*, progress=None, cancel_event=None, architecture=None):
    """Install official Blender stable for the current supported OS."""
    if sys.platform.startswith("win"):
        return install_latest_windows(
            progress=progress, cancel_event=cancel_event, architecture=architecture)
    if sys.platform.startswith("linux"):
        return install_latest_linux(
            progress=progress, cancel_event=cancel_event, architecture=architecture)
    raise BlenderInstallError(
        "Automatic Blender installation is currently supported on Windows and Linux")
