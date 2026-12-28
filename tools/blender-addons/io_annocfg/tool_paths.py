"""Path discovery helpers for the Blender add-on's optional external tools."""
from __future__ import annotations

import os
import shutil
from pathlib import Path


def _bundled_tools_dirs(addon_file):
    roots = []
    project_root = os.environ.get("ANNO_RDA_EXTRACT_DIR")
    if project_root:
        tools = Path(project_root).expanduser() / "tools"
        roots.extend((tools / "bin", tools))
    for parent in Path(addon_file).resolve().parents:
        if parent.name.lower() == "tools":
            roots.extend((parent / "bin", parent))
    seen = set()
    for root in roots:
        key = os.path.normcase(os.path.abspath(root))
        if key not in seen:
            seen.add(key)
            yield root


def _editor_extension_tool(executable_names):
    """Find external Anno tools bundled by an installed Anno Modding Tools extension."""
    names = {name.lower() for name in executable_names}
    if not names.intersection({
        "filedbreader", "filedbreader.exe",
        "annofcconverter", "annofcconverter.exe",
    }):
        return ""
    for editor in (".vscode", ".cursor"):
        root = Path.home() / editor / "extensions"
        if not root.is_dir():
            continue
        for pattern in ("*/external/FileDBReader", "*/external"):
            for extension in sorted(root.glob(pattern)):
                for name in executable_names:
                    candidate = extension / name
                    if candidate.is_file():
                        return str(candidate.resolve())
    return ""


def find_tool_path(configured, env_names, executable_names, addon_file):
    """Prefer a valid saved path, then env/project tools, and finally PATH."""
    values = [configured] if configured else []
    values.extend(os.environ.get(name, "") for name in env_names)
    for value in values:
        if not value:
            continue
        expanded = os.path.expandvars(os.path.expanduser(str(value)))
        path = Path(expanded)
        if path.is_file():
            return str(path.resolve())
        found = shutil.which(expanded)
        if found:
            return str(Path(found).resolve())

    for tools_dir in _bundled_tools_dirs(addon_file):
        for name in executable_names:
            path = tools_dir / name
            if path.is_file():
                return str(path.resolve())
    extension_tool = _editor_extension_tool(executable_names)
    if extension_tool:
        return extension_tool
    for name in executable_names:
        found = shutil.which(name)
        if found:
            return str(Path(found).resolve())
    return ""


def default_cfg_cache_path():
    base = (os.environ.get("LOCALAPPDATA") or os.environ.get("XDG_CACHE_HOME")
            or os.path.join(Path.home(), ".cache"))
    return str(Path(base) / "anno-rda-extract" / "cfg-cache")
