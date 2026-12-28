"""Reopen a saved project .blend from the app (Blender 3D on an open project).

    blender <project.blend> --python open_project.py

Nothing is imported: the .blend already holds the edited scene. This only
re-enables io_annocfg with the tool paths, and re-arms the save handler so
every Ctrl+S refreshes the project's GLB + manifest for the app's viewer.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402

try:
    import debug_tools  # noqa: E402
except Exception:  # noqa: BLE001
    debug_tools = None
import blender_project  # noqa: E402
import blender_viewport  # noqa: E402


def _log(message, **fields):
    if debug_tools is not None:
        debug_tools.log("blender-project", message, **fields)
    else:
        print("OPEN_PROJECT:", message, fields)


blend = bpy.data.filepath
manifest = {}
if blend:
    _glb, manifest_path = blender_project.project_files(blend)
    try:
        with open(manifest_path, encoding="utf-8") as fh:
            manifest = json.load(fh)
    except (OSError, ValueError):
        manifest = {}

try:
    import addon_utils
    addon_utils.enable("io_annocfg", default_set=True)
    import io_annocfg
    from io_annocfg.tool_paths import find_tool_path
    prefs = bpy.context.preferences.addons["io_annocfg"].preferences
    for attr, env_names, exe_names in (
            ("path_to_rdm4", ("RDM4",), ("rdm4-bin.exe", "rdm4-bin", "rdm4")),
            ("path_to_texconv", ("TEXCONV",), ("texconv.exe", "texconv")),
            ("path_to_filedb_reader", ("FILEDB_READER", "FILEDBREADER"), ("FileDBReader.exe", "FileDBReader"))):
        resolved = find_tool_path(getattr(prefs, attr, ""), env_names, exe_names, io_annocfg.__file__)
        if resolved:
            setattr(prefs, attr, resolved)
    output_rda = os.environ.get("ANNO_RDA_OUTPUT_DIR", "").strip()
    if output_rda and os.path.isdir(output_rda):
        prefs.path_to_rda_folder = output_rda
except Exception as exc:  # noqa: BLE001
    _log("io_annocfg setup skipped", error=f"{type(exc).__name__}: {exc}")

blender_viewport.sharpen_textures(_log)
blender_project.register_save_handler(
    game=manifest.get("game", os.environ.get("ANNO_RDA_GAME", "")),
    source=manifest.get("source", ""), import_mode=manifest.get("import_mode", ""))
_log("project reopened for editing", blend=blend, game=manifest.get("game", ""),
     source=manifest.get("source", ""), objects=len(bpy.data.objects),
     saves=manifest.get("saves", 0))
print(f"PROJECT_OPEN: {blend}")
