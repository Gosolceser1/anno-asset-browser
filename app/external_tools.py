"""Locate the bundled/external command-line tools and spawn them quietly.

Shared by the extractor core, the GUI and the asset browser so every caller
searches the same places in the same order. Imports no other app module.

Not named ``tool_paths``: the Blender add-on ships its own top-level
``tool_paths`` module and its tests put that folder on ``sys.path``, so a
same-named app module would be shadowed by whichever was imported first.
"""
from __future__ import annotations

import glob
import os
import shutil
import subprocess

PROJECT_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def tool_dirs() -> tuple[str, str]:
    """Bundled tool locations, new layout (tools/bin) first, old flat tools/ second."""
    return (os.path.join(PROJECT_ROOT, "tools", "bin"),
            os.path.join(PROJECT_ROOT, "tools"))


def _first_file(candidates: list[str]) -> str:
    """Absolute path of the first candidate that is an existing file, else ""."""
    for candidate in candidates:
        if candidate and os.path.isfile(candidate):
            return os.path.abspath(candidate)
    return ""


def _which(*names: str) -> str:
    """Absolute path of the first *names* found on PATH, else ""."""
    for name in names:
        found = shutil.which(name)
        if found:
            return os.path.abspath(found)
    return ""


def _editor_extension_tools(editors: tuple[str, ...], *parts: str) -> list[str]:
    """Copies shipped inside VS Code/Cursor extensions, newest-sorting first."""
    matches: list[str] = []
    for editor in editors:
        matches.extend(sorted(glob.glob(os.path.join(
            os.path.expanduser("~"), editor, "extensions", "*", "external", *parts)),
            reverse=True))
    return matches


def find_rdm4(explicit: str = "") -> str:
    """Resolve rdm4-bin: explicit path, $RDM4, tools/bin, tools/, VS Code extension, PATH."""
    candidates = [explicit, os.environ.get("RDM4", ""),
                  *[os.path.join(folder, "rdm4-bin.exe") for folder in tool_dirs()],
                  *[os.path.join(folder, "rdm4") for folder in tool_dirs()],
                  *_editor_extension_tools((".vscode",), "rdm4-bin.exe")]
    return _first_file(candidates) or _which("rdm4-bin", "rdm4")


def find_filedb(explicit: str = "") -> str:
    """Resolve FileDBReader: explicit path, tools/bin, tools/, VS Code/Cursor extension, PATH."""
    candidates = [explicit,
                  *[os.path.join(folder, "FileDBReader.exe") for folder in tool_dirs()],
                  *_editor_extension_tools((".vscode", ".cursor"),
                                           "FileDBReader", "FileDBReader.exe")]
    return _first_file(candidates) or _which("FileDBReader", "FileDBReader.exe")


def find_texconv(explicit: str = "") -> str:
    """Resolve texconv: explicit path, $TEXCONV, tools/bin, tools/, PATH."""
    candidates = [explicit, os.environ.get("TEXCONV", ""),
                  *[os.path.join(folder, "texconv.exe") for folder in tool_dirs()],
                  *[os.path.join(folder, "texconv") for folder in tool_dirs()]]
    return _first_file(candidates) or _which("texconv", "texconv.exe")


def no_window_flags() -> int:
    """``creationflags`` that stop a console tool from flashing a window on Windows; 0 elsewhere."""
    return getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
