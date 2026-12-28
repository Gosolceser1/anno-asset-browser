#!/usr/bin/env python3
"""Asset browser window of Anno Asset Browser.

Reads the merged game view without extracting. Previews textures (Pillow or the
bundled texconv), cfg dependency closures (with 3D models, textures, and raw
XML), text/config files, FileDB props, and interactive RDM 3D meshes.
"""
from __future__ import annotations

import actor_effects
import actor_sounds
import scene_layout
from studio_lighting import ShadingState
from entry_hint import EntryHint
import ask
import index_store
import near_names
import ships_1800
import xml_indent
from outliner_panel import file_title, part_title
import asset_entries
import rust_names
import rust_png
import rust_textures
import about_panel
import asset_facts_shelf
import asset_icons
import image_view
import drop_lists
import popup_menu
import sound_view
import speed_line
import text_find
import text_page
from tooltip import ToolTip
import list_icons
import clip_image
import load_steps
import kept_corners
import kept_icons
import exploded_card
import favorite_assets
import open_history
import picture_grid
import recent_assets
from ui_fonts import sized
from one_line_label import OneLineLabel, elide_middle, fit_middle
import bisect
import fnmatch
import glob
import copy
import dataclasses
import functools
import hashlib
import collections
import html
import io
import json
import math
import os
import pickle
import posixpath
import queue
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import threading
import time
import tkinter as tk
from tkinter import font as tkfont
from collections import Counter, OrderedDict
from tkinter import filedialog, ttk
import zlib

import anno_rda_extract as core
import blender_setup as _blender_setup
from external_tools import (  # find_* re-exported for the GUI and tools/dev scripts
    find_filedb, find_rdm4, find_texconv, no_window_flags,
)
import game_archive
import text_preview
import camera_shakes_117
import cfg_entry
import cfg_text
import cfg_hosts
import cfg_twins
import effect_only
import daytime
import decal_details_1800
import blender_shader_rules
import terrain_stone_nodes
import clip_pose
import clip_resample_117
import dds_mips
import dds_packed
import glb_io
import glb_pieces
import glb_materials
import ground_grid
import model_random
import ifo_markers
import joint_hosts
import ship_modules_117
import ship_placement_117
import turret_mounts
import audience_117
import crowd_levels_117
import gl_place_levels
import filedb_tree
import fc_codec
import feedback_actors
import feedback_constants_117
import feedback_constants_1800
import feedback_sources_117
import feedback_sources_1800
import feedback_spawn_1800
import feedback_state_117
import feedback_state_1800
import feedback_timeline
import first_stage
import first_tables
import quick_load
import object_links_117
import object_links_1800
import package_glb
import package_parts
import ground_limits_117
import lava_scene_117
import live_ground
import shared_parts
import shipped_picture
import terrain_adapt
import troop_117
import unit_scale
import vertex_animation_117
import used_files
import variant_flags_117
import view_state
import rdm4_textures
import rdm_glb
import rdm_mesh
import mesh_own_material
import model_twins
import night_people
import null_texture_117
import null_texture_1800
import asset_search
from glb_materials import (  # re-exported for the viewer, tools and tests
    anno_shader,
    is_engine_placeholder,
)
from cfg_text import IMAGE_EXTS, model_block_filename  # re-exported for tools and tests
from game_archive import (  # path rules re-exported for tools and tests
    GameArchive,
    close_archive_reader as _close_archive_reader,
    closest_path_candidate,
    collapse_root_twins,
    is_engine_dev_path as _is_engine_dev_path,
    known_dependency_companion as _known_dependency_companion,
    skin_base_paths,
    specific_dirs as _specific_dirs,
)
import archers_117
import artillery_117
import artillery_1800
import burn_fire
import debris
import ground_marks
import floor_dust
import particle_assets
import particle_playback
import phase_effects_117
import probe_scene
import probe_volume
import prop_assets
import prop_colors_1800
import prp_fields
import region_ambients
import sail_steps_117
import scene_markers
import owner_colour
import weather_117
import weather_1800
import sequence_models
import state_clock
import transform_steps
import triangle_census
import sequence_names

try:
    from mesh_viewer import GlbModel, MeshViewer
except Exception as _viewer_import_error:  # noqa: BLE001 - optional viewer
    GlbModel = MeshViewer = None
    MESH_VIEWER_UNAVAILABLE = (
        "The 3D preview needs the Pillow package, which this Python does not have.\n"
        "Install it with:  py -3 -m pip install Pillow  and restart the app."
        if getattr(_viewer_import_error, "name", "") == "PIL"
        else f"The 3D preview module failed to load: {_viewer_import_error!r}")
else:
    MESH_VIEWER_UNAVAILABLE = ""

try:
    import debug_tools
except Exception:  # noqa: BLE001
    debug_tools = None

try:
    from rdm_animation import (
        RDM_KIND_ANIMATION as _RDM_KIND_ANIMATION,
        RDM_KIND_MESH as _RDM_KIND_MESH,
        RDM_KIND_UNKNOWN as _RDM_KIND_UNKNOWN,
        clip_moves,
        has_skeleton as _rdm_has_skeleton,
        parse_animation,
        rdm_kind as _rdm_kind,
        skeleton_joints,
    )
except Exception:  # noqa: BLE001 - optional: preview then converts animation clips blindly
    _RDM_KIND_ANIMATION = "animation"
    _RDM_KIND_MESH = "mesh"
    _RDM_KIND_UNKNOWN = "unknown"
    _rdm_kind = None
    clip_moves = None
    parse_animation = None
    skeleton_joints = None
    _rdm_has_skeleton = None


class AnimationClipSelected(ValueError):
    """The selected .rdm holds only animation; the preview shows the clip's data."""

    def __init__(self, message, summary=None):
        super().__init__(message)
        self.summary = summary or {}


_ANSI_RE = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
_ASCII_TOOL_RE = re.compile(r"[^\x20-\x7e\n]")


# No limit of our own: the largest object places 3,922 things (roman_ruins_group_level3_03).
PACKAGE_MAX_PLACEMENTS = float(os.environ.get("ANNO_PACKAGE_MAX_PLACEMENTS", "inf"))

def _tool_error_text(output, limit=3):
    """The useful line(s) of an rdm4 error, without ANSI, logs or box drawing.

    rdm4 prints coloured `INFO` lines, a box, a `panicked at` line, then the
    chain of "While parsing field …" lines. Only the chain says what the file
    actually is, so the log lines are skipped even when they come first.
    """
    if not output:
        return ""
    text = _ANSI_RE.sub("", str(output))
    text = _ASCII_TOOL_RE.sub("", text)
    interesting = []
    for line in text.splitlines():
        stripped = line.strip(" -|╺╸━┅")
        if not stripped:
            continue
        if re.match(r"\[?\d{4}-\d\d-\d\dT", stripped):
            continue
        lowered = stripped.lower()
        if "] info " in lowered or "] debug " in lowered or "] warn " in lowered:
            continue
        if lowered.startswith(("note: run with `rust_backtrace", "panicked at",
                               "thread '", "called `result::unwrap()`",
                               "backtrace")):
            continue
        if lowered.startswith(("using input file", "export skeleton",
                               "export animation", "material index")):
            continue
        interesting.append(stripped)
        if len(interesting) >= limit:
            break
    return " / ".join(interesting)[:400]


def _dbg(tag, message, **fields):
    if debug_tools is not None:
        debug_tools.log(tag, message, **fields)


def _dbg_exception(tag, exc, **fields):
    if debug_tools is not None:
        debug_tools.exception(tag, (type(exc), exc, exc.__traceback__), **fields)
    else:
        _dbg(tag, "exception", error=f"{type(exc).__name__}: {exc}", **fields)


def _cfg_sequence_seconds(text, sequence):
    """Wall seconds of one pass of CFG *text*'s SEQUENCE *sequence* (its
    length over its Speed), or None when the CFG has no such sequence or it
    has no length."""
    for row in cfg_text.cfg_sequences(text or ""):
        if row["id"] == sequence:
            speed = float(row.get("speed") or 1.0)
            length = float(row.get("length") or 0.0) / (speed if speed > 0.0 else 1.0)
            return length if length > 0.0 else None
    return None


BLENDER_CHECK_KEEP_BLENDS = 3  # newest round-trip runs that keep their saved .blend files
_BLENDER_CHECK_RUN = re.compile(r"^\d{8}-\d{6}-\w+$")


def _prune_blender_check_blends(base, keep=BLENDER_CHECK_KEEP_BLENDS):
    """Drop the saved .blend files (~70 MB each) of all but the newest *keep* runs.

    Only for the app's own logs/blender-check folder and its stamped run folders;
    each run's reports, Blender logs and exported CFGs stay, except that run
    folders older than the newest debug_tools.BLENDER_CHECK_KEEP_RUNS are
    removed whole. Returns bytes freed from .blend files.
    """
    default_base = os.path.join(ROOT, "logs", "blender-check")
    if os.path.normcase(os.path.abspath(base)) != os.path.normcase(os.path.abspath(default_base)):
        return 0
    try:
        runs = sorted(name for name in os.listdir(base)
                      if _BLENDER_CHECK_RUN.match(name) and os.path.isdir(os.path.join(base, name)))
    except OSError:
        return 0
    freed = 0
    # Stamps sort by time; the game suffix only breaks ties within one second.
    for name in runs[:-keep] if keep > 0 else runs:
        blends = os.path.join(base, name, "blends")
        if not os.path.isdir(blends):
            continue
        size = sum(os.path.getsize(os.path.join(folder, file))
                   for folder, _dirs, files in os.walk(blends) for file in files)
        shutil.rmtree(blends, ignore_errors=True)
        if not os.path.isdir(blends):
            freed += size
        else:
            _dbg("blender-check", "could not remove old .blend files", path=blends, level="WARN")
    if freed:
        _dbg("blender-check", "old round-trip .blend files removed", runs_kept=keep,
             freed_mb=round(freed / 1048576, 1), base=base)
    if debug_tools is not None:
        # Whole run folders beyond the newest BLENDER_CHECK_KEEP_RUNS go too
        # (not counted in the return value); deletions are logged there.
        debug_tools.prune_stamped(base, debug_tools.BLENDER_CHECK_RUN_NAME,
                                  debug_tools.BLENDER_CHECK_KEEP_RUNS, "dir")
    return freed


def _remove_browser_temp(path, *, action, trace_id=""):
    try:
        if os.path.isdir(path):
            shutil.rmtree(path)
        elif os.path.exists(path):
            os.remove(path)
    except FileNotFoundError:
        pass
    except OSError as exc:
        _dbg_exception("cleanup", exc, action=action, path=path, trace_id=trace_id)


def _blender_userpref_path(blender, environment=None):
    """Find existing Blender preferences so isolated launches avoid Quick Setup."""
    env = environment or os.environ
    candidates = []
    configured = env.get("BLENDER_USER_CONFIG")
    if configured:
        candidates.append(os.path.join(configured, "userpref.blend"))
    version = _blender_setup.version_from_path(blender)
    if not version:
        version = _blender_setup.blender_version(blender)
    config_root = _blender_setup.config_root()
    if version and config_root:
        candidates.append(os.path.join(config_root, version, "config", "userpref.blend"))
    for candidate in candidates:
        try:
            if os.path.isfile(candidate):
                return candidate
        except OSError as exc:
            _dbg("blender", "could not inspect user preferences",
                 path=candidate, error=str(exc))
    return ""

BG = "#0f141b"
PANEL = "#161d26"
FG = "#d7dee8"
SOFT = "#9fb3c8"
ACCENT = "#3d7ea6"
ACCENT_FG = "#ffffff"
BORDER = "#2a3646"
LOG_BG = "#0b0f14"


TEXT_EXTS = {".cfg", ".fc", ".ifo", ".xml", ".json", ".txt", ".csv", ".lua", ".py",
             ".ini", ".yaml", ".yml", ".md", ".log"}
COMPLETE_CFG_TOKEN = "__complete_package__"
TEXT_PREVIEW_LIMIT = 1_500_000  # bytes of a text file the preview pane shows
UNSHIPPED_TEXTURE = "MISSING texture"  # package trace status: the game does not ship it
# Search as you type waits this long after the last key (one filter pass is
# ~0.4 s over the 1800 index, so per-key filtering would queue them up).
SEARCH_TYPING_DELAY_MS = 350
NAMED_ASSET_EXPANSION_CAP = 2000  # name/GUID matches whose files a search adds
SEARCH_NON_EDIT_KEYS = {"Return", "KP_Enter", "Up", "Down", "Left", "Right", "Home",
                        "End", "Tab", "Shift_L", "Shift_R", "Control_L", "Control_R",
                        "Alt_L", "Alt_R", "Escape"}
NOTHING_TO_DRAW = "Nothing to draw"  # package_debug.empty_package_reason prefix
PAGE_SIZE = 1_000
LIST_INSERT_BATCH = 200
LIST_INSERT_DELAY_MS = 5
# Longer than the OS double-click time (Windows default 500 ms): a click on a
# collapsed group waits this long before closing the drawer.
GROUP_DOUBLE_CLICK_MS = 550
FOLDER_OPTION_CAP = 800
ALL_ARCHIVES_LABEL = "(all archives)"
ALL_FOLDERS_LABEL = "(all folders)"
# Anno 117 ships 51 8K textures (50 at 8192x8192 = 67.1M px: ceremonial_ground,
# gambling_house_01, food_wine, theatre_01, volcano horizon, world_map; and one
# 8960x8960 = 80.3M px religion pattern); Anno 1800's largest is <= 40M px.
MAX_PIXELS = 85_000_000
# Modules besides this one whose code shapes a converted GLB: editing any of
# them invalidates the static render cache (their mtimes are part of its key).
CONVERSION_MODULES = ("rdm_mesh.py", "rdm_glb.py", "rdm_glb_colors.py", "columns.py",
                      "rdm_multimesh.py", "glb_materials.py", "cfg_text.py",
                      "game_archive.py", "glb_io.py", "glb_pieces.py", "package_glb.py",
                      "package_parts.py",
                      "rdm4_textures.py",
                      "shipped_picture.py", "transform_steps.py", "state_clock.py",
                      "object_links_117.py", "object_links_1800.py", "variant_flags_117.py",
                      "plant_wind_1800.py", "prop_colors_1800.py", "plant_wind_117.py", "null_texture_117.py",
                      "null_texture_1800.py",
                      "window_interior_117.py", "vertex_animation_117.py", "terrain_stone_1800.py",
                      "cloth_colliders.py", "cloth_ripples.py",
                      "cloth_sharing_117.py", "sail_steps_117.py",
                      "uv_transform.py", "feedback_actors.py", "feedback_compile_1800.py",
                      "feedback_compile_117.py", "feedback_sources_117.py",
                      "building_floor_117.py", "building_floor_1800.py",
                      "feedback_constants_117.py",
                      "feedback_spawn_117.py", "feedback_state_117.py",
                      "model_random.py", "night_people.py", "feedback_motion.py", "feedback_random.py", "feedback_random_117.py",
                      "feedback_random_1800.py", "feedback_sources_1800.py",
                      "feedback_spawn_1800.py", "feedback_state_1800.py",
                      "feedback_timeline.py", "terrain_adapt.py", "live_ground.py",
                      "cfg_twins.py", "ground_limits_117.py",
                      "model_twins.py", "ship_modules_117.py", "ship_placement_117.py",
                      "turret_mounts.py", "audience_117.py", "model_places.py", "crowd_levels_117.py",
                      "gl_place_levels.py")
ARCHIVE_INDEX_CACHE_LIMIT = 256 * 1024 * 1024
PACKAGE_MESH_CACHE_LIMIT = 384 * 1024 * 1024
PARSED_CLIPS_KEPT = 256     # more than any package plays; bounds the memory
_AUX_CACHE_LOCK = threading.Lock()
_ASSETS_XML_LOCK = threading.RLock()
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = os.path.dirname(os.path.abspath(__file__))

CUSTOM_TYPE_LABEL = "Custom (Ext)"

TYPE_PRESETS = {
    "All asset files": "dds,png,tga,cfg,prp,rdm,ifo,fc,xml",
    "Objects (.cfg)": "cfg",
    "3D Models (.rdm)": "rdm",
    "Textures (.dds, .png…)": "dds,png,tga,bmp,jpg",
    "Props (.prp)": "prp",
    "Config / Text": "cfg,xml,json,txt,ifo,fc",
    "Everything (*)": "",
}
PREVIEW_CUT = "… The preview stops here."
EVERY_FILE_LABEL = next(label for label, types in TYPE_PRESETS.items() if not types)


def _preset_listing(path):
    """The usual file type choice, or every file when that would hide *path*."""
    usual = next(iter(TYPE_PRESETS))
    ext = posixpath.splitext(path)[1].lstrip(".").lower()
    return usual if ext in TYPE_PRESETS[usual].split(",") else EVERY_FILE_LABEL


def _xml_syntax_spans(text):
    """Return coalesced character ranges for a lightweight XML syntax highlighter."""
    spans = {}

    def add(style, start, end):
        if end <= start:
            return
        ranges = spans.setdefault(style, [])
        if ranges and ranges[-1][1] == start:
            ranges[-1] = (ranges[-1][0], end)
        else:
            ranges.append((start, end))

    length = len(text)
    index = 0
    while index < length:
        if text.startswith("<!--", index):
            end = text.find("-->", index + 4)
            end = length if end < 0 else end + 3
            add("xml_comment", index, end)
            index = end
            continue
        if text.startswith("<![CDATA[", index):
            end = text.find("]]>", index + 9)
            end = length if end < 0 else end + 3
            add("xml_cdata", index, end)
            index = end
            continue
        if text.startswith("<?", index):
            end = text.find("?>", index + 2)
            end = length if end < 0 else end + 2
            add("xml_declaration", index, end)
            index = end
            continue
        if text.startswith("<!", index):
            end = index + 2
            quote = ""
            bracket_depth = 0
            while end < length:
                char = text[end]
                if quote:
                    if char == quote:
                        quote = ""
                elif char in ("'", '"'):
                    quote = char
                elif char == "[":
                    bracket_depth += 1
                elif char == "]" and bracket_depth:
                    bracket_depth -= 1
                elif char == ">" and not bracket_depth:
                    end += 1
                    break
                end += 1
            add("xml_declaration", index, end)
            index = end
            continue
        if text[index] == "<":
            end = index + 1
            quote = ""
            while end < length:
                char = text[end]
                if quote:
                    if char == quote:
                        quote = ""
                elif char in ("'", '"'):
                    quote = char
                elif char == ">":
                    break
                end += 1
            if end >= length:
                add("xml_punctuation", index, length)
                break

            add("xml_punctuation", index, index + 1)
            cursor = index + 1
            if text[cursor] == "/":
                add("xml_punctuation", cursor, cursor + 1)
                cursor += 1
            name_start = cursor
            while cursor < end and not text[cursor].isspace() and text[cursor] not in "/> ?=":
                cursor += 1
            add("xml_tag", name_start, cursor)

            while cursor < end:
                if text[cursor].isspace():
                    cursor += 1
                    continue
                if text[cursor] in "/?=":
                    add("xml_punctuation", cursor, cursor + 1)
                    cursor += 1
                    continue
                attr_start = cursor
                while cursor < end and not text[cursor].isspace() and text[cursor] not in "/> ?=":
                    cursor += 1
                if cursor == attr_start:
                    cursor += 1
                    continue
                add("xml_attribute", attr_start, cursor)
                while cursor < end and text[cursor].isspace():
                    cursor += 1
                if cursor < end and text[cursor] == "=":
                    add("xml_punctuation", cursor, cursor + 1)
                    cursor += 1
                    while cursor < end and text[cursor].isspace():
                        cursor += 1
                    if cursor < end and text[cursor] in ("'", '"'):
                        quote = text[cursor]
                        value_start = cursor
                        cursor += 1
                        while cursor < end and text[cursor] != quote:
                            cursor += 1
                        cursor = min(end, cursor + 1)
                        add("xml_string", value_start, cursor)
                    else:
                        value_start = cursor
                        while cursor < end and not text[cursor].isspace() and text[cursor] not in "/>":
                            cursor += 1
                        add("xml_string", value_start, cursor)

            add("xml_punctuation", end, end + 1)
            index = end + 1
            continue

        next_tag = text.find("<", index)
        end = length if next_tag < 0 else next_tag
        cursor = index
        while cursor < end:
            if text[cursor] == "&":
                semicolon = text.find(";", cursor + 1, min(end, cursor + 32))
                if semicolon >= 0:
                    add("xml_entity", cursor, semicolon + 1)
                    cursor = semicolon + 1
                    continue
            if text[cursor].isspace():
                cursor += 1
                continue
            value_start = cursor
            while cursor < end and not text[cursor].isspace() and text[cursor] != "&":
                cursor += 1
            if cursor == value_start:
                cursor += 1
            else:
                add("xml_value", value_start, cursor)
        index = end
    return spans


def _apply_xml_syntax_highlighting(widget, text, *, dark=True, spans=None):
    """Apply XML color ranges (or *spans*, in the same names) to a populated Tk Text
    widget in bounded batches."""
    palette = ({
        "xml_tag": "#89dceb",
        "xml_attribute": "#a6e3a1",
        "xml_string": "#f9e2af",
        "xml_value": "#cba6f7",
        "xml_comment": "#7f849c",
        "xml_cdata": "#94e2d5",
        "xml_declaration": "#f38ba8",
        "xml_entity": "#fab387",
        "xml_punctuation": "#bac2de",
    } if dark else {
        "xml_tag": "#0550ae",
        "xml_attribute": "#116329",
        "xml_string": "#953800",
        "xml_value": "#6639ba",
        "xml_comment": "#6e7781",
        "xml_cdata": "#0550ae",
        "xml_declaration": "#cf222e",
        "xml_entity": "#953800",
        "xml_punctuation": "#57606a",
    })
    if spans is None:
        spans = _xml_syntax_spans(text)
    to_index = _text_offset_indexer(text)
    for style, ranges in spans.items():
        widget.tag_configure(style, foreground=palette[style])
        for offset in range(0, len(ranges), 512):
            args = []
            for start, end in ranges[offset:offset + 512]:
                args.extend((to_index(start), to_index(end)))
            widget.tk.call(widget._w, "tag", "add", style, *args)
    return sum(len(ranges) for ranges in spans.values())


def non_mesh_skip_status(path):
    """Why a <Files>/<PropContainers> reference adds no mesh, in plain words.

    Light and effect CFGs hold no model (checked: every 1800 and 117 CFG under
    /lights/ is light-only); their lights and particles still reach the scene
    through the marker collector, which reads the same children.
    """
    low = path.lower()
    if "/lights/" in low:
        what = "light-only CFG; its light is drawn as a scene marker"
    elif low.endswith(".rdp"):
        what = "particle effect; drawn as a scene marker"
    else:
        what = "effect CFG; its particles/lights are drawn as scene markers"
    return f"SKIPPED as mesh: {what}"


def _is_xml_preview(path, text):
    """True when a text preview should be syntax-highlighted as XML."""
    suffix = os.path.splitext(path or "")[1].lower()
    if not text or text.startswith("Dependency summary for:"):
        return False
    return (suffix in {".cfg", ".xml", ".ifo", ".fc", ".rdp", ".prp"}
            or text.lstrip().startswith("<"))


def _text_offset_indexer(text):
    """Map character offsets to Tk ``line.column`` indices.

    ``1.0+Nc`` makes Tk walk N characters from the top for every index, so
    tagging a large CFG was quadratic (a 640 KB package CFG took ~3 minutes
    and froze the UI).  ``line.column`` indices resolve in O(log lines).
    """
    line_starts = [0]
    newline = text.find("\n")
    while newline >= 0:
        line_starts.append(newline + 1)
        newline = text.find("\n", newline + 1)

    def to_index(offset):
        line = bisect.bisect_right(line_starts, offset) - 1
        return f"{line + 1}.{offset - line_starts[line]}"
    return to_index


ASSET_REGISTRY_PATHS = {
    "117": "data/base/config/export/assets.xml",
    "1800": "data/config/export/main/asset/assets.xml",
}


@functools.lru_cache(maxsize=None)      # a few thousand names, asked for millions of times
def _asset_xml_local_name(tag):
    name = str(tag).rsplit("}", 1)[-1].split("[", 1)[0].split(" ", 1)[0].strip().lower()
    return name[2:] if name.startswith("m_") else name


def _asset_xml_child_text(node, path):
    current = node
    for wanted in path:
        current = next(
            (child for child in list(current)
             if _asset_xml_local_name(child.tag) == wanted.lower()),
            None,
        ) if current is not None else None
        if current is None:
            return ""
    return (current.text or "").strip()


def _asset_xml_descendant_texts(node):
    """The first text in *node* under each name, by lower-case name."""
    found = {}
    for child in node.iter():
        if child.text:
            value = child.text.strip()
            if value:
                found.setdefault(_asset_xml_local_name(child.tag), value)
    return found


TEMPLATE_REGISTRY_PATHS = {
    "117": "data/base/config/export/templates.xml",
    "1800": "data/config/export/main/asset/templates.xml",
}

TEXT_REGISTRY_PATHS = {
    "117": "data/base/config/gui/texts_english.xml",
    "1800": "data/config/gui/texts_english.xml",
}


def game_texts_from_xml(data):
    """Text id -> English text from texts_english.xml.

    117 keys each entry by <LineId>, 1800 by the asset <GUID>; reading only
    LineId left 1800 with no texts, so every 1800 name fell back to the raw one.
    """
    text = data.decode("utf-8", "replace") if isinstance(data, bytes) else data
    return {ident: html.unescape(shown) for ident, shown in re.findall(
        r"<(?:LineId|GUID)>(-?\d+)</(?:LineId|GUID)>\s*<Text>([^<]*)</Text>", text)}


# Templates that are scenery/tooling rather than things a player builds.
_LOW_PRIORITY_TEMPLATES = {
    "prop", "visualobject", "skin", "portrait", "positionmarker",
    "questobjectgeneric", "deprecatedprovincestoryobject",
    "deprecatedcampaignquestobject", "deprecatedprovincestoryquestunit",
    "simpleprop", "dummy", "effect", "editorobject",
}

LIST_HEADER_PREFIX = "\x00§"
# A list row "<prefix><lead>\x00<cfg>": one of the lead asset's variation CFGs
# that the asset list files under another asset (see shared_variation_cfgs).
VARIATION_ALIAS_PREFIX = "\x00≡"
OTHER_FILES_SECTION = "Other files"

# Top-level template groups that only hold editor/tooling templates.
_TEMPLATE_GROUP_NOISE = {"autocreatetemplates", "editor"}


def template_categories_from_xml(data):
    """Map template name -> the game's category path from templates.xml.

    templates.xml nests <Group><Name>Objects</Name><Group><Name>Buildings
    </Name>... <Template><Name>Production</Name>; the group names are the
    game's own organisation ("Objects / Buildings / Factories").
    """
    import xml.etree.ElementTree as ET
    root = ET.fromstring(data)
    out = {}

    def walk(node, path):
        name = ""
        for child in node:
            if child.tag == "Name":
                name = (child.text or "").strip()
                break
        here = path + [name] if name else path
        for child in node:
            if child.tag == "Group":
                walk(child, here)
            elif child.tag == "Template":
                tname = (child.findtext("Name") or "").strip()
                if tname:
                    out[tname] = " / ".join(here)

    for group in root:
        if group.tag == "Group":
            walk(group, [])
    return out


def _asset_records(index, cfg_path, game):
    """The records of *index* (_asset_guid_index_from_xml) for *cfg_path*,
    also when it is the copy of the file assets.xml names (cfg_twins)."""
    low = cfg_path.lower().replace("\\", "/")
    index = index or {}
    return list(index.get(low) or index.get(cfg_twins.source_name(low, game)) or ())


def _readable_name(name):
    """The game's internal *name* where it gives no text: "tree_beech_02" reads
    "Tree beech 02"; a name that already has spaces stays."""
    if "_" not in name or " " in name:
        return name
    words = " ".join(name.replace("_", " ").split())
    return words[:1].upper() + words[1:]


def game_identity_map(guid_index, template_categories, texts=None, own=None):
    """CFG path -> (category, template, game name) for list labels/search.

    The engine reads 117 CFGs from shared/ while assets.xml names data/, so
    both spellings resolve to the same identity. *own*: the record to use
    where it is not the first one (ships_1800).
    """
    out = {}
    for path, records in (guid_index or {}).items():
        record = (own or {}).get(path.lower()) or next((r for r in records if r.get("template")), None)
        if record is None:
            continue
        template = record.get("template", "")
        category = template_categories.get(template, "")
        if category.split(" / ", 1)[0].lower() in _TEMPLATE_GROUP_NOISE:
            category = ""
        texts = texts or {}
        name = record.get("name", "")
        display = (texts.get(record.get("text_id", ""))
                   or texts.get(record.get("guid", "")) or _readable_name(name))
        # No build-menu group: the template itself ("OrnamentalBuilding" ->
        # "Ornamental Building") says more than its folder ("Buildings").
        pretty = re.sub(r"(?<=[a-z])(?=[A-Z])|(?<=[A-Za-z])(?=\d)", " ",
                        re.sub(r"^DEPRECATED", "", template)).strip()
        group = (texts.get(record.get("category_id", ""))
                 or pretty
                 or (category.rsplit(" / ", 1)[-1] if category else ""))
        if texts.get(record.get("category_id", "")):
            rank = 0          # a real build-menu group
        elif template.lower() in _LOW_PRIORITY_TEMPLATES or not category:
            rank = 2          # props, skins, portraits, markers, editor bits
        else:
            rank = 1
        # (category path, template, internal name, in-game name, group, rank)
        ident = (category, template, name, display, group, rank)
        low = path.lower()
        out[low] = ident
        if low.startswith("data/"):
            out.setdefault("shared/" + low[5:], ident)
    return out


def variation_alias(lead, path):
    return f"{VARIATION_ALIAS_PREFIX}{lead.lower()}\x00{path}"


def alias_target(row):
    """The CFG a list row opens: itself, or the CFG a variation alias names."""
    if row.startswith(VARIATION_ALIAS_PREFIX):
        return row.rsplit("\x00", 1)[1]
    return row


def shared_variation_cfgs(guid_index, lead, listed, game="", own=None):
    """Variation CFGs of *lead*'s asset that *listed* does not already hold.

    1800 Tropical Forest (GUID 103125) has 10 variations; 9 are shared with
    Small Palm Tree, Palm Tree and Philodendron, and the list filed each
    shared CFG under the first asset naming it, so the forest showed only
    its bare variation 0. Returns ``[(variation, cfg path)]`` in variation
    order, for the asset whose record the list uses for *lead*.
    """
    records = _asset_records(guid_index, lead, game)
    record = (own or {}).get(cfg_twins.source_name(lead.lower().replace("\\", "/"), game)) \
        or next((r for r in records if r.get("template")), None)
    guid = record.get("guid") if record else None
    if not guid or record.get("variation") is None:
        return []
    by_guid = _variations_by_guid(guid_index)
    have = {cfg_twins.source_name(path.lower(), game) for path in listed}
    return [(variation, path) for variation, path in by_guid.get(guid, ())
            if cfg_twins.source_name(path.lower(), game) not in have]


_VARIATIONS_BY_GUID = {"index": None, "map": {}}


def _movement_asset_split(document, prop, tables=()):
    """``{guid: (template, BaseAssetGUID or None, text from its first <prop>)}``
    of an asset_entries.Document. Each of *tables* sees every asset too, so they come out
    of the same pass: ``add(guid, template, base, block)``. A table's ``tags`` are
    the openings it looks for; an asset without any of them says nothing to it, and
    it gets "" for the block. Without ``tags`` it gets every block."""
    tags = list(dict.fromkeys(tag for table in tables for tag in getattr(table, "tags", ())))
    looks = [(table.add, sum(1 << tags.index(tag) for tag in set(table.tags))
              if hasattr(table, "tags") else -1) for table in tables]
    assets = {}
    for guid, start, end, name, parent, section, inside in document.entries(prop, tags):
        assets[guid] = (name, parent, document.cut(section, end) if section >= 0 else "")
        block = None
        for add, wanted in looks:
            if wanted != -1 and not wanted & inside:
                add(guid, name, parent, "")
                continue
            if block is None:
                block = document.cut(start, end)
            add(guid, name, parent, block)
    return assets


def _section_value_reader(prop, field):
    """``value_in(text)``: the first ``<field>`` value inside a ``<prop>``
    section of ``text`` (searching each section up to its ``</prop>``, the
    last one to the end), or None. Same result as the tempered regex
    ``<prop>(?:(?!</prop>).)*?<field>`` without its per-character
    look-ahead, which made the movement tables cost ~10 s each."""
    opening, closing = f"<{prop}>", f"</{prop}>"
    pattern = re.compile(rf"<{field}>\s*([^<\s]+)\s*<")

    def value_in(text):
        start = text.find(opening)
        while start >= 0:
            end = text.find(closing, start)
            found = pattern.search(text, start, len(text) if end < 0 else end)
            if found:
                return found.group(1)
            if end < 0:
                return None
            start = text.find(opening, end)
        return None
    return value_in


def _template_blocks(text):
    """``[(name, block)]`` for each top-level template of templates.xml.

    A template can hold nested ``<Template>`` elements (117 NavalUnit's
    Actor), so each block runs to the next ``<Template><Name>``, not to the
    first ``</Template>``.
    """
    starts = [(found.start(), found.group(1))
              for found in re.finditer(r"<Template>\s*<Name>(\w+)</Name>", text)]
    blocks = []
    for index, (start, name) in enumerate(starts):
        end = starts[index + 1][0] if index + 1 < len(starts) else len(text)
        blocks.append((name, text[start:end]))
    return blocks


def _variations_by_guid(guid_index):
    if _VARIATIONS_BY_GUID["index"] is not guid_index:
        found = {}
        for path, records in guid_index.items():
            if path.startswith("shared/"):
                continue  # 117 engine duplicate of a data/ path
            for record in records:
                if record.get("guid") and record.get("variation") is not None:
                    found.setdefault(record["guid"], set()).add((record["variation"], path))
        _VARIATIONS_BY_GUID.update(index=guid_index,
                                   map={guid: sorted(items) for guid, items in found.items()})
    return _VARIATIONS_BY_GUID["map"]


def game_identity_label(ident):
    """Short row label: the in-game name and its build-menu group."""
    display, group = ident[3], ident[4]
    return f"{display} · {group}" if group and group != display else display


def _asset_guid_index_from_xml(data, available_cfg_paths, cancel_check=None):
    """Build a lightweight CFG-to-asset identity map from one game's assets.xml."""
    import xml.etree.ElementTree as ET

    available = {path.lower().replace("\\", "/").lstrip("/")
                 for path in available_cfg_paths}
    index = {}
    stats = {"assets": 0, "assets_with_guid": 0, "cfg_links": 0}
    ship_assets = {}    # GUID -> the metadata of a modular ship or its skin
    unit_elements = {}  # GUID -> (base GUID, models) of what mans its modules
    module_rules = ""

    def cfg_links(asset_node):
        found = []

        def walk(node, route=(), variation=None):
            tag = _asset_xml_local_name(node.tag)
            current_route = route + (tag,)
            if (tag == "variations" and len(current_route) >= 3
                    and current_route[-3:] == ("values", "object", "variations")):
                item_index = 0
                for child in list(node):
                    if _asset_xml_local_name(child.tag) == "item":
                        walk(child, current_route, item_index)
                        item_index += 1
                    else:
                        walk(child, current_route, variation)
                return

            if tag in {"cfg", "filename"} and node.text:
                raw = node.text.strip().replace("\\", "/")
                if raw.lower().endswith(".cfg"):
                    path = posixpath.normpath(raw).lstrip("/").lower()
                    if path in available:
                        found.append((path, "/".join(current_route), variation))

            for child in list(node):
                walk(child, current_route, variation)

        walk(asset_node)
        return found

    try:
        for _event, node in ET.iterparse(io.BytesIO(data), events=("end",)):
            if _asset_xml_local_name(node.tag) != "asset":
                continue
            stats["assets"] += 1
            guid = _asset_xml_child_text(node, ("values", "standard", "guid"))
            if guid:
                stats["assets_with_guid"] += 1
            texts = _asset_xml_descendant_texts(node)
            metadata = {
                "guid": guid,
                "name": _asset_xml_child_text(node, ("values", "standard", "name")),
                "icon": _asset_xml_child_text(node, ("values", "standard", "iconfilename")),
                "template": _asset_xml_child_text(node, ("template",))
                            or _asset_xml_child_text(node, ("values", "standard", "template")),
                "base_guid": texts.get("baseassetguid", ""),
                "line_id": texts.get("lineid", ""),
                "picking_asset": texts.get("pickingasset", ""),
                # Slot/SlotType: the kind of place on the island it is built on.
                "slot": _asset_xml_child_text(node, ("values", "slot", "slottype")),
                # Mesh/DefaultSequence: the SequenceType name the object plays
                # when placed (cfg_text.sequence_type_id).
                "default_sequence": texts.get("defaultsequence", ""),
                # In-game display name and build-menu category text ids.
                "text_id": _asset_xml_child_text(node, ("values", "text", "oasisid")),
                "category_id": texts.get("buildingcategoryname", ""),
                # Attacker/Turrets/Item/TurretCfg in order: the game mounts
                # the i-th at the CFG's .ifo dummy turret_<i> (1800 battle
                # cruiser: 3 x battle_cruiser_turret_01.cfg).
                "turrets": tuple(
                    posixpath.normpath(child.text.strip().replace("\\", "/")).lstrip("/").lower()
                    for child in node.iter()
                    if _asset_xml_local_name(child.tag) == "turretcfg"
                    and (child.text or "").strip()),
                # 117 modular ships and their skins: what they are made of.
                "ship": ship_modules_117.record(node),
                # 117 Hippodrome: the crowds on its .ifo dummies.
                "stands": audience_117.stands(node),
            }
            if metadata["ship"]:
                ship_assets[guid] = metadata
            models = ship_modules_117.element_models(node)
            if models is not None:
                unit_elements[guid] = metadata["base_guid"], models
            module_rules = module_rules or ship_placement_117.rules_text(node)
            seen = set()
            for path, field, variation in cfg_links(node):
                signature = (path, guid, variation, field)
                if signature in seen:
                    continue
                seen.add(signature)
                record = {
                    **metadata,
                    "cfg_path": path,
                    "field": field,
                    "variation": variation,
                }
                index.setdefault(path, []).append(record)
                stats["cfg_links"] += 1
            node.clear()
            if cancel_check is not None and cancel_check():
                return None, stats
    except ET.ParseError:
        raise
    _complete_ships(index, ship_assets, unit_elements, module_rules)
    return index, stats


def _complete_ships(index, ship_assets, unit_elements, module_rules):
    """Give the ship records of *index* what they inherit, the units and the
    placement rules of their modules, and list a ship that names no CFG of its
    own under the one of its base asset."""
    parents = {guid: ship["base_guid"] for guid, ship in ship_assets.items()}
    whole = ship_modules_117.inherit(
        {guid: ship["ship"] for guid, ship in ship_assets.items()}, parents)
    elements = ship_modules_117.element_cfgs(
        {guid: models for guid, (_base, models) in unit_elements.items()},
        {guid: base for guid, (base, _models) in unit_elements.items()})
    for kept in whole.values():
        if kept and "owner" in kept:
            kept.update(elements=elements, rules=module_rules)
    links = {}
    for records in index.values():
        for record in records:
            if record["guid"] in ship_assets:
                record["ship"] = whole[record["guid"]]
                links.setdefault(record["guid"], []).append(record)
    for guid, ship in ship_assets.items():
        if guid in links or not whole[guid]:
            continue
        base, seen = parents[guid], {guid}
        while base in parents and base not in links and base not in seen:
            seen.add(base)
            base = parents[base]
        for link in links.get(base, ()):
            index[link["cfg_path"]].append({
                **ship, "ship": whole[guid], "cfg_path": link["cfg_path"],
                "field": f"inherited from {base}", "variation": None})


# ---------------------------------------------------------------- tool paths
def find_blender(explicit=""):
    candidates = [explicit, os.environ.get("BLENDER", "")]
    roots = (os.environ.get("ProgramFiles"), os.environ.get("ProgramFiles(x86)"),
             os.environ.get("LOCALAPPDATA"), os.path.expanduser("~"))
    patterns = (os.path.join("Blender Foundation", "Blender *", "blender.exe"),
                os.path.join("Programs", "Blender Foundation", "Blender *", "blender.exe"))
    for root in roots:
        if root:
            for pattern in patterns:
                candidates.extend(sorted(
                    glob.glob(os.path.join(root, pattern)), reverse=True))
    if sys.platform.startswith("linux"):
        candidates.extend(sorted(glob.glob(os.path.join(
            os.path.expanduser("~"), ".local", "opt", "anno-rda-extractor",
            "Blender *", "blender")), reverse=True))
    for candidate in candidates:
        if candidate and os.path.isfile(candidate):
            return os.path.abspath(candidate)
    found = shutil.which("blender")
    return os.path.abspath(found) if found else ""


class ConversionCanceled(Exception):
    """The preview that asked for this conversion is gone."""


from rdm_multimesh import meta_count as rdm_meta_count, run_rdm4 as run_rdm4_pieces  # noqa: E402


def run_cancellable(command, cancel_check=None, timeout=90, **kwargs):
    """subprocess.run that kills the tool as soon as ``cancel_check()`` is
    true, so an abandoned preview stops burning CPU for the one the user is
    now waiting on."""
    if cancel_check is None:
        return subprocess.run(command, capture_output=True, text=True,
                              errors="replace", timeout=timeout, **kwargs)
    proc = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            text=True, errors="replace", **kwargs)
    deadline = time.monotonic() + timeout
    while True:
        try:
            out, err = proc.communicate(timeout=0.2)
            return subprocess.CompletedProcess(command, proc.returncode, out, err)
        except subprocess.TimeoutExpired:
            if cancel_check():
                proc.kill()
                proc.communicate()
                raise ConversionCanceled(command[0])
            if time.monotonic() > deadline:
                proc.kill()
                out, err = proc.communicate()
                raise subprocess.TimeoutExpired(command, timeout, out, err)




def _c4b_piece_hook(glb_path, rdm_piece):
    """Recover C4b vertex colours on one Meta piece before rdm_multimesh merges it.

    Colours are optional (the piece keeps its geometry), the same as the
    single-piece path in _patch_converted_glb, but a failure is logged here:
    run_rdm4 itself has no logger and would drop it silently.
    """
    from rdm_glb_colors import add_rdm_c4b_channels_to_glb
    try:
        add_rdm_c4b_channels_to_glb(glb_path, rdm_piece)
    except Exception as exc:  # noqa: BLE001 - optional enrichment, logged
        _dbg_exception("rdm4", exc, path=glb_path,
                       stage="preserve source C4b vertex data (multi-Meta piece)")


# Base colour PNGs of in-memory part conversions, by (archive, texture key).
_DIFFUSE_PNGS = rdm4_textures.PngCache()


def _hex_to_rgb(hex_color):
    text = (hex_color or "#0b0f14").lstrip("#")
    if len(text) == 6:
        return tuple(int(text[i:i + 2], 16) for i in (0, 2, 4))
    return (11, 15, 20)


def _texture_role(path):
    low = posixpath.basename(path).lower()
    for token, label in (
        ("_diff", "Color"), ("albedo", "Color"), ("_color", "Color"),
        ("_norm", "Normal"), ("_normal", "Normal"),
        ("_metal", "Metal"), ("_rgh", "Rough"), ("_rough", "Rough"),
        ("_height", "Height"), ("_disp", "Height"),
        ("_mask", "Mask"), ("_ao", "AO"), ("_emis", "Glow"),
    ):
        if token in low:
            return label
    return "Texture"


# ---------------------------------------------------------------- decoding
def _decode_with_texconv(data, texconv, suffix=".dds"):
    from PIL import Image
    with tempfile.TemporaryDirectory(prefix="anno-texconv-") as folder:
        source = os.path.join(folder, "texture" + (suffix or ".dds"))
        with open(source, "wb") as fh:
            fh.write(data)
        result = subprocess.run(
            [texconv, "-nologo", "-y", "--ignore-mips", "-ft", "png",
             "-f", "R8G8B8A8_UNORM", "-o", folder, source],
            capture_output=True, text=True, errors="replace", timeout=45, creationflags=no_window_flags())
        produced = [os.path.join(folder, name) for name in os.listdir(folder)
                    if name.lower().endswith(".png")]
        if not produced:
            detail = (result.stderr or result.stdout).strip().splitlines()
            raise ValueError("texconv failed: " + (detail[-1] if detail else "no PNG output"))
        with Image.open(produced[0]) as image:
            image.load()
            return image.copy()


def _open_image(data, texconv, suffix):
    """Pillow image and its source size, cap-checked. DDS layouts Pillow
    rejects decode in memory (dds_packed.decode_uncompressed); texconv, when
    given, is the last resort (Export/Extract only: it writes a temp file)."""
    from PIL import Image

    def fallback():
        decoded = dds_packed.decode_uncompressed(data) if suffix.lower() == ".dds" else None
        if decoded is not None:
            return decoded
        if texconv and suffix.lower() == ".dds":
            return _decode_with_texconv(data, texconv, suffix)
        return None

    old_max_pixels = Image.MAX_IMAGE_PIXELS
    if old_max_pixels is not None and old_max_pixels < MAX_PIXELS:
        Image.MAX_IMAGE_PIXELS = MAX_PIXELS
    try:
        image = rust_textures.opened(data, MAX_PIXELS)
    except Exception:
        image = fallback()
        if image is None:
            raise
    finally:
        Image.MAX_IMAGE_PIXELS = old_max_pixels
    width, height = image.size
    if width * height > MAX_PIXELS:
        raise ValueError(f"{width}x{height} exceeds the {MAX_PIXELS // 1_000_000}M-pixel cap")
    try:
        image.load()
    except Exception:
        image = fallback()
        if image is None:
            raise
    return image, width, height


SOURCE_SIZE_KEY = "annoSourceSize"


def _source_size_info(data):
    """PNG text naming a DDS's own mip-0 size ("256x256"), or None.

    decode_image fits textures to a fixed size; shaders that divide by
    GetDimensions (prop_plant.fx PROP_TINT_ENABLED) need the game's size.
    """
    if len(data) < 20 or data[:4] != b"DDS ":
        return None
    from PIL import PngImagePlugin
    height, width = struct.unpack_from("<II", data, 12)
    info = PngImagePlugin.PngInfo()
    info.add_text(SOURCE_SIZE_KEY, f"{width}x{height}")
    return info


def decode_image(data, size=(760, 760), texconv="", suffix=".dds", bg_rgb=(20, 26, 34),
                 keep_alpha=False, upscale=True):
    """Decode archive bytes; optionally upscale small textures for previews. *size* None:
    the size it ships in."""
    from PIL import Image
    packed_size = dds_packed.packed_map_size(data) if suffix.lower() == ".dds" else None
    if packed_size:
        # Integer terrain material maps: 8-bit converters saturate them.
        width, height = packed_size
        image = dds_packed.decode_packed_map(data, max(size or packed_size))
        result = image if keep_alpha else image.convert("RGB")
        result.anno_source = (width, height)
        return result
    image, width, height = _open_image(data, texconv, suffix)
    alpha_only = suffix.lower() == ".dds" and dds_packed.alpha_only_dds(data)
    if alpha_only:
        image = image.convert("RGBA").getchannel("A")  # A8: the data is alpha
    dds_payload = (data if suffix.lower() == ".dds" and not alpha_only
                   and data[:4] == b"DDS " else None)
    def fit(img):
        if size is None:
            return img
        img = img.copy()
        img.thumbnail(size)
        target = max(size)
        source_max = max(img.size)
        if upscale and 128 < source_max < target:
            factor = min(4.0, target / source_max)
            img = img.resize((max(1, int(img.width * factor)),
                              max(1, int(img.height * factor))),
                             Image.Resampling.LANCZOS)
        return img

    if keep_alpha and "A" in image.getbands():
        # Pillow premultiplies RGBA while resampling, so texels with alpha 0
        # came back black. Anno packs data in alpha (gloss in normal maps, AO
        # in metal maps): that wiped the normal XY wherever gloss was 0.
        rgba = image.convert("RGBA")
        image = fit(rgba.convert("RGB"))
        image.putalpha(fit(rgba.getchannel("A")))
    else:
        image = fit(image)
    if keep_alpha:
        result = image.convert("RGBA")
        result.anno_source = (width, height)
        if dds_payload is not None and result.size == (width, height):
            result.anno_dds = dds_payload
        return result
    background = Image.new("RGBA", image.size, (*bg_rgb, 255))
    background.alpha_composite(image.convert("RGBA"))
    result = background.convert("RGB")
    result.anno_source = (width, height)
    if dds_payload is not None and result.size == (width, height):
        result.anno_dds = dds_payload
    return result




def _alpha_is_data(path):
    """Whether alpha holds a value of its own (gloss in normal maps, AO in metal
    maps) and not how see-through the picture is."""
    return _texture_role(path) not in ("Color", "Texture")


def _decode_thumbnail(data, path, bg_rgb=None, side=280):
    """The texture *path* on the colour *bg_rgb*, or see-through where the game's is."""
    solid = _alpha_is_data(path)
    size = side, side
    small = dds_mips.small_copy(data, side)         # unpacking the full size is slow
    image = decode_image(small or data, size, suffix=os.path.splitext(path)[1], bg_rgb=bg_rgb,
                         keep_alpha=solid or bg_rgb is None)
    result = image.convert("RGB") if solid else image
    result.anno_source = image.anno_source
    if small:
        full = dds_mips.parse_compressed_dds(data)
        result.anno_source = full["width"], full["height"]
    return result


def _decode_large(data, path):
    """The texture *path* to look at closely, in an image_view.ImageView."""
    return decode_image(data, (image_view.LARGEST, image_view.LARGEST),
                        suffix=os.path.splitext(path)[1], keep_alpha=True, upscale=False)


def _cache_folder():
    base = os.environ.get("LOCALAPPDATA") or os.environ.get("XDG_CACHE_HOME") \
        or os.path.join(os.path.expanduser("~"), ".cache")
    folder = os.path.join(base, "anno-rda-extract", "browser-cache")
    try:
        os.makedirs(folder, exist_ok=True)
    except OSError:
        return ""
    return folder


def _trim_archive_index_cache(folder=None):
    """Bound the combined merged-index/material metadata cache using file mtime as LRU."""
    folder = folder or _cache_folder()
    if not folder or not os.path.isdir(folder):
        return
    try:
        with _AUX_CACHE_LOCK:
            entries = []
            total = 0
            with os.scandir(folder) as scan:
                for entry in scan:
                    if (not entry.is_file(follow_symlinks=False)
                            or not entry.name.lower().endswith((".pkl", ".json"))):
                        continue
                    stat = entry.stat(follow_symlinks=False)
                    entries.append((entry.path, stat.st_mtime_ns, stat.st_size))
                    total += stat.st_size
            removed = 0
            for path, _modified, size in sorted(entries, key=lambda item: item[1]):
                if total <= ARCHIVE_INDEX_CACHE_LIMIT:
                    break
                try:
                    os.remove(path)
                    total -= size
                    removed += size
                except OSError as exc:
                    _dbg("cache", "could not prune archive index cache file",
                         path=path, error=str(exc))
            if removed:
                _dbg("cache", "trimmed archive index cache",
                     bytes=removed, remaining=total)
    except OSError as exc:
        _dbg("cache", "archive index cache trim failed", error=str(exc))


def _cache_key(install, refs, game):
    h = hashlib.sha1()
    h.update(f"asset-index-v2|{game}|{os.path.realpath(install.root)}|{len(refs)}"
             .encode("utf-8", "replace"))
    for ref in refs:
        try:
            info = os.stat(ref.path)
            h.update(
                f"|{ref.name}|{os.path.normcase(os.path.abspath(ref.path))}|"
                f"{info.st_size}|{info.st_mtime_ns}".encode("utf-8", "replace"))
        except OSError as exc:
            _dbg("cache", "archive fingerprint unavailable",
                 path=ref.path, error=str(exc))
            return ""
    return h.hexdigest()[:20]


_GENERIC_PATH_FOLDERS = frozenset({
    "data", "base", "shared", "graphics", "maps", "textures", "texture",
    "rdm", "meshes", "mesh", "lod0", "lod1", "lod2", "lod3", "lod4",
    "buildings", "props", "library", "export", "main", "asset", "assets",
})

_TEX_ROLE_SUFFIXES = (
    ("diff", "diff"),
    ("diffuse", "diff"),
    ("albedo", "diff"),
    ("norm", "norm"),
    ("normal", "norm"),
    ("metal", "metal"),
    ("metallic", "metal"),
    ("mask", "mask"),
    ("height", "height"),
    ("rga", "rga"),
    ("ao", "ao"),
    ("emissive", "emissive"),
    ("glow", "glow"),
    ("opacity", "opacity"),
    ("alpha", "alpha"),
    ("rough", "rough"),
)


def _pack_badge(folder_name):
    low = (folder_name or "").lower()
    if low == "shared":
        return "shared"
    if low == "addondata":
        return "Addon"
    match = re.fullmatch(r"(c?dlc)(\d+)", low)
    if match:
        prefix = "CDLC" if match.group(1) == "cdlc" else "DLC"
        return f"{prefix} {int(match.group(2))}"
    return ""


_GAME_ASSET_WORDS = {
    "117": {
        "proper": {
            "albion": "Albion", "latium": "Latium", "celtic": "Celtic",
            "roman": "Roman", "prydein": "Prydein", "egypt": "Egypt",
            "egyptian": "Egyptian",
        },
        "joined": {
            "pirateoutpost": "pirate outpost",
            "legioneagle": "legion eagle",
            "workareaslot": "work area slot",
            "3rdparty": "third-party",
            "marshveg": "marsh",
            "noskirt": "no skirt",
            "simplecfg": "model object",
            "questobject": "quest object",
            "stonepine": "stone pine",
            "waterplant": "water plant",
            "watergrass": "water grass",
            "fishshoal": "fish shoal",
            "wildhorse": "wild horse",
            "groundplane": "ground plane",
            "watertank": "water tank",
        },
    },
    "1800": {
        "proper": {
            "enbesa": "Enbesa", "africa": "Africa", "african": "African",
            "arctic": "Arctic", "docklands": "Docklands", "botanica": "Botanica",
        },
        "joined": {
            "3rdparty": "third-party",
            "questobject": "quest object",
            "questgiver": "quest giver",
            "groundplate": "ground plate",
            "nogroundplate": "no ground plate",
            "multifactory": "multi factory",
            "riverslot": "river slot",
            "hedgesystem": "hedge system",
            "wallsystem": "wall system",
            "waterpump": "water pump",
            "lightpost": "light post",
            "steampipe": "steam pipe",
            "winefestival": "wine festival",
            "goatenclosure": "goat enclosure",
        },
    },
    "2070": {
        "proper": {
            "eden": "Eden", "ecos": "Ecos", "tycoon": "Tycoon", "tycoons": "Tycoons",
        },
        "joined": {
            "harboursystem": "harbour system",
            "jungletree": "jungle tree",
            "parksystem": "park system",
            "glasssystem": "glass system",
            "powerplant": "power plant",
            "powerpole": "power pole",
            "markethouse": "market house",
            "startship": "start ship",
            "buildspace": "build space",
            "cargoprops": "cargo props",
            "rockbridge": "rock bridge",
            "smallmountain": "small mountain",
            "mediummountain": "medium mountain",
            "pathblocker": "path blocker",
            "buildblocker": "build blocker",
            "streetlamp": "street lamp",
            "lightbuoy": "light buoy",
        },
    },
}


def filter_tag(value, longest=30):
    """The last folders of *value*, which tell it from others, uncut."""
    value = value.replace("\\", "/").strip("/")
    if len(value) <= longest:
        return value
    end = value[2 - longest:]
    return "…/" + end.split("/", 1)[1] if "/" in end else "…" + end


def format_asset_display_name(path, game=""):
    """Turn an archive virtual path into a calm, readable asset name (sentence case)."""
    normalized = (path or "").replace("\\", "/").strip("/")
    if not normalized:
        return ""
    filename = posixpath.basename(normalized)
    stem, ext = posixpath.splitext(filename)
    ext_low = ext.lstrip(".").lower()

    # Detect texture role & mip index (_diff_0, _norm_0, etc.) first so
    # patterns like *_lod_4_diff_0.dds expose both the role and the LOD tag.
    role_tag = ""
    if ext_low in IMAGE_EXTS or ext_low == "dds":
        stem_no_mip = re.sub(r"_[0-4]$", "", stem)
        for token, short in _TEX_ROLE_SUFFIXES:
            role_match = re.search(rf"(?:^|[_-]){token}$", stem_no_mip, re.IGNORECASE)
            if role_match:
                candidate = stem_no_mip[:role_match.start()]
                if candidate:
                    stem = candidate
                    role_tag = short
                break
        # Strip noisy texture-pipeline prefixes and embedded pixel sizes (pbr_, _1024x1024)
        cleaned = re.sub(r"^pbr[_-]+", "", stem, flags=re.IGNORECASE)
        cleaned = re.sub(r"[_-]\d{2,4}x\d{2,4}(?=$|[_-])", "", cleaned, flags=re.IGNORECASE)
        if cleaned.strip("_- "):
            stem = cleaned.strip("_- ")

    # Detect LOD suffix (hide lod0 clutter; keep LOD1-4 explicit)
    lod_tag = ""
    # A role word may follow the LOD (`*_lod0_cutout.rdm`); keep it in the name.
    lod_match = re.search(r"(?:^|[_-])lod[_-]?([0-4])((?:[_-][a-z]+)?)$", stem, re.IGNORECASE)
    if lod_match:
        lod_num = int(lod_match.group(1))
        stem = (stem[:lod_match.start()] + lod_match.group(2)) or stem
        if lod_num > 0:
            lod_tag = f"LOD{lod_num}"

    words_cfg = _GAME_ASSET_WORDS.get(str(game or ""), {})
    proper = words_cfg.get("proper", {})
    joined = words_cfg.get("joined", {})

    # Split camelCase, underscores/hyphens, expand game run-together words,
    # and split word+number runs (garden01 -> garden 01).
    spaced = re.sub(r"([a-z])([A-Z])", r"\1 \2", stem)
    spaced = re.sub(r"[_-]+", " ", spaced).strip()
    raw_words = []
    for word in spaced.split():
        expanded = joined.get(word.lower())
        if expanded:
            raw_words.extend(expanded.split())
            continue
        match = re.fullmatch(r"([A-Za-z]{3,})(\d+)", word)
        if match:
            head = joined.get(match.group(1).lower(), match.group(1))
            raw_words.extend(head.split())
            raw_words.append(match.group(2))
        else:
            raw_words.append(word)

    # Join single-letter variant suffix to preceding number (02 a -> 02a)
    # and apply sentence case with game proper nouns capitalized.
    out = []
    last_numeric = False
    for word in raw_words:
        if len(word) == 1 and word.isalpha() and word.islower() and last_numeric and out:
            out[-1] = out[-1] + word
            last_numeric = False
            continue
        low = word.lower()
        if low in proper:
            out.append(proper[low])
        elif word.isalpha():
            if len(word) <= 2 and word.isupper():
                out.append(word)
            else:
                out.append(low)
        else:
            out.append(word)
        last_numeric = bool(word and word[-1].isdigit())

    pretty = " ".join(out) if out else stem
    if pretty and pretty[0].islower():
        pretty = pretty[0].upper() + pretty[1:]
    if role_tag:
        pretty = f"{pretty} ({role_tag})"
    if lod_tag:
        pretty = f"{pretty} [{lod_tag}]"
    return pretty


def _asset_context_hint(path, game=""):
    """Short distinguishing folder/pack context (e.g. 'DLC 1 · Roman / institution')."""
    normalized = (path or "").replace("\\", "/").strip("/")
    if not normalized or "/" not in normalized:
        return ""
    parts = [p for p in normalized.split("/") if p]
    if len(parts) <= 1:
        return ""
    filename = parts[-1]
    stem_low = posixpath.splitext(filename)[0].lower()
    stem_base = re.sub(r"(?:[_-]lod[0-4]|[_-](?:diff|norm|metal|mask)(?:_\d+)?)$", "", stem_low)
    folders = parts[:-1]

    pack = ""
    if folders:
        if folders[0].lower() == "shared":
            pack = "shared"
        elif folders[0].lower() == "addondata":
            pack = "Addon"
        elif len(folders) >= 2:
            pack = _pack_badge(folders[1])

    proper = _GAME_ASSET_WORDS.get(str(game or ""), {}).get("proper", {})
    meaningful = []
    for folder in folders:
        low = folder.lower()
        if low in _GENERIC_PATH_FOLDERS or _pack_badge(folder):
            continue
        if low in (stem_low, stem_base):
            continue
        # Skip asset-instance folders already repeated at the start of the filename
        # (e.g. institution_01/rdm/institution_01_main.rdm -> keeps 'Celtic / institution').
        if ("_" in low or any(ch.isdigit() for ch in low)) and (
                stem_base.startswith(low + "_") or stem_base.startswith(low + "-")):
            continue
        meaningful.append(proper.get(low, folder.replace("_", " ")))

    tail = meaningful[-2:] if len(meaningful) >= 2 else meaningful
    pieces = []
    if pack:
        pieces.append(pack)
    if tail:
        pieces.append(" / ".join(tail))
    return " · ".join(pieces)


_ROLE_ORDER = ("Color", "Normal", "Metal", "Rough", "Height", "Mask", "AO", "Glow")


def _by_texture_set(items):
    """The pictures of one surface side by side, its colour first; the surfaces
    stay in the order they came."""
    places = {}

    def key(item):
        path = item[3] or item[0]
        name = re.sub(r"\s*\([^)]+\)", "", format_asset_display_name(path))
        role = _texture_role(path)
        return (places.setdefault((posixpath.dirname(path).lower(), name), len(places)),
                _ROLE_ORDER.index(role) if role in _ROLE_ORDER else len(_ROLE_ORDER))
    return sorted(items, key=key)


def _elide_head(text, max_chars):
    """Keep the end of *text* (where names differ), marking the cut with '…'."""
    if not text or max_chars is None or len(text) <= max_chars or max_chars < 4:
        return text
    return "…" + text[-(max_chars - 1):]


def _elide_name(name, max_chars):
    """Shorten a display name so the part that tells siblings apart survives.

    Assets in one folder share their leading words ("Irrigation channel …"),
    so cutting the middle at a fixed width left rows that all read the same.
    Keep the first word for recognition and as much of the ending as fits.
    """
    if len(name) <= max_chars:
        return name
    first = name.split(" ", 1)[0]
    if len(first) + 2 <= max_chars - 10:
        tail_budget = max_chars - len(first) - 2
        return f"{first} …{name[-tail_budget:].lstrip()}"
    return _elide_head(name, max_chars)


def clash_labels(paths):
    """Short labels that tell same-named assets apart.

    For each set of paths whose asset name repeats, label every path with the
    first folder where they differ (`celtic`/`roman`, `base`/`dlc03`), so a
    narrow list can show "Roman · Institution 01" instead of two equal rows.
    """
    by_name = {}
    for path in paths:
        key = asset_group_key(path)
        by_name.setdefault(
            (posixpath.basename(key), posixpath.splitext(path)[1].lower()), []).append(path)
    labels = {}
    for same in by_name.values():
        if len(same) < 2:
            continue
        # data/ and shared/ copies of one file fold into one row, so the root
        # never tells clashing rows apart: compare below it, or the two
        # modular-kit temples (caeso_island / diana_island) read the same.
        parts = [_without_game_root(path.lower().replace("\\", "/")).split("/")[1:-1]
                 for path in same]
        depth = min(len(p) for p in parts)
        index = next((i for i in range(depth) if len({p[i] for p in parts}) > 1), None)
        if index is None:
            continue
        for path, folders in zip(same, parts):
            label = folders[index]
            match = re.fullmatch(r"(c?dlc)0*(\d+)", label)
            if match:
                label = f"{match.group(1).upper()} {match.group(2)}"
            else:
                label = label.replace("_", " ").strip().capitalize()
            labels[path.lower()] = label[:12]
    return labels


def format_asset_list_row(path, raw=False, game="", max_chars=None, extra="",
                          label=""):
    """Format one Asset Browser list row with kind badge, polished name, and context.

    *max_chars* is how many characters the list shows; rows are shortened to
    keep their distinguishing ending visible. Raw paths keep the filename end.
    """
    if not path:
        return ""
    if raw:
        if extra:
            budget = (max_chars - len(extra) - 3) if max_chars else None
            return f"{_elide_head(path, max(12, budget) if budget else None)}  {extra}"
        return _elide_head(path, max_chars)
    normalized = path.replace("\\", "/").strip("/")
    ext = posixpath.splitext(normalized)[1].lstrip(".").upper()
    tag = (ext[:4] if ext else "FILE").ljust(4)
    name = format_asset_display_name(normalized, game=game)
    budget = max(14, (max_chars - len(tag) - 1) if max_chars else 36)
    if label:
        budget = max(10, budget - len(label) - 3)
    if extra:
        budget = max(12, budget - len(extra) - 2)
    name = _elide_name(name, budget)
    if label:
        # Same name elsewhere in the list: lead with the folder that differs.
        name = f"{label} · {name}"
    if extra:
        name = f"{name}  {extra}"
    context = _asset_context_hint(normalized, game=game)
    if label and context:
        context = _context_without(context, label)
    if context:
        return f"{tag} {name}  · {context}"
    return f"{tag} {name}"


def _context_without(context, label):
    """*context* minus the folder already shown as the row's clash label
    ("Caeso island · Sanctuary temple 01 · modular level kits / caeso island"
    said the island twice)."""
    wanted = label.lower()
    pieces = []
    for piece in context.split(" · "):
        folders = [f for f in piece.split(" / ") if f.lower()[:12] != wanted]
        if folders:
            pieces.append(" / ".join(folders))
    return " · ".join(pieces)


_GROUP_SUBDIRS = {"rdm", "maps", "anim", "anims", "textures", "tex", "fc", "ifo",
                  "physics", "lod", "lods", "cutout"}
_GROUP_ENDINGS = ("cutout", "diff", "norm", "metal", "rga", "mask", "height", "dye", "ao",
                  "spec", "gloss", "emissive")
_GROUP_SUFFIX_RE = re.compile(
    rf"(?:[_-]lod[_-]?\d)?(?:[_-](?:{'|'.join(_GROUP_ENDINGS)}))?"
    r"(?:[_-]\d)?(?:[_-]lod[_-]?\d)?$")
_GROUP_EXT_RANK = {"cfg": 0, "rdm": 1, "fc": 2, "ifo": 3, "prp": 4, "xml": 5}


_GROUP_KEYS = {}        # path -> its key, for all the files of the lists shown so far


def asset_group_key(path):
    """_asset_group_key, kept: it is asked for every listed file on each filter change
    (UI thread; 117: 178,490 rows, ~300k calls), and group_asset_paths fills in whole lists."""
    key = _GROUP_KEYS.get(path)
    if key is None:
        if len(_GROUP_KEYS) >= 1 << 20:
            _GROUP_KEYS.clear()
        key = _GROUP_KEYS[path] = _asset_group_key(path)
    return key


def _asset_group_key(path):
    """Key shared by one asset's files: its cfg, every LOD and cutout mesh,
    its ifo/fc and its texture maps (`x.cfg`, `rdm/x_lod0.rdm`, `rdm/x_lod1.rdm`,
    `x.ifo`, `maps/x_diff_0.dds` -> one key)."""
    normalized = _without_game_root((path or "").replace("\\", "/").lower())
    folder, name = posixpath.split(normalized)
    # `x/physics/rdm/x.rdm` belongs to `x/x.cfg`, and 117's low-detail
    # `maps/lod4/pbr_x_lod4_diff_0.dds` to `x.cfg`: drop every asset subfolder.
    while folder and (posixpath.basename(folder) in _GROUP_SUBDIRS
                      or _LOD_FOLDER_RE.fullmatch(posixpath.basename(folder))):
        folder = posixpath.dirname(folder)
    stem = posixpath.splitext(name)[0]
    if stem.startswith("pbr_") and "/maps" in posixpath.dirname(normalized) + "/":
        stem = stem[len("pbr_"):]
    base = _GROUP_SUFFIX_RE.sub("", stem) or stem
    return f"{folder}/{base}"


_PROP_MESH_REF_RE = re.compile(r"<MeshFileName>([^<]+)<", re.I)
_CFG_MESH_REF_RE = re.compile(r"<filename>([^<]+\.(?:fbx|rdm))</filename>")


def _mesh_reference_stem(path):
    """A mesh path as CFGs name it: lower case, no extension, no _lodN."""
    stem = posixpath.splitext(path.strip().lower().replace("\\", "/"))[0]
    return re.sub(r"_lod\d+$", "", stem)


_LOD_FOLDER_RE = re.compile(r"lod[_-]?\d")


def _without_game_root(path):
    """*path* with 117's baked ``shared/`` root read as ``data/``.

    The engine loads the shared/ copy of a CFG while assets.xml and the art
    folders name data/, so the two are one asset and share one list row.
    """
    if path.startswith("shared/"):
        return "data/" + path[len("shared/"):]
    return path


# Pure in the path and asked for every listed file on each filter change
# (UI thread; 117: 178,490 rows, ~300k calls): cached.
@functools.lru_cache(maxsize=1 << 20)
def _group_member_rank(path):
    low = path.lower()
    ext = posixpath.splitext(low)[1].lstrip(".")
    stem = posixpath.splitext(posixpath.basename(low))[0]
    lod = re.search(r"lod[_-]?(\d)", stem)
    return (_GROUP_EXT_RANK.get(ext, 9), 1 if "cutout" in stem else 0,
            int(lod.group(1)) if lod else 0, low)


def group_asset_paths(paths):
    """Group sorted *paths* into assets.

    Returns ``(leads, members)``: one lead path per asset, in first-seen
    order, and ``members[lead.lower()]`` with every file of that asset, the
    lead first (cfg, then the LOD0 mesh, then the rest).
    """
    if not isinstance(paths, (list, tuple)):
        paths = list(paths)
    found = rust_names.groups(paths, _GROUP_SUBDIRS, _GROUP_ENDINGS, tuple(_GROUP_EXT_RANK))
    if found is not None:
        keys, numbers = found
        if len(_GROUP_KEYS) + len(keys) > 1 << 20:
            _GROUP_KEYS.clear()
        _GROUP_KEYS.update(zip(paths, keys))
        assets = [[paths[number] for number in files] for files in numbers]
        return [files[0] for files in assets], {files[0].lower(): files for files in assets}
    keys = {path: asset_group_key(path) for path in paths}
    present = set(keys.values())
    order = []
    buckets = {}
    for path in paths:
        key = keys[path]
        # `institution_01/rdm/institution_01_main.rdm` belongs to the asset its
        # folder is named after (`institution_01/institution_01.cfg`).
        folder = posixpath.dirname(key)
        owner = f"{folder}/{posixpath.basename(folder)}"
        if owner != key and owner in present:
            key = owner
        bucket = buckets.get(key)
        if bucket is None:
            bucket = buckets[key] = []
            order.append(key)
        bucket.append(path)
    leads = []
    members = {}
    for key in order:
        files = sorted(buckets[key], key=_group_member_rank)
        leads.append(files[0])
        members[files[0].lower()] = files
    return leads, members


def asset_group_summary(files):
    """`CFG RDM×5 IFO` for the files of one asset."""
    counts = Counter(
        (posixpath.splitext(path)[1].lstrip(".").upper() or "FILE") for path in files)
    ordered = sorted(counts, key=lambda ext: (_GROUP_EXT_RANK.get(ext.lower(), 9), ext))
    return " ".join(ext if counts[ext] == 1 else f"{ext}×{counts[ext]}" for ext in ordered)


_QUERY_SPLIT_RE = re.compile(r"[\s_\-/\\.·…\[\]()|,]+")


def _seed_blender_userpref(blender, config_dir):
    """Give an isolated Blender config a saved userpref.blend.

    An empty config makes Blender treat every viewer launch as a first run:
    it shows the Quick Setup splash despite --no-splash and reports
    "Unable to Load File". One generated file is cached per Blender binary.
    """
    target = os.path.join(config_dir, "userpref.blend")
    if not blender or os.path.isfile(target):
        return
    cache = _cache_folder()
    key = hashlib.sha1(os.path.normcase(os.path.abspath(blender)).encode()).hexdigest()[:12]
    cached = os.path.join(cache, f"blender-userpref-{key}", "userpref.blend") if cache else ""
    try:
        if not (cached and os.path.isfile(cached)):
            seed_dir = os.path.dirname(cached) if cached else config_dir
            os.makedirs(seed_dir, exist_ok=True)
            env = os.environ.copy()
            env["BLENDER_USER_CONFIG"] = seed_dir
            subprocess.run(
                [blender, "--background", "--factory-startup", "--python-expr",
                 "import bpy; bpy.context.preferences.view.show_splash=False; "
                 "bpy.ops.wm.save_userpref()"],
                env=env, capture_output=True, timeout=120,
                creationflags=no_window_flags())
            cached = os.path.join(seed_dir, "userpref.blend")
        if os.path.isfile(cached) and cached != target:
            shutil.copy2(cached, target)
    except (OSError, subprocess.SubprocessError) as exc:
        _dbg("blender", "userpref seed failed", error=str(exc))


def asset_query_matcher(query, game=""):
    """Return a predicate over lower-cased paths for the search box.

    Accepts what the list shows as well as raw paths: words may come in any
    order and are matched against the path with `_ - / .` read as spaces, so
    "3way bassin [LOD3]", "CDLC 5" and "ornamental / canal" all find their
    files. Joined path words (`pirateoutpost`) also answer to their display
    spelling ("pirate outpost"). Glob characters keep plain glob matching.
    """
    query = (query or "").strip().lower()
    if not query:
        return None
    if any(ch in query for ch in "*?[]") and not re.search(r"\[lod\d\]", query):
        # A search box glob finds the pattern anywhere in the path.
        pattern = query if query.startswith("*") else "*" + query
        pattern = pattern if pattern.endswith("*") else pattern + "*"
        return lambda low: fnmatch.fnmatch(low, pattern)
    path_query = query.replace("\\", "/")
    if "/" in path_query and not re.search(r"\s", path_query):
        # A pasted path means that path: "roman/..." must not also match
        # "roman_celtic/..." or "roman_egypt/...". Anchor on folder starts.
        needle = "/" + path_query.strip("/")
        return lambda low: needle in "/" + low.replace("\\", "/")
    tokens = [token for token in _QUERY_SPLIT_RE.split(query) if token]
    if not tokens:
        return None
    joined = _GAME_ASSET_WORDS.get(str(game or ""), {}).get("joined", {})
    if not joined:
        joined = {key: value for words in _GAME_ASSET_WORDS.values()
                  for key, value in words.get("joined", {}).items()}
    # "theater" also finds stage_theatre, "harbour" harbor_* and so on.
    spellings = [asset_search.token_variants(token) for token in tokens]
    # Only a spelling that holds a searched word can add a match; the whole
    # table, tried on every path, was most of the search time.
    wanted = [spelling for options in spellings for spelling in options]
    aliases = [(key, value.lower()) for key, value in joined.items()
               if any(spelling in value.lower() for spelling in wanted)]

    def has_all(text):
        for options in spellings:       # plain loops: this runs for every file
            for spelling in options:
                if spelling in text:
                    break
            else:
                return False
        return True

    def match(low):
        # Tokens hold no separators, so a token is in the path read with
        # separators as spaces exactly when it is in the raw path.
        if has_all(low):
            return True
        if not aliases:
            return False
        extra = " ".join(value for key, value in aliases if key in low)
        if not extra:
            return False
        return has_all(f"{low} {extra}")

    return match


def archive_line(browser, path=""):
    """"<archive>   <size> bytes" for *path*, else for the selected list row.

    Pass the previewed file: a texture opened from a CFG's materials or the
    package report is not the selected row, and the line showed that row's
    archive and size instead."""
    if not path:
        selected = browser.listbox.curselection()
        if not selected:
            return ""
        path = (browser._path_at(selected[0]) if hasattr(browser, "_path_at")
                else browser.listbox.get(selected[0]))
    pair = browser.entries.get(path.lower())
    if not pair:
        return ""
    archive, entry = pair
    return f"{archive}   {core.human(entry.raw_size)}"


# ---------------------------------------------------------------- browser


MATERIAL_TEXTURE_CACHE_LIMIT = 384 * 1024 * 1024
# Shipped compressed DDS payloads kept for the viewer's GL upload (block
# stream + every mip level, dds_mips). Bounded like the PNG decode cache.
MATERIAL_DDS_CACHE_LIMIT = 256 * 1024 * 1024
# Viewer-only texture decode cap. Anno 117 ships 8192x8192 model maps
# (ceremonial_ground, food_wine, gambling_house_01, theatre_01, ...); the old
# 4096 cap silently resized their normal/metal maps to 4K (4x fewer texels)
# while the base colour stayed 8K. 8192 keeps the shipped _0.dds resolution.
MATERIAL_TEXTURE_MAX_SIDE = 8192


# (archive, texture) -> the DDS a preview takes as shipped, b"" where it cannot.
_SHIPPED_TEXTURES = rdm4_textures.PngCache(MATERIAL_DDS_CACHE_LIMIT)


def _clear_texture_caches():
    """Forget every texture read from the archives, which have changed."""
    _SHIPPED_TEXTURES.clear()
    _DIFFUSE_PNGS.clear()
    glb_materials.clear_derived_caches()


def _remember_texture(by_file, file_key, png):
    """LRU insert; evict the oldest textures past the size limit so a long
    browsing session does not keep every texture it ever decoded."""
    by_file[file_key] = png
    by_file.move_to_end(file_key)
    total = sum(len(v) for v in by_file.values())
    while total > MATERIAL_TEXTURE_CACHE_LIMIT and len(by_file) > 1:
        _old, dropped = by_file.popitem(last=False)
        total -= len(dropped)


def _archive_attribute(name):
    """A browser attribute that reads and writes ``browser.archive.<name>``."""
    return property(lambda self: getattr(self.archive, name),
                    lambda self, value: setattr(self.archive, name, value),
                    doc=f"Forwarded to GameArchive.{name}.")


# Shown at the bottom right until a part is clicked.
LIST_WIDTH_SAMPLE = "Aegyptian Residence granary large 0123456789"   # width of a usual row letter
OPEN_IN_BLENDER, EXPORT_GLB = "Open in Blender", "Export GLB…"
STILL_PICTURE, ONE_MODEL = "Still picture (Blender)", "Show one model"
WELCOME_CLOSED = "Pick a building, ship or prop to see it in 3D."
WELCOME_OPEN = "Pick a building, ship or prop from the list on the left."
TILES = 4                # pictures in a row of the start screen
TILE_SIZE = 144, 90      # at 100 % screen scale
TILE_ICON = 48
LAY_OUT_AFTER_MS = 200   # the window's edge is no longer being dragged
SCENE_UNDO_STEPS = 50
VISITED_AFTER_MS = 1200  # an object shown this long is one to go back to
ADD_FAVORITE = "Add to favorites"
REMOVE_FAVORITE = "Remove from favorites"
PREVIOUS = "Previous object"
NEXT = "Next object"
COMPARE = "Compare with another…"
RECENT_AFTER_MS = 5000   # an object shown this long counts as looked at
CONTROLS_HINTS = 3       # app starts that show VIEWER_HELP over the first model
VIEWER_HELP = "Drag: turn · Right-drag: move · Wheel: zoom · Click a part to inspect it"


class AssetBrowser(ttk.Frame):

    # --- archive view: state and reads live in GameArchive (game_archive.py) ---

    @property
    def archive(self):
        """The loaded game's GameArchive.

        Created on first use as well as in ``__init__``: tools and tests build a
        browser with ``object.__new__`` and never run ``__init__``.
        """
        archive = self.__dict__.get("_archive")
        if archive is None:
            archive = self.__dict__["_archive"] = GameArchive(game_source=self._game_id)
        return archive

    @archive.setter
    def archive(self, archive):
        self.__dict__["_archive"] = archive

    def _game_id(self):
        return str(getattr(getattr(self, "app", None), "game", "") or "")

    entries = _archive_attribute("entries")
    readers = _archive_attribute("readers")
    archive_paths = _archive_attribute("archive_paths")
    _read_lock = _archive_attribute("read_lock")
    _pick_cache = _archive_attribute("pick_cache")
    _pick_resolution = _archive_attribute("pick_resolution")
    _basename_index = _archive_attribute("basename_index")
    _basename_rows = _archive_attribute("basename_rows")

    def _read_bytes(self, archive, entry):
        return self.archive.read_bytes(archive, entry)

    def _read_entry_bytes(self, path):
        """Raw bytes of an archive file, or None when the game has no such file."""
        pair = self.archive.entries.get(str(path).lower())
        return self.archive.read_bytes(*pair) if pair else None

    def _read_entry(self, path):
        if str(path).lower() == scene_layout.SCENE_CFG:
            return self._scene_cfg_text()
        return self.archive.read_entry(path)

    def _first_mesh(self, path):
        """The first mesh of the RDM *path*, or None when it does not read."""
        data = self._read_entry_bytes(path)
        try:
            return rdm_mesh.parse(data, tangents=False).meshes[0] if data else None
        except (rdm_mesh.RdmError, struct.error) as exc:
            _dbg_exception("package", exc, stage="mesh of a cloth", path=path)
            return None

    def _cfg_as_placed(self, path):
        """The text of a CFG for whoever places its parts: with the steps that a
        linked part takes from another one, by the rule of the open game."""
        text = self._read_entry(path)
        for links in (object_links_117, object_links_1800):
            if self._game_id() == links.GAME:
                return links.expanded(text)
        return text

    # --- Scene: several assets of one game in the viewer (scene_layout) ---

    def _scene_entries(self) -> list:
        """The scene's assets (scene_layout.SceneEntry, viewer space) for the
        open game ([] for another game's)."""
        scene = getattr(self, "_scene", None)
        return list(scene[1]) if scene and scene[0] == self._game_id() else []

    def _scene_cfgs(self) -> list:
        return [entry.cfg for entry in self._scene_entries()]

    def _scene_mirrored(self) -> bool:
        return package_glb.uses_anno_1800_mesh_mirror(
            getattr(getattr(self, "app", None), "game", ""))

    def _scene_cfg_text(self) -> str:
        return scene_layout.scene_cfg_text(self._scene_entries(), self._scene_mirrored())

    def scene_extent(self, cfg_path, yaw_degrees=0.0) -> tuple:
        """An asset's footprint ``(min_x, max_x)`` in viewer space, turned."""
        return scene_layout.footprint_extent(self._package_ifo_markers(cfg_path), yaw_degrees)

    def _scene_name(self, cfg_path) -> str:
        """The one name an asset has in a scene: a 117 CFG ships under two
        (cfg_twins), and two names would make it two different assets."""
        copy = cfg_twins.engine_name(cfg_path.lower(), self._game_id())
        return copy if copy in self.entries else cfg_path.lower()

    def add_to_scene(self, cfg_path: str, beside: str = "") -> None:
        """Add an asset right of the others (one game per scene) and show the scene.
        *beside*: an asset that has to be there too."""
        cfg_path = self._scene_name(cfg_path)
        entries = self._scene_entries()
        new = [cfg_path]
        if beside and all(entry.cfg != self._scene_name(beside) for entry in entries):
            new.insert(0, self._scene_name(beside))
        for cfg in new:
            extents = [self.scene_extent(entry.cfg, entry.yaw_degrees) for entry in entries]
            entries = scene_layout.append_entry(entries, extents, cfg, self.scene_extent(cfg))
        self._before_scene_change("Add to scene")
        self._scene = (self._game_id(), entries)
        _dbg("action", "scene asset added", cfg=cfg_path, assets=len(entries),
             x=round(entries[-1].x, 3))
        self.status_var.set(
            f"Scene: {len(entries)} object{'' if len(entries) == 1 else 's'}")
        panel = getattr(self, "_scene_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.follow(entries)       # else its next change would drop the new one
        self._frame_scene = True
        self.open_scene()

    def compare(self) -> None:
        """Pick another object to stand beside the one on show."""
        shown = self._shown_object()
        in_scene = (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG
        self.pick_for_scene("" if in_scene else shown)

    def pick_for_scene(self, beside="") -> None:
        """The Ctrl+K box with objects only; the chosen one joins the scene, and
        *beside* before it unless it is there."""
        import quick_find
        last = getattr(self.app, "_quick_find", None)
        if last is not None and last.winfo_exists():
            return
        known = {path: (name, where) for path, name, where in self.named_assets()}

        def entry(path, name, where):
            return quick_find.Entry(name, where, lambda: self.add_to_scene(path, beside), path=path)
        first = [entry(path, name, where)
                 for rows, where in ((self._favorites(), "Favorite"), (self._recent(), "Recent"))
                 for path, name in rows if path in known]
        self.app._quick_find = quick_find.QuickFind(
            self.app, self.colors, [entry(path, *row) for path, row in known.items()],
            first=first, icon=self.give_icon, asks="Type an object",
            does="shows it beside this one" if beside else "adds it to the scene")

    def move_scene_asset(self, cfg_path, dx, dz, copy=None) -> None:
        """A viewer drag: move *cfg_path*'s asset by (dx, dz) metres (viewer
        space), snapped to tiles, keeping the camera. *copy*: which entry of
        the scene, for an asset it holds twice; None the first."""
        entries = self._scene_entries()
        cfg = self._scene_name(str(cfg_path))
        if copy is None or not (copy < len(entries) and entries[copy].cfg == cfg):
            copy = next((index for index, entry in enumerate(entries) if entry.cfg == cfg), None)
        if copy is None:
            return
        entries[copy] = scene_layout.moved(entries[copy], dx, dz)
        self.set_scene_entries(entries, "Move")
        panel = getattr(self, "_scene_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.follow(entries)

    def _before_scene_change(self, what) -> None:
        """Keep the scene as it is now; *what* names the change for Undo."""
        steps = self.__dict__.setdefault("_scene_undo", [])
        steps.append((self._game_id(), what, list(self._scene_entries())))
        del steps[:-SCENE_UNDO_STEPS]

    def scene_undo(self) -> str:
        """What Ctrl+Z would undo in the open game's scene, "" for nothing."""
        steps = self.__dict__.get("_scene_undo") or [("", "", [])]
        game, what, _entries = steps[-1]
        return what if what and game == self._game_id() else ""

    def undo_scene_change(self) -> None:
        """Ctrl+Z: the scene as it was before its last change."""
        what = self.scene_undo()
        if not what:
            return
        _game, _what, entries = self._scene_undo.pop()
        shown = (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG
        self._scene = (self._game_id(), entries) if entries else None
        _dbg("action", "scene change undone", change=what, assets=len(entries))
        panel = getattr(self, "_scene_panel", None)
        panel = panel if panel is not None and panel.winfo_exists() else None
        if entries:
            if panel is not None:
                panel.follow(entries)
            if shown:
                self._remember_view()
            self.open_scene()
        else:
            if panel is not None:
                panel.destroy()
            if shown:
                self.current_cfg_path = ""
                self._clear_preview_bar()
                self._show_welcome()
                self._set_preview_title("No asset selected")
        self.app.status.configure(text=f"Undone: {what}")

    def set_scene_entries(self, entries, what="") -> None:
        """Replace the scene's placements (the Arrange panel) and rebuild it."""
        entries = [dataclasses.replace(entry, cfg=self._scene_name(entry.cfg)) for entry in entries]
        before = self._scene_entries()
        if entries != before:
            self._before_scene_change(
                what or ("Remove from scene" if len(entries) < len(before) else "Arrange scene"))
        self._scene = (self._game_id(), entries) if entries else None
        _dbg("action", "scene arranged", assets=len(entries),
             placements=[(posixpath.basename(e.cfg), round(e.x, 3), round(e.z, 3),
                          e.yaw_degrees) for e in entries])
        if entries:
            if (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG:
                self._remember_view()
            self.open_scene()
        else:
            self.status_var.set("scene cleared")

    def _scene_assets_of_parts(self, instances) -> dict:
        """{model path (lower) or owner CFG (lower): scene asset CFG} for a
        scene package (the outliner groups parts per asset); {} otherwise. A
        model two assets share stays with the first."""
        marks = getattr(self, "_package_scene_marks", None) or []
        if not marks:
            return {}
        owners = scene_layout.asset_of_placements(marks, len(instances))
        result = {}
        for (rdm, owner_cfg, *_rest), asset in zip(instances, owners):
            if asset is None:
                continue
            for key in (str(rdm).lower().replace("\\", "/"),
                        str(owner_cfg).lower().replace("\\", "/")):
                result.setdefault(key, asset)
        return result

    def arrange_scene(self) -> None:
        """Open the panel that moves, turns and removes the scene's assets."""
        if not self._scene_entries():
            return
        from scene_panel import ScenePanel
        panel = getattr(self, "_scene_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.follow(self._scene_entries())
            panel.lift()
            return
        self._scene_panel = ScenePanel(self.winfo_toplevel(), self._scene_entries(),
                                       extent=self.scene_extent,
                                       on_apply=self.set_scene_entries,
                                       colors=getattr(self, "colors", None),
                                       name_of=self._shown_name,
                                       on_add=self.pick_for_scene)
        # In the corner of the view: the scene must stay in sight.
        self.update_idletasks()         # a list just closed leaves its room to the view
        view = getattr(self.mesh_viewer, "canvas", None) or self
        self._scene_panel.open_at(view.winfo_rootx() + 12, view.winfo_rooty() + 12)

    def save_scene(self) -> None:
        """Write the scene (game, assets, places, turns) to a file the user picks."""
        entries = self._scene_entries()
        if not entries:
            return
        path = filedialog.asksaveasfilename(
            title="Save scene", defaultextension=scene_layout.SCENE_FILE_SUFFIX,
            filetypes=[("Scene", "*" + scene_layout.SCENE_FILE_SUFFIX), ("All files", "*.*")])
        if not path:
            return
        try:
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(scene_layout.scene_file_text(self._game_id(), entries))
        except OSError as exc:
            _dbg_exception("action", exc, stage="save scene", path=path)
            ask.tell(self, "The scene was not saved", str(exc))
            return
        _dbg("action", "scene saved", path=path, assets=len(entries))
        self.app.file_saved(path, "Scene saved")

    def load_scene(self) -> None:
        """Open a saved scene; it must be for the open game and its assets must exist."""
        path = filedialog.askopenfilename(
            title="Load Scene",
            filetypes=[("Scene", "*" + scene_layout.SCENE_FILE_SUFFIX), ("All files", "*.*")])
        if not path:
            return
        try:
            with open(path, encoding="utf-8") as handle:
                game, entries = scene_layout.read_scene_file(handle.read())
        except (OSError, ValueError) as exc:
            _dbg_exception("action", exc, stage="load scene", path=path)
            ask.tell(self, "The scene was not opened", str(exc))
            return
        if game and game != self._game_id():
            ask.tell(self, f"This scene is for Anno {game}",
                     "Choose that game at the top right, then load the scene again.")
            return
        missing = [e.cfg for e in entries if e.cfg not in self.entries]
        entries = [e for e in entries if e.cfg in self.entries]
        _dbg("action", "scene loaded", path=path, assets=len(entries), missing=missing)
        if missing:
            names = [self._shown_name(cfg) for cfg in missing[:12]]
            if len(missing) > len(names):
                names.append(f"and {len(missing) - len(names)} more")
            ask.tell(self, "Some objects are missing",
                     "They are not in this game and were left out:\n" + "\n".join(names))
        self._frame_scene = True
        self.set_scene_entries(entries, "Load scene")

    def clear_scene(self) -> None:
        self._before_scene_change("Clear scene")
        self._scene = None
        _dbg("action", "scene cleared")
        self.app.status.configure(text="Scene cleared · Ctrl+Z brings it back")
        panel = getattr(self, "_scene_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.destroy()

    def open_scene(self) -> None:
        """Show every scene asset together as one package."""
        if not self._scene_cfgs():
            self.status_var.set("The scene is empty. More > Compare with another… puts two objects in it")
            return
        if (self.current_cfg_path or "").lower() != scene_layout.SCENE_CFG:
            self.current_cfg_models = []    # the asset's own parts, not the scene's
        self.current_cfg_path = scene_layout.SCENE_CFG
        self.selected_cfg_model.set(COMPLETE_CFG_TOKEN)
        self._start_cfg_package_preview(scene_layout.SCENE_CFG)

    def _entry_bytes(self, path):
        """Raw bytes of the file at *path*, or None when the archives lack it."""
        pair = self.entries.get(path.lower())
        return self._read_bytes(pair[0], pair[1]) if pair else None

    def _best_lod(self, path):
        return self.archive.best_lod(path)

    def _pick_ref(self, target, ext, with_confidence=False):
        return self.archive.pick_ref(target, ext, with_confidence=with_confidence)

    def _leaf_index(self):
        return self.archive.leaf_index()

    def __init__(self, parent, app):
        super().__init__(parent)
        self.pack_propagate(False)
        self.app = app
        self.colors = getattr(app, "colors", None) or {
            "bg": BG, "panel": PANEL, "fg": FG, "soft": SOFT,
            "accent": ACCENT, "accent_fg": ACCENT_FG,
            "border": BORDER, "log_bg": LOG_BG,
        }
        self.archive = GameArchive(game_source=self._game_id)
        self.winner = {}
        self.loaded = False
        self.all_rows = []
        self._populate_gen = 0
        self._scan_gen = 0
        self.paths = []
        self._group_leads = []
        self._group_members = {}
        self._member_of = {}
        self._filter_cache = {}
        self.queue = queue.Queue()
        self.scanning = False
        self.scanned = False
        self.preview_token = 0
        self._last_select_path = ""
        self._last_select_time = 0.0
        self.photo = None
        self.gallery_photos = []
        self.model_cache = {}
        self._asset_cache_fingerprint = ""
        self._asset_guid_index = None
        self._asset_guid_index_fingerprint = ""
        self._asset_guid_index_status = ""
        self._asset_guid_registry_archive = ""
        self._asset_guid_lock = threading.Lock()
        self._asset_guid_registry_path = ""
        self._package_mesh_cache = OrderedDict()
        # LOD switcher: (cfg path lower, level) chosen in the viewer, else best.
        self._package_lod_choice = None
        self._view_to_restore = None  # (what it showed, ViewState, same clock)
        self._viewer_shows = None     # (cfg, model path) of the open 3D view
        self._viewer_shading = ShadingState()  # kept from one asset to the next
        self._viewer_grid = ground_grid.Choice(self.app.settings)   # the same, and saved
        self._sequence_choice = None  # (cfg path lower, sequence id) from the viewer
        self._ground_choice = None    # (cfg path lower, ground height) from the viewer
        self._ship_choice = None      # (cfg path lower, GUID of the ship or skin) picked
        self._feedback_state_choice = None   # (cfg path lower, FeedbackSequenceType) picked
        self._sequence_tables = None
        self._last_package_lod_levels = ()
        self._package_mesh_cache_bytes = 0
        self._package_mesh_cache_lock = threading.Lock()
        self._material_index_lock = threading.Lock()
        material_lock = getattr(self, "_material_index_lock", None)
        if material_lock is None:
            self.material_map = None
        else:
            with material_lock:
                self.material_map = None
        self.browser_tmp = []
        self.viewer_proc = None
        self.mesh_viewer = None
        self.last_images = []
        self._prop_asset_cache = {}
        self._prop_mesh_status = {}
        self._last_dep_trace = []
        self._last_dep_counts = {}
        self._dep_reports = {}
        self._last_package_components = []
        self._last_package_components_cfg = ""
        self._last_package_placements = []
        self._last_package_placements_cfg = ""
        self._material_texture_png_cache = {}
        self.model_view_mode = "orbit"
        self.asset_drawer_open = False
        self.current_cfg_path = ""
        self.current_cfg_models = []
        self.current_model_path = ""
        self.current_model_cfg_hint = ""
        self.current_bundle_items = []
        self.current_bundle_detail = ""
        self.current_bundle_total = 0
        self.selected_cfg_model = tk.StringVar()

        self.texconv = find_texconv(getattr(app, "texconv_path", ""))
        self.blender = find_blender(getattr(app, "blender_path", ""))
        self.rdm4 = find_rdm4(getattr(app, "rdm4_path", ""))
        self.filedb = find_filedb(getattr(app, "filedb_path", ""))

        # Starts empty: the user wants the whole list, not a "buildings" filter.
        self.search_var = tk.StringVar(value="")
        self.type_var = tk.StringVar(value="All asset files")
        self.ext_var = tk.StringVar(value=TYPE_PRESETS["All asset files"])
        self.archive_var = tk.StringVar(value=ALL_ARCHIVES_LABEL)
        self.quality_var = tk.StringVar(value="high")
        self.folder_var = tk.StringVar(value=ALL_FOLDERS_LABEL)
        self.image_format_var = tk.StringVar(value="png")
        self.image_alpha_var = tk.StringVar(value="none")
        self.image_delete_var = tk.BooleanVar(value=False)
        self.deep_var = tk.BooleanVar(value=False)
        self.hide_lods_var = tk.BooleanVar(value=True)
        self.raw_paths_var = tk.BooleanVar(value=False)
        self.group_assets_var = tk.BooleanVar(value=True)
        self._group_members = {}
        self._expanded_groups = set()
        self.mode_var = tk.StringVar(value="Blender bundle")
        self.status_var = tk.StringVar(value="ready")

        self._destroyed = False
        self._poll_after_id = None
        self._build()
        self.bind("<Destroy>", self._on_browser_destroy, add="+")
        self._poll_after_id = self.after(80, self._poll)

    def _cancel_timers(self):
        self._destroyed = True
        for attr in ("_poll_after_id", "_list_resize_job", "_search_after",
                     "_reflow_after"):
            job = getattr(self, attr, None)
            if job is not None:
                try:
                    self.after_cancel(job)
                except tk.TclError:
                    pass
                setattr(self, attr, None)

    def _on_browser_destroy(self, event):
        if event.widget is self:
            self._cancel_timers()

    def _hairline(self, parent, orient="horizontal"):
        bg = self.colors.get("border", BORDER)
        if orient == "vertical":
            line = tk.Frame(parent, width=1, bg=bg, bd=0, highlightthickness=0)
        else:
            line = tk.Frame(parent, height=1, bg=bg, bd=0, highlightthickness=0)
        self._hairlines.append(line)
        return line

    # ------------------------------------------------------------ UI
    def _build(self):
        self._hairlines = []
        self._tooltips = []
        outer = ttk.Frame(self, padding=0)
        outer.pack(fill="both", expand=True)
        outer.columnconfigure(0, weight=1)
        outer.rowconfigure(2, weight=1)

        # ---- Row 0: ONE unified 34px Preview Strip (Browse + Title + View Controls + Actions) ----
        toolbar = ttk.Frame(outer, style="Strip.TFrame", padding=(8, 4))
        toolbar.grid(row=0, column=0, sticky="ew")
        self.toolbar_frame = toolbar
        toolbar.columnconfigure(2, weight=1)

        left_strip = ttk.Frame(toolbar, style="Strip.TFrame")
        left_strip.grid(row=0, column=0, sticky="w")
        self.browse_button = ttk.Button(
            left_strip, text="Asset list", style="Compact.TButton",
            command=self._toggle_asset_drawer)
        self.browse_button.pack(side="left", padx=(0, 8))
        # What is about the object on show; away while there is none.
        self._object_strip = ttk.Frame(left_strip, style="Strip.TFrame")
        self._object_strip.pack(side="left", fill="y")
        self._hairline(self._object_strip, "vertical").pack(
            side="left", fill="y", padx=(0, 8), pady=2)
        self.preview_title = ttk.Label(
            self._object_strip, text="No asset selected",
            style="StripTitle.TLabel", anchor="w")
        self.preview_title.pack(side="left")

        # Contextual single-row bar for .cfg/.rdm view switcher + Orbit/Static + GLB
        self.preview_bar = ttk.Frame(toolbar, style="Strip.TFrame")
        self.preview_bar.grid(row=0, column=2, sticky="ew", padx=(10, 8))
        self.preview_bar.grid_remove()
        self._preview_nav_row = None
        self._preview_modes_row = None
        self._cfg_model_combo = None
        self._cfg_model_combo_width = None

        right_strip = ttk.Frame(toolbar, style="Strip.TFrame")
        right_strip.grid(row=0, column=3, sticky="e")
        self.bottom_actions = right_strip
        self._header_strips = (left_strip, right_strip)
        self._preview_bar_wrapped = False
        toolbar.bind("<Configure>", lambda _e: self._reflow_preview_header(), add="+")
        self.preview_bar.bind(
            "<Configure>", lambda _e: self._reflow_preview_header(), add="+")
        # The two main actions stay visible; the rest is in the More menu.
        self.asset_menu = menu = tk.Menu(self, tearoff=0)
        menu.add_command(label=ADD_FAVORITE, command=self.toggle_favorite, accelerator="Ctrl+D")
        menu.add_command(label=PREVIOUS, command=lambda: self.go_through(-1),
                         accelerator="Alt+Left")
        menu.add_command(label=NEXT, command=lambda: self.go_through(1), accelerator="Alt+Right")
        menu.add_command(label=COMPARE, command=self.compare)
        menu.add_separator()
        menu.add_command(label=OPEN_IN_BLENDER, command=self.open_in_blender)
        menu.add_command(label=EXPORT_GLB, command=self.export_glb)
        menu.add_command(label=STILL_PICTURE, command=lambda: self._switch_model_view("render"))
        self._extract_menu = tk.Menu(menu, tearoff=0)
        menu.add_cascade(label="What Extract saves", menu=self._extract_menu)
        menu.add_separator()
        self._one_model_menu = tk.Menu(menu, tearoff=0)
        menu.add_cascade(label=ONE_MODEL, menu=self._one_model_menu)
        self._inspect_menu = inspect = tk.Menu(menu, tearoff=0)
        inspect.add_command(label="Dependencies", command=self._preview_cfg_deps)
        inspect.add_command(label="Source XML", command=self._preview_cfg_xml)
        inspect.add_command(label="Debug report", command=self.debug_selected_package)
        inspect.add_separator()
        self.details_var = tk.BooleanVar(value=bool(self.app.settings.get("show_details")))
        exploded_card.Card.remember_in(self.app.settings)
        inspect.add_checkbutton(
            label="List props inside props too", variable=self.deep_var,
            command=self._on_deep_toggle)
        inspect.add_checkbutton(
            label="Details bar", variable=self.details_var, command=self._show_details)
        menu.add_cascade(label="Inspect", menu=inspect)
        self.asset_menu.configure(postcommand=self._refresh_asset_menu)
        self.app.paint_menu(self.asset_menu)
        self.about_button = ttk.Button(right_strip, text="Info", style="Compact.TButton",
                                       command=self.toggle_about)
        self.about_button.pack(side="left", padx=(0, 5))
        self.asset_menu_button = ttk.Menubutton(
            right_strip, text="More ▾", style="Compact.TButton", menu=self.asset_menu)
        popup_menu.attach(self.asset_menu_button)
        self.asset_menu_button.pack(side="left", padx=(0, 5))
        self.primary_button = ttk.Button(
            right_strip, text="Extract", style="CompactAccent.TButton",
            command=self.extract_deps)
        self.primary_button.pack(side="left")
        self.primary_button.state(["disabled"])

        self._toolbar_line = self._hairline(outer, "horizontal")
        self._toolbar_line.grid(row=1, column=0, sticky="ew")

        # ---- Row 2: Full-bleed Viewport + on-demand Left Docked Asset Drawer ----
        workspace = ttk.Frame(outer)
        self.preview_pane = workspace
        workspace.grid(row=2, column=0, sticky="nsew")
        workspace.columnconfigure(1, weight=1)
        workspace.rowconfigure(0, weight=1)
        workspace.bind("<Configure>", self._update_preview_header_wrap)

        drawer_wrap = ttk.Frame(workspace, style="Panel.TFrame")
        self.left_pane = drawer_wrap
        drawer_wrap.grid(row=0, column=0, sticky="ns")
        drawer_wrap.columnconfigure(0, weight=1)
        drawer_wrap.rowconfigure(0, weight=1)

        drawer = ttk.Frame(drawer_wrap, style="Panel.TFrame", padding=(8, 7), width=386)
        self._drawer_frame = drawer
        # A fixed 386 px drawer showed ~30 characters on a 4K screen, too few
        # for asset names; it now takes a share of the window.
        workspace.bind("<Configure>", self._size_drawer_width, add="+")
        drawer.grid(row=0, column=0, sticky="nsew")
        drawer.grid_propagate(False)
        drawer.columnconfigure(0, weight=1)
        drawer.rowconfigure(2, weight=1)
        self._hairline(drawer_wrap, "vertical").grid(row=0, column=1, sticky="ns")

        drawer_header = ttk.Frame(drawer, style="Panel.TFrame")
        drawer_header.grid(row=0, column=0, sticky="ew", pady=(0, 6))
        self.drawer_close_button = ttk.Button(
            drawer_header, text="×", width=2, style="Compact.TButton",
            command=self.close_asset_drawer)
        self.drawer_close_button.pack(side="right")
        self.count_label = ttk.Label(
            drawer_header, text="", style="PanelSoft.TLabel")
        self.count_label.pack(side="left")

        controls = ttk.Frame(drawer, style="Panel.TFrame")
        controls.grid(row=1, column=0, sticky="ew", pady=(0, 6))
        search_row = ttk.Frame(controls, style="Panel.TFrame")
        search_row.pack(fill="x")
        search_row.columnconfigure(0, weight=1)
        self.search_entry = ttk.Entry(search_row, textvariable=self.search_var)
        self.search_entry.grid(row=0, column=0, sticky="ew")
        EntryHint(self.search_entry, self.search_var, "Search name or GUID")
        self.search_entry.bind("<Return>", lambda _e: self.scan())
        self.search_entry.bind("<KeyRelease>", self._search_typed, add="+")
        self.search_entry.bind("<Escape>", self._on_search_escape, add="+")
        self.search_clear_button = ttk.Button(
            search_row, text="×", width=2, style="Compact.TButton",
            command=self._clear_search_box)
        self.search_clear_button.grid(row=0, column=1, padx=(4, 0))
        self.search_clear_button.grid_remove()
        self.search_var.trace_add("write", self._sync_search_clear_button)
        filter_row = ttk.Frame(controls, style="Panel.TFrame")
        filter_row.pack(fill="x", pady=(5, 0))
        self.type_box = ttk.Combobox(
            filter_row, textvariable=self.type_var, state="readonly", width=16,
            values=list(TYPE_PRESETS.keys()))
        self.type_box.pack(side="left")
        self.type_box.bind("<<ComboboxSelected>>", self._on_type_preset)
        self.advanced_var = tk.BooleanVar(value=False)
        self.advanced_check = ttk.Checkbutton(
            filter_row, text="Filters", style="Panel.TCheckbutton",
            variable=self.advanced_var,
            command=self._toggle_advanced)
        self.advanced_check.pack(side="right")

        self.filter_tags = ttk.Frame(controls, style="Panel.TFrame")
        self.advanced_frame = ttk.Frame(controls, style="Panel.TFrame")
        self.advanced_frame.columnconfigure(1, weight=1)
        ttk.Label(self.advanced_frame, text="Folder", style="PanelSoft.TLabel").grid(
            row=0, column=0, sticky="w", padx=(0, 7), pady=2)
        self.folder_box = ttk.Combobox(
            self.advanced_frame, textvariable=self.folder_var, state="normal")
        self.folder_box.grid(row=0, column=1, sticky="ew", pady=2)
        self.folder_box.bind("<<ComboboxSelected>>", lambda _e: self._apply_folder())
        self.folder_box.bind("<Return>", lambda _e: self._apply_folder())
        ttk.Label(self.advanced_frame, text="Types", style="PanelSoft.TLabel").grid(
            row=1, column=0, sticky="w", padx=(0, 7), pady=2)
        ext_entry = ttk.Entry(self.advanced_frame, textvariable=self.ext_var)
        ext_entry.grid(row=1, column=1, sticky="ew", pady=2)
        ext_entry.bind("<Return>", lambda _e: (self._sync_type_with_ext(), self.scan()))
        ext_entry.bind("<FocusOut>", lambda _e: self._sync_type_with_ext())
        self.ext_entry = ext_entry
        ttk.Label(self.advanced_frame, text="Archive", style="PanelSoft.TLabel").grid(
            row=2, column=0, sticky="w", padx=(0, 7), pady=2)
        self.archive_box = ttk.Combobox(
            self.advanced_frame, textvariable=self.archive_var, state="normal")
        self.archive_box.grid(row=2, column=1, sticky="ew", pady=2)
        self.archive_box.bind("<<ComboboxSelected>>", lambda _e: self.scan())
        self.archive_box.bind("<Return>", lambda _e: self.scan())
        # Two short columns: one long row ran out of the drawer.
        advanced_actions = ttk.Frame(self.advanced_frame, style="Panel.TFrame")
        advanced_actions.grid(row=5, column=0, columnspan=2, sticky="ew", pady=(4, 0))
        advanced_actions.columnconfigure(1, weight=1)
        self.hide_lods_check = ttk.Checkbutton(
            advanced_actions, text="Hide low-detail copies", style="Panel.TCheckbutton",
            variable=self.hide_lods_var, command=self.scan)
        self.hide_lods_check.grid(row=0, column=0, columnspan=2, sticky="w")
        self.raw_paths_check = ttk.Checkbutton(
            advanced_actions, text="File paths", style="Panel.TCheckbutton",
            variable=self.raw_paths_var, command=self._refresh_list_labels)
        self.raw_paths_check.grid(row=1, column=0, sticky="w")
        self.group_assets_check = ttk.Checkbutton(
            advanced_actions, text="Sections", style="Panel.TCheckbutton",
            variable=self.group_assets_var, command=self._regroup)
        self.group_assets_check.grid(row=1, column=1, sticky="w", padx=(12, 0))
        self.thumb_button = ttk.Button(
            advanced_actions, text="Thumbnails", style="Compact.TButton",
            command=self.load_grid)
        self.thumb_button.grid(row=2, column=0, sticky="w", pady=(6, 0))
        ttk.Button(
            advanced_actions, text="Clear filters", style="Compact.TButton",
            command=self._reset_filters).grid(row=2, column=1, sticky="e", pady=(6, 0))
        for variable in (self.folder_var, self.archive_var):
            variable.trace_add("write", self._count_filters)
        self._toggle_advanced()

        list_frame = ttk.Frame(drawer, style="Panel.TFrame")
        list_frame.grid(row=2, column=0, sticky="nsew")
        list_frame.columnconfigure(0, weight=1)
        list_frame.rowconfigure(0, weight=1)
        self.list_holder = tk.Frame(list_frame, highlightthickness=1,
                                    highlightbackground=self.colors.get("border", BORDER))
        self.list_holder.grid(row=0, column=0, sticky="nsew")
        list_bg = self.colors.get("input", self.colors.get("log_bg", self.colors["panel"]))
        self.listbox = tk.Listbox(
            self.list_holder, selectmode="extended", exportselection=False,
            bg=list_bg, fg=self.colors["fg"],
            selectbackground=self.colors.get("selected", self.colors["accent"]),
            selectforeground=self.colors["fg"],
            borderwidth=0, highlightthickness=0,
            font="TkDefaultFont", width=30)
        self.list_icons = list_icons.ListIcons(self.list_holder, self.listbox, self._row_icon)
        self.list_icons.pack(side="left", fill="y")
        self.listbox.pack(side="left", fill="both", expand=True)
        self.listbox.bind("<<ListboxSelect>>", self._on_select)
        self.listbox.bind("<ButtonRelease-1>", self._on_click)
        self.listbox.bind("<Button-3>", self._show_list_menu)
        self.listbox.bind("<Double-Button-1>", self._toggle_group_at_event)
        self.listbox.bind("<Return>", self._toggle_group_at_event)
        self.listbox.bind("<KeyPress>", lambda _event: setattr(self, "_list_by_key", True))
        self.listbox.bind("<ButtonPress-1>", lambda _event: setattr(self, "_list_by_key", False))
        self.listbox.bind("<Right>", lambda _event: self._list_sideways(True))
        self.listbox.bind("<Left>", lambda _event: self._list_sideways(False))
        open_history.let_through(self.listbox)      # Alt+Left and Alt+Right
        # Rows are shortened to the visible width, so a resize re-lays them out.
        self.listbox.bind("<Configure>", self._on_list_resize, add="+")
        self.list_menu = tk.Menu(self, tearoff=0)
        yscroll = ttk.Scrollbar(list_frame, orient="vertical", command=self.listbox.yview)
        yscroll.grid(row=0, column=1, sticky="ns")
        xscroll = ttk.Scrollbar(list_frame, orient="horizontal", command=self.listbox.xview)
        xscroll.grid(row=1, column=0, sticky="ew")

        def show_xscroll(first, last):
            """Only there when a row is wider than the list."""
            xscroll.set(first, last)
            # Readable names are cut to the list's width; only paths are not.
            if self.raw_paths_var.get() and (float(first) > 0.0 or float(last) < 1.0):
                xscroll.grid()
            else:
                xscroll.grid_remove()

        def moved(first, last):
            yscroll.set(first, last)
            self.list_icons.refresh()

        self.listbox.configure(yscrollcommand=moved, xscrollcommand=show_xscroll)

        drawer_footer = ttk.Frame(drawer, style="Panel.TFrame")
        drawer_footer.grid(row=3, column=0, sticky="ew", pady=(6, 0))
        self.selected_button = ttk.Button(
            drawer_footer, text="Extract selected", style="Compact.TButton",
            command=self.extract_selected)
        self.selected_button.pack(side="left")
        self.selected_button.state(["disabled"])        # until a row is selected
        self.more_button = ttk.Button(
            drawer_footer, text="Show more", style="Compact.TButton",
            command=self.load_more)
        self.more_button.state(["disabled"])        # shown once a list has more rows
        drawer_wrap.grid_remove()

        # Full-bleed Preview Viewport
        canvas_frame = ttk.Frame(workspace)
        canvas_frame.grid(row=0, column=1, sticky="nsew")
        self.canvas_frame = canvas_frame
        canvas_frame.columnconfigure(0, weight=1)
        canvas_frame.rowconfigure(0, weight=1)
        self.canvas = tk.Canvas(
            canvas_frame, bg=self.colors["bg"], highlightthickness=0, borderwidth=0)
        self.canvas.grid(row=0, column=0, sticky="nsew")
        self.preview_scrollbar = ttk.Scrollbar(
            canvas_frame, orient="vertical", command=self.canvas.yview)
        self.preview_scrollbar.grid(row=0, column=1, sticky="ns")
        self.canvas.configure(yscrollcommand=self.preview_scrollbar.set)
        self._text_preview_scrollbar = None
        self._text_preview_widget = None
        self._message_card = None
        self.gallery = ttk.Frame(self.canvas)
        self.gallery.grid_propagate(False)
        self.gallery.pack_propagate(False)
        self.canvas_window = self.canvas.create_window((0, 0), window=self.gallery, anchor="nw")
        self.gallery.bind("<Configure>", self._gallery_size)
        self.canvas.bind("<Configure>", self._canvas_size)
        self._bind_preview_scroll(self.canvas)
        self._bind_preview_scroll(self.gallery)

        self.about = about_panel.AboutPanel(
            workspace, self.colors, ask=self._give_facts, go=self.open_asset,
            has=lambda path: path.lower() in self.entries,
            copy=lambda text: self._copy_text(text, "text"))
        workspace.bind("<Configure>", lambda _event: self._place_about(), add="+")

        # ---- Row 3-4: Clean compact Bottom Info & Counts Bar ----
        info_line = self._hairline(outer, "horizontal")
        info_line.grid(row=3, column=0, sticky="ew")
        info_bar = ttk.Frame(outer, style="MenuBar.TFrame", padding=(10, 4))
        info_bar.grid(row=4, column=0, sticky="ew")
        self._details_widgets = (info_line, info_bar)
        self.full_view = False
        self._show_details()
        info_bar.columnconfigure(0, weight=1)
        self.preview_info = ttk.Label(
            info_bar, text="",
            style="MenuBarSoft.TLabel", wraplength=1_200, justify="left", anchor="w")
        self.preview_info.grid(row=0, column=0, sticky="ew")
        try:
            self.preview_notes_label = ttk.Label(
                info_bar, text="", style="MenuBarWarn.TLabel", anchor="e")
        except tk.TclError:
            self.preview_notes_label = ttk.Label(
                info_bar, text="", style="MenuBarSoft.TLabel", anchor="e")
        self.preview_notes_label.grid(row=0, column=1, sticky="e", padx=(10, 0))
        self.preview_notes_label.grid_remove()
        self.preview_notes_tooltip = None
        self.preview_notes_tooltip = self._mode_tooltip(self.preview_notes_label, "")
        # One line, always: a wrapped two-line selection summary made the
        # bar taller, the 3D view shorter, and every click resized and
        # redrew the view (flicker, the picture jumping). Cut text keeps its
        # full wording in the tooltip.
        self.action_hint = OneLineLabel(
            info_bar, text="", style="MenuBarSoft.TLabel",
            wraplength=520, anchor="e")
        self.action_hint.grid(row=0, column=2, sticky="e", padx=(12, 0))
        self.action_hint.tooltip = self._mode_tooltip(self.action_hint, "")
        self.hint_label = self.action_hint
        self.status_var.trace_add("write", self._on_status_var_changed)
        outer.bind("<Configure>", self._update_action_hint_wrap)

        self._bind_tooltips()
        self._update_mode()
        self._show_welcome()

    def _show_welcome(self):
        """The start screen, also after a game change or a cleared list."""
        self._show_message("Anno Asset Browser", WELCOME_CLOSED, show_browse=True)

    def _show_object_bar(self, on):
        """The object's name, More and Extract: only where there is an object.
        On the start screen they could do nothing."""
        strip = getattr(self, "_object_strip", None)
        if strip is None or on == bool(strip.winfo_manager()):
            return
        if on:
            strip.pack(side="left", fill="y")
            self.bottom_actions.grid()
        else:
            strip.pack_forget()
            self.bottom_actions.grid_remove()
        self._show_toolbar()
        self._place_about()

    def _show_toolbar(self):
        """Away in full screen, and on the start screen: only Asset list was left
        there, which Browse assets does as well."""
        for widget in (self.toolbar_frame, self._toolbar_line):
            if self.full_view or not self.bottom_actions.winfo_manager():
                widget.grid_remove()
            else:
                widget.grid()

    def toggle_about(self):
        """The panel with what the game says about the object (I)."""
        if not self.bottom_actions.winfo_manager() or self.full_view:
            return
        wanted = not self.about.winfo_manager()
        self.app.settings["show_about"] = wanted
        self._place_about()
        if wanted and not self.about.winfo_manager():
            self.status_var.set("Make the window wider to see Info")

    def _place_about(self):
        """Show the panel where it is wanted, there is an object and room for both."""
        about = getattr(self, "about", None)
        if about is None:
            return
        room = self.preview_pane.winfo_width() - (
            getattr(self, "_drawer_width", 0) if self.asset_drawer_open else 0)
        shown = bool(self.app.settings.get("show_about") and self.bottom_actions.winfo_manager()
                     and not self.full_view and about.fits(room))
        if shown != bool(about.winfo_manager()):
            if shown:
                about.grid(row=0, column=2, sticky="ns")
            else:
                about.grid_forget()
            self.about_button.configure(
                style="CompactOn.TButton" if shown else "Compact.TButton")
        about.follow(self.current_cfg_path)

    def _recent(self):
        """The objects looked at last; a favorite is listed there already."""
        app = getattr(self, "app", None)
        settings, game = getattr(app, "settings", None) or {}, getattr(app, "game", "")
        return [(path, name) for path, name in recent_assets.listed(settings, game)
                if not favorite_assets.holds(settings, game, path)]

    def _favorites(self):
        app = getattr(self, "app", None)
        return favorite_assets.listed(getattr(app, "settings", None) or {}, getattr(app, "game", ""))

    def _shown_object(self):
        """The object on show as the list has it. *current_cfg_path* may be the
        shared file behind it, which is another path for the same object."""
        row = getattr(self, "_last_select_path", "")
        if self.current_cfg_path and row.lower().endswith(".cfg"):
            return row
        return self.current_cfg_path

    def _favorite_label(self, path):
        held = favorite_assets.holds(self.app.settings, self.app.game, path)
        return REMOVE_FAVORITE if held else ADD_FAVORITE

    def toggle_favorite(self, path=None):
        """Star or unstar *path*, else the object on show (Ctrl+D)."""
        path = path or self._shown_object()
        if not path:
            self.app.status.configure(text="Open an object first; then Ctrl+D makes it a favorite")
            return
        name = self._shown_name(path)
        added = favorite_assets.toggle(self.app.settings, self.app.game, path, name)
        self.app._save_current_settings()
        self.app.status.configure(
            text=f"{name} {'is now a favorite' if added else 'is no longer a favorite'}")
        if getattr(self, "_recent_box", None) is not None and self._recent_box.winfo_exists():
            self._show_welcome()

    def _history(self):
        """What was opened in the game on show; each game has its own."""
        histories = self.__dict__.setdefault("_histories", {})
        return histories.setdefault(self.app.game, open_history.OpenHistory())

    def _visited(self, path):
        """Called a little later: rows only passed by while typing or with the
        arrow keys are not places to go back to."""
        if getattr(self, "_last_select_path", "") == path:
            self._history().visit(path)

    def go_through(self, step):
        """-1: what was open before; 1: forward again."""
        history = self._history()
        if step < 0:
            history.visit(getattr(self, "_last_select_path", ""))
        path = history.go(step)
        if path:
            self.open_asset(path, self._shown_name(path))

    def _remember_recent(self, path, tries=12):
        """Called a little later: what was only passed by is not remembered,
        a large object that is still loading is asked for again."""
        if getattr(self, "_last_select_path", "") != path:
            return
        if self.mesh_viewer is not None:
            recent_assets.add(self.app.settings, self.app.game, path, self._shown_name(path))
            self._keep_view(path)
        elif tries > 1:
            self.after(RECENT_AFTER_MS, self._remember_recent, path, tries - 1)

    def _keep_view(self, path):
        """The object as it stands in the 3D view, for its tile on the start screen."""
        renderer = getattr(self.mesh_viewer, "_gl", None)
        if renderer is None:
            return
        try:
            picture = kept_icons.small_view(
                speed_line.without(self.mesh_viewer, renderer.capture))
        except Exception as exc:  # noqa: BLE001 - a picture less, nothing else
            _dbg_exception("icons", exc, path=path, stage="start screen picture")
            return
        kept_icons.keep(_cache_folder(), self.app.game, path, picture, kept_icons.VIEWS)

    def viewer_menus(self):
        """[(title, menu)] of the 3D view on show, for Ctrl+K."""
        viewer = self.mesh_viewer
        if viewer is None or not viewer.winfo_exists():
            return []
        menus = (("View", getattr(viewer, "_display_menu", None)),
                 ("Light", getattr(viewer, "_light_menu", None)),
                 ("Sound", getattr(getattr(viewer, "sound", None), "menu", None)))
        return [(title, menu) for title, menu in menus if menu is not None]

    def _row_icon(self, index, done):
        """For the asset list: the icon of a named object's row."""
        path = str(self._path_at(index))
        if path.startswith(LIST_HEADER_PREFIX) or path.lower() in getattr(self, "_member_of", {}):
            return
        self.give_icon(path, done, list_icons.SIZE)

    def _title_icon(self, path):
        """The icon of the object on show, before its name."""
        self.preview_title.configure(image="")
        shown = self._last_preview_title_args

        def draw(picture):
            if self._last_preview_title_args is shown:
                self.preview_title.configure(image=picture, compound="left")
        if path:
            self.give_icon(path.split("\n", 1)[0], draw, 20)

    def give_icon(self, path, done, size=asset_icons.SIZE):
        """Call *done*(picture) with the game's icon of the CFG *path*, if any."""
        key, icons = getattr(self, "_icon_names", None) or (None, {})
        icon = icons.get(path.lower())
        if icon and key == self._game_identity_wanted_key():
            self.give_icon_file(icon, done, size=size)

    def give_icon_file(self, icon, done, absent=None, size=asset_icons.SIZE):
        """Call *done*(picture) with *icon*, a file as assets.xml writes it, or
        *absent*() when the archives do not hold it."""
        self._give_picture((icon, size, True), done, absent)

    def give_texture(self, named, done, absent, size):
        """The same of a texture. *named*: (the CFG that names it, its path there)."""
        self._give_picture((named, size, False), done, absent)

    def give_large_texture(self, named, done):
        """Call *done*(picture, whether its alpha is data) with the texture *named*; without
        a picture when it cannot be read."""
        threading.Thread(target=self._read_large_texture, args=(named, done),
                         daemon=True).start()

    def _read_large_texture(self, named, done):
        """Off the UI thread."""
        picture, path = None, ""
        try:
            path = self._texture_file(*named)
            if path:
                picture = _decode_large(self._read_bytes(*self.entries[path]), path)
        except Exception as exc:  # noqa: BLE001 - a picture less, nothing else
            _dbg_exception("image", exc, path=path)
        _dbg("ui", "texture shown large", named=named, path=path or "NOT FOUND")
        self.app.queue.put(("call", lambda: done(picture, _alpha_is_data(path))))

    def _give_picture(self, wanted, done, absent):
        """*wanted*: (what assets.xml or a CFG names, size, whether it is an icon)."""
        key = self._game_identity_wanted_key()
        store = self.__dict__.get("_icon_store")
        if store is None:
            store = self._icon_store = asset_icons.IconStore(
                self._read_small_picture, lambda function: self.app.queue.put(("call", function)))
        store.give((key, *wanted), done, absent)

    def _icon_file(self, icon, version):
        """The file in the archives of the *icon* that assets.xml names, "" without one.
        *version*: the game and which version of its files."""
        files = self.entries
        if version[0] != "117":
            return asset_icons.shipped(icon, files)
        known = getattr(self, "_icon_resolutions", None)
        if known is None or known[0] != version:
            known = self._icon_resolutions = version, asset_icons.by_resolution(files)
        return asset_icons.shipped_117(icon, files, known[1])

    def _texture_file(self, cfg, path):
        """The file of the texture that a material of *cfg* names, "" without one. Found
        as for the 3D view, so that the picture is the one on the model."""
        target = core._resolve_blender_ref(cfg, path)
        return self._pick_ref(target, "dds") or self._pick_ref(
            target, posixpath.splitext(target)[1].lstrip("."))

    def _read_small_picture(self, key):
        """Off the UI thread. *key*: what _give_picture wants, of which version of the files.
        None when the archives do not hold it."""
        version, named, size, is_icon = key
        path = self._icon_file(named, version) if is_icon else self._texture_file(*named)
        if not path:
            _dbg("icons", "picture NOT FOUND", named=named, icon=is_icon)
            return None
        try:
            data = self._read_bytes(*self.entries[path])
            if not is_icon:
                return _decode_thumbnail(data, path, side=size)
            return decode_image(data, (size, size), keep_alpha=True, upscale=False,
                                suffix=posixpath.splitext(path)[1])
        except Exception as exc:  # noqa: BLE001 - a picture less, nothing else
            _dbg_exception("icons", exc, path=path)
            return None

    def _give_facts(self, path, done):
        """Call *done* with what assets.xml says about the object of the CFG *path*
        (asset_facts.Facts, None when nothing), once it is read."""
        game = self._game_id()
        rules = asset_facts_shelf.RULES.get(game)
        entries = self.entries if isinstance(self.entries, dict) else {}
        pairs = [entries.get(file) for file in rules.FILES] if rules else [None]
        if None in pairs:
            _dbg("facts", "asset files NOT FOUND", game=game)
            done(None)
            return
        key = game, tuple((str(archive), getattr(entry, "raw_size", 0),
                           getattr(entry, "mtime", 0)) for archive, entry in pairs)
        folder = _cache_folder()
        name = hashlib.sha1(repr(key).encode()).hexdigest()
        shelf = self.__dict__.get("_facts_shelf")
        if shelf is None:
            shelf = self._facts_shelf = asset_facts_shelf.Shelf(
                lambda file: self._read_bytes(*self.entries[file]),
                lambda function: self.app.queue.put(("call", function)),
                lambda exc: _dbg_exception("facts", exc, path=path))
        shelf.give(game, key, os.path.join(folder, f"asset-facts-{name}.pkl") if folder else "",
                   lambda: _asset_records(self._asset_guid_index_for_game()[0], path, game),
                   done, cfg_twins.source_name(path, game),   # as assets.xml names it
                   lambda: self._hosts_of(path, game, key))

    def _hosts_of(self, path, game, key):
        """``(CFG, its records)`` of the objects of assets.xml that place the CFG
        *path*; *key* names the version of the files."""
        index = self._asset_guid_index_for_game()[0] or {}

        def read(file):
            pair = self.entries.get(file)
            return self._read_bytes(*pair).decode("utf-8", "replace") if pair else ""
        kept = self.__dict__.get("_placed_by")
        if kept is None or kept[0] != key:
            kept = self._placed_by = key, cfg_hosts.index(
                [file for file in index if file.endswith(".cfg")], read, game)
        return [(host, _asset_records(index, host, game))
                for host in cfg_hosts.of(kept[1], path, game)]

    def _give_recent_icons(self):
        """Pictures on the start screen's tiles: the 3D view of last time, else
        the icon; the icon of last time until the game's data is read."""
        from PIL import Image, ImageTk
        folder, game = _cache_folder(), getattr(getattr(self, "app", None), "game", "")
        size, icon = self._tile_pixels(*TILE_SIZE), self._tile_pixels(TILE_ICON)[0]

        def show(tile, picture):
            if not tile.winfo_exists():
                return
            if picture.size != size:            # an icon, in the middle of an empty tile
                empty = Image.new("RGBA", size, self.colors["panel"])
                left, top = ((a - b) // 2 for a, b in zip(size, picture.size))
                empty.paste(picture, (left, top), picture)
                picture = empty
            tile.kept_picture = ImageTk.PhotoImage(picture, master=tile)    # Tk holds no reference
            tile.configure(image=tile.kept_picture, compound="top")

        def draw(tile, path, picture):
            picture = ImageTk.getimage(picture)
            show(tile, picture)
            kept_icons.keep(folder, game, path, picture)
        for path, tile in getattr(self, "_recent_buttons", ()):
            view = kept_icons.last(folder, game, path, kept_icons.VIEWS)
            if view is not None:
                show(tile, view.resize(size, Image.LANCZOS))
                continue
            before = kept_icons.last(folder, game, path)
            show(tile, before if before is not None else Image.new("RGBA", (1, 1)))
            self.give_icon(path, lambda picture, b=tile, p=path: draw(b, p, picture), icon)

    def _tile_pixels(self, *sides):
        scale = self.winfo_fpixels("1i") / 96
        return tuple(round(side * scale) for side in sides)

    def named_assets(self):
        """[(path, in-game name, section)], each name once per section."""
        rows = {}
        for path, ident in sorted((getattr(self, "_game_identity", None) or {}).items()):
            rows.setdefault((ident[3], ident[4]), path)
        return [(path, name, str(section).replace("_", " "))
                for (name, section), path in rows.items() if name]

    def open_asset(self, path, name):
        """Show *path* as if it had been searched and clicked, so that the list
        and the Extract button are about it too."""
        self.app._select_workspace(self)
        ident = (getattr(self, "_game_identity", None) or {}).get(path.lower())
        query = name if ident is not None else posixpath.basename(path)
        self._open_wanted = (query, path)
        self._list_types(_preset_listing(path))
        self.archive_var.set(ALL_ARCHIVES_LABEL)
        self.folder_var.set(ALL_FOLDERS_LABEL)
        self.search_var.set(query)
        if self.loaded:
            self._filter_loaded()
        else:
            self.scan()

    def _list_types(self, label):
        self.type_var.set(label)
        self.ext_var.set(TYPE_PRESETS[label])

    def _search_all_types(self):
        self._list_types(EVERY_FILE_LABEL)
        self._filter_loaded()

    def _find_in_list(self, path):
        """Open the list at *path*, whatever was searched or filtered before."""
        self.open_asset_drawer()
        self.open_asset(path, posixpath.basename(path))

    def _wanted_row(self):
        """The row open_asset asked for, its section or group opened; None
        when there is none or the search text is another by now."""
        query, path = getattr(self, "_open_wanted", None) or ("", "")
        if not path or self.search_var.get() != query:
            return None
        low = path.lower()

        def row():
            return next((i for i, p in enumerate(self.paths) if p.lower() == low), None)

        if row() is None:
            lead = next((lead for lead, files in (getattr(self, "_group_members", None) or {}).items()
                         if any(item.lower() == low for item in files)), low)
            for header, leads in getattr(self, "_sections", {}).items():
                if any(item.lower() == lead for item in leads):
                    self._collapsed_sections.discard(header.split(":", 1)[1])
            self.paths = self._grouped_view(self._group_leads)
            if row() is None and lead != low:
                self._toggle_group(lead)
        index = row()
        if index is not None:
            self._shown = min(len(self.paths), max(self._shown, index + PAGE_SIZE))
            self._refresh_list_labels()
        return index

    def _show_selected_count(self):
        """Several rows picked: the button says how many it will extract."""
        button = getattr(self, "selected_button", None)
        if button is not None:
            count = len(self.listbox.curselection())
            button.configure(text=f"Extract selected ({count})" if count > 1 else "Extract selected")
            button.state(["!disabled" if count else "disabled"])

    def show_no_game(self):
        """Start screen while no game is found: say so, and how to go on."""
        self._show_message(
            "No game found",
            "Choose the folder of Anno 117, 1800 or 2070 (the one with \"maindata\" in it).",
            action=("Choose the game folder…", self.app.browse_install))

    def _refresh_asset_menu(self):
        """GLB export needs a model or a package on show."""
        is_complete, model, _cfg, _number = self._resolve_3d_target()
        project = getattr(self, "_open_project", None)
        has_model = bool(self.current_cfg_models if self.current_cfg_path
                         else is_complete or model)
        wanted = {
            OPEN_IN_BLENDER: has_model or bool(
                project and project.get("token") == self.preview_token),
            EXPORT_GLB: is_complete or bool(model),
            STILL_PICTURE: bool(self.blender and self.rdm4 and self.mesh_viewer is not None),
            ONE_MODEL: len(self.current_cfg_models) > 1,
        }
        self.asset_menu.entryconfigure(
            0, state="normal" if self.current_cfg_path else "disabled",
            label=self._favorite_label(self._shown_object()))
        history, shown = self._history(), getattr(self, "_last_select_path", "")
        wanted[PREVIOUS] = history.can(-1) or bool(shown and history.can(0)
                                                   and history.here() != shown)
        wanted[NEXT] = history.can(1)
        wanted[COMPARE] = bool(self.current_cfg_path)
        for label, enabled in wanted.items():
            self.asset_menu.entryconfigure(label, state="normal" if enabled else "disabled")
        for label in ("Dependencies", "Source XML"):
            self._inspect_menu.entryconfigure(
                label, state="normal" if self.current_cfg_path else "disabled")
        self._fill_extract_menu()
        self._one_model_menu.delete(0, "end")
        for value, label in self._model_choices():
            self._one_model_menu.add_radiobutton(
                label=label, value=value, variable=self.selected_cfg_model,
                command=self._preview_cfg_model)
        self.app.paint_menu(self._one_model_menu)

    def _model_choices(self):
        """``(value, label)`` of the whole object and of each of its models."""
        models = self.current_cfg_models
        return [(COMPLETE_CFG_TOKEN, f"Whole object ({len(models)} models)"),
                *((model, posixpath.basename(model)) for model in models)]

    def _show_details(self):
        """Show or hide the bar with counts, notes and the part's facts."""
        shown = bool(self.details_var.get())
        self.app.settings["show_details"] = shown
        for widget in self._details_widgets:
            if shown and not self.full_view:
                widget.grid()
            else:
                widget.grid_remove()

    def set_full_view(self, full):
        """Leave only the 3D view and its player bar, or bring the rest back."""
        self.full_view = full
        if full:
            self.close_asset_drawer()
        if self.mesh_viewer is not None:
            self.mesh_viewer.set_full_view(full)
        self._show_toolbar()
        self._show_details()
        self._place_about()

    def _say_parts_missing(self):
        """The message, and a click on it lists what is missing."""
        self.status_var.set("Some parts are missing. Click to see which")
        status = getattr(getattr(self, "app", None), "status", None)
        if hasattr(status, "act") and getattr(self.app, "proc", None) is None:
            status.act(self._preview_cfg_deps)

    def _on_status_var_changed(self, *_args):
        try:
            text = (self.status_var.get() or "").strip()
        except (AttributeError, tk.TclError):
            return
        app_status = getattr(getattr(self, "app", None), "status", None)
        if app_status is not None and getattr(self.app, "proc", None) is None:
            try:
                app_status.configure(text="" if text == "ready" else text)
            except (AttributeError, tk.TclError):
                pass
        if text and text != "ready":
            low = text.lower()
            if any(token in low for token in (
                    "failed", "copied ", "saved", "cleared", "exported", "debug report",
                    "not found", "must be configured", "switch game",
                    "empty:", "choose an output", "select a", "stopped with an error")):
                self._set_action_hint(text)

    def _sync_search_clear_button(self, *_args):
        btn = getattr(self, "search_clear_button", None)
        if btn is None:
            return
        try:
            if self.search_var.get():
                btn.grid()
            else:
                btn.grid_remove()
        except tk.TclError:
            pass

    def _clear_search_box(self):
        if not self.search_var.get():
            return
        self.search_var.set("")
        try:
            self.search_entry.focus_set()
        except tk.TclError:
            pass
        if getattr(self, "loaded", False):
            self._filter_loaded()

    def _on_search_escape(self, _event=None):
        if self.search_var.get():
            self._clear_search_box()
            return "break"
        if getattr(self, "asset_drawer_open", False):
            self.close_asset_drawer()
            return "break"
        return None

    def _mode_tooltip(self, widget, text):
        tip_cls = getattr(self.app, "tooltip_class", None)
        if tip_cls is not None:
            tip = tip_cls(widget, text, self.colors)
            if hasattr(self, "_tooltips"):
                self._tooltips.append(tip)
            return tip
        return None

    def _bind_tooltips(self):
        tip_cls = getattr(self.app, "tooltip_class", None)
        if tip_cls is None:
            return
        for widget, text in (
            (self.search_entry,
             "Search by name, GUID or wildcard. Filters as you type; Enter applies now."),
            (self.folder_box,
             "Choose a detected folder path (including descendants), or type a custom path prefix."),
            (self.archive_box,
             "Choose a winning archive or type an archive glob such as data*.rda."),
            (self.advanced_frame,
             "Narrow large result sets by file extension and archive."),
            (self.thumb_button, "Show a thumbnail grid of the first 24 images in the current list."),
            (self.hide_lods_check,
             "Models ship in up to 5 detail levels: _lod0 is full detail, _lod1–_lod4 are "
             "simpler copies the game uses when zoomed out. Hiding them keeps one row per "
             "model; previews always use the best one."),
            (self.raw_paths_check, "Show archive paths instead of readable asset names."),
            (self.group_assets_check,
             "Group a CFG with its models, textures and companions under one row."),
            (self.ext_entry,
             "Comma-separated extensions to list (empty = every file). Press Enter to apply."),
            (self.type_box, "Which kind of file to list."),
            (self.folder_box, "Type a part of the name, then press ↓ to choose or Enter to use it."),
            (self.archive_box, "Type a part of the name, then press ↓ to choose."),
            (self.browse_button,
             "Toggle the in-window asset drawer (Ctrl+B). Closing returns full width to the preview."),
            (self.drawer_close_button, "Close asset drawer (Ctrl+B or Esc in empty search)."),
            (self.search_clear_button, "Clear search query (Esc)."),
            (self.about_button, "What the game says about this object: cost, production, "
             "region, and where its goods come from (I)"),
            (self.asset_menu_button, "Open in Blender, export, what Extract saves, show one model, inspect."),
            (self.primary_button, lambda: "Save this object with its models and textures in\n"
             + (self.app.out_var.get().strip() or "a folder you choose")),
            (self.selected_button, "Extract only the exact files highlighted in the list."),
        ):
            self._mode_tooltip(widget, text)
        self.preview_title_tooltip = self._mode_tooltip(self.preview_title, "")
        self.preview_info_tooltip = self._mode_tooltip(self.preview_info, "")

    @staticmethod
    def _short_preview_path(path, keep=1):
        normalized = (path or "").replace("\\", "/").rstrip("/")
        parts = [part for part in normalized.split("/") if part]
        if len(parts) <= keep:
            return path
        if keep == 1:
            return parts[-1]
        return "…/" + "/".join(parts[-keep:])

    def _shown_name(self, path):
        """The in-game name of *path*, else its file name made readable.
        *path* may be a CFG and, on a second line, one of its models."""
        ident = (getattr(self, "_game_identity", None) or {}).get(
            path.split("\n", 1)[0].lower())
        if ident is not None:
            return ident[3]
        return format_asset_display_name(
            path, game=getattr(getattr(self, "app", None), "game", ""))

    def _set_preview_title(self, text, full_path=""):
        self._last_preview_title_args = (text, full_path)
        self._place_about()
        shown = text
        raw_var = getattr(self, "raw_paths_var", None)
        use_raw = bool(raw_var.get()) if raw_var is not None else False
        if full_path and not use_raw:
            pretty = self._shown_name(full_path)
            if pretty:
                ext = posixpath.splitext(full_path)[1].lstrip(".").upper()
                if "  →  " in text:
                    suffix = text.split("  →  ", 1)[1].strip()
                    shown = f"{pretty} · {suffix}" if suffix else pretty
                elif ext and ext != "CFG":
                    shown = f"{pretty}  ({ext})"
                else:
                    shown = pretty
        self.preview_title.configure(text=shown)
        if hasattr(self, "_w"):
            self._title_icon(full_path)
        tooltip = getattr(self, "preview_title_tooltip", None)
        if tooltip is not None:
            if tooltip.tip is not None:
                tooltip.hide()
            tooltip.text = full_path

    @staticmethod
    def _format_preview_info_bar(text):
        """Compact single-line status text and note count for the bottom bar.

        Moves verbose caveats/notes and extra identity metadata out of the
        inline status line (they stay in the full hover tooltip).
        """
        raw = str(text or "")
        primary_groups = []
        note_count = 0
        note_prefixes = (
            "note:", "visual caveat:", "material caveat:", "visual warning:",
            "note ·", "visual caveat ·", "material caveat ·", "visual warning ·",
        )
        for line in raw.splitlines():
            stripped = line.strip()
            if not stripped:
                continue
            low = stripped.lower()
            if low.startswith("asset identity"):
                parts = [p.strip() for p in stripped.split("·") if p.strip()]
                # Drop "Asset identity" header and trailing Template / variation
                kept = [
                    p for p in parts[1:]
                    if not p.lower().startswith(("template ", "variation "))
                    and "asset guid links" not in p.lower()
                ]
                if kept:
                    primary_groups.append(" · ".join(kept[:2]))
                continue
            if low.startswith(note_prefixes):
                note_count += 1
                continue
            parts = [p.strip() for p in stripped.split("·") if p.strip()]
            kept = []
            for part in parts:
                plow = part.lower()
                if plow.startswith(note_prefixes):
                    note_count += 1
                elif plow.startswith("deps "):
                    # "18/18 placed" is already shown; full deps stay in tooltip.
                    continue
                elif plow in ("0 missing", "0 unsupported"):
                    continue
                else:
                    kept.append(part)
            if kept:
                primary_groups.append(" · ".join(kept))
        compact = "  |  ".join(primary_groups)
        return compact, note_count

    def _set_preview_info(self, text):
        raw = str(text or "")
        compact, note_count = self._format_preview_info_bar(raw)
        info = getattr(self, "preview_info", None)
        if info is not None:
            info.configure(text=compact)
        tooltip = getattr(self, "preview_info_tooltip", None)
        if tooltip is not None:
            if tooltip.tip is not None:
                tooltip.hide()
            tooltip.text = raw
        notes_label = getattr(self, "preview_notes_label", None)
        if notes_label is not None:
            if note_count > 0:
                word = "note" if note_count == 1 else "notes"
                notes_label.configure(text=f"ⓘ {note_count} {word}")
                notes_label.grid()
            else:
                notes_label.configure(text="")
                notes_label.grid_remove()
        notes_tip = getattr(self, "preview_notes_tooltip", None)
        if notes_tip is not None:
            if notes_tip.tip is not None:
                notes_tip.hide()
            notes_tip.text = raw

    def _set_action_hint(self, text):
        hint = getattr(self, "action_hint", None)
        if hint is not None:
            try:
                hint.configure(text=text)
            except tk.TclError:
                pass

    def _list_visible_chars(self):
        """How many fixed-width characters the list shows across."""
        listbox = getattr(self, "listbox", None)
        if listbox is None:
            return None
        try:
            width = listbox.winfo_width()
            if width <= 1:
                return None
            import tkinter.font as tkfont
            font = tkfont.nametofont("TkDefaultFont")
            char = -(-font.measure(LIST_WIDTH_SAMPLE) // len(LIST_WIDTH_SAMPLE)) or 7
        except (tk.TclError, RuntimeError):
            return None
        return max(16, (width - 6) // char)

    def _on_list_resize(self, _event=None):
        chars = self._list_visible_chars()
        if chars is None or chars == getattr(self, "_list_chars", None):
            return
        self._list_chars = chars
        pending = getattr(self, "_list_resize_job", None)
        if pending is not None:
            try:
                self.after_cancel(pending)
            except tk.TclError:
                pass
        self._list_resize_job = self.after(120, self._refresh_after_resize)

    def _refresh_after_resize(self):
        self._list_resize_job = None
        self._refresh_list_labels()

    def _format_list_row(self, path):
        if path.startswith(LIST_HEADER_PREFIX):
            title = path.split(":", 1)[1]
            count = len(getattr(self, "_sections", {}).get(path, ()))
            arrow = "▸" if title in getattr(self, "_collapsed_sections", ()) else "▾"
            chars, end = getattr(self, "_list_chars", None), f"  · {count}"
            return self._cut_row(f"{arrow} {title.replace('_', ' ')}",
                                 chars - len(end) if chars else None) + end
        raw_var = getattr(self, "raw_paths_var", None)
        raw = bool(raw_var.get()) if raw_var is not None else False
        ident = (getattr(self, "_game_identity", None) or {}).get(path.lower())
        if (ident is not None and not raw
                and path.lower() not in getattr(self, "_member_of", {})):
            return self._format_identity_row(path, ident)
        game = getattr(getattr(self, "app", None), "game", "")
        chars = getattr(self, "_list_chars", None)
        low = path.lower()
        groups = getattr(self, "_group_members", None) or {}
        files = groups.get(low)
        if files is not None and len(files) > 1:
            expanded = low in getattr(self, "_expanded_groups", ())
            marker = "▾" if expanded else "▸"
            count = f"  ({len(files)})"      # stands last, so it is never cut
            room = chars - len(count) if chars else None
            row = format_asset_list_row(
                path, raw=raw, game=game, max_chars=(room - 2) if room else None,
                label=getattr(self, "_name_clash", {}).get(low, ""))
            return self._cut_row(f"{marker} {row}", room) + count
        if low in getattr(self, "_member_of", {}):
            target = alias_target(path)
            label = ""
            if path.startswith(VARIATION_ALIAS_PREFIX):
                variation = getattr(self, "_variation_aliases", {}).get(low)
                owner = (getattr(self, "_game_identity", None) or {}).get(target.lower())
                label = f"variation {variation}" + (f" · also {owner[3]}" if owner else "")
            row = format_asset_list_row(
                target, raw=raw, game=game, max_chars=(chars - 4) if chars else None,
                label=label)
            return self._cut_row(f"   ↳ {row}", chars)
        prefix = "  " if groups else ""
        row = prefix + format_asset_list_row(
            path, raw=raw, game=game, max_chars=(chars - len(prefix)) if chars else None,
            label=getattr(self, "_name_clash", {}).get(low, ""))
        return self._cut_row(row, chars)

    @staticmethod
    def _cut_row(row, chars):
        """*row* with "…" where the list's edge would cut it."""
        return row[:chars - 1].rstrip(" ·") + "…" if chars and len(row) > chars else row

    # Row colours: quiet section bands, bright game-named buildings, blue
    # expanded variant files, grey files the game data does not name.
    ROW_COLORS = {
        "header": ("#b9c4d0", "#1f262e"),
        "named": ("#e6edf3", None),
        "member": ("#7fb2d9", None),
        "plain": ("#8b96a3", None),
    }
    ROW_COLORS_LIGHT = {
        "header": ("#44505d", "#eef1f5"),
        "named": ("#1d2228", None),
        "member": ("#1f5c99", None),
        "plain": ("#5e6977", None),
    }
    ROW_COLORS_CONTRAST = {
        "header": ("#ffbf00", "#1a1a1a"),
        "named": ("#ffffff", None),
        "member": ("#66ccff", None),
        "plain": ("#cccccc", None),
    }

    def _row_palette(self):
        theme = getattr(getattr(self, "app", None), "theme", "dark")
        if theme == "light":
            return self.ROW_COLORS_LIGHT
        if theme == "contrast":
            return self.ROW_COLORS_CONTRAST
        return self.ROW_COLORS

    def _row_kind(self, path):
        if path.startswith(LIST_HEADER_PREFIX):
            return "header"
        low = path.lower()
        if low in getattr(self, "_member_of", {}):
            return "member"
        if low in (getattr(self, "_game_identity", None) or {}):
            return "named"
        return "plain" if getattr(self, "_game_identity", None) else "named"

    def _color_rows(self, start, end):
        lb = getattr(self, "listbox", None)
        if lb is None or not hasattr(lb, "itemconfigure"):
            return
        base_bg = lb.cget("bg") if hasattr(lb, "cget") else None
        palette = self._row_palette()
        colors = getattr(self, "colors", None) or {}
        light = getattr(getattr(self, "app", None), "theme", "dark") == "light"
        sel_fg = (colors.get("fg", "#1d2228") if light else "#ffffff")
        for index in range(start, min(end, len(self.paths))):
            fg, bg = palette[self._row_kind(self.paths[index])]
            try:
                lb.itemconfigure(index, foreground=fg,
                                 background=bg or base_bg,
                                 selectforeground=sel_fg)
            except (tk.TclError, TypeError, AttributeError):
                return

    def _format_identity_row(self, path, ident):
        """`▸ CFG  Sawmill (4)  · Refinery · Roman celtic` from game data."""
        low = path.lower()
        files = (getattr(self, "_group_members", None) or {}).get(low)
        count = f"  ({len(files)})" if files is not None and len(files) > 1 else ""
        if count:
            marker = "▾ " if low in getattr(self, "_expanded_groups", ()) else "▸ "
        else:
            marker = "· " if getattr(self, "_group_members", None) else ""
        n = getattr(self, "_ident_variants", {}).get(low, 1)
        clash = getattr(self, "_ident_clash", {}).get(low, "")
        text = f"{marker}{ident[3]}"
        if n > 1:
            text += f"  ×{n}"
        if clash:
            text += f"  · {clash}"
        chars = getattr(self, "_list_chars", None)
        if chars and len(text) > chars:
            text = text[:max(8, chars - 1)] + "…"
        return text

    def _section_of(self, lead):
        ident = (getattr(self, "_game_identity", None) or {}).get(lead.lower())
        return ident[4] if ident is not None else OTHER_FILES_SECTION

    def _rank_leads(self, leads, identities):
        """Best matches first: sections ordered by their best lead, leads by
        relevance inside a section; the game order breaks ties.

        Sorted by path alone, "3rd party 02 ship" listed 3rd_party_03_shipwreck
        before the ship itself.
        """
        try:
            query = self.search_var.get().strip()
        except (AttributeError, tk.TclError):
            query = ""
        self._section_best = {}
        if not query or any(ch in query for ch in "*?"):
            return leads
        guid = asset_search.guid_query(query)
        guid_hits = set((getattr(self, "_guid_paths", None) or {}).get(guid, ()))

        def tier(lead):
            low = lead.lower()
            if low in guid_hits:
                return asset_search.EXACT
            return asset_search.relevance(query, lead, identities.get(low))

        tiers = {lead: tier(lead) for lead in leads}
        best = {}
        for lead in leads:
            section = self._section_of(lead)
            best[section] = min(best.get(section, asset_search.TOKENS), tiers[lead])
        self._section_best = best
        position = {lead: index for index, lead in enumerate(leads)}
        first = {}
        for lead in leads:
            first.setdefault(self._section_of(lead), position[lead])

        # Files without a name come last, also when one is called exactly like
        # the search ("tree": 1,516 files stood before every named tree), unless
        # no named object matches better than by scattered words.
        named = any(rank != asset_search.TOKENS for section, rank in best.items()
                    if section != OTHER_FILES_SECTION)

        def order(lead):
            section = self._section_of(lead)
            last = section == OTHER_FILES_SECTION
            return (last and (named or best[section] == asset_search.TOKENS), best[section],
                    first[section], tiers[lead], position[lead])

        return sorted(leads, key=order)

    def _grouped_view(self, leads):
        """Display list: each lead, followed by its files when expanded.

        With game names loaded, leads come in sections ("Refinery") that
        get one header row each instead of repeating the group per row.
        """
        out = []
        member_of = {}
        sections = {}
        use_headers = bool(getattr(self, "_game_identity", None))
        collapsed = getattr(self, "_collapsed_sections", set())
        current = None
        hidden = False
        for lead in leads:
            if use_headers:
                section = self._section_of(lead)
                if section != current:
                    current = section
                    header = f"{LIST_HEADER_PREFIX}{len(sections)}:{section}"
                    sections[header] = []
                    out.append(header)
                    hidden = section in collapsed
                sections[header].append(lead)
                if hidden:
                    continue
            out.append(lead)
            low = lead.lower()
            if low in self._expanded_groups:
                for member in self._group_members.get(low, ())[1:]:
                    out.append(member)
                    member_of[member.lower()] = low
        self._member_of = member_of
        self._sections = sections
        return out

    def _regroup(self):
        rows = getattr(self, "rows", None)
        if rows is not None:
            self._populate(rows, len(rows))

    def _toggle_group_at_event(self, event=None):
        if event is not None and getattr(event, "y", None) is not None and event.keysym != "Return":
            index = self.listbox.nearest(event.y)
        else:
            selected = self.listbox.curselection()
            if not selected:
                return None
            index = selected[0]
        if 0 <= index < len(self.paths):
            path = self.paths[index]
            if path.startswith(LIST_HEADER_PREFIX):
                if getattr(event, "keysym", "") == "Return":
                    self._toggle_section(path)
                return "break"
            if path.lower() in self._member_of:
                return None  # a file inside an open group: no collapse, no jump to its lead
            lead = path.lower()
            if self._toggle_group(lead):
                return "break"
        return None

    def _list_sideways(self, right):
        """Right opens a section or group, then steps into it; Left closes it,
        or goes from a row to the group or section it stands in."""
        self._list_by_key = True
        selected = self.listbox.curselection()
        if not selected or selected[0] >= len(self.paths):
            return "break"
        index = selected[0]
        path, low = self.paths[index], self.paths[index].lower()
        section = path.startswith(LIST_HEADER_PREFIX)
        if section:
            is_open = path.split(":", 1)[1] not in getattr(self, "_collapsed_sections", ())
        else:
            is_open = low in self._expanded_groups
        holds = section or len(self._group_members.get(low, ())) > 1
        if holds and is_open != right:
            if section:
                self._toggle_section(path)
            else:
                self._toggle_group(low)
        elif right and holds:
            self._list_go(index + 1)
        elif not right and not section:
            lead = self._member_of.get(low)
            self._list_go(next((i for i in range(index - 1, -1, -1)
                                if self.paths[i].lower() == lead
                                or lead is None
                                and self.paths[i].startswith(LIST_HEADER_PREFIX)), index))
        return "break"

    def _list_go(self, index):
        """Select one row the way the arrow keys do."""
        if not 0 <= index < self.listbox.size() or (index,) == self.listbox.curselection():
            return
        self.listbox.selection_clear(0, "end")
        self.listbox.selection_set(index)
        self.listbox.selection_anchor(index)
        self.listbox.activate(index)
        self.listbox.see(index)
        self.listbox.event_generate("<<ListboxSelect>>")

    def _toggle_section(self, header):
        title = header.split(":", 1)[1]
        collapsed = getattr(self, "_collapsed_sections", set())
        if title in collapsed:
            collapsed.discard(title)
        else:
            collapsed.add(title)
        self._collapsed_sections = collapsed
        self.paths = self._grouped_view(self._group_leads)
        index = self.paths.index(header) if header in self.paths else 0
        self._shown = min(len(self.paths),
                          max(getattr(self, "_shown", 0), index + PAGE_SIZE))
        self._refresh_list_labels()
        try:
            self.listbox.selection_clear(0, "end")
            self.listbox.selection_set(index)
            self.listbox.activate(index)
            self.listbox.see(index)
        except (AttributeError, tk.TclError):
            pass
        def _pin(index=index):
            try:
                self.listbox.selection_clear(0, "end")
                self.listbox.selection_set(index)
                self.listbox.selection_anchor(index)
            except (AttributeError, tk.TclError):
                pass
        # The click's own release/motion would extend an "extended" selection
        # over the rows that just opened; pin it to the header afterwards.
        try:
            self.after_idle(_pin)
            self.after(120, _pin)
        except (AttributeError, tk.TclError, RuntimeError):
            pass
        self._last_select_path = header
        self._matched = len(self.paths)
        self._update_count()

    def _toggle_group(self, lead_low):
        files = self._group_members.get(lead_low)
        if not files or len(files) < 2:
            return False
        if lead_low in self._expanded_groups:
            self._expanded_groups.discard(lead_low)
        else:
            self._expanded_groups.add(lead_low)
        leads = self._group_leads
        shown_leads = sum(1 for p in self.paths[:self._shown]
                          if p.lower() not in self._member_of)
        self.paths = self._grouped_view(leads)
        visible = 0
        shown = 0
        for path in self.paths:
            if path.lower() not in self._member_of:
                if visible == shown_leads:
                    break
                visible += 1
            shown += 1
        self._shown = shown
        self._refresh_list_labels()
        index = next((i for i, p in enumerate(self.paths) if p.lower() == lead_low), None)
        if index is not None:
            self.listbox.selection_clear(0, "end")
            self.listbox.selection_set(index)
            self.listbox.activate(index)
            self.listbox.see(index)
        return True

    def _listed_files(self):
        """Every file behind the current list, groups expanded."""
        if not getattr(self, "_group_members", None):
            return list(self.paths)
        files = []
        seen = set()
        for lead in self._group_leads:
            for member in self._group_members.get(lead.lower(), (lead,)):
                path = alias_target(member)
                if path.lower() not in seen:
                    seen.add(path.lower())
                    files.append(path)
        return files

    def _path_at(self, index):
        paths = getattr(self, "paths", None)
        if paths and 0 <= index < len(paths):
            return alias_target(paths[index])
        return self.listbox.get(index)

    def _label_clashes(self, leads):
        """Same-named rows get their labels; for a whole game's list a moment
        later, from a thread: 124,000 names held the window for a second."""
        if len(leads) <= PAGE_SIZE:
            self._name_clash = clash_labels(leads)
            return
        self._name_clash = {}

        def work():
            labels = clash_labels(leads)
            self.queue.put(("name_clash", leads, labels))

        threading.Thread(target=work, daemon=True).start()

    def _refresh_list_labels(self):
        last_title = getattr(self, "_last_preview_title_args", None)
        if last_title is not None and hasattr(self, "preview_title"):
            self._set_preview_title(*last_title)
        if not getattr(self, "paths", None) or not hasattr(self, "listbox"):
            return
        selected = self.listbox.curselection()
        active = self.listbox.index("active")
        top = self.listbox.yview()[0]
        shown = min(getattr(self, "_shown", len(self.paths)), len(self.paths))
        self.listbox.delete(0, "end")
        if shown:
            self.listbox.insert(
                "end", *(self._format_list_row(p) for p in self.paths[:shown]))
            self._color_rows(0, shown)
        for idx in selected:
            if 0 <= idx < shown:
                self.listbox.selection_set(idx)
        # Filling an empty list leaves the keyboard on its last row: the next
        # Down went to the end of the list.
        self.listbox.activate(max(0, active))
        self.listbox.yview_moveto(top)

    def _update_preview_header_wrap(self, event=None):
        width = getattr(event, "width", 0) or self.preview_pane.winfo_width()
        browse_width = self.browse_button.winfo_reqwidth() + 16
        title_wrap = min(1_600, max(220, width - browse_width - 24))
        hint_width = 0
        if getattr(self, "action_hint", None) is not None:
            try:
                hint_width = min(420, self.action_hint.winfo_reqwidth() + 24)
            except (AttributeError, tk.TclError):
                hint_width = 0
        info_wrap = min(1_600, max(260, width - hint_width - 24))
        wrap = (title_wrap, info_wrap)
        if wrap == getattr(self, "_preview_header_wrap", None):
            return
        self._preview_header_wrap = wrap
        try:
            self.preview_info.configure(wraplength=info_wrap)
        except tk.TclError:
            pass

    def _show_preview_bar(self):
        """Grid the preview bar beside the title, or on its own header row
        when one row cannot hold title, bar and the right-hand buttons."""
        # Tests build bare browsers with object.__new__: default to one row.
        if getattr(self, "_preview_bar_wrapped", False):
            self.preview_bar.grid(row=1, column=0, columnspan=4, sticky="ew",
                                  padx=(0, 8), pady=(4, 0))
        else:
            self.preview_bar.grid(row=0, column=2, columnspan=1, sticky="ew",
                                  padx=(10, 8), pady=0)
        if hasattr(self, "_header_strips") and not getattr(self, "_destroyed", False):
            # The bar's contents are packed after this call and measured at
            # idle time; check once they have a requested size.
            pending = getattr(self, "_reflow_after", None)
            if pending is not None:
                try:
                    self.after_cancel(pending)
                except tk.TclError:
                    pass
            try:
                self._reflow_after = self.after(60, self._reflow_preview_header)
            except tk.TclError:
                self._reflow_after = None

    def _reflow_preview_header(self):
        self._reflow_after = None
        if getattr(self, "_destroyed", False):
            return
        toolbar = getattr(self, "toolbar_frame", None)
        if toolbar is None or self.preview_bar.winfo_manager() != "grid":
            return
        try:
            width = toolbar.winfo_width()
            if width <= 1:
                return
            left_strip, right_strip = self._header_strips
            needed = (left_strip.winfo_reqwidth() + self.preview_bar.winfo_reqwidth()
                      + right_strip.winfo_reqwidth() + 40)
        except tk.TclError:
            return
        wrapped = needed > width
        if wrapped == self._preview_bar_wrapped:
            return
        self._preview_bar_wrapped = wrapped
        _dbg("ui", "preview header reflowed", wrapped=wrapped, width=width,
             needed=needed)
        self._show_preview_bar()

    def _toggle_asset_drawer(self):
        self._set_asset_drawer_open(not self.asset_drawer_open)
        return "break"

    def open_asset_drawer(self):
        """Open the in-window browser list for menu and keyboard navigation."""
        return self._set_asset_drawer_open(True)

    def close_asset_drawer(self):
        """Close the in-window asset drawer, returning all space to the preview."""
        if not self.asset_drawer_open:
            return False
        return self._set_asset_drawer_open(False)

    def _set_asset_drawer_open(self, enabled):
        enabled = bool(enabled)
        if enabled == self.asset_drawer_open:
            return False
        self.asset_drawer_open = enabled
        if enabled:
            self.left_pane.grid()
            self.browse_button.configure(text="Asset list", style="CompactOn.TButton")
            empty_btn = getattr(self, "_empty_browse_btn", None)
            if empty_btn is not None:
                try:
                    empty_btn.pack_forget()
                except tk.TclError:
                    pass
            empty_detail = getattr(self, "_empty_detail_lbl", None)
            if empty_detail is not None:
                try:
                    if empty_detail.winfo_exists():
                        empty_detail.configure(
                            text=WELCOME_OPEN)
                except tk.TclError:
                    pass
            try:
                self.search_entry.focus_set()
            except tk.TclError:
                pass
        else:
            self.left_pane.grid_remove()
            self.browse_button.configure(text="Asset list", style="Compact.TButton")
            empty_btn = getattr(self, "_empty_browse_btn", None)
            if empty_btn is not None:
                try:
                    if empty_btn.winfo_exists():
                        empty_btn.pack(pady=(12, 0), before=self._recent_box)
                except tk.TclError:
                    pass
            empty_detail = getattr(self, "_empty_detail_lbl", None)
            if empty_detail is not None:
                try:
                    if empty_detail.winfo_exists():
                        empty_detail.configure(
                            text=WELCOME_CLOSED)
                except tk.TclError:
                    pass
        if self.mesh_viewer is not None and self.mesh_viewer.winfo_exists():
            self.after(40, self._size_mesh_gallery)
        self._place_about()
        _dbg("ui", "asset browser drawer toggled",
             trace_id=getattr(self, "_active_preview_trace", ""),
             drawer_open=self.asset_drawer_open,
             preview_size=f"{self.canvas.winfo_width()}x{self.canvas.winfo_height()}")
        return True

    def _size_drawer_width(self, event=None):
        width = getattr(event, "width", 0)
        drawer = getattr(self, "_drawer_frame", None)
        if not width or drawer is None:
            return
        target = int(min(760, max(386, width * 0.28)))
        if abs(target - getattr(self, "_drawer_width", 0)) < 8:
            return
        self._drawer_width = target
        try:
            drawer.configure(width=target)
        except tk.TclError:
            pass

    def _size_drawer(self, _event=None):
        """Drawer uses grid column 0 beside the viewport so OpenGL never overlaps."""
        return

    def _update_action_hint_wrap(self, event=None):
        width = getattr(event, "width", 0) or self.winfo_width()
        wrap = min(1_600, max(240, width // 2 - 24))
        if wrap == getattr(self, "_action_hint_wrap", None):
            return
        self._action_hint_wrap = wrap
        try:
            self.action_hint.configure(wraplength=wrap)
        except tk.TclError:
            pass

    def apply_theme(self, colors):
        self.colors = colors
        list_bg = colors.get("input", colors.get("log_bg", colors["panel"]))
        if hasattr(self, "listbox"):
            self.listbox.configure(
                bg=list_bg, fg=colors["fg"],
                selectbackground=colors.get("selected", colors["accent"]),
                selectforeground=colors["fg"])
            self.list_holder.configure(highlightbackground=colors.get("border", BORDER))
            self.list_icons.refresh()
            shown = min(getattr(self, "_shown", len(getattr(self, "paths", ()))),
                        len(getattr(self, "paths", ())))
            if shown:
                self._color_rows(0, shown)
        if hasattr(self, "about"):
            self.about.apply_theme(colors)
        for tip in getattr(self, "_tooltips", ()):
            tip.colors = colors
        for view in (getattr(self, name, None) for name in (
                "_image_view", "_text_find", "_files_view")):
            if view is not None and view.winfo_exists():
                view.apply_theme(colors)
        if hasattr(self, "canvas"):
            self.canvas.configure(bg=colors["bg"])
        if getattr(self, "_recent_buttons", ()):
            self._give_recent_icons()       # an icon's tile is painted in the theme's colour
        for line in getattr(self, "_hairlines", ()):
            try:
                line.configure(bg=colors.get("border", BORDER))
            except tk.TclError:
                pass
        if hasattr(self, "asset_menu"):
            self.app.paint_menu(self.asset_menu)
        if self.mesh_viewer is not None:
            self.mesh_viewer.apply_theme(colors)
        scene_panel = getattr(self, "_scene_panel", None)
        if scene_panel is not None:
            try:
                if scene_panel.winfo_exists():
                    scene_panel.apply_theme(colors)
            except tk.TclError:
                pass
        dark = getattr(self.app, "theme", "dark") != "light"
        for part in (getattr(self, "_text_numbers", None), getattr(self, "_text_find", None)):
            if part is not None and part.winfo_exists():
                part.apply_theme(colors)
        for child in self.gallery.winfo_children():
            if isinstance(child, tk.Text):
                child.configure(
                    bg=colors["log_bg"], fg=colors["fg"], insertbackground=colors["fg"],
                    selectbackground=colors["accent"], selectforeground=colors["accent_fg"])
                kind = getattr(self, "_text_preview_kind", "")
                source = getattr(self, "_text_preview_source", "")
                if kind == "xml" and source:
                    try:
                        _apply_xml_syntax_highlighting(child, source, dark=dark)
                    except Exception as exc:  # noqa: BLE001 - highlighting is cosmetic; keep theming the rest
                        _dbg_exception("theme", exc, action="xml syntax highlighting",
                                       chars=len(source))
                elif kind == "code":
                    _apply_xml_syntax_highlighting(child, source, dark=dark, spans={
                        name: () for name in ("xml_comment", "xml_string", "xml_value",
                                              "xml_declaration")})
                elif kind == "deps" and source:
                    self._format_dependency_text(child, source, dark=dark)
            elif isinstance(child, tk.Frame):
                try:
                    child.configure(
                        bg=colors["panel"],
                        highlightbackground=colors["border"],
                        highlightcolor=colors["accent"])
                    for sub in child.winfo_children():
                        if isinstance(sub, tk.Label):
                            if str(sub.cget("image")):
                                sub.configure(bg=colors["log_bg"])
                            else:
                                is_meta = getattr(sub, "_is_meta_label", False)
                                sub.configure(
                                    bg=colors["panel"],
                                    fg=colors["soft"] if is_meta else colors["fg"])
                except tk.TclError:
                    pass

    def _limit_type_presets(self):
        """Offer only file-type presets this game has files for (Anno 117
        ships no .prp, so "Props (.prp)" always listed nothing)."""
        winner = getattr(self, "winner", {}) or {}
        known, present = getattr(self, "_index_suffixes", (None, None))
        if known is not winner:
            present = index_store.suffixes(winner)
        labels = [label for label, preset in TYPE_PRESETS.items()
                  if not preset or present & set(preset.split(","))]
        try:
            self.type_box.configure(values=labels)
        except (AttributeError, tk.TclError):
            return
        _dbg("filter", "type presets for game", shown=labels,
             hidden=[label for label in TYPE_PRESETS if label not in labels])

    def _sync_type_with_ext(self):
        """Show "Custom" in the type box when Ext no longer matches it."""
        normalized = ",".join(
            part.strip().lstrip(".").lower()
            for part in self.ext_var.get().split(",") if part.strip())
        for label, preset in TYPE_PRESETS.items():
            if normalized == preset:
                if self.type_var.get() != label:
                    self.type_var.set(label)
                return
        self.type_var.set(CUSTOM_TYPE_LABEL)

    def _on_deep_toggle(self):
        """Nested props changes the CFG model list and Dependencies only, so
        rebuild just those instead of re-running every preview."""
        _dbg("action", "nested props toggled", deep=self.deep_var.get(),
             cfg=self.current_cfg_path)
        if self.current_cfg_path:
            self._select_token = None       # the same row again, on purpose
            self._on_select()

    def _on_type_preset(self, _event=None):
        preset = TYPE_PRESETS.get(self.type_var.get(), "")
        self.ext_var.set(preset)
        if self.loaded:
            self._filter_loaded()

    def _reset_filters(self):
        """Every list option back to its default (what Extract saves is not
        a list option and stays)."""
        _dbg("action", "asset filters reset")
        self.search_var.set("")
        self.type_var.set("All asset files")
        self.ext_var.set(TYPE_PRESETS["All asset files"])
        self.archive_var.set(ALL_ARCHIVES_LABEL)
        self.folder_var.set(ALL_FOLDERS_LABEL)
        self.hide_lods_var.set(True)
        self.raw_paths_var.set(False)
        self.group_assets_var.set(True)
        if self.loaded:
            self._filter_loaded()

    def _count_filters(self, *_args):
        """How many filters are in force, on the check box that hides them."""
        count = sum(bool(value) and not value.startswith("(all") for value in (
            self.folder_var.get(), self.archive_var.get()))
        self.advanced_check.configure(text=f"Filters ({count})" if count else "Filters")
        self._show_filter_tags()

    def _show_filter_tags(self):
        """While the filters are folded away: each one in force, with an × that
        ends it. Else a short list gives no reason for being short."""
        tags = getattr(self, "filter_tags", None)
        if tags is None:
            return
        for tag in tags.winfo_children():
            tag.destroy()
        rows = () if self.advanced_var.get() else (
            ("Folder", self.folder_var, ALL_FOLDERS_LABEL, self._apply_folder),
            ("Archive", self.archive_var, ALL_ARCHIVES_LABEL, self.scan))
        for title, variable, everything, apply in rows:
            value = variable.get().strip()
            if not value or value.startswith("(all"):
                continue

            def end(variable=variable, everything=everything, apply=apply):
                variable.set(everything)
                apply()
            tag = ttk.Button(tags, text=f"{title}: {filter_tag(value)}  ×",
                             style="Chip.TButton", command=end)
            tag.pack(anchor="w", pady=(4, 0))
            ToolTip(tag, f"{value}\nClick to show everything again.", self.colors)
        if tags.winfo_children():
            tags.pack(fill="x", pady=(2, 0))
        else:
            tags.pack_forget()

    def _toggle_advanced(self):
        if self.advanced_var.get():
            self.advanced_frame.pack(fill="x", pady=(6, 0))
        else:
            self.advanced_frame.pack_forget()
        self._show_filter_tags()

    def copy_picture(self):
        """Ctrl+C: the 3D view or the picture on show, to the clipboard."""
        viewer, view = self.mesh_viewer, getattr(self, "_image_view", None)
        if viewer is not None and viewer.large_texture.view is not None:
            viewer, view = None, viewer.large_texture.view
        image = None
        if viewer is not None:
            image = (speed_line.without(viewer, viewer._gl.capture) if viewer._gl is not None
                     else viewer._last_image)
            image = image.convert("RGB") if image is not None else None
        elif view is not None and view.winfo_exists():
            image = view.picture()
        if image is None:
            return
        done = clip_image.copy(image, self.winfo_toplevel().winfo_id())
        self.app.status.configure(
            text=f"Picture copied ({image.width} × {image.height})" if done
            else "The picture could not be copied; another program may be using the clipboard")

    def _update_mode(self):
        """The main button does what More > "What Extract saves" says."""
        pictures = self.mode_var.get() == "Image export"
        self.primary_button.configure(
            text="Export images" if pictures else "Extract",
            command=self.export_images if pictures else self.extract_deps)
        self.hint_label.configure(
            text="Saves the pictures of the selected object or folder." if pictures
            else "Saves the selected object with all it needs.")

    def _fill_extract_menu(self):
        menu = self._extract_menu
        menu.delete(0, "end")

        def choices(variable, rows, command=""):
            for value, label in rows:
                menu.add_radiobutton(label=label, value=value, variable=variable, command=command)

        choices(self.mode_var, (("Blender bundle", "Object with models and textures"),
                                ("Image export", "Only its pictures")), self._update_mode)
        menu.add_separator()
        if self.mode_var.get() == "Image export":
            choices(self.image_format_var, (("png", "PNG"), ("jpg", "JPG"), ("bmp", "BMP")))
            menu.add_separator()
            choices(self.image_alpha_var, (("none", "Leave alpha out"),
                                           ("separate", "Alpha as a file of its own"),
                                           ("premultiply", "Alpha multiplied in")))
            menu.add_separator()
            menu.add_checkbutton(label="Delete the .dds files afterwards",
                                 variable=self.image_delete_var)
        else:
            choices(self.quality_var, (("high", "Textures: full size"),
                                       ("medium", "Textures: medium"),
                                       ("low", "Textures: small"),
                                       ("all", "Textures: every size")))
        self.app.paint_menu(menu)

    def _bind_preview_scroll(self, widget):
        widget.bind("<MouseWheel>", self._scroll_preview, add="+")
        widget.bind("<Button-4>", self._scroll_preview, add="+")
        widget.bind("<Button-5>", self._scroll_preview, add="+")

    def _scroll_preview(self, event):
        if getattr(event, "num", None) == 4:
            units = -3
        elif getattr(event, "num", None) == 5:
            units = 3
        else:
            delta = getattr(event, "delta", 0)
            units = -3 if delta > 0 else 3
        self.canvas.yview_scroll(units, "units")
        return "break"

    def _fit_preview(self, image):
        from PIL import Image
        width = max(320, self.canvas.winfo_width() - 28)
        height = max(320, self.canvas.winfo_height() - 28)
        scale = min(width / max(1, image.width), height / max(1, image.height))
        scale = min(scale, 2.5)
        source = getattr(image, "anno_source", image.size)
        if max(source) <= 128:
            scale = 1.0
        if abs(scale - 1.0) > 0.01:
            resample = (Image.Resampling.NEAREST
                        if max(source) <= 128 and scale > 1
                        else Image.Resampling.LANCZOS)
            image = image.resize((max(1, int(image.width * scale)),
                                  max(1, int(image.height * scale))),
                                 resample)
        return image

    def _refresh_scrollregion(self):
        self.gallery.update_idletasks()
        bbox = self.canvas.bbox("all")
        if bbox:
            self.canvas.configure(scrollregion=bbox)

    def _reset_preview_canvas(self):
        if not hasattr(self, "canvas") or not hasattr(self, "gallery"):
            return
        try:
            width = max(200, self.canvas.winfo_width())
            height = max(200, self.canvas.winfo_height())
            self.gallery.configure(width=width, height=height)
            self.canvas.itemconfigure(self.canvas_window, width=width)
            self.canvas.configure(scrollregion=(0, 0, width, height))
            self.canvas.yview_moveto(0)
        except (AttributeError, tk.TclError):
            pass

    def _size_mesh_gallery(self):
        if self.mesh_viewer is None or not self.mesh_viewer.winfo_exists():
            return
        self._reset_preview_canvas()
        self.mesh_viewer.render()

    def _canvas_size(self, event):
        self.canvas.itemconfigure(self.canvas_window, width=event.width)
        self.gallery.configure(width=event.width)
        # Always follow the window: a resize during loading left the gallery
        # at its old height, and the viewer created next inherited it.
        # A page of pictures is higher than the window; cut to it, its last
        # rows could not be scrolled to.
        self.gallery.configure(height=max(200, event.height, getattr(self, "_rows_height", 0)))
        if (getattr(self, "_gallery_again", None) is not None
                and abs(event.width - self._laid_width) > 8):
            if getattr(self, "_again_after", None) is not None:
                self.after_cancel(self._again_after)
            self._again_after = self.after(LAY_OUT_AFTER_MS, self._lay_out_again)
        if self.mesh_viewer is not None:
            try:
                if self.mesh_viewer.winfo_exists():
                    self.mesh_viewer.render()
            except tk.TclError:
                pass
        self._refresh_scrollregion()

    def _lay_out_again(self):
        """The pictures for the width the window has now, at the same place."""
        self._again_after = None
        again = getattr(self, "_gallery_again", None)
        if again is not None and abs(self.canvas.winfo_width() - self._laid_width) > 8:
            place = self.canvas.yview()[0]
            again()
            self.canvas.yview_moveto(place)

    def _gallery_size(self, _event):
        self.canvas.configure(scrollregion=self.canvas.bbox("all"))

    # ------------------------------------------------------------ scan
    def ensure_scan(self):
        if not self.scanning and not self.scanned:
            self.scan()

    def has_cached_index(self):
        """True when opening the Assets tab can use the persisted winner cache."""
        try:
            install = core.Install.detect(
                self.app.game, self.app.install_path or None)
            refs = core.load_order(install, "index", lambda _message: None)
            folder = _cache_folder()
            if not folder:
                return False
            fingerprint = _cache_key(install, refs, install.game)
            return bool(fingerprint) and os.path.isfile(
                os.path.join(folder, fingerprint + ".pkl"))
        except Exception as exc:  # noqa: BLE001
            if getattr(self.app, "install_path", ""):
                _dbg("cache", "cached index check skipped",
                     game=getattr(self.app, "game", ""),
                     install=getattr(self.app, "install_path", ""),
                     error=f"{type(exc).__name__}: {exc}")
            return False

    def invalidate(self):
        self.preview_token += 1
        self._scan_gen += 1
        self.scanning = False
        self._clear_asset_memory_caches("browser invalidated")
        self._asset_cache_fingerprint = ""
        self.loaded = False
        self.scanned = False
        self.winner = {}
        self.all_rows = []
        self.rows = []
        self.paths = []
        self._group_leads = []
        self._group_members = {}
        self._member_of = {}
        self.current_cfg_path = ""
        self.current_cfg_models = []
        self.current_model_path = ""
        self.current_model_cfg_hint = ""
        self.current_bundle_items = []
        self.current_bundle_detail = ""
        self.current_bundle_total = 0
        self.last_images = []
        self.material_map = None
        self.archive.unload()
        lock = self.__dict__.setdefault("_material_texture_lock", threading.Lock())
        with lock:
            # Texture PNGs belong to the previous game's archives.
            self._material_texture_png_cache = {}
            self._material_texture_png_by_file = collections.OrderedDict()
        _clear_texture_caches()
        self._filter_cache = {}
        self.listbox.delete(0, "end")
        self._clear_preview_bar()
        self._show_welcome()
        self.count_label.configure(text="")

    def _clear_asset_memory_caches(self, reason):
        model_count = len(getattr(self, "model_cache", {}))
        for name in ("model_cache", "_prop_asset_cache", "_prop_mesh_status",
                     "_dep_reports"):
            cache = getattr(self, name, None)
            if cache is not None:
                cache.clear()
        self.material_map = None
        self._asset_guid_index = None
        self._asset_guid_index_fingerprint = ""
        self._asset_guid_index_status = ""
        self._asset_guid_registry_archive = ""
        self._asset_guid_registry_path = ""
        self._last_dep_trace = []
        self._last_dep_counts = {}
        self._last_package_components = []
        self._last_package_components_cfg = ""
        self._last_package_placements = []
        self._last_package_placements_cfg = ""
        self.archive.clear_resolution_cache()
        with self.__dict__.setdefault("_material_texture_lock", threading.Lock()):
            self._material_texture_png_cache = {}
            self._material_texture_png_by_file = collections.OrderedDict()
        _clear_texture_caches()
        package_count = 0
        lock = getattr(self, "_package_mesh_cache_lock", None)
        if lock is not None:
            with lock:
                package_count = len(self._package_mesh_cache)
                self._package_mesh_cache.clear()
                self._package_mesh_cache_bytes = 0
        _dbg("cache", "asset memory caches invalidated", reason=reason,
             rendered_models=model_count, package_meshes=package_count)

    def _set_asset_cache_fingerprint(self, fingerprint):
        previous = getattr(self, "_asset_cache_fingerprint", "")
        self._asset_cache_fingerprint = fingerprint
        if previous != fingerprint and (previous or fingerprint):
            self.preview_token += 1
            self._clear_asset_memory_caches("archive fingerprint changed")

    def _search_typed(self, event=None):
        """Filter as you type, once typing pauses (an index scan only on Enter)."""
        if getattr(event, "keysym", "") in SEARCH_NON_EDIT_KEYS:
            return
        pending = getattr(self, "_search_after", None)
        if pending is not None:
            try:
                self.after_cancel(pending)
            except (ValueError, tk.TclError):
                pass
        self._search_after = self.after(SEARCH_TYPING_DELAY_MS, self._search_settled)

    def _search_settled(self):
        self._search_after = None
        query = self.search_var.get().strip().lower()
        if not getattr(self, "loaded", False) or query == getattr(
                self, "_last_filter_query", None):
            return
        _dbg("action", "search as you type", query=query)
        self._filter_loaded()

    def scan(self):
        if self.scanning and not self.loaded:
            return
        if self.loaded:
            _dbg("action", "asset filter applied", query=self.search_var.get().strip(),
                 type=self.type_var.get(), folder=self.folder_var.get(),
                 archive=self.archive_var.get().strip())
            self._filter_loaded()
            return
        if getattr(self.app, "installs", None) == [] and not self.app.install_path:
            self.show_no_game()         # nothing to read until a folder is chosen
            return
        self._scan_gen += 1
        scan_gen = self._scan_gen
        self.scanning = True
        _dbg("action", "asset index scan requested",
             query=self.search_var.get().strip(), game=getattr(self.app, "game", ""),
             install=getattr(self.app, "install_path", ""))
        self.status_var.set("reading the game's files…")
        self.count_label.configure(text="reading the game's files…")

        def work():
            readers = {}
            futures = {}
            try:
                if scan_gen != self._scan_gen:
                    return
                install = core.Install.detect(self.app.game, self.app.install_path or None)
                refs = core.load_order(install, "index", lambda _m: None)
                cache_path = ""
                folder = _cache_folder()
                fingerprint = _cache_key(install, refs, install.game) if folder else ""
                if folder and fingerprint:
                    cache_path = os.path.join(
                        folder, fingerprint + ".pkl")
                    if os.path.isfile(cache_path):
                        self.queue.put(
                            ("index_progress", scan_gen, 0, len(refs), ""))
                        try:
                            with open(cache_path, "rb") as fh:
                                winner, in_pieces = index_store.unpacked(fh.read())
                            try:
                                os.utime(cache_path, None)
                            except OSError as exc:
                                _dbg("cache", "could not refresh archive index cache age",
                                     cache_path=cache_path, error=str(exc))
                            _dbg("scan", "cache hit", cache=cache_path, entries=len(winner))
                            _trim_archive_index_cache(folder)
                            self._index_suffixes = (winner, index_store.suffixes(winner))
                            self.queue.put(("scan_ok", scan_gen, {}, winner, refs, fingerprint))
                            if not in_pieces:       # stored by an earlier version
                                self._store_index(cache_path, winner)
                            return
                        except Exception as cache_exc:  # noqa: BLE001
                            _dbg_exception("cache", cache_exc, action="load archive index",
                                           cache_path=cache_path)
                            try:
                                with open(os.path.join(folder, "cache-error.txt"), "a",
                                          encoding="utf-8") as log:
                                    log.write(f"{cache_path}: {type(cache_exc).__name__}: {cache_exc}\n")
                            except OSError as log_exc:
                                _dbg("cache", "could not write cache error note",
                                     cache_path=cache_path, error=str(log_exc))
                            try:
                                os.remove(cache_path)
                            except FileNotFoundError:
                                pass
                            except OSError as remove_exc:
                                _dbg("cache", "could not remove invalid archive index cache",
                                     cache_path=cache_path, error=str(remove_exc))
                _dbg("scan", "cache miss", cache=cache_path)
                from concurrent.futures import ThreadPoolExecutor, as_completed
                archives = {}

                def parse_ref(ref):
                    if scan_gen != self._scan_gen:
                        return ref.name, None, None
                    reader = None
                    try:
                        reader = core.Reader(path=ref.path, name=ref.name)
                        return ref.name, reader, core.parse_rda(reader, ref.name)
                    except Exception as exc:
                        if reader is not None:
                            _close_archive_reader(
                                reader, action="close reader after index parse failure",
                                archive=ref.name, path=ref.path)
                        raise core.ExtractError(
                            f"failed to open/index archive {ref.name} ({ref.path}): {exc}") from exc

                with ThreadPoolExecutor(max_workers=min(8, os.cpu_count() or 4)) as pool:
                    futures = {pool.submit(parse_ref, ref): ref for ref in refs}
                    for done, future in enumerate(as_completed(futures), 1):
                        name, reader, arch = future.result()
                        if reader is None:
                            continue
                        if scan_gen != self._scan_gen:
                            _close_archive_reader(
                                reader, action="close stale scan reader",
                                archive=name, path=getattr(reader, "path", ""))
                            continue
                        readers[name] = reader
                        archives[name] = arch
                        self.queue.put(("index_progress", scan_gen, done, len(refs), name))

                if scan_gen != self._scan_gen:
                    for name, reader in readers.items():
                        _close_archive_reader(
                            reader, action="close invalidated scan reader",
                            archive=name, path=getattr(reader, "path", ""))
                    return
                self.queue.put(
                    ("index_progress", scan_gen, len(refs), len(refs), "finishing the asset list"))
                winner, _, _ = core.merged_view(refs, lambda ref: archives[ref.name])
                _dbg("scan", "merged", archives=len(refs), entries=len(winner))
                if cache_path and scan_gen == self._scan_gen:
                    try:
                        temp_cache = (f"{cache_path}.{os.getpid()}."
                                      f"{threading.get_ident()}.tmp")
                        with open(temp_cache, "wb") as fh:
                            fh.write(index_store.packed(winner))
                        if scan_gen != self._scan_gen:
                            raise RuntimeError("scan superseded; index cache not saved")
                        os.replace(temp_cache, cache_path)
                        _trim_archive_index_cache(folder)
                    except Exception as exc:  # noqa: BLE001
                        _dbg_exception("cache", exc, action="save archive index",
                                       cache_path=cache_path)
                        try:
                            os.remove(temp_cache)
                        except FileNotFoundError:
                            pass
                        except OSError as cleanup_exc:
                            _dbg("cache", "could not remove partial archive index cache",
                                 temp_path=temp_cache, error=str(cleanup_exc))
                self.queue.put(("scan_ok", scan_gen, readers, winner, refs, fingerprint))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception(
                    "scan", exc, stage="archive index scan", scan_generation=scan_gen,
                    game=getattr(self.app, "game", ""),
                    install=getattr(self.app, "install_path", ""))
                for name, reader in readers.items():
                    _close_archive_reader(
                        reader, action="close reader after scan failure",
                        archive=name, path=getattr(reader, "path", ""))
                known = {id(reader) for reader in readers.values()}
                for future in futures:
                    if not future.done() or future.cancelled():
                        continue
                    ref = futures[future]
                    try:
                        result = future.result()
                    except Exception as cleanup_exc:
                        _dbg("scan", "additional archive index failure",
                             archive=ref.name, path=ref.path,
                             error=f"{type(cleanup_exc).__name__}: {cleanup_exc}")
                        continue
                    reader = result[1]
                    if reader is not None and id(reader) not in known:
                        _close_archive_reader(
                            reader, action="close unclaimed reader",
                            archive=ref.name, path=ref.path)
                if scan_gen == self._scan_gen:
                    self.queue.put(("scan_err", scan_gen, str(exc)))

        threading.Thread(target=work, daemon=True).start()

    def _game_identity_wanted_key(self):
        """(game, archive fingerprint) the template sections must come from."""
        game = str(getattr(getattr(self, "app", None), "game", ""))
        return game, getattr(self, "_asset_cache_fingerprint", "")

    def _start_game_identity_load(self):
        """Build CFG -> game category/template/name once, off the UI thread."""
        game, _fingerprint = key = self._game_identity_wanted_key()
        if getattr(self, "_game_identity_key", None) == key:
            return
        self._game_identity_key = key
        template_path = TEMPLATE_REGISTRY_PATHS.get(game)
        entries = getattr(self, "entries", None)
        if not isinstance(entries, dict) or not template_path:
            return

        def work():
            try:
                index, status, _path, _archive = self._asset_guid_index_for_game(
                    trace_id="game-identity")
                entries = self.entries if isinstance(self.entries, dict) else {}
                pair = entries.get(template_path.lower())
                if status != "ready" or not pair:
                    _dbg("identity", "game identity unavailable", game=game,
                         status=status, templates=bool(pair))
                    return
                categories = template_categories_from_xml(
                    self._read_bytes(pair[0], pair[1]))
                texts = {}
                _entries = self.entries if isinstance(self.entries, dict) else {}
                text_pair = _entries.get(
                    TEXT_REGISTRY_PATHS.get(game, "").lower())
                if text_pair:
                    texts = game_texts_from_xml(
                        self._read_bytes(text_pair[0], text_pair[1]))
                own = self._own_records = ships_1800.own_records(index, categories, game)
                identity = game_identity_map(index, categories, texts, own)
                guids = asset_search.guid_paths(index)
                self._icon_names = key, asset_icons.names(index, own)
                self.queue.put(("game_identity", key, identity, guids))
                _dbg("identity", "game identity ready", game=game,
                     cfgs=len(identity), templates=len(categories), guids=len(guids))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("identity", exc, game=game,
                               stage="build game identity")

        threading.Thread(target=work, daemon=True).start()

    def _filter_loaded(self):
        self._scan_gen += 1
        scan_gen = self._scan_gen
        query = self.search_var.get().strip().lower()
        self._last_filter_query = query
        exts = {part.strip().lstrip(".").lower()
                for part in self.ext_var.get().split(",") if part.strip()}
        archive_filter = self.archive_var.get().strip().lower()
        if archive_filter == ALL_ARCHIVES_LABEL.lower():
            archive_filter = ""
        hide_lods = self.hide_lods_var.get()
        lod_re = re.compile(r"_lod[1-4](?:\.[^.]+)?$", re.IGNORECASE)
        self.preview_token += 1
        self._last_select_path = ""
        self.scanning = True
        self.status_var.set("loading asset list…")
        winner = self.winner
        identities = getattr(self, "_game_identity", None) or {}
        if identities and getattr(self, "_game_identity_key", None) != self._game_identity_wanted_key():
            # Another game's (or archive set's) template map: after switching
            # 1800 -> 117 every 117 path missed it and landed in "Other files".
            _dbg("identity", "stale game identity dropped",
                 had=getattr(self, "_game_identity_key", None),
                 wanted=self._game_identity_wanted_key(), cfgs=len(identities))
            self._game_identity = identities = {}
            self._guid_paths = {}
        if not identities:
            self._start_game_identity_load()
        cache_key = (query, tuple(sorted(exts)), archive_filter, hide_lods,
                     len(getattr(self, "_game_identity", None) or {}))
        filter_cache = getattr(self, "_filter_cache", None)
        if filter_cache is None:
            filter_cache = self._filter_cache = {}
        cached = filter_cache.get(cache_key)
        if cached is not None:
            rows, matched, folder_values = cached
            self.queue.put(("filtered", scan_gen, rows, matched, folder_values))
            return

        matcher = asset_query_matcher(
            query, getattr(getattr(self, "app", None), "game", ""))
        guid = asset_search.guid_query(query)
        guid_hits = set((getattr(self, "_guid_paths", None) or {}).get(guid, ()))

        def work():
            started = time.perf_counter()
            matched = 0
            rows = []
            folder_prefixes = set()
            parents = set()  # each distinct folder is expanded once, after the scan
            archive_ok = {}  # fnmatch per archive name, not per entry (~441k)
            named = set()  # matched by in-game name or GUID, not by path
            try:
                # The files of the chosen types stay ready: typing changes only
                # the words, and most of a game's files are of other types.
                kept_for = (id(winner), len(winner), frozenset(exts), archive_filter, hide_lods)
                kept = getattr(self, "_typed_files", None)
                if kept is None or kept[0] != kept_for or kept[1] is not winner:
                    files = []
                    for index, (key, (archive, entry)) in enumerate(winner.items()):
                        if index % 1024 == 0 and scan_gen != self._scan_gen:
                            return
                        low = entry.path.lower()
                        if archive_filter:
                            ok = archive_ok.get(archive)
                            if ok is None:
                                ok = archive_ok[archive] = fnmatch.fnmatch(
                                    archive.lower(), archive_filter)
                            if not ok:
                                continue
                        if exts and low.rsplit(".", 1)[-1] not in exts:
                            continue
                        if hide_lods and lod_re.search(low):
                            continue
                        files.append((low, key, archive, entry))
                    kept = self._typed_files = (kept_for, winner, files)
                for index, (low, key, archive, entry) in enumerate(kept[2]):
                    if index % 1024 == 0 and scan_gen != self._scan_gen:
                        return
                    path = entry.path
                    if low in guid_hits:
                        named.add(low)
                    elif matcher is not None and not matcher(low):
                        ident = identities.get(low)
                        if ident is None or not matcher(
                                low + " " + " ".join(map(str, ident[:5])).lower()):
                            continue
                        named.add(low)
                    rows.append((key, archive, entry))
                    matched += 1
                    parents.add(posixpath.dirname(path.replace("\\", "/")))
                if scan_gen != self._scan_gen:
                    return
                extra = self._files_of_named_assets(
                    named, rows, winner, archive_filter, exts, hide_lods, lod_re)
                rows.extend(extra)
                matched += len(extra)
                for _key, _archive, entry in extra:
                    parents.add(posixpath.dirname(entry.path.replace("\\", "/")))
                for parent in parents:
                    parts = [part for part in parent.split("/") if part]
                    for depth in range(1, len(parts) + 1):
                        folder_prefixes.add("/".join(parts[:depth]))
                rows.sort(key=lambda item: item[2].path.lower())
                # Fill group_asset_paths' per-path caches here, off the UI
                # thread: cold, _populate spent seconds on them (1800, 195,865
                # rows: first list fill 12.8 s).
                warm_started = time.perf_counter()
                grouped = group_asset_paths([entry.path for _key, _archive, entry in rows])
                # _populate reuses this result for these very rows instead of
                # grouping ~196k paths again on the UI thread.
                self._grouped_rows = (rows, grouped)
                if identities and not query:
                    # The whole list by the game's names: most of a second.
                    guid_index = getattr(self, "_asset_guid_index", None) or {}
                    self._named_rows = (rows, identities, guid_index, self._by_game_name(
                        list(grouped[0]),
                        {lead: list(files_of) for lead, files_of in grouped[1].items()},
                        identities, guid_index))
                _dbg("filter", "group keys warmed", rows=len(rows),
                     ms=round((time.perf_counter() - warm_started) * 1000, 1))
                if scan_gen != self._scan_gen:
                    return
                folder_values = [
                    ALL_FOLDERS_LABEL,
                    *sorted(folder_prefixes, key=str.lower)[:FOLDER_OPTION_CAP],
                ]
                if matched <= 20_000:
                    self._filter_cache[cache_key] = (rows, matched, folder_values)
                    if len(self._filter_cache) > 8:
                        self._filter_cache.pop(next(iter(self._filter_cache)))
                _dbg("filter", "computed", rows=matched, query=query,
                     extensions=sorted(exts), archive=archive_filter,
                     ms=round((time.perf_counter() - started) * 1000, 1))
                self.queue.put(
                    ("filtered", scan_gen, rows, matched, folder_values))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("filter", exc, stage="filter cached archive index",
                               generation=scan_gen, query=query,
                               extensions=sorted(exts), archive=archive_filter)
                self.queue.put(("filter_err", scan_gen, str(exc)))
                return
            if identities:      # the list has its names now: nothing else to wait for
                self._read_first_tables()

        threading.Thread(target=work, daemon=True).start()

    def _read_first_tables(self):
        """Read here, off the UI thread, what the first building of the open game
        would wait for (first_tables); once per game and state of its archives."""
        key = self._game_identity_wanted_key()
        if self.__dict__.get("_first_tables_key") == key:
            return
        self._first_tables_key = key
        started = time.perf_counter()
        first_tables.read(
            self, lambda: self._game_identity_wanted_key() == key,
            lambda name, exc: _dbg_exception("assets", exc, stage=f"read the {name} ahead"))
        _dbg("assets", "tables of the first building read ahead", game=key[0],
             ms=round((time.perf_counter() - started) * 1000, 1))

    @staticmethod
    def _files_of_named_assets(named, rows, winner, archive_filter, exts,
                               hide_lods, lod_re):
        """Rows for the rest of each asset found by name or GUID.

        Only the CFG carries the in-game name, so "Stage Theater" listed one
        bare CFG while "stage theatre" (its folder) listed all 78 files. The
        asset's meshes, maps and ifo share its folder and group key.
        """
        if not named:
            return []
        if len(named) > NAMED_ASSET_EXPANSION_CAP:
            # A broad name match ("building") already lists thousands of
            # assets; adding every one's files would only bury the list.
            _dbg("filter", "named-asset files not added: too many name matches",
                 named=len(named), cap=NAMED_ASSET_EXPANSION_CAP)
            return []
        keys = {asset_group_key(path) for path in named}
        folders = tuple(posixpath.dirname(path) + "/" for path in named)
        have = {entry.path.lower() for _key, _archive, entry in rows}
        extra = []
        for key, (archive, entry) in winner.items():
            low = entry.path.lower()
            if (low in have or not low.startswith(folders)
                    or asset_group_key(low) not in keys):
                continue
            if archive_filter and not fnmatch.fnmatch(archive.lower(), archive_filter):
                continue
            if exts and low.rsplit(".", 1)[-1] not in exts:
                continue
            if hide_lods and lod_re.search(low):
                continue
            extra.append((key, archive, entry))
        return extra

    @staticmethod
    def _store_index(cache_path, winner):
        temp = f"{cache_path}.{os.getpid()}.{threading.get_ident()}.tmp"
        try:
            with open(temp, "wb") as fh:
                fh.write(index_store.packed(winner))
            os.replace(temp, cache_path)
        except OSError as exc:      # the old one still serves
            _dbg("cache", "index cache not rewritten", cache_path=cache_path, error=str(exc))
            try:
                os.remove(temp)
            except OSError:
                pass

    def _scan_done(self, readers, winner, refs, fingerprint=""):
        self.archive.replace(winner, readers, {ref.name: ref.path for ref in refs})
        self.winner = winner
        self._parsed_clips = OrderedDict()      # another game's files
        self._filter_cache = {}
        if hasattr(self, "archive_box"):
            self.archive_box.configure(
                values=[ALL_ARCHIVES_LABEL, *sorted(self.archive_paths, key=core.natural_key)])
        if not fingerprint:
            game = getattr(self.app, "game", "")
            if game:
                try:
                    install = core.Install.detect(
                        game, getattr(self.app, "install_path", "") or None)
                    fingerprint = _cache_key(install, refs, install.game)
                except Exception as exc:  # noqa: BLE001
                    _dbg("cache", "archive fingerprint unavailable",
                         error=f"{type(exc).__name__}: {exc}")
        self._set_asset_cache_fingerprint(fingerprint)
        try:
            import shader_sources
            game = str(getattr(self.app, "game", ""))
            def _shader_source_bytes(path, archive=self.archive):
                pair = archive.entries.get(str(path).lower())
                if not pair:
                    return None
                return archive.read_bytes(pair[0], pair[1])
            shader_sources.install(
                lambda path: self.archive.read_entry(path),
                lambda g=game, f=fingerprint: (g, f),
                read_bytes=_shader_source_bytes,
                entries=self.archive.entries,
                game=game)
            owner_colour.install(lambda: self._asset_movement_values("speed"))
        except Exception as exc:  # noqa: BLE001 - sources are reported by the reader
            _dbg("shaders", "shader source install failed",
                 error=f"{type(exc).__name__}: {exc}")
        self.loaded = True
        self.scanned = True
        self.scanning = False
        self._limit_type_presets()
        try:
            self.app.status.configure(text="ready")
        except (AttributeError, tk.TclError):
            pass
        self._filter_loaded()

    def _set_rows(self, rows, matched, folder_values=None):
        _dbg("filter", "display", rows=len(rows), matched=matched)
        self.all_rows = rows
        if folder_values is None:
            folders = set()
            # Expand each distinct folder once, not once per file (117:
            # 178,490 rows, ~1.2 s on the UI thread per filter change).
            parents = {entry.path.replace("\\", "/").rpartition("/")[0]
                       for _key, _archive, entry in rows}
            for parent in parents:
                parts = [part for part in parent.split("/") if part]
                folders.update(
                    "/".join(parts[:depth]) for depth in range(1, len(parts) + 1))
            folder_values = [
                ALL_FOLDERS_LABEL,
                *sorted(folders, key=str.lower)[:FOLDER_OPTION_CAP],
            ]
        self.folder_box.configure(values=folder_values)
        current_folder = self.folder_var.get()
        if not current_folder or current_folder == ALL_FOLDERS_LABEL:
            self.folder_var.set(ALL_FOLDERS_LABEL)
            self._populate(rows, matched)
        else:
            # Keep editable prefixes even if they are outside the first
            # displayed folder suggestions.
            self._apply_folder()

    def _by_game_name(self, leads, members, identities, guid_index, rank=None):
        """The rows by the game's names: ``(leads, members, aliases, number of
        variants, labels of equal names)``. Changes *members*. Without *rank*
        it touches nothing of the window, so the filter thread runs it."""
        # The game's own organisation first: category, template, name.
        def game_order(path):
            ident = identities.get(path.lower())
            if ident is None:
                return (9, "", "", path.lower())
            return (1 if ident[5] >= 2 else 0, ident[4].lower(),
                    ident[3].lower(), path.lower())
        leads = sorted(leads, key=game_order)
        if rank is not None:
            leads = rank(leads, identities)
        # One row per in-game building: every variant, culture copy
        # and shared/ duplicate of "Barley Farm" folds into it.
        merged, buckets = [], {}
        variants = {}
        for lead in leads:
            ident = identities.get(lead.lower())
            if ident is None:
                merged.append(lead)
                continue
            bucket = (ident[3].lower(), ident[4].lower())
            head = buckets.get(bucket)
            if head is None:
                buckets[bucket] = lead
                merged.append(lead)
                variants[lead.lower()] = [lead]
                members.setdefault(lead.lower(), [lead])
                continue
            variants[head.lower()].append(lead)
            group = members.setdefault(head.lower(), [head])
            for path in members.pop(lead.lower(), [lead]):
                if path not in group:
                    group.append(path)
        leads = merged
        aliases = {}
        game = self._game_id()
        for lead in leads:
            low = lead.lower()
            group = members.get(low)
            if group is None:
                continue
            shared = shared_variation_cfgs(
                guid_index, lead, group, game, getattr(self, "_own_records", None))
            for variation, path in shared:
                copy = cfg_twins.engine_name(path, game)
                if low.startswith("shared/") and copy in self.entries:
                    path = copy     # the list shows the copies here
                if path.lower() not in self.entries:
                    continue
                alias = variation_alias(lead, path)
                group.append(alias)
                aliases[alias.lower()] = variation
                variants.setdefault(low, [lead]).append(alias)
        if aliases:
            _dbg("filter", "shared variation CFGs listed under their assets",
                 aliases=len(aliases))
        by_name = {}
        for lead in leads:
            ident = identities.get(lead.lower())
            if ident is not None:
                by_name.setdefault((ident[3].lower(), ident[4].lower()), []).append(lead)
        # Same in-game name in several cultures/DLCs ("Sawmill"): tell them
        # apart by the first folder that differs.
        clashes = {}
        for same in by_name.values():
            if len(same) > 1:
                clashes.update(clash_labels(same))
        return (leads, members, aliases,
                {low: len(items) for low, items in variants.items()}, clashes)

    def _populate(self, rows, matched):
        self.rows = rows
        files = [entry.path for _key, _archive, entry in rows]
        self._file_count = len(files)
        self._member_of = {}
        group_var = getattr(self, "group_assets_var", None)
        if group_var is not None and group_var.get():
            warm = getattr(self, "_grouped_rows", None)
            if warm is not None and warm[0] is rows:
                # Same rows the filter worker grouped; copies, because the
                # merge below appends to and pops from them.
                leads = list(warm[1][0])
                members = {lead: list(files_of) for lead, files_of in warm[1][1].items()}
            else:
                leads, members = group_asset_paths(files)
            identities = getattr(self, "_game_identity", None) or {}
            if identities:
                guid_index = getattr(self, "_asset_guid_index", None) or {}
                ready = getattr(self, "_named_rows", None)
                if (ready is not None and ready[0] is rows and ready[1] is identities
                        and ready[2] is guid_index and not self.search_var.get().strip()):
                    self._section_best = {}
                    named = ready[3]
                else:
                    named = self._by_game_name(
                        leads, members, identities, guid_index, self._rank_leads)
                (leads, members, self._variation_aliases, self._ident_variants,
                 self._ident_clash) = named
            else:
                self._ident_variants = {}
                self._ident_clash = {}
            self._group_leads = leads
            self._group_members = members
            self._expanded_groups = {
                low for low in getattr(self, "_expanded_groups", set()) if low in members}
            if identities:
                query = ""
                try:
                    query = self.search_var.get().strip()
                except (AttributeError, tk.TclError):
                    pass
                titles = {self._section_of(lead) for lead in leads}
                # No search: an overview of every section, each one click
                # away. A search opens the sections that matched, except
                # the catch-all of unnamed files.
                # A single section opens: a lone collapsed "OTHER FILES"
                # header (e.g. the 3D Models filter) showed nothing to click.
                # ...unless it holds the best match ("3rd party 02 ship" is
                # a file with no in-game name).
                section_best = getattr(self, "_section_best", {})
                other_exact = (
                    section_best.get(OTHER_FILES_SECTION) == asset_search.EXACT
                    and not any(tier != asset_search.TOKENS
                                for title, tier in section_best.items()
                                if title != OTHER_FILES_SECTION))
                if len(titles) <= 1:
                    self._collapsed_sections = set()
                elif not query:
                    self._collapsed_sections = set(titles)
                elif other_exact:
                    self._collapsed_sections = set()
                else:
                    self._collapsed_sections = {OTHER_FILES_SECTION} & titles
            self.paths = self._grouped_view(leads)
            matched = len(self.paths)
        else:
            self._group_leads = files
            self._group_members = {}
            self._ident_clash = {}
            self._expanded_groups = set()
            self._sections = {}
            self.paths = files
        self._matched = matched
        # Rows of different folders that would read the same (base game and a
        # DLC both ship `ship_hull_slots_03.cfg`) lead with their location.
        self._label_clashes(self._group_leads)
        self._shown = min(PAGE_SIZE, len(self.paths))
        self._populate_gen += 1
        generation = self._populate_gen
        self.listbox.configure(state="normal")
        self.listbox.delete(0, "end")
        self._update_count(loading=True)
        self.status_var.set("loading results…")
        self.more_button.state(["disabled"])

        def add(start):
            if generation != self._populate_gen:
                return
            end = min(start + LIST_INSERT_BATCH, self._shown)
            if end > start:
                self.listbox.insert(
                    "end", *(self._format_list_row(p) for p in self.paths[start:end]))
                if start == 0:
                    self.listbox.activate(0)    # it stands on the last row otherwise
                self._color_rows(start, end)
            if end < self._shown:
                self.after(LIST_INSERT_DELAY_MS, add, end)
            else:
                self._populate_done(matched)

        if self._shown:
            self.after(0, add, 0)
        else:
            self._populate_done(matched)

    def _update_count(self, loading=False):
        matched = getattr(self, "_matched", len(self.paths))
        shown = getattr(self, "_shown", len(self.paths))
        if loading:
            text = f"{matched:,} loading…"
        elif shown < matched:
            text = f"{shown:,} / {matched:,}"
        else:
            text = f"{matched:,}"
        if getattr(self, "_group_members", None) and not loading:
            assets = len(getattr(self, "_group_leads", ()))
            files = getattr(self, "_file_count", 0)
            text = (f"{assets:,} asset{'' if assets == 1 else 's'} · "
                    f"{files:,} file{'' if files == 1 else 's'}")
            if shown < matched and not getattr(self, "_sections", None):
                text = f"{shown:,} / " + text
        if not matched and not loading:
            text = "No matches"
        self.count_label.configure(text=text)
        if shown < matched:
            self.more_button.pack(side="right")
            self.more_button.state(["!disabled"])
        else:
            self.more_button.pack_forget()

    def load_more(self):
        if not self.paths or self._shown >= len(self.paths):
            return
        end = min(len(self.paths), self._shown + PAGE_SIZE)
        start = self._shown
        self._shown = end
        generation = self._populate_gen
        self.more_button.state(["disabled"])

        def add(pos):
            if generation != self._populate_gen:
                return
            stop = min(pos + LIST_INSERT_BATCH, end)
            self.listbox.insert(
                "end", *(self._format_list_row(p) for p in self.paths[pos:stop]))
            self._color_rows(pos, stop)
            if stop < end:
                self.after(LIST_INSERT_DELAY_MS, add, stop)
            else:
                self._update_count()

        self.after(0, add, start)

    def _populate_done(self, matched):
        self.scanning = False
        self._update_count()
        self.status_var.set("ready")
        app_status = getattr(getattr(self, "app", None), "status", None)
        if app_status is not None:
            try:
                if str(app_status.cget("text")).lower().startswith(
                        ("indexing…", "loading ", "reading ", "finishing ")):
                    app_status.configure(text="")
            except (AttributeError, tk.TclError):
                pass
        if self.paths:
            if getattr(self, "_found_nothing", False):
                # Closed sections select nothing: the page went on saying that
                # nothing was found, next to a full list.
                self._found_nothing = False
                self._show_welcome()
                self._set_preview_title("No asset selected")
            # Auto-preview the first asset row. A section header must never be
            # "clicked" implicitly: that toggles it open/closed on its own.
            wanted = self._wanted_row()
            first = wanted if wanted is not None else next(
                (i for i, p in enumerate(self.paths[:self._shown])
                 if not p.startswith(LIST_HEADER_PREFIX)), None)
            if (matched <= PAGE_SIZE or wanted is not None) and first is not None:
                self.listbox.selection_clear(0, "end")
                self.listbox.selection_set(first)
                self.listbox.activate(first)
                self.listbox.see(0 if wanted is None else first)
                if len(self.paths) == 1:
                    self._size_drawer()
                self._on_select()
                self.after(120, self._size_drawer)
            elif matched <= PAGE_SIZE:
                self.listbox.selection_clear(0, "end")
                self.listbox.see(0)
            else:
                # Large result sets should not trigger an implicit archive read
                # or text preview while thousands of rows are being paged in.
                self.listbox.selection_clear(0, "end")
                self._clear_preview_bar()
                self._show_welcome()
                self.current_cfg_path = ""
                self.current_cfg_models = []
                self.current_model_path = ""
                self.current_model_cfg_hint = ""
                self.current_bundle_items = []
                self.current_bundle_detail = ""
                self.current_bundle_total = 0
                self.last_images = []
                try:
                    self.selected_cfg_model.set("")
                except (AttributeError, tk.TclError):
                    pass
                self._set_preview_title("No asset selected")
                self.preview_info.configure(
                    text=(f"{matched:,} matches. Showing the first "
                          f"{self._shown:,}; type more of the name, or select one."))
                self.action_hint.configure(
                    text="Filters narrow the list by folder, file type or archive.")
        else:
            self._clear_preview_bar()
            self._found_nothing = True
            query = elide_middle(self.search_var.get().strip(), 40)
            title = f"Nothing found for “{query}”" if query else "Nothing found"
            named = {name: path for path, name, _section in reversed(self.named_assets())}
            meant = near_names.near(query, named) if query else []
            if meant:
                self._show_message(title, "Did you mean:", choices=[
                    (name, lambda p=named[name], n=name: self.open_asset(p, n))
                    for name in meant])
            elif query and self.ext_var.get().strip():
                self._show_message(
                    title, "Only some file types were searched.",
                    action=("Search all file types", self._search_all_types))
            else:
                self._show_message(
                    title, "Try part of the name, or show all assets again.",
                    action=("Show all assets", self._reset_filters))
            self._set_preview_title("No matching assets")
            self.preview_info.configure(text="")
            self.primary_button.state(["disabled"])     # nothing on show to extract
            self._show_object_bar(False)
        self._show_selected_count()

    def _apply_folder(self):
        folder = self.folder_var.get()
        normalized = folder.strip().replace("\\", "/").strip("/")
        if not normalized or normalized.lower() == ALL_FOLDERS_LABEL.lower():
            self._populate(self.all_rows, len(self.all_rows))
            return
        prefix = normalized.lower() + "/"
        rows = [row for row in self.all_rows
                if row[2].path.lower().startswith(prefix)]
        if not rows:        # a part of a folder's name
            part = normalized.lower()
            rows = [row for row in self.all_rows
                    if part in row[2].path.lower().rpartition("/")[0]]
        self._populate(rows, len(rows))

    # ------------------------------------------------------------ selection & previews
    def _on_click(self, _event=None):
        self.after(1, self._on_select)
        self.after(60, self._close_after_single_pick)

    def _close_after_single_pick(self, deferred=False):
        selected = self.listbox.curselection()
        if not (self.asset_drawer_open and len(selected) == 1):
            return
        # Opening a section header or a variant group is browsing, not a pick:
        # closing the drawer there hid the rows the click just revealed.
        try:
            path = str(self._path_at(selected[0]) or "")
        except (AttributeError, tk.TclError):
            path = ""
        if path.startswith(LIST_HEADER_PREFIX):
            return
        groups = getattr(self, "_group_members", None) or {}
        if len(groups.get(path.lower(), ())) > 1:
            if path.lower() in getattr(self, "_expanded_groups", ()):
                return
            if not deferred:
                # A collapsed group opens on double-click. Closing 60 ms after
                # its first click hid the list before the second click landed,
                # so with Group on the files inside a group were unreachable.
                self.after(GROUP_DOUBLE_CLICK_MS, self._close_after_single_pick, True)
                return
        self.close_asset_drawer()

    def _preview_size(self):
        width = max(400, self.canvas.winfo_width() - 24)
        height = max(400, self.canvas.winfo_height() - 24)
        side = min(900, max(320, min(width, height)))
        return (side, side)

    def _new_preview_trace(self, action, path, token):
        if debug_tools is not None:
            trace_id = debug_tools.new_trace(f"preview-{token}")
        else:
            trace_id = f"{os.getpid()}-{token}-{time.time_ns():x}"
        self._active_preview_trace = trace_id
        if debug_tools is not None and hasattr(debug_tools, "begin_capture"):
            debug_tools.begin_capture(
                path, game=str(getattr(getattr(self, "app", None), "game", "")),
                action=action, trace=trace_id)
        _dbg("trace", "preview action", trace_id=trace_id, action=action, path=path)
        return trace_id

    def _mesh_preview_summary(self, path, model, textures, note=""):
        lines = [
            f"{len(model.triangles):,} triangles · "
            f"{len(textures)} textured materials",
        ]
        if note:
            lines.insert(0, note)
        if (not self.current_cfg_path and not getattr(self, "_standalone_owner_cfg", "")
                and not getattr(model, "material_source", "")):
            lines.append(
                "No .cfg or .prp places this mesh and its own file names no texture that "
                "ships with the game. Any texture shown is matched by name only.")
        counts = self._dep_reports.get((self.current_cfg_path or path).lower())
        if counts is not None:
            instances = counts.get("instances", 0)
            unique = counts.get("unique", 0)
            if counts.get("partial"):
                shown = counts.get("placed", counts.get("instances", 0))
                total = instances or shown
                status = f"PARTIAL {shown}/{total} placed"
                if counts.get("convert_failed"):
                    status += (
                        f" · {counts.get('failed_models', 0)} model conversion failure(s)")
                if counts.get("capped"):
                    status += " · placement cap reached"
                if counts.get("depth_limited"):
                    status += " · child CFG depth limit reached"
                if counts.get("prop_decode_failed"):
                    status += f" · {counts['prop_decode_failed']} prop container(s) not decoded"
            else:
                status = f"Complete package · {instances}/{instances} placed"
            status += (
                f" · deps {instances} parts / {unique} unique"
                f" · {counts.get('missing', 0)} missing"
                f" · {counts.get('unsupported', 0)} unsupported")
            if counts.get("missing_textures", 0):
                status += (f" · {counts['missing_textures']} texture(s) not in the game"
                           " (nothing in their place; see Dependencies)")
            if counts.get("unverified", 0):
                status += f" · {counts['unverified']} unverified fallback(s)"
            lines.append(status)
        material_info = (getattr(model, "material_info", {}) or {}).values()
        preserved_c4b_attributes = sorted({
            attribute
            for info in material_info
            for attribute in info.get("preserved_vertex_color_attributes", ())
        })
        missing_c4b_streams = sorted({
            stream_index
            for info in material_info
            for stream_index in info.get("missing_vertex_color_streams", ())
        })
        for label, warning in self._material_caveats(
                material_info, preserved_c4b_attributes, missing_c4b_streams):
            if len(lines) > 1:
                lines[1] += f" · {label}: {warning}"
            else:
                lines.append(f"{label[:1].upper()}{label[1:]} · {warning}")
        asset_identity = self._asset_guid_summary(self.current_cfg_path or path)
        if asset_identity:
            lines.append(f"Asset identity · {asset_identity}")
        return "\n".join(lines)

    @staticmethod
    def _material_caveats(material_info, preserved_c4b_attributes, missing_c4b_streams):
        """(label, text) caveats for the preview summary: only what really
        changes the look and is not drawn. Known C4b roles and settings that
        need a game scene are notes, not caveats."""
        material_info = list(material_info)
        caveats = []
        if preserved_c4b_attributes:
            roles = Counter(info.get("vertex_data_role", "")
                            for info in material_info
                            if info.get("preserved_vertex_color_attributes"))
            unknown = roles.pop("", 0)
            undrawn = Counter()
            for role in list(roles):
                if "(not drawn)" in role:
                    undrawn[role] += roles.pop(role)
            if roles:
                caveats.append(("note", "C4b vertex data = " + ", ".join(
                    sorted(roles)) + " (data, not colour)"))
            if undrawn:
                caveats.append((
                    "visual caveat",
                    f"C4b vertex data on {sum(undrawn.values())} material(s): "
                    + ", ".join(sorted(undrawn)) + " (kept in the GLB, not drawn)"))
            if unknown:
                caveats.append((
                    "visual caveat",
                    f"C4b vertex data on {unknown} material(s), engine use unknown "
                    "(kept in the GLB, not drawn)"))
        elif missing_c4b_streams:
            caveats.append(("visual warning", "RDM4 omitted source C4b stream(s): "
                            + ", ".join(str(index) for index in missing_c4b_streams)))
        unmapped = sorted({field for info in material_info
                           for field in info.get("uninterpreted_prp_fields", ())})
        if unmapped:
            shown = ", ".join(unmapped[:4]) + (" …" if len(unmapped) > 4 else "")
            caveats.append(("material caveat",
                            f"{len(unmapped)} PRP setting(s) not drawn: {shown}"))
        return caveats

    def _clear_preview_bar(self):
        for child in self.preview_bar.winfo_children():
            child.destroy()
        self._cfg_preview_bar_signature = None
        self._preview_nav_row = None
        self._preview_modes_row = None
        self._cfg_model_combo = None
        self._cfg_model_combo_width = None
        self.preview_bar.grid_remove()

    def _new_preview_bar_rows(self):
        nav_row = ttk.Frame(self.preview_bar, style="Strip.TFrame")
        nav_row.pack(fill="x")
        nav_row.bind("<Configure>", self._fit_cfg_model_combo)
        self._preview_nav_row = nav_row
        self._preview_modes_row = nav_row
        return nav_row

    def _new_preview_modes_row(self):
        if getattr(self, "_preview_nav_row", None) is not None:
            self._preview_modes_row = self._preview_nav_row
            return self._preview_nav_row
        return self._new_preview_bar_rows()

    @staticmethod
    def _preview_combo_columns(row_width, fixed_width, char_width=8):
        available = max(0, row_width - fixed_width - 40)
        return max(8, min(32, available // max(1, char_width)))

    def _fit_cfg_model_combo(self, event=None):
        combo = getattr(self, "_cfg_model_combo", None)
        row = getattr(self, "_preview_nav_row", None)
        if combo is None or row is None:
            return
        width = getattr(event, "width", 0) or row.winfo_width()
        if width <= 1:
            return
        fixed_width = sum(
            child.winfo_reqwidth() + 8
            for child in row.winfo_children() if child is not combo)
        try:
            char_width = int(row.tk.call("font", "measure", "TkDefaultFont", "0"))
        except (tk.TclError, TypeError, ValueError):
            char_width = 8
        columns = self._preview_combo_columns(width, fixed_width, char_width)
        if columns == getattr(self, "_cfg_model_combo_width", None):
            return
        self._cfg_model_combo_width = columns
        try:
            combo.configure(width=columns)
        except tk.TclError:
            pass

    def _show_cfg_bar(self, active="textures"):
        if not self.current_cfg_path:
            self._clear_preview_bar()
            return
        signature = (
            self.current_cfg_path.lower(),
            active,
            tuple(getattr(self, "current_cfg_models", ()) or ()),
            tuple(getattr(self, "last_images", ()) or ()),
            getattr(self, "model_view_mode", "orbit"),
            self.selected_cfg_model.get(),
        )
        expected_rows = 1
        existing_rows = self.preview_bar.winfo_children()
        if (getattr(self, "_cfg_preview_bar_signature", None) == signature
                and len(existing_rows) == expected_rows):
            self._show_preview_bar()
            _dbg("ui", "duplicate cfg preview bar suppressed",
                 trace_id=getattr(self, "_active_preview_trace", ""),
                 cfg=self.current_cfg_path, active=active, rows=expected_rows)
            return
        self._clear_preview_bar()
        self._show_preview_bar()
        nav_row = self._new_preview_bar_rows()

        # Segmented view tabs on ONE clean strip
        tabs_wrap = ttk.Frame(nav_row, style="SegWrap.TFrame", padding=1)
        tabs_wrap.pack(side="left")
        first_tab = True

        def add_tab(label, is_active, cmd):
            nonlocal first_tab
            ttk.Button(
                tabs_wrap, text=label,
                style="SegActive.TButton" if is_active else "Seg.TButton",
                command=cmd,
            ).pack(side="left", padx=(0 if first_tab else 1, 0))
            first_tab = False

        if self.current_cfg_models:
            add_tab("3D", active == "model", self._preview_cfg_model)
        elif self._shows_effects_alone():
            add_tab("3D (effects)", active == "model",
                    lambda: self._preview_cfg_model(mode="orbit"))
        if self.last_images:
            add_tab("Images", active == "textures", self._show_cfg_bundle_view)
        # Opened from the More menu; a tab only while on show.
        if active == "deps":
            add_tab("Dependencies", True, self._files_again)
        elif active == "xml":
            add_tab("Source XML", True, self._preview_cfg_xml)

        if (active == "model" and not self._shows_effects_alone()
                and (self.current_model_path or self.current_cfg_models)):
            self._pack_3d_mode_buttons(nav_row)

        if active == "model" and len(self.current_cfg_models) > 1:
            choices, labels = zip(*self._model_choices())
            if self.selected_cfg_model.get() not in choices:
                self.selected_cfg_model.set(COMPLETE_CFG_TOKEN)
        # Picked in More > Show one model; on the bar only while one is shown.
        if (active == "model" and len(self.current_cfg_models) > 1
                and self.selected_cfg_model.get() != COMPLETE_CFG_TOKEN):
            combo = ttk.Combobox(
                nav_row, state="readonly", width=22, values=labels)
            self._cfg_model_combo = combo
            combo.current(choices.index(self.selected_cfg_model.get()))

            def on_pick(_e):
                sel = combo.current()
                if 0 <= sel < len(choices):
                    self.selected_cfg_model.set(choices[sel])
                    self._preview_cfg_model()

            combo.bind("<<ComboboxSelected>>", on_pick)
            combo.pack(side="left", padx=(6, 6))

        self._fit_cfg_model_combo()
        self._cfg_preview_bar_signature = signature
        _dbg("ui", "cfg preview bar shown",
             trace_id=getattr(self, "_active_preview_trace", ""),
             cfg=self.current_cfg_path, active=active,
             rows=len(self.preview_bar.winfo_children()))

    def _pack_3d_mode_buttons(self, bar):
        """The way back from Blender's still picture to the live view."""
        view_mode = getattr(self, "model_view_mode", "orbit")
        if view_mode != "render" or not self.blender:
            return
        mode_wrap = ttk.Frame(bar, style="SegWrap.TFrame", padding=1)
        mode_wrap.pack(side="right")
        ttk.Button(
            mode_wrap, text="Live 3D",
            style="SegActive.TButton" if (view_mode == "orbit" or not self.blender) else "Seg.TButton",
            command=lambda: self._switch_model_view("orbit"),
        ).pack(side="left")
        self._mode_tooltip(mode_wrap.winfo_children()[-1], "Live 3D view: turn, zoom, play.")
        if self.blender and self.rdm4:
            ttk.Button(
                mode_wrap, text="Still picture",
                style="SegActive.TButton" if view_mode == "render" else "Seg.TButton",
                command=lambda: self._switch_model_view("render"),
            ).pack(side="left", padx=(1, 0))
            self._mode_tooltip(mode_wrap.winfo_children()[-1], "Still picture rendered by Blender.")

    def _show_standalone_model_bar(self):
        self._clear_preview_bar()
        self._show_preview_bar()
        nav_row = self._new_preview_bar_rows()
        owner = self._owner_cfg_for_rdm(self.current_model_path) if self.current_model_path else ""
        self._standalone_owner_cfg = owner or ""
        if owner:
            ttk.Button(
                nav_row,
                text=f"Complete Package ({posixpath.basename(owner)})",
                style="CompactAccent.TButton",
                command=lambda p=owner: self._open_complete_cfg(p),
            ).pack(side="left")
        else:
            alone = ttk.Label(nav_row, text="Single model", style="StripSoft.TLabel")
            alone.pack(side="left", padx=(2, 6))
            self._mode_tooltip(alone, "Not placed by any .cfg. Materials come from its .prp, "
                                      "else from the texture its own file names.")
        self._pack_3d_mode_buttons(nav_row)

    def _switch_model_view(self, mode):
        _dbg("action", "model display mode selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             mode=mode, cfg=self.current_cfg_path, model=self.current_model_path)
        if mode == "orbit" and self._shows_current():
            self.model_view_mode = mode
            return
        self._remember_view()
        self.model_view_mode = mode
        if self.current_cfg_path and self.current_model_path == COMPLETE_CFG_TOKEN:
            self._start_cfg_package_preview(self.current_cfg_path, mode=mode)
        elif self.current_cfg_path and self.current_cfg_models:
            self._preview_cfg_model(mode=mode)
        elif self.current_model_path:
            self._start_model_preview(self.current_model_path, cfg_hint=self.current_model_cfg_hint, mode=mode)

    def _open_complete_cfg(self, cfg_path):
        pair = self.entries.get(cfg_path.lower())
        if not pair:
            return
        self.current_cfg_path = cfg_path
        self.current_cfg_models = [self.current_model_path] if self.current_model_path else []
        self.selected_cfg_model.set(COMPLETE_CFG_TOKEN)
        self._start_cfg_package_preview(cfg_path, mode=getattr(self, "model_view_mode", None))

    def _model_render_size(self):
        cw = max(960, self.canvas.winfo_width() - 24)
        ch = max(720, self.canvas.winfo_height() - 24)
        rw = max(1024, min(1856, (cw + 31) & ~63))
        rh = max(768, min(1344, (ch + 31) & ~63))
        return (rw, rh)

    def _package_start_key(self, cfg_path, mode):
        """What a package build shows. Two starts with the same key are one
        request (a double event); a new detail level, sequence, state or scene
        layout is a new one, however soon it comes."""
        scene = (getattr(self, "_scene", None)
                 if cfg_path.lower() == scene_layout.SCENE_CFG else None)
        return (cfg_path.lower(), mode,
                getattr(self, "_package_lod_choice", None),
                getattr(self, "_sequence_choice", None),
                getattr(self, "_feedback_state_choice", None),
                getattr(self, "_ground_choice", None),
                getattr(self, "_ship_choice", None),
                tuple(scene[1]) if scene else None)

    def _start_cfg_package_preview(self, cfg_path, mode=None):
        now = time.monotonic()
        start_key = self._package_start_key(cfg_path, mode)
        # Only a build that is still current may swallow a repeat start: if
        # another selection bumped preview_token since, that build is being
        # canceled and suppressing this start would leave the preview stuck.
        if (getattr(self, "_pkg_start_key", None) == start_key
                and getattr(self, "_pkg_start_token", None) == self.preview_token
                and now - getattr(self, "_pkg_start_time", 0.0) < 0.6):
            _dbg("package", "duplicate start suppressed",
                 trace_id=getattr(self, "_active_preview_trace", ""),
                 cfg=cfg_path, mode=mode)
            return
        self._pkg_start_key = start_key
        self._pkg_start_time = now
        pair = self.entries.get(cfg_path.lower())
        if not pair and cfg_path.lower() == scene_layout.SCENE_CFG:
            pair = ("scene", scene_layout.SCENE_CFG)
        if not pair:
            return
        archive, entry = pair
        self.current_model_path = COMPLETE_CFG_TOKEN
        self.current_model_cfg_hint = cfg_path
        if mode is None:
            mode = "orbit"
        self.model_view_mode = mode
        self.preview_token += 1
        token = self.preview_token
        trace_id = self._new_preview_trace("complete package", cfg_path, token)
        self._pkg_start_token = token
        _dbg("package", "preview start", trace_id=trace_id,
             cfg=cfg_path, mode=mode, token=token)
        kept = mode == "orbit" and self._keeps_view()
        if not kept and not self._says_loading(cfg_path):
            self._clear_gallery()
        self._show_cfg_bar(active="model")
        self._set_preview_title(self._short_preview_path(cfg_path), cfg_path)
        if mode == "render" and self.blender and self.rdm4:
            self.preview_info.configure(
                text=f"{archive}   |   preparing for Blender…")
            self.status_var.set("Blender is rendering…")
            self._show_message(
                "Blender is rendering the picture…",
                "Live 3D shows it at once and lets you turn it.")
            threading.Thread(
                target=self._load_cfg_package_model,
                args=(token, cfg_path, self._model_render_size(), trace_id),
                daemon=True).start()
        else:
            self.preview_info.configure(
                text=f"{archive}   |   loading…")
            self.status_var.set("loading…")
            if not kept:    # else the open view stays until the new one is ready
                self._show_loading(cfg_path)
            threading.Thread(
                target=self._load_cfg_package_mesh,
                args=(token, cfg_path, trace_id),
                # An open view of it stays; a scene must show what just joined it.
                kwargs={"in_stages": (not kept and self._view_to_restore is None
                                      and cfg_path.lower() != scene_layout.SCENE_CFG)},
                daemon=True).start()

    def _show_load_step(self, step, done=0, total=0):
        """The step on the loading page, once the wait is long enough to ask
        about. A view that stays up until the new one is ready shows none."""
        card = getattr(self, "_message_card", None)
        waiting = getattr(card, "waiting", None)
        if waiting is None or not card.winfo_exists():
            return
        since, bar, label = waiting
        card.step = step, done, total
        early = load_steps.SHOWN_AFTER - (time.monotonic() - since)
        if early > 0:       # a long first step says nothing more by itself
            self.after(int(early * 1000) + 20, self._show_step_of, card, card.step)
            return
        if str(bar.cget("mode")) != "determinate":
            bar.stop()
            bar.configure(mode="determinate", maximum=1.0)
            label.pack(fill="x", pady=(6, 0), before=bar)
        bar.configure(value=load_steps.share(step, done, total))
        label.configure(text=load_steps.words(step, done, total))

    def _show_step_of(self, card, step):
        """Later: *step*, if *card* is still up and has come no further."""
        if card is getattr(self, "_message_card", None) and card.step == step:
            self._show_load_step(*step)

    def _start_model_preview(self, chosen, cfg_hint="", mode=None):
        """Show one model: *chosen* is its path, or the picker's name for one
        of the CFG's entries that share a mesh (model_twins.choice)."""
        model_path, number = model_twins.split_choice(chosen)
        pair = self.entries.get(model_path.lower())
        if not pair:
            return
        archive, entry = pair
        self.current_model_path = chosen
        self.current_model_cfg_hint = cfg_hint
        if mode is None:
            mode = "orbit"
        self.model_view_mode = mode
        self.preview_token += 1
        token = self.preview_token
        trace_id = self._new_preview_trace("model", model_path, token)
        _dbg("package", "preview start", trace_id=trace_id,
             model=model_path, cfg=cfg_hint, mode=mode, token=token)
        kept = mode == "orbit" and self._keeps_view()
        if not kept:
            self._clear_gallery()
        if self.current_cfg_path:
            self._show_cfg_bar(active="model")
            self._set_preview_title(
                f"{self._short_preview_path(self.current_cfg_path)}  →  "
                f"{posixpath.basename(chosen)}",
                f"{self.current_cfg_path}\n{chosen}")
        else:
            self._show_standalone_model_bar()
            self._set_preview_title(self._short_preview_path(model_path), model_path)

        if mode == "render" and self.blender and self.rdm4:
            self.preview_info.configure(
                text=f"{archive}   {core.human(entry.raw_size)}   |   preparing for Blender…")
            self.status_var.set("Blender is rendering…")
            self._show_message(
                "Blender is rendering the picture…",
                "Live 3D shows it at once and lets you turn it.")
            threading.Thread(
                target=self._load_model,
                args=(token, model_path, archive, entry, self._model_render_size(),
                      cfg_hint, trace_id, number),
                daemon=True).start()
        else:
            self.preview_info.configure(
                text=f"{archive}   {core.human(entry.raw_size)}   |   loading…")
            self.status_var.set("loading…")
            if not kept:
                self._show_loading(model_path)
            threading.Thread(
                target=self._load_mesh,
                args=(token, model_path, archive, entry, cfg_hint, trace_id, number),
                daemon=True).start()

    def _show_cfg_bundle_view(self):
        if not self.current_cfg_path:
            return
        _dbg("action", "preview tab selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             tab="textures", cfg=self.current_cfg_path)
        self._picture_home = self._show_cfg_bundle_view
        self._remember_view()
        self.mesh_viewer = None
        self._set_preview_title(
            self._short_preview_path(self.current_cfg_path), self.current_cfg_path)
        self._set_preview_info(self.current_bundle_detail)
        self._set_action_hint("Click a picture to see it in full size")
        self._show_cfg_bar(active="textures")
        if self.current_bundle_items is not None:
            if self.current_bundle_items:
                self._show_images()
            else:
                self._show_message(
                    "This object has no images", "Its .cfg names none that the game holds.")
            return
        if not self.last_images:
            self.current_bundle_items = []
            self._show_message(
                "This object has no images", "Its .cfg names none that the game holds.")
            return
        self.preview_token += 1
        token = self.preview_token
        cfg_root = self.current_cfg_path
        images = list(self.last_images)
        self.status_var.set("loading images…")
        self._show_message("Loading images…", "")
        well_rgb = _hex_to_rgb(self.colors.get("log_bg", LOG_BG))

        def work():
            items = []
            failed = 0
            for candidate in images:
                if token != self.preview_token:
                    return
                pair = self.entries.get(candidate)
                if not pair:
                    continue
                try:
                    cdata = self._read_bytes(pair[0], pair[1])
                    items.append((
                        posixpath.basename(candidate),
                        _decode_thumbnail(cdata, candidate, well_rgb),
                        "", candidate))
                except Exception as exc:  # noqa: BLE001
                    failed += 1
                    _dbg_exception("texture", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                                   cfg=cfg_root, texture=candidate)
            if token == self.preview_token:
                self.queue.put(("cfg_thumbs", token, cfg_root, items, failed))

        threading.Thread(target=work, daemon=True).start()

    def _preview_cfg_model(self, mode=None):
        mode = mode or self.model_view_mode
        model_path = self.selected_cfg_model.get()
        if mode == "orbit" and self._shows_current(model_path):
            return
        _dbg("action", "cfg model selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             cfg=self.current_cfg_path, model=model_path, mode=mode)
        if model_path == COMPLETE_CFG_TOKEN and self.current_cfg_path:
            self._start_cfg_package_preview(self.current_cfg_path, mode=mode)
            return
        self._start_model_preview(model_path, cfg_hint=self.current_cfg_path, mode=mode)

    def _preview_cfg_xml(self):
        if not self.current_cfg_path:
            return
        pair = self.entries.get(self.current_cfg_path.lower())
        if not pair:
            return
        _dbg("action", "preview tab selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             tab="config XML", cfg=self.current_cfg_path)
        archive, entry = pair
        self.preview_token += 1
        token = self.preview_token
        self._remember_view()
        self.mesh_viewer = None
        self._show_cfg_bar(active="xml")
        self._set_preview_title(
            self._short_preview_path(self.current_cfg_path), self.current_cfg_path)
        self._set_preview_info("Loading the .cfg file…")
        self._set_action_hint("The object's .cfg file as the game reads it")
        self._show_message("Loading the .cfg file…", "reading from archive")
        threading.Thread(
            target=self._load_text, args=(token, self.current_cfg_path, archive, entry),
            daemon=True).start()

    def _preview_cfg_deps(self):
        if not self.current_cfg_path:
            return
        _dbg("action", "preview tab selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             tab="dependencies", cfg=self.current_cfg_path,
             deep=self.deep_var.get())
        self.preview_token += 1
        token = self.preview_token
        self._remember_view()
        self.mesh_viewer = None
        self._show_cfg_bar(active="deps")
        self._set_preview_title(
            self._short_preview_path(self.current_cfg_path), self.current_cfg_path)
        self._set_preview_info("Collecting the files it needs…")
        self._set_action_hint("Every file this object needs, and the archive it comes from")
        self._show_message("Collecting the files it needs…", "Models, textures and other objects placed in it")
        deep = self.deep_var.get()
        cfg_root = self.current_cfg_path
        package_report = getattr(self, "_dep_reports", {}).get(cfg_root.lower())
        package_trace = list(getattr(self, "_last_dep_trace", [])) if package_report else []
        package_counts = dict(package_report or {})
        package_components = (
            list(getattr(self, "_last_package_components", []))
            if getattr(self, "_last_package_components_cfg", "") == cfg_root.lower()
            else [])
        archive_order = list(getattr(self, "archive_paths", {}))
        archive_order_index = {name: index + 1 for index, name in enumerate(archive_order)}

        def work():
            try:
                pending = [cfg_root.lower()]
                seen_cfg = set()
                resolved = []
                seen_files = set()
                missing = []
                unverified = []
                ambiguous = []
                unverified_seen = set()
                ambiguous_seen = set()
                while pending:
                    cfg_p = pending.pop()
                    if cfg_p in seen_cfg or cfg_p not in self.entries:
                        continue
                    seen_cfg.add(cfg_p)
                    if cfg_p not in seen_files:
                        seen_files.add(cfg_p)
                        ar, en = self.entries[cfg_p]
                        resolved.append(("cfg", en.path, ar, en.raw_size))
                    text = self._read_entry(cfg_p)
                    for raw, ext in core._blender_refs(text):
                        target = core._resolve_blender_ref(cfg_p, raw)
                        picked, confidence = self._pick_ref(
                            target, ext, with_confidence=True)
                        if not picked:
                            missing.append((raw, target))
                            ambiguous_key = (raw, target, confidence)
                            if confidence and ambiguous_key not in ambiguous_seen:
                                ambiguous_seen.add(ambiguous_key)
                                ambiguous.append((raw, target, confidence))
                            continue
                        unverified_key = (target, picked, confidence)
                        if confidence and unverified_key not in unverified_seen:
                            unverified_seen.add(unverified_key)
                            unverified.append((raw, target, picked, confidence))
                        if ext == "cfg" and deep and picked not in seen_cfg:
                            pending.append(picked)
                        if picked not in seen_files:
                            seen_files.add(picked)
                            ar, en = self.entries[picked]
                            pext = picked.rsplit(".", 1)[-1].lower()
                            kind = ("model" if pext in ("rdm", "fbx") else
                                    ("cfg" if pext in ("cfg", "bfg") else "asset"))
                            resolved.append((kind, en.path, ar, en.raw_size))
                    # Keep adjacent CFG sidecars visible like the extractor's
                    # --deps closure, while leaving them distinct from placements.
                    for suffix in (".ifo", ".fc", ".bfg", ".prp"):
                        companion = cfg_p[:-4] + suffix
                        pair = self.entries.get(companion)
                        if pair and companion not in seen_files:
                            seen_files.add(companion)
                            companion_archive, companion_entry = pair
                            resolved.append((
                                f"sidecar {suffix}", companion_entry.path,
                                companion_archive, companion_entry.raw_size))
                total_bytes = sum(sz for _, _, _, sz in resolved)
                asset_cfg_paths = set(seen_cfg)
                asset_cfg_paths.update(
                    target.lower() for kind, target, _depth, status in package_trace
                    if kind == "cfg" and status == "ok")
                asset_metadata, asset_status, registry_path, registry_archive = (
                    self._asset_guid_metadata_for_cfgs(
                        asset_cfg_paths, trace_id=getattr(self, "_active_preview_trace", ""),
                        cancel_check=lambda: token != self.preview_token))
                lines = [
                    f"Dependency summary for: {cfg_root}",
                    f"Scope: {'full closure (with nested props)' if deep else 'direct cfg references only'}",
                    f"Resolved files: {len(resolved)}   |   Total size: {core.human(total_bytes)}",
                    "",
                    f"Resolved entries ({len(resolved)}):",
                ]
                for kind, fpath, ar, sz in sorted(resolved, key=lambda x: (x[0], x[1].lower())):
                    lines.append(f"[{kind}] {fpath}")
                    lines.append(f"    Archive: {ar}  ·  Size: {core.human(sz)}")
                if missing:
                    lines.append("")
                    lines.append(f"Unresolved / engine-external references ({len(missing)}):")
                    for raw, tgt in missing[:40]:
                        lines.extend([
                            f"  Requested: {raw}",
                            f"  Target:    {tgt}",
                            "  Outcome:   MISSING",
                            "",
                        ])
                if unverified:
                    lines.append("")
                    lines.append(f"Unverified fallback resolutions ({len(unverified)}):")
                    for raw, tgt, picked, confidence in unverified[:40]:
                        lines.extend([
                            f"  Requested: {tgt}",
                            f"  Picked:    {picked}",
                            f"  Confidence: {confidence}",
                            "",
                        ])
                if ambiguous:
                    lines.append("")
                    lines.append(f"Ambiguous fallback not used ({len(ambiguous)}):")
                    for raw, tgt, confidence in ambiguous[:40]:
                        lines.extend([
                            f"  Requested: {tgt}",
                            f"  Source reference: {raw}",
                            f"  Rejected candidate class: {confidence}",
                            "",
                        ])
                if package_counts:
                    lines.extend([
                        "",
                        "Package build status: " +
                        ("PARTIAL" if package_counts.get("partial") else "conversion complete"),
                        (f"Package components: {package_counts.get('placed', 0)}/"
                         f"{package_counts.get('instances', 0)} placements shown · "
                         f"{package_counts.get('converted_unique', package_counts.get('unique', 0))}/"
                         f"{package_counts.get('unique', 0)} unique models converted · "
                         f"{package_counts.get('convert_failed', 0)} failed placements · "
                         f"{package_counts.get('missing', 0)} missing · "
                         f"{package_counts.get('unsupported', 0)} unsupported"
                         f"{' · textures not in the game (nothing in their place): ' + str(package_counts.get('missing_textures')) if package_counts.get('missing_textures') else ''}"
                         f"{' · props not decoded: ' + str(package_counts.get('prop_decode_failed')) if package_counts.get('prop_decode_failed') else ''}"
                         f"{' · placement cap reached' if package_counts.get('capped') else ''}"
                         f"{' · depth-limited CFGs: ' + str(package_counts.get('depth_limited')) if package_counts.get('depth_limited') else ''}"),
                    ])
                component_kinds = {
                    "cfg", "model", "instancing model", "file/prop", "prop mesh",
                    "resolver", "convert", "limit", "prop decode",
                }
                component_rows = [
                    item for item in package_trace
                    if len(item) == 4 and item[0] in component_kinds
                ]
                if component_rows:
                    lines.extend([
                        "",
                        f"Package reference outcomes ({len(component_rows)} rows):",
                    ])
                    for kind, requested, depth, status in component_rows:
                        indent = "  " * max(0, min(int(depth), 8))
                        lines.extend([
                            f"{indent}[{kind}] {requested}",
                            f"{indent}  Outcome: {status}",
                            "",
                        ])
                if package_components:
                    lines.extend([
                        "",
                        (f"Modder component/placement inventory "
                         f"({len(package_components)} rows; repeated placements preserved):"),
                    ])

                    def format_values(values):
                        if values is None:
                            return "(not recorded)"
                        return "(" + ", ".join(f"{float(value):.8g}" for value in values) + ")"

                    for component in package_components:
                        placement = component.get("placement_index")
                        tag = (f"#{int(placement):03d}" if placement is not None
                               else "[reference]")
                        owner_cfg = component.get("source_cfg", "")
                        asset_records = asset_metadata.get(owner_cfg.lower(), [])
                        asset_labels = [
                            self._asset_identity_label(record)
                            for record in asset_records
                        ]
                        asset_label = ("; ".join(asset_labels)
                                       if asset_labels else "no direct asset GUID link")
                        resolved_path = component.get("resolved_path", "")
                        winner = self.entries.get(resolved_path.lower()) if resolved_path else None
                        archive_label = "(not recorded)"
                        if winner:
                            archive = winner[0]
                            order_index = archive_order_index.get(archive)
                            archive_label = (
                                archive
                                + (f"[{order_index}]" if order_index is not None else ""))
                        transform = component.get("local_transform") or {}
                        transform_fields = (
                            f"Position={format_values(transform.get('position'))}",
                            f"RotationXYZW={format_values(transform.get('rotation'))}",
                            f"Scale={format_values(transform.get('scale'))}",
                        )
                        if transform:
                            explicit = []
                            for field_name, present in (
                                    ("Position", transform.get("explicit_position")),
                                    ("Rotation", transform.get("explicit_rotation")),
                                    ("Scale", transform.get("explicit_scale"))):
                                explicit.append(f"{field_name}={'source' if present else 'default'}")
                            transform_fields += (", ".join(explicit),)
                        world_position = component.get("world_position")
                        if world_position is not None:
                            transform_fields += (
                                f"WorldPosition={format_values(world_position)}",)
                        conversion_status = component.get(
                            "conversion_status", "not recorded")
                        resolution_status = component.get(
                            "resolution_status", "unknown")
                        lines.append(
                            f"{tag}  {component.get('kind', 'component')}")
                        lines.append(f"    Resolution status: {resolution_status}")
                        lines.append(f"    Conversion status: {conversion_status}")
                        lines.append(f"    Owner CFG: {owner_cfg or '(not recorded)'}")
                        evidence_cfg = component.get("resolution_evidence_cfg")
                        if evidence_cfg:
                            lines.append(f"    Resolution evidence CFG: {evidence_cfg}")
                        lines.append(f"    Asset identity: {asset_label}")
                        lines.append(
                            f"    Requested path: {component.get('requested_path', '') or '(none)'}")
                        lines.append(
                            f"    Resolved path: {resolved_path or '(none)'}")
                        lines.append(f"    Winning archive: {archive_label}")
                        lines.extend(
                            f"    {field}" for field in transform_fields)
                        source_prop = component.get("source_prop")
                        if source_prop:
                            lines.append(f"    Source PRP: {source_prop}")
                        for material_index, material in enumerate(
                                component.get("prop_materials", ())):
                            material_fields = [f"PRP material {material_index + 1}"]
                            if material.get("prop_type"):
                                material_fields.append(
                                    f"type={material['prop_type']}")
                            if material.get("alpha_mode"):
                                material_fields.append(
                                    f"alpha={material['alpha_mode']}")
                            if material.get("alpha_cutoff") is not None:
                                material_fields.append(
                                    f"alpha cutoff={float(material['alpha_cutoff']):.3f}")
                            if material.get("double_sided") is not None:
                                material_fields.append(
                                    f"double-sided={bool(material['double_sided'])}")
                            if material.get("vertex_format"):
                                material_fields.append(
                                    f"vertex format={material['vertex_format']}")
                            if material.get("color"):
                                material_fields.append(
                                    f"diffuse multiplier={format_values(material['color'])}")
                            lines.append(f"    {' · '.join(material_fields)}")
                            for name, value in material.get("prp_settings", ()):
                                lines.append(f"      PRP {name}: {value}")
                        lines.append("")
                lines.extend([
                    "",
                    *self._asset_guid_text_lines(
                        asset_cfg_paths, asset_metadata, asset_status,
                        registry_path, registry_archive),
                    ])
                info = f"{len(resolved)} resolved files   |   {total_bytes / (1024 * 1024):.2f} MiB"
                if unverified:
                    info += f"   |   {len(unverified)} unverified fallback(s)"
                root_assets = asset_metadata.get(cfg_root.lower(), [])
                if root_assets and root_assets[0].get("guid"):
                    info += f"   |   GUID {root_assets[0]['guid']}"
                self._files_table = {
                    "token": token, "cfg": cfg_root, "text": "\n".join(lines), "info": info,
                    "found": used_files.groups(resolved, missing)}
                self.queue.put(("text", token, cfg_root, "\n".join(lines), info))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception(
                    "deps", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                    cfg=cfg_root, deep=deep, stage="dependency details")
                self.queue.put(("text", token, cfg_root, "", f"dependency scan failed: {exc}"))

        threading.Thread(target=work, daemon=True).start()

    def _show_files(self, path=""):
        """The Dependencies page: the collected files as a table, at *path*."""
        table = self._files_table
        self._clear_gallery()
        self.preview_info.configure(text=table["info"])
        self._set_action_hint("Double-click a file to see it")
        self.preview_scrollbar.grid_remove()
        self.gallery.configure(width=max(200, self.canvas.winfo_width()),
                               height=max(200, self.canvas.winfo_height()))
        self._files_view = view = used_files.FilesView(
            self.gallery, table["found"], self.colors, core.human, self._open_used_file,
            lambda: self._show_text(table["text"], table["info"], path=table["cfg"]),
            lambda paths: self._copy_text("\n".join(paths), "the path" if len(paths) == 1
                                          else f"{len(paths)} paths"))
        view.place(x=0, y=0, relwidth=1.0, relheight=1.0)
        if path:
            view.select(path)

    def _open_used_file(self, path):
        if path.lower().endswith(used_files.PICTURES):
            self._picture_home = self._files_again
            self._inspect_bundle_image(path)
            return
        model = next((held for held in self.current_cfg_models if held.lower() == path.lower()), "")
        if model:                   # as More > Show one model
            self.selected_cfg_model.set(model)
            self._preview_cfg_model()
        else:
            self._find_in_list(path)

    def _files_again(self):
        """Back on the Dependencies page, without collecting everything anew."""
        table = getattr(self, "_files_table", None)
        if table is None or table["cfg"] != self.current_cfg_path:
            self._preview_cfg_deps()
            return
        self.preview_token += 1
        self._show_cfg_bar(active="deps")
        self._set_preview_title(
            self._short_preview_path(self.current_cfg_path), self.current_cfg_path)
        cfg, left = getattr(self, "_picture_left", None) or ("", "")
        self._show_files(left if cfg == self.current_cfg_path else "")

    def _leave_picture(self):
        """From a single picture to the page it was opened from."""
        getattr(self, "_picture_home", self._show_cfg_bundle_view)()

    def _resolve_3d_target(self):
        """Return (is_complete, rdm_path, cfg_path, entry number) preferring full
        .cfg packages; the number is None but for a picked twin (model_twins)."""
        paths = self._selection()
        sel = paths[0] if paths else ""
        if self.current_cfg_path:
            chosen = self.selected_cfg_model.get()
            if (chosen and chosen != COMPLETE_CFG_TOKEN
                    and chosen in self.current_cfg_models):
                rdm, number = model_twins.split_choice(chosen)
                return (False, rdm, self.current_cfg_path, number)
            return (True, "", self.current_cfg_path, None)
        if sel.lower().endswith(".cfg"):
            return (True, "", sel, None)
        rdm = sel if sel.lower().endswith(".rdm") else (
            self.current_model_path if self.current_model_path and self.current_model_path.lower().endswith(".rdm") else "")
        if rdm:
            owner = self._owner_cfg_for_rdm(rdm)
            if owner:
                return (True, "", owner, None)
            return (False, rdm, "", None)
        return (False, "", "", None)

    def export_glb(self):
        if not self.rdm4:
            ask.tell(self, "rdm4 is needed to export", "Locate rdm4-bin.exe on the Tools tab.")
            return
        is_complete, rdm_path, cfg_path, number = self._resolve_3d_target()
        if is_complete:
            default_name = posixpath.basename(cfg_path).rsplit(".", 1)[0] + "_complete.glb"
        elif rdm_path and rdm_path.lower() in self.entries:
            default_name = posixpath.basename(rdm_path).rsplit(".", 1)[0] + ".glb"
        else:
            self.status_var.set("select an object with a 3D model first")
            return
        out_path = filedialog.asksaveasfilename(
            title="Export GLB model", defaultextension=".glb",
            initialfile=default_name,
            filetypes=[("Binary glTF", "*.glb"), ("All files", "*")], parent=self)
        if not out_path:
            return
        trace_id = (debug_tools.new_trace("export")
                    if debug_tools is not None
                    else f"export-{os.getpid()}-{time.time_ns():x}")
        _dbg("action", "GLB export requested", trace_id=trace_id,
             complete=is_complete, cfg=cfg_path, model=rdm_path, output=out_path)
        self.status_var.set(f"exporting {os.path.basename(out_path)}…")

        def work():
            try:
                with tempfile.TemporaryDirectory(prefix="anno-export-glb-") as folder:
                    if is_complete:
                        glb, inst_cnt, _uniq, tex_cnt = self._build_cfg_package_glb(
                            cfg_path, folder, include_props=True, trace_id=trace_id)
                        counts = self._dep_reports.get(cfg_path.lower(), self._last_dep_counts)
                        total_parts = counts.get("instances", inst_cnt)
                        partial = bool(counts.get("partial"))
                        label = "PARTIAL package" if partial else "complete package"
                        msg = (
                            f"Exported {label} ({inst_cnt}/{total_parts} parts placed, "
                            f"{tex_cnt} GLB texture objects) to:\n{out_path}")
                        if partial:
                            msg += (
                                "\n\nSome components were unavailable. Successful geometry "
                                "was kept; open Dependencies to inspect every missing, "
                                "unsupported, or failed component.")
                        else:
                            msg = ""        # the line at the bottom says it
                    else:
                        pair = self.entries[rdm_path.lower()]
                        target, target_archive, target_entry, _data, note, _clip = (
                            self._resolve_preview_rdm(
                                rdm_path, pair[0], pair[1], cfg_path, trace_id))
                        glb, tex_cnt = self._convert_rdm_to_glb(
                            target, target_archive, target_entry, folder,
                            cfg_hint=cfg_path, trace_id=trace_id,
                            **self._lone_mesh_overrides(
                                target, target_archive, target_entry, cfg_path, trace_id,
                                number))
                        msg = (f"Exported {posixpath.basename(target)} "
                               f"({tex_cnt} textures) to:\n{out_path}\n\n{note}"
                               if note else "")
                    shutil.copyfile(glb, out_path)
                _dbg("action", "GLB export complete", trace_id=trace_id,
                     output=out_path, bytes=os.path.getsize(out_path))
                self.queue.put(("export_glb_ok", out_path, msg))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("export", exc, trace_id=trace_id,
                               cfg=cfg_path, model=rdm_path, output=out_path)
                self.queue.put(("export_glb_err", str(exc)))

        threading.Thread(target=work, daemon=True).start()

    def _show_list_menu(self, event):
        idx = self.listbox.nearest(event.y)
        if idx >= 0 and idx not in self.listbox.curselection():
            self.listbox.selection_clear(0, "end")
            self.listbox.selection_set(idx)
            self.listbox.activate(idx)
            if not str(self._path_at(idx) or "").startswith(LIST_HEADER_PREFIX):
                self._on_select()
        current = self.listbox.curselection()
        header_path = self._path_at(current[0]) if len(current) == 1 else ""
        if str(header_path or "").startswith(LIST_HEADER_PREFIX):
            menu = self.list_menu
            menu.delete(0, "end")
            menu.configure(
                bg=self.colors["panel"], fg=self.colors["fg"],
                activebackground=self.colors["accent"],
                activeforeground=self.colors["accent_fg"])
            title = header_path.split(":", 1)[1]
            collapsed = title in getattr(self, "_collapsed_sections", set())
            menu.add_command(
                label=("Expand section" if collapsed else "Collapse section"),
                command=lambda p=header_path: self._toggle_section(p))
            popup_menu.show(menu, event.x_root, event.y_root)
            return
        paths = self._selection()
        if not paths:
            return
        path = paths[0]
        pair = self.entries.get(path.lower())
        menu = self.list_menu
        menu.delete(0, "end")
        menu.configure(
            bg=self.colors["panel"], fg=self.colors["fg"],
            activebackground=self.colors["accent"], activeforeground=self.colors["accent_fg"])
        low = path.lower()
        owner = self._owner_cfg_for_rdm(path) if low.endswith(".rdm") else None
        if owner:
            menu.add_command(
                label=f"Open the whole object ({posixpath.basename(owner)})",
                command=lambda o=owner: self._open_complete_cfg(o))
        menu.add_command(label="Extract the object", command=self.extract_deps)
        menu.add_command(label="Extract only the selected files", command=self.extract_selected)
        if low.endswith((".cfg", ".rdm")):
            menu.add_command(label="Export GLB…", command=self.export_glb)
        menu.add_separator()
        if low.endswith(".cfg"):
            menu.add_command(label=self._favorite_label(path),
                             command=lambda p=path: self.toggle_favorite(p))
        self._add_scene_menu(menu, path if low.endswith(".cfg") else "")
        menu.add_separator()
        menu.add_command(label="Show only this folder",
                         command=lambda f=posixpath.dirname(path): self._filter_to_folder(f))
        menu.add_command(label="Use this folder in the Extract tab", command=self.custom_extraction)
        menu.add_command(label="Copy path", command=lambda p=path: self._copy_text(p, "path"))
        if pair:
            menu.add_command(label=f"Copy archive name ({pair[0]})",
                             command=lambda a=pair[0]: self._copy_text(a, "archive"))
        popup_menu.show(menu, event.x_root, event.y_root)

    def _add_scene_menu(self, menu, cfg):
        """Scenes: several objects shown together. *cfg*: what can be added."""
        scene = getattr(self, "_scene_menu", None)
        if scene is None:
            scene = self._scene_menu = tk.Menu(menu, tearoff=0)
        scene.delete(0, "end")
        if cfg:
            menu.add_command(label="Add to scene", command=lambda: self.add_to_scene(cfg))
        count = len(self._scene_cfgs())
        if count:
            scene.add_command(label="Show", command=self.open_scene)
            scene.add_command(label="Arrange…", command=self.arrange_scene)
            scene.add_command(label="Save…", command=self.save_scene)
        scene.add_command(label="Load…", command=self.load_scene)
        if count:
            scene.add_command(label="Clear", command=self.clear_scene)
        undo = self.scene_undo()
        if undo:
            scene.add_separator()
            scene.add_command(label=f"Undo: {undo}", command=self.undo_scene_change,
                              accelerator="Ctrl+Z")
        self.app.paint_menu(scene)
        menu.add_cascade(label=f"Scene ({count})" if count else "Scene", menu=scene)

    def _copy_text(self, value, label):
        self.clipboard_clear()
        self.clipboard_append(value)
        short = len(value) <= 200 and "\n" not in value
        self.status_var.set(f"Copied {label}: {value}" if short else f"Copied {label}")

    def _filter_to_folder(self, folder):
        if folder and folder in self.folder_box["values"]:
            self.folder_var.set(folder)
            self._apply_folder()
        elif folder:
            self.search_var.set(folder)
            self.folder_var.set("(all folders)")
            self.scan()

    def _picture_kinds(self):
        return picture_grid.kinds(
            [_texture_role(item[3] or item[0]) for item in self.current_bundle_items or ()],
            _ROLE_ORDER)

    def _pictures_shown(self):
        """The object's pictures as the Images view has them: sorted, and only
        of the kind chosen there."""
        items = _by_texture_set(self.current_bundle_items or ())
        role = picture_grid.wanted(getattr(self, "_picture_role", picture_grid.ALL),
                                   self._picture_kinds())
        return [item for item in items if not role or _texture_role(item[3] or item[0]) == role]

    def _show_images(self):
        """The Images view of the object, with its choice of kinds in the bar."""
        self._display_gallery(self._pictures_shown(), total=self.current_bundle_total
                              - (len(self.current_bundle_items) - len(self._pictures_shown())))
        self._gallery_again = self._show_images
        found, row = self._picture_kinds(), getattr(self, "_preview_nav_row", None)
        last = getattr(self, "_kinds_button", None)
        if last is not None and last.winfo_exists():
            last.destroy()
        self._kinds_button = None
        if row is None or not row.winfo_exists() or len(found) < 2 or (
                len(self.current_bundle_items) <= picture_grid.FEW):
            return
        menu = tk.Menu(self, tearoff=0)
        choice = tk.StringVar(self, picture_grid.wanted(
            getattr(self, "_picture_role", picture_grid.ALL), found))

        def choose():
            self._picture_role = choice.get()
            self._picture_left = None
            self._show_images()
        for role in (picture_grid.ALL, *(role for role, _count in found)):
            menu.add_radiobutton(
                label=picture_grid.label(role, found).split(" of ")[0],
                variable=choice, value=role, command=choose)
        self.app.paint_menu(menu)
        self._kinds_button = button = ttk.Menubutton(
            row, text=picture_grid.label(choice.get(), found) + " ▾",
            style="Compact.TButton", menu=menu)
        button.choice = choice
        button.bind("<Destroy>", lambda _event: menu.destroy())
        popup_menu.attach(button)
        ToolTip(button, "Which pictures to show: only the colors, the normal maps and so on.",
                self.colors)
        button.pack(side="left", padx=(8, 0))

    def _pictures_beside(self, path):
        """(the picture before, the one after, "3 of 28") in the order of the
        Images view; None when *path* was not opened from there."""
        if not self.current_cfg_path:
            return None
        paths = [item[3] for item in self._pictures_shown() if item[3]]
        if path not in paths or len(paths) < 2:
            return None
        at = paths.index(path)
        return paths[at - 1], paths[(at + 1) % len(paths)], f"{at + 1} of {len(paths)}"

    def _inspect_bundle_image(self, image_path):
        pair = self.entries.get(image_path.lower())
        if not pair:
            return
        _dbg("action", "bundle texture selected",
             trace_id=getattr(self, "_active_preview_trace", ""),
             cfg=self.current_cfg_path, texture=image_path)
        self._picture_left = self.current_cfg_path, image_path
        archive, entry = pair
        self.preview_token += 1
        token = self.preview_token
        self.mesh_viewer = None
        self._clear_preview_bar()
        self._show_preview_bar()
        if self.current_cfg_path:
            ttk.Button(
                self.preview_bar,
                text=f"← {self._shown_name(self.current_cfg_path)}",
                style="CompactAccent.TButton",
                command=self._leave_picture,
            ).pack(side="left")
        ttk.Button(
            self.preview_bar, text="Find in the list", style="Compact.TButton",
            command=lambda p=image_path: self._find_in_list(p),
        ).pack(side="left", padx=(6, 0))
        self._set_preview_title(self._short_preview_path(image_path), image_path)
        self.preview_info.configure(text=f"{archive}   {core.human(entry.raw_size)}   |   loading…")
        self._show_message("Loading texture…", "reading full resolution from archive")
        threading.Thread(
            target=self._load_image,
            args=(token, image_path, archive, entry, False),
            daemon=True).start()

    def _on_select(self, _event=None):
        selected = self.listbox.curselection()
        self._show_selected_count()
        if not selected:
            try:
                self.primary_button.state(["disabled"])
            except (AttributeError, tk.TclError):
                pass
            return
        try:
            self.primary_button.state(["!disabled"])
        except (AttributeError, tk.TclError):
            pass
        path = self._path_at(selected[0])
        if path.startswith(LIST_HEADER_PREFIX) and len(selected) == 1:
            # A click on a section header opens or closes the section. One
            # click reaches here twice (<<ListboxSelect>> on press, then
            # _on_click on release): toggling on both opened the section and
            # shut it again at once, so some sections seemed not to open.
            # The arrow keys only pass over it; Enter, Left and Right act on it.
            if getattr(self, "_list_by_key", False):
                return
            now = time.monotonic()
            if (path == getattr(self, "_last_header_toggle", None)
                    and now - getattr(self, "_last_header_time", 0.0) < 0.4):
                return
            self._last_header_toggle = path
            self._last_header_time = now
            self._toggle_section(path)
            return
        now = time.monotonic()
        if path == self._last_select_path and now - self._last_select_time < 0.35:
            _dbg("select", "duplicate suppressed", path=path, index=selected[0])
            return
        if (path == self._last_select_path
                and getattr(self, "_select_token", None) == self.preview_token
                and getattr(self, "_failed_preview_token", None) != self.preview_token):
            # A search auto-previews its first row; clicking that row while it
            # loads, or after, converted the same mesh (or whole package) a
            # second time.  A click on a failed preview still retries it.
            _dbg("select", "already showing", path=path, index=selected[0])
            return
        self._last_select_path = path
        self._last_select_time = now
        _dbg("select", "row", path=path, index=selected[0])
        try:
            self._preview_selected_row(path)
        finally:
            # The preview this row started; any later one (a CFG part, Static
            # mode, another row) makes a click on the row preview it again.
            self._select_token = self.preview_token

    def _preview_selected_row(self, path):
        pair = self.entries.get(path.lower())
        if pair is None:
            return
        archive, entry = pair
        suffix = os.path.splitext(path)[1].lower()
        if suffix == ".cfg" and hasattr(self, "_w"):
            self.after(RECENT_AFTER_MS, self._remember_recent, path)
        if hasattr(self, "_w"):
            self.after(VISITED_AFTER_MS, self._visited, path)
        self.current_cfg_path = ""
        self.current_cfg_models = []
        self.current_model_path = ""
        self.current_model_cfg_hint = ""
        self._mesh_note = ""
        self.current_bundle_items = []
        self.last_images = []
        self.mesh_viewer = None
        self._clear_preview_bar()

        try:
            if suffix == ".rdm":
                self.action_hint.configure(
                    text="More > Open in Blender opens it for editing.")
            else:
                self.action_hint.configure(
                    text="")
        except (AttributeError, tk.TclError):
            pass

        if suffix == ".rdm":
            owner = self._owner_cfg_for_rdm(path)
            if owner:
                try:
                    parts = len(self._collect_cfg_package_nodes(owner, include_props=True))
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception("package", exc, action="count owner package parts",
                                   path=path, cfg=owner)
                    parts = 0
                if parts > 1:
                    self._open_complete_cfg(owner)
                    return
            self._start_model_preview(path, cfg_hint=owner)
            return

        self.preview_token += 1
        token = self.preview_token
        self._clear_gallery()
        self._set_preview_title(self._short_preview_path(path), path)
        self.preview_info.configure(
            text=f"{archive}   {core.human(entry.raw_size)}")
        self._show_loading(path)
        if suffix in IMAGE_EXTS:
            self.preview_info.configure(text=f"{archive_line(self, path)}   |   loading…")
            threading.Thread(
                target=self._load_image,
                args=(token, path, archive, entry, True),
                daemon=True).start()
        elif suffix == ".cfg":
            self.status_var.set("loading…")
            threading.Thread(
                target=self._load_cfg,
                args=(token, path, archive, entry, self.deep_var.get()),
                daemon=True).start()
        elif suffix == ".prp":
            self.status_var.set("loading…")
            threading.Thread(
                target=self._load_prop, args=(token, path, archive, entry), daemon=True).start()
        elif suffix in TEXT_EXTS:
            threading.Thread(
                target=self._load_text, args=(token, path, archive, entry), daemon=True).start()
        else:
            threading.Thread(
                target=self._load_binary, args=(token, path, archive, entry), daemon=True).start()

    def _verify_submodel_glb(self, glb, *, rdm_path, cfg_hint, trace_id):
        """Check a converted part (a glb_io.Glb) before the merge."""
        if not glb.binary:
            raise ValueError(f"conversion produced an empty GLB for {rdm_path}")
        if debug_tools is None:
            info = {"ok": True, "bytes": len(glb.binary)}
        else:
            info = debug_tools.verify_glb(glb)
            _dbg("verify", "submodel glb", trace_id=trace_id, cfg=cfg_hint,
                 rdm=rdm_path, **info)
            if not info.get("ok"):
                raise ValueError(f"conversion produced an invalid GLB for {rdm_path}: {info}")
        return info

    def _package_mesh_cache_key(self, cfg_path):
        if not self._asset_cache_fingerprint:
            return None
        if cfg_path.lower() == scene_layout.SCENE_CFG:
            return None   # a scene changes with every add: never cached
        return (self._asset_cache_fingerprint, cfg_path.lower(), "props",
                self._package_lod_for(cfg_path), self._picked_sequence(),
                self._picked_feedback_state(cfg_path), self._picked_ground(cfg_path),
                self._picked_ship(cfg_path))

    def _picked_ground(self, cfg_path: str) -> float:
        """The height the user moved this package's ground to, 0.0 its own."""
        choice = getattr(self, "_ground_choice", None)
        return choice[1] if choice and choice[0] == cfg_path.lower() else 0.0

    def _on_slot(self, cfg_path: str) -> bool:
        """Whether Anno 1800 puts this building on a slot of the island, a river's
        or a mine's: its asset names a Slot/SlotType (terrain_adapt)."""
        if self._game_id() != "1800":
            return False
        index, *_rest = self._asset_guid_index_for_game()
        return any(record.get("slot") for record in _asset_records(index, cfg_path, "1800"))

    def _ground_limits(self, cfg_path: str) -> dict:
        """How far the game lets the ground "rise" above and "fall" below this
        building; a limit it does not have is left out ({} for Anno 1800, whose
        rule is NOT FOUND)."""
        if self._game_id() != ground_limits_117.GAME:
            return {}
        if "_ground_limits_117" not in self.__dict__:
            self._ground_limits_117 = ground_limits_117.limits(
                self._asset_xml_text(ground_limits_117.ASSETS_PATH) or "")
        guids = self._cfg_guids(cfg_path)
        fall = ground_limits_117.deepest(guids, self._ground_limits_117,
                                         self._asset_parents() if guids else {})
        return {"rise": 0.0} if fall is None else {"rise": 0.0, "fall": fall}

    def _package_lod_for(self, cfg_path: str) -> int | None:
        """The LOD level picked for this package in the viewer, or None (best)."""
        # Tests build bare browsers with object.__new__, so read it defensively.
        choice = getattr(self, "_package_lod_choice", None)
        if choice and choice[0] == cfg_path.lower():
            return choice[1]
        return None

    def _lod_variant(self, path: str, level: int | None) -> tuple[str, tuple[int, ...]]:
        """(path at the LOD nearest ``level``, LOD levels that exist for it).

        ``level`` None keeps ``path``. A part without the requested level uses
        its nearest existing one (ties go to the more detailed).
        """
        match = re.search(r"lod([0-4])", path, re.IGNORECASE)
        if not match:
            return path, ()
        head, tail = path[:match.start()], path[match.end():]
        levels = tuple(level_ for level_ in range(5)
                       if f"{head}lod{level_}{tail}".lower() in self.entries)
        if level is None or not levels:
            return path, levels
        chosen = min(levels, key=lambda level_: (abs(level_ - level), level_))
        return f"{head}lod{chosen}{tail}", levels

    def _apply_package_lod(self, instances, level, cfg_path, trace_id=""):
        """Swap every part to the chosen LOD; return (instances, all levels)."""
        levels = set()
        swapped = 0
        result = []
        for rdm_path, owner_cfg, world, diffs, overrides in instances:
            if not rdm_path.startswith("__decal__:"):
                picked, found = self._lod_variant(rdm_path, level)
                levels.update(found)
                if picked != rdm_path:
                    swapped += 1
                    rdm_path = picked
            result.append((rdm_path, owner_cfg, world, diffs, overrides))
        if level is not None:
            _dbg("package", "LOD applied", trace_id=trace_id, cfg=cfg_path,
                 level=level, swapped=swapped, parts=len(instances),
                 levels=sorted(levels))
        return result, tuple(sorted(levels))

    def _picked_sequence(self) -> int | None:
        """The sequence id picked in the viewer for the open asset, else None."""
        return self._sequence_picked_for(getattr(self, "current_cfg_path", "") or "")

    def _sequence_picked_for(self, cfg_path: str) -> int | None:
        choice = getattr(self, "_sequence_choice", None)
        return choice[1] if choice and choice[0] == cfg_path.lower() else None

    def _package_sequence(self, cfg_path, trace_id=""):
        """The sequence an object is told to play: the viewer's pick, else the
        one its own script orders, else the one its asset names
        (Mesh/DefaultSequence), else None for the CFG's own default."""
        picked = self._picked_sequence()
        if picked is None:
            picked = self._scripted_sequence(cfg_path, trace_id)
        return self._asset_default_sequence(cfg_path, trace_id) if picked is None else picked

    def _scripted_sequence(self, cfg_path, trace_id=""):
        """What the .fc beside *cfg_path* orders the building itself to play in
        the feedback state shown (sequence_models.scripted_sequence), or None."""
        document = self._feedback_document(cfg_path, trace_id)
        if document is None or not any(config.main_object for config in document.configs):
            return None
        return sequence_models.scripted_sequence(
            document, self._feedback_state_type(cfg_path, document, cfg_path),
            cfg_text.normalize_cfg(self._read_entry(cfg_path) or ""))

    def _package_state(self, cfg_path, picked):
        """The sequence id *cfg_path* and its child files play
        (sequence_models.package_state; the hand-down is decoded in 1800 only)."""
        if self._game_id() != "1800":
            return picked
        return sequence_models.package_state(
            cfg_text.normalize_cfg(self._read_entry(cfg_path) or ""), picked)

    def _sequence_name_tables(self) -> tuple[dict[int, str], dict[int, str]]:
        """(actions, infos) Lua tables naming sequence ids; empty in 1800."""
        cached = getattr(self, "_sequence_tables", None)
        if cached is not None and cached[0] is self.entries:
            return cached[1]
        tables = []
        for path in (sequence_names.ACTIONS_LUA, sequence_names.INFOS_LUA):
            text = self._read_entry(path) if path in self.entries else ""
            tables.append(sequence_names.parse_lua_table(text or ""))
        self._sequence_tables = (self.entries, tuple(tables))
        return self._sequence_tables[1]

    def _sequence_info(self, cfg_paths: list[str], top_cfg: str) -> dict | None:
        """Sequences the viewer can play: those that move a model in any of
        ``cfg_paths`` or drive its effects, sounds or states (117's Volcano
        erupts without moving a model), with names, plus the top CFG's
        default and the pick. None when there is nothing to choose between."""
        actions, infos = self._sequence_name_tables()
        found = {}
        default_id = None
        for cfg in dict.fromkeys(cfg_paths):
            text = self._read_entry(cfg) or ""
            if "<Sequences>" not in text:
                continue
            count = max(self._cfg_model_count(text), 1)
            animated = {index for index in range(count)
                        if self._cfg_model_animation_entries(text, index)}
            is_top = cfg.lower() == top_cfg.lower()
            if is_top:
                default = cfg_text.playing_sequence(cfg_text.normalize_cfg(text))
                default_id = (default["id"] if default and not default.get("placed_only")
                              else None)
                named = self._scripted_sequence(cfg)
                if named is None:
                    named = self._asset_default_sequence(cfg)
                default_id = default_id if named is None else named
            for sequence in self._cfg_sequences(text):
                if (cfg_text.drives_something(sequence, animated)
                        or (is_top and sequence["id"] == default_id)):
                    if sequence["id"] not in found:
                        sequence = dict(sequence, animation=sequence_names.clip_animation_name(
                            sequence["clips"],
                            lambda index, text=text: self._cfg_model_animation_entries(text, index)),
                            still=self._sequence_is_still(cfg, text, sequence))
                    found.setdefault(sequence["id"], sequence)
        if len(found) < 2:
            return None
        choices = []
        # Anno 1800 names its plain ids in assets.xml, Anno 117 in the Lua tables.
        # The build has read that file; the window does not wait for it here.
        types = (self.__dict__.get("_sequence_ids_by_game", {}).get("1800", {})
                 if self._game_id() == "1800" else {})
        for ident, sequence in sorted(found.items()):
            label = sequence_names.sequence_label(
                sequence_names.sequence_name(ident, actions, infos,
                                             sequence.get("animation", ""), types),
                default=ident == default_id, still=sequence.get("still", False))
            choices.append({"id": ident, "label": label,
                            "length": round(sequence["length"], 3),
                            "looped": sequence["looped"]})
        return {"choices": choices, "default": default_id,
                "current": self._picked_sequence()}

    def _sequence_is_still(self, cfg: str, text: str, sequence: dict) -> bool:
        """True when every clip *sequence* plays loads and none moves a bone.

        A clip that does not resolve or parse counts as moving: the picker only
        says "no motion" when the clip files prove it. Parsed results are cached
        per (cfg, clip reference).
        """
        if clip_moves is None or not sequence["clips"]:
            return False
        cache = self.__dict__.setdefault("_clip_motion_cache", {})
        for clip in sequence["clips"]:
            entries = self._cfg_model_animation_entries(text, clip["model"])
            if not 0 <= clip["animation"] < len(entries):
                return False
            raw = entries[clip["animation"]][1]
            key = (cfg.lower(), raw.lower())
            if key not in cache:
                parsed, _path = self._load_cfg_clip(cfg, raw)
                cache[key] = None if parsed is None else clip_moves(parsed)
            if cache[key] is not False:
                return False
        return True

    def _viewer_sequence_info(self, model, clip) -> dict | None:
        """Sequence choices for an animated preview of the open CFG, or for
        a still one with effects, or None."""
        cfg = getattr(self, "current_cfg_path", "") or ""
        if not cfg or (clip is None and not getattr(model, "anno_particles", None)
                       and self._picked_sequence() is None):
            return None     # a picked one keeps its picker, to choose another
        # A feedback actor plays what its .fc script says, whatever is picked.
        cfgs = [cfg] + [part.get("cfg") for part in getattr(model, "skin_parts", None) or ()
                        if part.get("cfg") and not part.get("steps")]
        try:
            return self._sequence_info(cfgs, cfg)
        except Exception as exc:  # noqa: BLE001 - the picker is optional
            _dbg_exception("anim", exc, action="list sequences", cfg=cfg)
            return None

    def _picked_feedback_state(self, package=""):
        """The state picked in the viewer for *package*, or None."""
        choice = getattr(self, "_feedback_state_choice", None)
        package = package or getattr(self, "current_cfg_path", "") or ""
        return choice[1] if choice and choice[0] == package.lower() else None

    def _feedback_state_type(self, cfg_path="", document=None, package="") -> int:
        """The FeedbackSequenceType *cfg_path* plays inside *package* (the
        open one): the picked one, else the one its asset normally shows by
        the game's own rule (feedback_state_1800, feedback_state_117)."""
        picked = self._picked_feedback_state(package)
        if picked is not None:
            return picked
        if document is None:
            return feedback_actors.WORK
        guids = self._cfg_guids(cfg_path)
        if self._game_id() == feedback_sources_117.GAME:
            numbers = feedback_constants_117.constants()
            if numbers is None:
                return feedback_actors.WORK
            return self._feedback_states().state(
                guids, document.valid_sequence_ids, numbers.accepted_states)
        if not guids:
            return feedback_actors.WORK    # no asset names it: show what it can do
        numbers = feedback_constants_1800.constants()
        return self._feedback_states().state(
            guids, document.valid_sequence_ids, numbers.accepted_states if numbers else 0)

    def _feedback_record(self, package):
        """``(states with loops, state played or None)`` of *package*'s last build."""
        key = (package or "").lower()
        return (set(self.__dict__.get("_feedback_states_seen", {}).get(key) or ()),
                self.__dict__.get("_feedback_states_played", {}).get(key))

    def _set_feedback_record(self, package, seen=(), played=None):
        """Replace *package*'s record: empty when a build starts, a kept
        model's own when that model is shown again."""
        key = (package or "").lower()
        self.__dict__.setdefault("_feedback_states_seen", {})[key] = set(seen)
        states = self.__dict__.setdefault("_feedback_states_played", {})
        states.pop(key, None)
        if played is not None:
            states[key] = played

    def _viewer_feedback_states(self, cfg_path):
        """``{"choices": [names], "current": name}`` for the viewer's State
        picker, or None when the package's feedback has one state or none."""
        seen = (getattr(self, "_feedback_states_seen", None) or {}).get(
            (cfg_path or "").lower()) or set()
        if len(seen) < 2:
            return None
        # A state the package has no loop for plays its Default loop (plan).
        state = self._picked_feedback_state(cfg_path)
        if state is None:
            state = self.__dict__.get("_feedback_states_played", {}).get(
                cfg_path.lower(), feedback_actors.WORK)
        if state not in seen:
            state = feedback_actors.DEFAULT
        return {"choices": [feedback_actors.SEQUENCE_TYPES[key] for key in sorted(seen)],
                "current": feedback_actors.SEQUENCE_TYPES[state]}

    def set_feedback_state(self, name: str) -> None:
        """Viewer State picker: replay the package with the feedback loops of
        game state *name* (Default, Work, LowProductivity, Cheer, ...)."""
        cfg_path = self.current_cfg_path
        if not cfg_path or name not in feedback_actors.SEQUENCE_TYPES:
            return
        self._feedback_state_choice = (cfg_path.lower(),
                                       feedback_actors.SEQUENCE_TYPES.index(name))
        self._remember_view()
        _dbg("action", "feedback state picked", cfg=cfg_path, state=name)
        if self.current_model_path == COMPLETE_CFG_TOKEN:
            self._start_cfg_package_preview(cfg_path)
        elif self.current_model_path:
            self._start_model_preview(self.current_model_path, cfg_hint=cfg_path)

    def set_sequence(self, sequence_id: int | None) -> None:
        """Viewer sequence picker: replay the open asset with ``sequence_id``
        (None = the game's default), keeping the camera."""
        cfg_path = self.current_cfg_path
        if not cfg_path:
            return
        self._sequence_choice = ((cfg_path.lower(), sequence_id)
                                 if sequence_id is not None else None)
        self._remember_view(same_clock=False)
        _dbg("action", "sequence picked", cfg=cfg_path, sequence=sequence_id)
        if self.current_model_path == COMPLETE_CFG_TOKEN:
            self._start_cfg_package_preview(cfg_path)
        elif self.current_model_path:
            self._start_model_preview(self.current_model_path, cfg_hint=cfg_path)

    def _picked_ship(self, cfg_path):
        """The GUID of the ship or skin picked for a 117 hull CFG, or None."""
        choice = getattr(self, "_ship_choice", None)
        return choice[1] if choice and choice[0] == cfg_path.lower() else None

    def _ships_of(self, cfg_path, trace_id=""):
        """``(ship shown, all ships and skins)`` built on the hull *cfg_path*
        (ship_modules_117), ``(None, [])`` for anything else."""
        if self._game_id() != ship_modules_117.GAME:
            return None, []
        index, *_rest = self._asset_guid_index_for_game(trace_id)
        ships = ship_modules_117.ships(_asset_records(index, cfg_path, self._game_id()))
        picked = self._picked_ship(cfg_path)
        return next((ship for ship in ships if ship["guid"] == picked),
                    ships[0] if ships else None), ships

    def _package_ship_pieces(self, cfg_path, trace_id=""):
        """``(pieces, notes)`` of the ship shown for the hull *cfg_path*."""
        try:
            ship, ships = self._ships_of(cfg_path, trace_id)
            if ship is None:
                return [], []
            pieces, notes = ship_modules_117.assemble(
                cfg_path, ship, ships, self._sibling_ifo,
                self._small_game_xml(self._game_id(), ship_placement_117.PROPERTIES_PATH))
        except (OSError, ValueError) as exc:
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path, stage="ship modules")
            return [], [f"ship not assembled: {exc}"]
        _dbg("package", "ship assembled", trace_id=trace_id, cfg=cfg_path, guid=ship["guid"],
             name=ship.get("name"), pieces=len(pieces), left_out=notes)
        return pieces, notes

    def _sibling_ifo(self, cfg_path):
        """The text of the .ifo beside *cfg_path*, "" without one."""
        pair = self.entries.get((posixpath.splitext(cfg_path)[0] + ".ifo").lower())
        return self._expand_anno_xml_closers(ifo_markers.drop_repeated_tags(
            self._read_bytes(*pair).decode("utf-8", "replace"))) if pair else ""

    def _viewer_ship_choices(self, cfg_path):
        """``{"choices": [(label, GUID)], "current": GUID}`` for the viewer's Ship
        picker, or None when the open CFG is not a hull several ships share."""
        ship, ships = self._ships_of(cfg_path or "")
        if len(ships) < 2:
            return None
        return {"choices": [(f"{entry.get('name') or 'Ship'} ({entry['guid']})", entry["guid"])
                            for entry in ships],
                "current": ship["guid"]}

    def set_ship(self, guid: str) -> None:
        """Viewer Ship picker: put the open hull together as another ship or skin."""
        cfg_path = self.current_cfg_path
        if not cfg_path:
            return
        self._ship_choice = (cfg_path.lower(), guid)
        self._remember_view()
        _dbg("action", "ship picked", cfg=cfg_path, guid=guid)
        self._start_cfg_package_preview(cfg_path)

    def set_ground(self, height: float) -> None:
        """Viewer ground control. The open view has moved its parts already
        (live_ground); a package whose people need new paths is put together
        again behind it. Exports and later builds take the height too."""
        cfg_path = self.current_cfg_path
        if not cfg_path:
            return
        self._ground_choice = (cfg_path.lower(), height) if height else None
        ground = getattr(getattr(self.mesh_viewer, "model", None), "ground", None) or {}
        _dbg("action", "ground moved", cfg=cfg_path, height=height,
             rebuild=not ground.get("exact"))
        if not ground.get("exact"):
            self._start_cfg_package_preview(cfg_path)

    def _shown_now(self, model_path=None, path=""):
        """What a 3D view of the current choice shows: (cfg, model path), or
        the file *path* of a view that belongs to neither (a project)."""
        cfg = (self.current_cfg_path or "").lower()
        model = (model_path or self.current_model_path or "").lower()
        return (cfg, model) if cfg or model else (path.lower(), "")

    def _shows_current(self, model_path=None) -> bool:
        """Is a 3D view of the current choice open?"""
        return self._viewer_open() and self._viewer_shows == self._shown_now(model_path)

    def _viewer_open(self) -> bool:
        viewer = getattr(self, "mesh_viewer", None)
        return viewer is not None and bool(viewer.winfo_exists())

    def _keeps_view(self) -> bool:
        """May the open view stay until its successor is ready? Only with the
        memory for both at once."""
        return self._shows_current() and view_state.room_for_another(self.mesh_viewer.model)

    def _remember_view(self, same_clock=True) -> None:
        """Keep what the user set up in the open 3D view for the next one of
        the same asset (view_state). Without an open view, what was kept stays."""
        if self._viewer_open():
            self._view_to_restore = (
                self._viewer_shows, view_state.ViewState.of(self.mesh_viewer), same_clock)

    def set_package_lod(self, level: int | None) -> None:
        """Viewer LOD picker: rebuild the package at ``level`` (None = best),
        keeping the camera where it is."""
        cfg_path = self.current_cfg_path
        if not cfg_path:
            return
        self._package_lod_choice = (cfg_path.lower(), level) if level is not None else None
        self._remember_view()
        _dbg("action", "package LOD picked", cfg=cfg_path, level=level)
        self._start_cfg_package_preview(cfg_path)

    def _package_mesh_cache_get(self, key):
        if key is None:
            return None
        with self._package_mesh_cache_lock:
            cached = self._package_mesh_cache.get(key)
            if cached is None:
                return None
            self._package_mesh_cache.move_to_end(key)
            return cached[0]

    def _package_mesh_cache_put(self, key, model):
        if key is None:
            return
        estimate = len(model.triangles) * 900
        seen_images = set()
        for image in (getattr(model, "embedded_textures", None) or {}).values():
            if id(image) in seen_images:
                continue
            seen_images.add(id(image))
            estimate += (getattr(image, "stored_bytes", None)
                         or image.width * image.height * 4)
        if estimate > PACKAGE_MESH_CACHE_LIMIT:
            _dbg("cache", "package mesh too large for memory cache",
                 triangles=len(model.triangles), estimated_bytes=estimate)
            return
        with self._package_mesh_cache_lock:
            old = self._package_mesh_cache.pop(key, None)
            if old:
                self._package_mesh_cache_bytes -= old[1]
            self._package_mesh_cache[key] = (model, estimate)
            self._package_mesh_cache_bytes += estimate
            while (self._package_mesh_cache_bytes > PACKAGE_MESH_CACHE_LIMIT
                   and self._package_mesh_cache):
                _old_key, (_old_model, old_size) = self._package_mesh_cache.popitem(last=False)
                self._package_mesh_cache_bytes -= old_size
        _dbg("cache", "package mesh cached", cfg=key[1], triangles=len(model.triangles),
             estimated_bytes=estimate, cache_bytes=self._package_mesh_cache_bytes)

    def _load_image(self, token, path, archive, entry, use_best_lod=True):
        try:
            shown = self._best_lod(path) if use_best_lod else path
            if shown.lower() in self.entries:
                archive, entry = self.entries[shown.lower()]
            image = _decode_large(self._read_bytes(archive, entry), shown)
            source = getattr(image, "anno_source", image.size)
            detail = f"source {source[0]}x{source[1]}"
            if shown != path:
                detail += f"   |   showing {posixpath.basename(shown)}"
            self.queue.put(("image", token, path, image, detail))
        except Exception as exc:  # noqa: BLE001
            detail = str(exc)
            _dbg_exception("image", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                           path=path, archive=archive)
            self.queue.put(("image", token, path, None, detail))

    def find_in_text(self):
        """Put the keyboard in the search bar of the text on show, if there is one."""
        files = getattr(self, "_files_view", None)
        if files is not None and files.winfo_exists():
            files.entry.focus_set()
            return True
        bar = getattr(self, "_text_find", None)
        if self._text_preview_widget is None or bar is None or not bar.winfo_exists():
            return False
        bar.focus()
        return True

    def _load_binary(self, token, path, archive, entry):
        try:
            full = self._read_bytes(archive, entry)
            if text_preview.looks_like_text(full):
                # Text under an extension the preview does not list (.rdp,
                # .a7me, .fx, ...): show it as text, not as a hex dump.
                self._queue_text(token, path, full)
                return
            if path.lower().endswith(".wem"):
                try:
                    self.queue.put(("sound", token, path, *self._decoded_sound(path, full)))
                    return
                except Exception as exc:  # noqa: BLE001 - its bytes can still be shown
                    _dbg_exception("sound", exc, path=path)
            data = full[:4096]
            lines = []
            for offset in range(0, len(data), 16):
                chunk = data[offset:offset + 16]
                hexpart = " ".join(f"{byte:02x}" for byte in chunk)
                ascii_part = "".join(chr(byte) if 32 <= byte < 127 else "." for byte in chunk)
                lines.append(f"{offset:08x}  {hexpart:<47}  {ascii_part}")
            self.queue.put(("bytes", token, path, "\n".join(lines),
                            "binary preview (first 4 KiB, hex + ASCII)", len(full)))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("binary", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                           path=path, archive=archive)
            self.queue.put(("text", token, path, "", str(exc)))

    def _decoded_sound(self, path, data):
        """(clip, its facts in words) of a Wwise sound file."""
        import wwise_vorbis
        if self._game_id() == "117":
            import sounds_117 as sounds
        else:
            import sounds_1800 as sounds
        library = sounds.library_for(self)
        info = wwise_vorbis.parse_wem_header(data)
        clip = library.clips.clip(path.lower(), data, path)
        sides = {1: "Mono", 2: "Stereo"}.get(info.channels, f"{info.channels} channels")
        facts = (sound_view.spoken_in(path), sides, f"{info.sample_rate / 1000:g} kHz",
                 info.codec.capitalize())
        return clip, " · ".join(fact for fact in facts if fact)

    def _show_sound(self, path, clip, facts):
        self._show_message(self._short_preview_path(path), "")
        view = sound_view.SoundView(self._message_card, clip, facts, self.colors)
        view.pack(pady=(14, 0))
        view.button.focus_set()
        self.preview_info.configure(text=f"{archive_line(self, path)}   |   {facts}")

    def _show_no_preview(self, path, text, info, size):
        """A file nothing here can show: say so; its bytes are one click away."""
        ext = posixpath.splitext(path)[1].lower()
        self._show_message(
            f"No preview for {ext} files" if ext else "No preview for this file",
            f"{core.human(size)}. Extract saves it as it is.",
            action=("Show its bytes", lambda: self._show_text(text, info, path=path)))
        self.preview_info.configure(text=archive_line(self, path))

    def _queue_text(self, token, path, raw):
        text, note = text_preview.readable(path, raw, TEXT_PREVIEW_LIMIT)
        if xml_indent.needs_indent(text):
            text = xml_indent.indented(text)
        detail = core.human(len(raw)) + (f"   |   {note}" if note else "")
        if note.endswith(f"first {TEXT_PREVIEW_LIMIT:,} bytes"):
            text += (f"\n\n{PREVIEW_CUT} The file has {core.human(len(raw))}; "
                     "extract it to read all of it.")
        self.queue.put(("text", token, path, text, detail))

    def _load_text(self, token, path, archive, entry):
        try:
            self._queue_text(token, path, self._read_bytes(archive, entry))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("text", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                           path=path, archive=archive)
            self.queue.put(("text", token, path, "", str(exc)))

    def _load_prop(self, token, path, archive, entry):
        try:
            data = self._read_bytes(archive, entry)
            text = data[:1_500_000].decode("utf-8", "replace")
            if text.lstrip().startswith("<"):
                if xml_indent.needs_indent(text):
                    text = xml_indent.indented(text)
                self.queue.put((
                    "text", token, path, text,
                    f"{archive}   {core.human(len(data))}"))
                return
            if not self.filedb:
                self.queue.put((
                    "text", token, path, "",
                    "Binary PRP preview needs FileDBReader (Tools or File > Locate FileDBReader)."))
                return
            with tempfile.TemporaryDirectory(prefix="anno-prop-") as folder:
                source = os.path.join(folder, "prop.prp")
                with open(source, "wb") as fh:
                    fh.write(data)
                result = subprocess.run(
                    [self.filedb, "fctohex", "-y", "-f", source],
                    capture_output=True, text=True, errors="replace", timeout=60,
                    creationflags=no_window_flags())
                xml_path = os.path.join(folder, "prop.xml")
                if (result.returncode != 0 or not os.path.isfile(xml_path)
                        or os.path.getsize(xml_path) <= 0):
                    detail = (result.stderr or result.stdout or "").strip()[-300:]
                    raise ValueError(
                        f"FileDBReader fctohex failed (exit {result.returncode}): "
                        f"{detail or 'prop.xml missing or empty'}")
                with open(xml_path, encoding="utf-8", errors="replace") as fh:
                    text = fh.read(1_500_000)
            if xml_indent.needs_indent(text):
                text = xml_indent.indented(text)
            self.queue.put(("text", token, path, text, "prop decoded from FileDB"))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("props", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                           path=path, archive=archive)
            self.queue.put(("text", token, path, "", f"prop preview failed: {exc}"))

    def _day_settings(self):
        """The open game's clock (daytime.settings), or None."""
        self._asset_movement_values("speed")        # reads assets.xml once
        return self.__dict__.get("_day_settings_by_game", {}).get(self._game_id())

    def _ambient_name(self, cfg_path):
        """The ambient *cfg_path* stands in: that of the volcano phase it shows,
        else that of its region (region_ambients). "" when NOT FOUND."""
        game = self._game_id()
        self._asset_movement_values("speed")        # reads assets.xml once
        regions = self.__dict__.get("_region_tables", {}).get(game)
        if regions is None:
            return ""
        guids = self._cfg_guids(cfg_path)
        phases = self._phase_tables[game]
        if phases.volcanoes.intersection(guids):
            playing = phases.playing(self._playing_sequence_name(cfg_path))
            if playing and playing[1].ambient:
                _dbg("lighting", "ambient of the volcano phase", cfg=cfg_path,
                     phase=playing[1].name, ambient=playing[1].ambient)
                return playing[1].ambient
        region, reason = regions.choose(guids, cfg_path)
        name = regions.ambient(region, self._read_entry_bytes)
        _dbg("lighting", "ambient of the region", cfg=cfg_path, region=region or "NOT FOUND",
             reason=reason, ambient=name or "NOT FOUND", level="INFO" if name else "WARN")
        return name

    def _game_lighting(self, asset_path, time=""):
        """The current game's own ambient lighting (117 and 1800 kept apart),
        at one of its times of day (daytime.TIMES) or, without *time*, by day."""
        game = str(getattr(self.app, "game", ""))
        try:
            import game_lighting
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("lighting", exc, action="import game_lighting")
            return None
        try:
            ambient = game_lighting.ambient_path(game, self._ambient_name(asset_path))
        except Exception as exc:  # noqa: BLE001 - an unreadable map must not stop the preview
            _dbg_exception("lighting", exc, action="find the ambient", asset=asset_path)
            ambient = ""
        key = (game, ambient, time)
        cache = self.__dict__.setdefault("_game_lighting_cache", {})
        if key not in cache:
            try:
                at = None
                if time:
                    clock = self._day_settings()
                    if clock is None or time not in clock["times"]:
                        raise LookupError(f"the game's clock has no {time}")
                    at = (time, daytime.light_fraction(clock["times"][time], clock["map"]))
                cache[key] = game_lighting.load(game, self._read_entry, ambient,
                                                self._read_entry_bytes, at)
                if time and cache[key] is not None:
                    cache[key]["day_share"] = daytime.day_share(clock["times"][time], clock["map"])
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("lighting", exc, game=game, asset=asset_path)
                cache[key] = None
        light = cache[key]
        if light is None:
            _dbg("lighting", "game lighting unavailable: studio world used", game=game,
                 ambient=ambient or "NOT FOUND", level="WARN")
            return None
        _dbg("lighting", "game lighting", game=game, ambient=light["path"],
             global_ambient=light.get("global_path", ""),
             sun_dir=[round(v, 3) for v in light["sun_dir"]],
             sun=[round(v, 3) for v in light["sun_col"]],
             sky=[round(v, 3) for v in light["sky"]], ground=[round(v, 3) for v in light["ground"]],
             exposure=light["exposure"], tonemap=("ApproxACES (117)" if game == "117"
                                                   else "gamma + Tone Mapping Lite (1800)"),
             tm_max_linear=light["tm_max_linear"], tm_white=light["tm_white"],
             time=time or light.get("time", ""), sky_source=light.get("sky_source", ""),
             sun_ao=light.get("sun_ao"), notes=light["notes"])
        return light

    # CFG text parsing lives in cfg_text.py; kept as methods for existing callers.
    _cfg_field = staticmethod(cfg_text.cfg_field)
    _model_chunk = staticmethod(cfg_text.model_chunk)
    _material_lod_indices = staticmethod(cfg_text.material_lod_indices)
    _cfg_model_rows = staticmethod(cfg_text.cfg_model_rows)
    _cfg_references_rdm = staticmethod(cfg_text.cfg_references_rdm)
    _material_records = staticmethod(cfg_text.material_records)
    _diffuses_from_cfg = staticmethod(cfg_text.diffuses_from_cfg)
    _normalize_cfg = staticmethod(cfg_text.normalize_cfg)
    _expand_anno_xml_closers = staticmethod(cfg_text.expand_anno_xml_closers)
    _cfg_mentions_rdm = staticmethod(cfg_text.cfg_mentions_rdm)
    _animation_entries = staticmethod(cfg_text.animation_entries)
    _cfg_model_animation_entries = staticmethod(cfg_text.cfg_model_animation_entries)
    _cfg_sequences = staticmethod(cfg_text.cfg_sequences)
    _cfg_model_count = staticmethod(cfg_text.cfg_model_count)
    _cfg_default_plays = staticmethod(cfg_text.cfg_default_plays)
    _cfg_default_animation = staticmethod(cfg_text.cfg_default_animation)
    _IDLE_SEQUENCES = cfg_text.IDLE_SEQUENCES

    def _asset_guid_index_for_game(self, trace_id="", cancel_check=None):
        """Lazily index asset-GUID-to-CFG links using the selected game's schema path."""
        game = str(getattr(getattr(self, "app", None), "game", ""))
        registry_path = ASSET_REGISTRY_PATHS.get(game)
        if not registry_path:
            return {}, "unsupported", "", ""
        source_fingerprint = getattr(self, "_asset_cache_fingerprint", "")
        fingerprint = source_fingerprint or f"{game}:{registry_path}"
        # Tools and audits call this through lightweight browser stubs that
        # were built before these lazily-initialized fields existed (the
        # animation diagnostics hit "'Stub' object has no attribute
        # '_asset_guid_lock'"). Fill in only what is missing.
        lock = getattr(self, "_asset_guid_lock", None)
        if lock is None:
            lock = threading.Lock()
            try:
                self._asset_guid_lock = lock
            except Exception:  # noqa: BLE001 - immutable stub; use the local lock
                pass
        for attr, default in (("_asset_guid_index", None),
                              ("_asset_guid_index_fingerprint", ""),
                              ("_asset_guid_index_status", ""),
                              ("_asset_guid_registry_archive", ""),
                              ("_asset_guid_registry_path", "")):
            if not hasattr(self, attr):
                try:
                    setattr(self, attr, default)
                except Exception:  # noqa: BLE001 - immutable stub
                    pass
        with lock:
            if (self._asset_guid_index is not None
                    and self._asset_guid_index_fingerprint == fingerprint):
                return (self._asset_guid_index, self._asset_guid_index_status,
                        self._asset_guid_registry_path or registry_path,
                        getattr(self, "_asset_guid_registry_archive", ""))
            entries = getattr(self, "entries", None)
            if not isinstance(entries, dict):
                entries = {}
            pair = entries.get(registry_path.lower())
            if not pair:
                self._asset_guid_index = {}
                self._asset_guid_index_fingerprint = fingerprint
                self._asset_guid_index_status = "missing"
                self._asset_guid_registry_archive = ""
                self._asset_guid_registry_path = registry_path
                _dbg("guid", "asset registry not found", trace_id=trace_id,
                     game=game, path=registry_path)
                return {}, "missing", registry_path, ""

            archive, entry = pair
            started = time.perf_counter()
            cache_key = (f"{game}:{registry_path}:{archive}:"
                         f"{getattr(entry, 'raw_size', 0)}:"
                         f"{getattr(entry, 'mtime', 0)}")
            cache_path_fn = getattr(self, "_asset_guid_cache_path", None)
            cache_path = (cache_path_fn(cache_key)
                          if source_fingerprint
                          and getattr(self, "_asset_guid_disk_cache", True)
                          and callable(cache_path_fn)
                          else "")
            if cache_path:
                try:
                    with open(cache_path, "rb") as fh:
                        payload = pickle.load(fh)
                    if (isinstance(payload, dict)
                            and payload.get("key") == cache_key
                            and isinstance(payload.get("index"), dict)):
                        self._asset_guid_index = payload["index"]
                        self._asset_guid_index_fingerprint = fingerprint
                        self._asset_guid_index_status = "ready"
                        self._asset_guid_registry_archive = archive
                        self._asset_guid_registry_path = registry_path
                        _dbg("guid", "asset registry cache hit", trace_id=trace_id,
                             game=game, path=registry_path, archive=archive,
                             entries=len(payload["index"]),
                             ms=round((time.perf_counter() - started) * 1000, 1))
                        return (payload["index"], "ready", registry_path, archive)
                    _dbg("guid", "asset registry cache rejected", trace_id=trace_id,
                         cache=cache_path, reason="key or payload mismatch")
                except FileNotFoundError:
                    _dbg("guid", "asset registry cache miss", trace_id=trace_id,
                         cache=cache_path)
                except (OSError, pickle.UnpicklingError, EOFError, ValueError,
                        AttributeError, TypeError) as exc:
                    _dbg("guid", "asset registry cache rejected", trace_id=trace_id,
                         cache=cache_path, error=f"{type(exc).__name__}: {exc}")
            try:
                data = self._read_bytes(archive, entry)
                index, stats = _asset_guid_index_from_xml(
                    data, self.entries.keys(), cancel_check=cancel_check)
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("guid", exc, trace_id=trace_id, game=game,
                               path=registry_path, archive=archive,
                               stage="asset registry parse")
                return {}, "error", registry_path, archive
            if index is None:
                return {}, "cancelled", registry_path, archive
            if (game != str(getattr(getattr(self, "app", None), "game", ""))
                    or (source_fingerprint and source_fingerprint
                        != getattr(self, "_asset_cache_fingerprint", ""))):
                return {}, "stale", registry_path, archive
            self._asset_guid_index = index
            self._asset_guid_index_fingerprint = fingerprint
            self._asset_guid_index_status = "ready"
            self._asset_guid_registry_archive = archive
            self._asset_guid_registry_path = registry_path
            if cache_path:
                temp = f"{cache_path}.{os.getpid()}.{threading.get_ident()}.tmp"
                try:
                    with open(temp, "wb") as fh:
                        pickle.dump({"key": cache_key, "index": index},
                                    fh, protocol=5)
                    os.replace(temp, cache_path)
                    _trim_archive_index_cache(os.path.dirname(cache_path))
                except OSError:
                    try:
                        os.remove(temp)
                    except OSError:
                        pass
            _dbg("guid", "asset registry indexed", trace_id=trace_id,
                 game=game, path=registry_path, archive=archive,
                 bytes=len(data), assets=stats.get("assets", 0),
                 assets_with_guid=stats.get("assets_with_guid", 0),
                 cfg_links=stats.get("cfg_links", 0), cfg_paths=len(index),
                 ms=round((time.perf_counter() - started) * 1000, 1))
            return index, "ready", registry_path, archive

    def _asset_xml_text(self, path):
        """Whole text of a game XML such as assets.xml, or "".

        _read_entry stops at the 64 MB CFG safety cap, and 1800's assets.xml
        is 289 MB: anything past the cap (DLC06 wildebeest, scholars, ...)
        would be missing.
        """
        return self._asset_xml(path).text

    def _asset_xml(self, path):
        """The asset_entries.Document of a game XML, empty without one: 1800's assets.xml
        is not made a text as a whole."""
        pair = self.entries.get(path.lower())
        try:
            data = self._read_bytes(*pair) if pair else b""
        except Exception as exc:  # noqa: BLE001 - the caller falls back to defaults
            _dbg_exception("archive", exc, path=path, stage="game xml read")
            data = b""
        return asset_entries.Document(data)

    _SEQUENCE_XML = "data/config/export/main/asset/assets.xml"

    def _sequence_id_table(self):
        """assets.xml ``<SequenceIDs>`` (cfg_text.parse_sequence_ids), read once
        per game, in the same pass as the movement table (_assets_xml_pass)."""
        game = self._game_id()
        tables = self.__dict__.setdefault("_sequence_ids_by_game", {})
        if game not in tables:
            self._assets_xml_pass(game, self._SEQUENCE_XML)
        return tables.get(game, {})

    def _assets_xml_pass(self, game, path):
        """Read one game's assets.xml once (289 MB on 1800, ~13 s) and fill
        every table built from it that is still missing: the SequenceIDs
        table and the movement asset split. Each used to read and decode the
        whole file again. One caller reads, the others wait for its tables."""
        with _ASSETS_XML_LOCK:
            self._fill_assets_xml_tables(game, path)

    def _fill_assets_xml_tables(self, game, path):
        fields = self._MOVEMENT_FIELDS.get(game)
        wanted = [("_sequence_ids_by_game", game)] if path == self._SEQUENCE_XML else []
        if fields is not None and fields[0] + "assets.xml" == path:
            wanted.append(("_movement_asset_cache", (game, fields[1])))
        if wanted and all(key in self.__dict__.get(table, {}) for table, key in wanted):
            return
        document = self._asset_xml(path)
        if fields is not None:
            for name in ("properties.xml", "templates.xml"):
                self._small_game_xml(game, fields[0] + name)
        if game == weather_117.GAME:
            self._small_game_xml(game, variant_flags_117.DATASETS)
        if self._game_id() != game:     # those files were looked for in another game
            raise RuntimeError(f"Anno {game} was closed while its assets were read")
        # What only a few assets of Anno 1800 say is looked for in those.
        told = (asset_entries.Excerpt(cfg_text.SEQUENCE_IDS, owner_colour.LIST,
                                      weather_1800.FEATURE, daytime.FEATURE)
                if game == weather_1800.GAME else document)
        if fields is not None and fields[0] + "assets.xml" == path:
            cache = self.__dict__.setdefault("_movement_asset_cache", {})
            if (game, fields[1]) not in cache:
                states = (feedback_state_117.StateTable(feedback_constants_117.constants())
                          if game == feedback_sources_117.GAME
                          else feedback_state_1800.StateTable())
                phases = phase_effects_117.Tables()
                regions = region_ambients.Regions(game)
                nights = night_people.Table(game)
                split = _movement_asset_split(
                    document, fields[1],
                    (states, regions, nights,
                     *((phases,) if game == phase_effects_117.GAME else ()),
                     *((told,) if game == weather_1800.GAME else ())))
                text = told.text
                self.__dict__.setdefault("_phase_tables", {})[game] = phases
                owner_colour.add(game, text)
                if game == weather_1800.GAME:
                    weather_1800.add(text)
                elif game == weather_117.GAME:
                    weather_117.add(self._small_game_xml(game, fields[0] + "properties.xml"))
                    camera_shakes_117.add(
                        text, self._small_game_xml(game, fields[0] + "properties.xml"))
                    self._building_variants = variant_flags_117.Variants(
                        text, self._small_game_xml(game, variant_flags_117.DATASETS))
                self.__dict__.setdefault("_day_settings_by_game", {})[game] = (
                    daytime.settings(text))
                templates = _template_blocks(
                    self._small_game_xml(game, fields[0] + "templates.xml"))
                for table in (states, regions, nights):
                    table.add_templates(
                        templates, self._small_game_xml(game, fields[0] + "properties.xml"))
                self.__dict__.setdefault("_region_tables", {})[game] = regions
                self.__dict__.setdefault("_night_tables", {})[game] = nights
                self.__dict__.setdefault("_feedback_state_tables", {})[game] = states
                cache[(game, fields[1])] = split     # last: it says all are there
        if path == self._SEQUENCE_XML:
            tables = self.__dict__.setdefault("_sequence_ids_by_game", {})
            if game not in tables:
                text = told.text
                tables[game] = cfg_text.parse_sequence_ids(
                    text if cfg_text.SEQUENCE_IDS in text else document.text)
                _dbg("anim", "sequence id table", game=game, names=len(tables[game]))

    _building_variants = variant_flags_117.Variants()

    def _variant_mask(self, cfg):
        """The VisibleFlags bits of the Anno 117 object *cfg* (variant_flags_117)."""
        self._asset_movement_values("speed")        # reads assets.xml once
        return self._building_variants.mask_of(cfg)

    def _feedback_states(self):
        """The StateTable of the open game (feedback_state_1800 or _117)."""
        self._asset_movement_values("speed")
        return self._feedback_state_tables[self._game_id()]

    def _cfg_guids(self, cfg_path, trace_id=""):
        """The GUIDs of the assets that show *cfg_path*, in file order."""
        index, *_rest = self._asset_guid_index_for_game(trace_id)
        return [int(record["guid"]) for record in _asset_records(index, cfg_path, self._game_id())
                if record.get("guid")]

    def _small_game_xml(self, game, path):
        """Text of a small game XML (properties.xml, templates.xml), kept for
        the session: the six movement tables each read both again."""
        cache = self.__dict__.setdefault("_small_xml_cache", {})
        if not cache.get((game, path)):     # "" too: another game may have been open
            cache[(game, path)] = self._asset_xml_text(path)
        return cache[(game, path)]

    def _asset_default_sequence(self, cfg_path, trace_id=""):
        """The sequence id the asset's Mesh/DefaultSequence names for
        *cfg_path* (1800 only), when the CFG has it; else None."""
        if str(getattr(getattr(self, "app", None), "game", "")) != "1800":
            return None
        try:
            index, *_rest = self._asset_guid_index_for_game(trace_id)
            records = (index or {}).get(cfg_path.lower()) or []
            name = next((r.get("default_sequence") for r in records
                         if r.get("default_sequence")), "")
            wanted = cfg_text.sequence_type_id(name, self._sequence_id_table())
            if wanted is None:
                return None
            text = self._read_entry(cfg_path) or ""
            text = text.decode("utf-8", "replace") if isinstance(text, bytes) else text
            if not any(sequence["id"] == wanted
                       for sequence in cfg_text.cfg_sequences(text)):
                _dbg("anim", "asset default sequence not in cfg", cfg=cfg_path,
                     name=name, sequence=wanted)
                return None
            _dbg("anim", "asset default sequence", cfg=cfg_path, name=name,
                 sequence=wanted)
            return wanted
        except Exception as exc:  # noqa: BLE001 - index is optional here
            _dbg("anim", "asset default sequence unavailable", error=str(exc))
            return None

    def _asset_guid_cache_path(self, cache_key):
        folder = _cache_folder()
        if not folder:
            return ""
        digest = hashlib.sha1(cache_key.encode("utf-8", "replace")).hexdigest()
        # v7: records carry "turrets", "default_sequence" and "ship" (with its
        # units and placement rules); ships that inherit their hull are listed too.
        # v8: "icon". v9: "stands". v10: "slot".
        return os.path.join(folder, f"asset-guid-v10-{digest}.pkl")

    def _asset_guid_metadata_for_cfgs(self, cfg_paths, trace_id="", cancel_check=None):
        index, status, registry_path, archive = self._asset_guid_index_for_game(
            trace_id=trace_id, cancel_check=cancel_check)
        if index is None:
            return {}, status, registry_path, archive
        return ({path.lower(): _asset_records(index, path, self._game_id()) for path in cfg_paths},
                status, registry_path, archive)

    def _start_asset_guid_lookup(self, cfg_path, cfg_paths, trace_id=""):
        game = str(getattr(self.app, "game", ""))
        fingerprint = getattr(self, "_asset_cache_fingerprint", "")

        def cancelled():
            return (game != str(getattr(self.app, "game", ""))
                    or (fingerprint and fingerprint != self._asset_cache_fingerprint))

        def work():
            try:
                metadata, status, registry_path, archive = self._asset_guid_metadata_for_cfgs(
                    cfg_paths, trace_id=trace_id, cancel_check=cancelled)
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("guid", exc, trace_id=trace_id, cfg=cfg_path,
                               stage="asset registry lookup")
                metadata, status, registry_path, archive = {}, "error", "", ""
            self.queue.put(("asset_guid_metadata", cfg_path, list(cfg_paths),
                            metadata, status, registry_path, archive))

        threading.Thread(target=work, daemon=True).start()

    @classmethod
    def _asset_guid_text_lines(cls, cfg_paths, metadata, status,
                               registry_path="", archive=""):
        lines = ["Asset registry identity links:"]
        if status != "ready":
            details = {
                "missing": "registry file not present in the selected game's winner view",
                "unsupported": "no verified registry path for this game",
                "error": "registry could not be parsed; see diagnostics",
                "cancelled": "lookup canceled after game/selection change",
                "stale": "lookup result discarded after game/archive change",
            }
            reason = details.get(status, status or "unknown status")
            lines.append(f"  GUID lookup unavailable ({reason}): {registry_path or '(unknown registry path)'}")
            return lines
        lines.append(f"  Source: {registry_path} · winner archive: {archive}")
        for cfg_path in sorted({path.lower() for path in cfg_paths}):
            records = metadata.get(cfg_path, [])
            if not records:
                lines.append(
                    f"  [no direct asset GUID link] {cfg_path} "
                    "(not inferred from filename)")
                continue
            for record in records:
                fields = [f"GUID={record.get('guid') or '(not present)'}"]
                if record.get("name"):
                    fields.append(f"Name={record['name']}")
                if record.get("template"):
                    fields.append(f"Template={record['template']}")
                if record.get("base_guid"):
                    fields.append(f"BaseAssetGUID={record['base_guid']}")
                if record.get("variation") is not None:
                    fields.append(f"Variation={record['variation']}")
                if record.get("line_id"):
                    fields.append(f"LineID={record['line_id']}")
                if record.get("picking_asset"):
                    fields.append(f"PickingAsset={record['picking_asset']}")
                fields.append(f"link={record.get('field') or '(field unknown)'}")
                lines.append(f"  [asset] {cfg_path} · " + " · ".join(fields))
        return lines

    def _asset_guid_summary(self, cfg_path):
        index = getattr(self, "_asset_guid_index", None)
        if index is None:
            return ""
        status = getattr(self, "_asset_guid_index_status", "")
        if status == "missing":
            return "assets.xml missing from winner view"
        if status == "error":
            return "asset GUID lookup failed"
        records = _asset_records(index, cfg_path, self._game_id())
        if not records:
            if status == "ready":
                return "asset registry: no direct GUID link"
            return f"asset GUID lookup: {status or 'unavailable'}"
        if len(records) > 1:
            return f"{len(records)} asset GUID links; see Dependencies"
        record = records[0]
        return self._asset_identity_label(record)

    @staticmethod
    def _asset_identity_label(record):
        values = []
        guid = record.get("guid")
        values.append(f"GUID {guid}" if guid else "GUID not present")
        if record.get("name"):
            values.append(str(record["name"]))
        if record.get("template"):
            values.append(f"Template {record['template']}")
        if record.get("variation") is not None:
            values.append(f"variation {record['variation']}")
        return " · ".join(values)

    ENGINE_TEXTURE_ROOTS = ("data/base/graphics/engine/", "data/graphics/effects/")

    def _engine_texture_key(self, name):
        for root in self.ENGINE_TEXTURE_ROOTS:
            key = root + name
            if key in self.entries:
                return key
        return ""

    def _verified_sibling_cfg_relocation(
            self, cfg_path, requested_path, resolved_path, source_text=""):
        """Verify a relocated 1800 RDM through its same-named sibling CFG."""
        if str(getattr(getattr(self, "app", None), "game", "")) != "1800":
            return ""
        requested = posixpath.normpath(
            requested_path.replace("\\", "/")).lower()
        resolved = posixpath.normpath(
            resolved_path.replace("\\", "/")).lower()
        if not requested.endswith(".rdm") or not resolved.endswith(".rdm"):
            return ""

        mesh_dir = posixpath.dirname(resolved)
        if posixpath.basename(mesh_dir).lower() != "rdm":
            return ""
        sibling_cfg = posixpath.join(
            posixpath.dirname(mesh_dir),
            posixpath.basename(cfg_path.replace("\\", "/")).lower(),
        )
        entries = getattr(self, "entries", {})
        if sibling_cfg not in entries:
            return ""

        source_text = source_text or self._read_entry(cfg_path)
        sibling_text = self._read_entry(sibling_cfg)
        if not source_text or not sibling_text:
            return ""
        source_rows = self._cfg_model_rows(cfg_path, source_text)
        sibling_rows = self._cfg_model_rows(sibling_cfg, sibling_text)
        if not source_rows or len(source_rows) != len(sibling_rows):
            return ""

        source_indices = [
            index for index, (_kind, path, _transform) in enumerate(source_rows)
            if path == requested
        ]
        sibling_indices = [
            index for index, (_kind, path, _transform) in enumerate(sibling_rows)
            if path == resolved
        ]
        if not source_indices or source_indices != sibling_indices:
            return ""
        if any(
                (source_row[0], posixpath.basename(source_row[1]), source_row[2])
                != (sibling_row[0], posixpath.basename(sibling_row[1]),
                    sibling_row[2])
                for source_row, sibling_row in zip(source_rows, sibling_rows)):
            return ""

        return sibling_cfg

    def _engine_cfg_path(self, cfg_path):
        return self.archive.engine_cfg_path(cfg_path)

    def _load_material_texture_png(self, raw, cfg_path):
        """Decode a CFG/PRP normal or metallic texture for GLB binding.

        Decoded PNGs are kept per resolved archive file (a texture shared by
        many CFGs is decoded once), in a size-capped LRU guarded by a lock:
        package conversion calls this from several worker threads.
        """
        lock = self.__dict__.setdefault("_material_texture_lock", threading.Lock())
        with lock:
            refs = self.__dict__.setdefault("_material_texture_png_cache", {})
            by_file = self.__dict__.setdefault(
                "_material_texture_png_by_file", collections.OrderedDict())
            key = (cfg_path.lower(), raw.lower())
            file_key = refs.get(key)
            if file_key == "":
                return b""
            if file_key is not None and file_key in by_file:
                by_file.move_to_end(file_key)
                return by_file[file_key]
        try:
            target = core._resolve_blender_ref(cfg_path, raw)
            ext = target.rsplit(".", 1)[-1] if "." in target else "dds"
            picked = self._pick_ref(target, "dds") or self._pick_ref(target, ext)
            file_key = picked.lower() if picked else ""
            pending = self.__dict__.setdefault("_material_texture_pending", {})
            with lock:
                if len(refs) > 50000:
                    refs.clear()
                refs[key] = file_key
                if file_key and file_key in by_file:
                    by_file.move_to_end(file_key)
                    return by_file[file_key]
                # Package workers start together and share maps: one decodes,
                # the others wait for its PNG (Heavy 06: 27 loads, 12.7 s of
                # decoding in 2.6 s of wall time).
                waiting = pending.get(file_key) if file_key else None
                if file_key and waiting is None:
                    pending[file_key] = threading.Event()
            if waiting is not None:
                waiting.wait(120.0)
                with lock:
                    if file_key in by_file:
                        by_file.move_to_end(file_key)
                        return by_file[file_key]
                return self._decode_material_texture_png(file_key, picked, lock, by_file,
                                                         refs, key, cfg_path, raw)
            try:
                return self._decode_material_texture_png(file_key, picked, lock, by_file,
                                                         refs, key, cfg_path, raw)
            finally:
                with lock:
                    event = pending.pop(file_key, None)
                if event is not None:
                    event.set()
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("materials", exc, action="decode material texture",
                           cfg=cfg_path, texture=raw)
            with lock:
                refs[key] = ""
            return b""

    def _preview_texture(self, key):
        """Archive texture *key* as the shipped DDS, for the viewer to upload
        its compressed blocks and mip chain unchanged; b"" when that texture
        has to be unpacked (no DDS, unreadable, or a format the card does not
        take), which is remembered as well."""
        key = key.lower()
        pair = self.entries.get(key)
        if not pair or not key.endswith(".dds"):
            return b""

        def read():
            try:
                data = bytes(self._read_bytes(*pair))
            except Exception as exc:  # noqa: BLE001 - the PNG loader decides what then
                _dbg_exception("materials", exc, action="read shipped texture", texture=key)
                return b""
            if self._game_id() == vertex_animation_117.GAME and vertex_animation_117.picture(data):
                return data         # where broken pieces fly
            return data if shipped_picture.goes_as_shipped(data) else b""

        return _SHIPPED_TEXTURES.fetch((pair[0], key), read)

    def _load_material_texture(self, raw, cfg_path):
        """A material texture for a preview: the shipped DDS, or the PNG where
        that cannot go to the card. Exports use _load_material_texture_png."""
        try:
            target = core._resolve_blender_ref(cfg_path, raw)
            ext = target.rsplit(".", 1)[-1] if "." in target else "dds"
            picked = self._pick_ref(target, "dds") or self._pick_ref(target, ext)
            shipped = self._preview_texture(picked) if picked else b""
        except Exception as exc:  # noqa: BLE001 - the PNG loader reports the texture
            _dbg_exception("materials", exc, action="read shipped texture",
                           cfg=cfg_path, texture=raw)
            shipped = b""
        return shipped or self._load_material_texture_png(raw, cfg_path)

    def _decode_material_texture_png(self, file_key, picked, lock, by_file, refs, key,
                                     cfg_path, raw):
        """_load_material_texture_png's decode of one archive texture."""
        try:
            pair = self.entries.get(file_key) if file_key else None
            if not pair:
                with lock:
                    refs[key] = ""
                return b""
            data = self._read_bytes(pair[0], pair[1])
            image = decode_image(
                data, (MATERIAL_TEXTURE_MAX_SIDE, MATERIAL_TEXTURE_MAX_SIDE),
                suffix=os.path.splitext(picked)[1], bg_rgb=(0, 0, 0),
                keep_alpha=True, upscale=False)
            png = rust_png.written(image, _source_size_info(data))
            # The glTF normal / ORM / glow builders start from these pixels
            # instead of decoding the PNG again.
            glb_materials.remember_decoded(png, image)
            with lock:
                _remember_texture(by_file, file_key, png)
            return png
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("materials", exc, action="decode material texture",
                           cfg=cfg_path, texture=raw)
            with lock:
                refs[key] = ""
            return b""

    def _resolve_cfg_diffs(self, cfg_key, diffs):
        resolved = []
        for raw in diffs:
            if not raw:
                resolved.append("")
                continue
            target = core._resolve_blender_ref(cfg_key, raw)
            ext = target.rsplit(".", 1)[-1] if "." in target else "tga"
            picked = self._pick_ref(target, ext)
            resolved.append(self._best_lod(picked) if picked else "")
        return resolved

    def _model_diffuses(self, rdm_path, cfg_hint=""):
        """Find cfg material->diffuse paths for this model, in material order."""
        parent = posixpath.dirname(rdm_path)
        root = posixpath.dirname(parent)
        candidates = []
        if cfg_hint:
            candidates.append(cfg_hint.lower())
        folder_cfgs = self._cfgs_under(root)
        folder_cfgs.sort(key=lambda key: ("lod0" not in key, key))
        for k in folder_cfgs:
            if k not in candidates:
                candidates.append(k)

        for cfg_key in candidates:
            text = self._read_entry(cfg_key)
            if not self._cfg_mentions_rdm(cfg_key, text, rdm_path):
                continue
            diffs = self._diffuses_from_cfg(text, rdm_path=rdm_path)
            if diffs:
                return self._resolve_cfg_diffs(cfg_key, diffs)
        mapped = self._diffuses_by_material_name(rdm_path)
        if any(mapped):
            return mapped
        for cfg_key in candidates:
            text = self._read_entry(cfg_key)
            if not self._cfg_mentions_rdm(cfg_key, text, rdm_path):
                continue
            diffs = self._diffuses_from_cfg(text, rdm_path=rdm_path)
            if diffs:
                return self._resolve_cfg_diffs(cfg_key, diffs)
        if mapped:
            # The RDM names its materials but none resolve in its own tree:
            # do not paint an unrelated building's texture onto it.
            return mapped
        images = []
        for key in sorted(self._keys_under(root, ".dds")):
            if "diff" in key or "albedo" in key:
                images.append(self._best_lod(key))
        return images[:8]

    def _material_index(self):
        lock = getattr(self, "_material_index_lock", None)
        if lock is None:
            lock = self.__dict__.setdefault("_material_index_lock", threading.Lock())
        with lock:
            return self._build_material_index()

    def _build_material_index(self):
        if self.material_map is not None:
            return self.material_map
        cache_path = self._material_index_cache_path()
        if cache_path:
            if os.path.isfile(cache_path):
                try:
                    with open(cache_path, encoding="utf-8") as fh:
                        self.material_map = {name: tuple(value)
                                             for name, value in json.load(fh).items()}
                    try:
                        os.utime(cache_path, None)
                    except OSError as exc:
                        _dbg("materials", "could not refresh material-index cache age",
                             cache_path=cache_path, error=str(exc))
                    _dbg("materials", "index cache hit", entries=len(self.material_map))
                    _trim_archive_index_cache(os.path.dirname(cache_path))
                    return self.material_map
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception("materials", exc, action="load material index",
                                   cache_path=cache_path)
        index = {}
        keys = [key for key in self.entries if key.endswith(".cfg")]
        keys.sort(key=lambda key: (0 if key.startswith("data/base/") else 1, key))
        for key in keys:
            text = self._read_entry(key)
            block = re.search(r"<Materials>(.*?)</Materials>", text, re.S | re.I)
            if not block:
                continue
            for item in re.finditer(r"<Config>(.*?)</Config>", block.group(1), re.S | re.I):
                body = item.group(1)
                name = re.search(r"<Name>(.*?)</Name>", body, re.S | re.I)
                diffuse = re.search(
                    r"<c(?:Model|Cloth)Diff(?:use)?Tex>(.*?)</c(?:Model|Cloth)Diff(?:use)?Tex>",
                    body, re.S | re.I)
                if not name or not diffuse:
                    continue
                clean = name.group(1).strip()
                if clean and clean not in index:
                    index[clean] = (key, diffuse.group(1).strip())
        self.material_map = index
        _dbg("materials", "index built", entries=len(index), cached=bool(cache_path))
        if cache_path:
            temp = f"{cache_path}.{os.getpid()}.{threading.get_ident()}.tmp"
            try:
                with open(temp, "w", encoding="utf-8") as fh:
                    json.dump({name: list(value) for name, value in index.items()}, fh)
                os.replace(temp, cache_path)
                _trim_archive_index_cache(os.path.dirname(cache_path))
            except OSError as exc:
                _dbg("materials", "material index cache save failed",
                     cache_path=cache_path, error=str(exc))
                try:
                    os.remove(temp)
                except FileNotFoundError:
                    pass
                except OSError as cleanup_exc:
                    _dbg("materials", "could not remove partial material-index cache",
                         temp_path=temp, error=str(cleanup_exc))
        return index

    def _material_index_cache_path(self):
        folder = _cache_folder()
        if not folder or not self._asset_cache_fingerprint:
            return ""
        return os.path.join(
            folder, f"material-index-v2-{self._asset_cache_fingerprint}.json")

    _rdm_material_names = staticmethod(glb_materials.rdm_material_names)

    def _local_material_diffuses(self, rdm_path, names):
        """Match RDM material names to diffuse maps in the model's own asset tree."""
        root = posixpath.dirname(
            posixpath.dirname(rdm_path.replace("\\", "/").lower()))
        candidates = [
            key for key in self._keys_under(root, ".dds")
            if "diff" in key or "albedo" in key
        ]
        resolved = []
        for name in names:
            token = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
            best = None
            if token:
                token_parts = set(token.split("_"))
                for key in candidates:
                    stem = posixpath.basename(key.lower()).rsplit(".", 1)[0]
                    if token in stem:
                        score = 100
                    elif token_parts and token_parts <= set(stem.split("_")):
                        score = 60
                    else:
                        continue
                    rank = (score, -len(stem), key)
                    if best is None or rank > best[0]:
                        best = (rank, key)
            if best is None:
                best = self._numbered_material_diffuse(token, candidates)
            resolved.append(best[1] if best else "")
        return resolved

    @staticmethod
    def _numbered_material_diffuse(token, candidates):
        """A weaker match for a max-style copy name: ``Roof3`` / ``Wood2``
        against ``maps/roof_diff_0.dds``.  The unused 117 aurochs ranch
        module drew all white because only the exact token was tried."""
        plain = re.sub(r"_?\d+$", "", token)
        if plain == token or len(plain) < 3:
            return None
        parts = set(plain.split("_"))
        best = None
        for key in candidates:
            stem = posixpath.basename(key.lower()).rsplit(".", 1)[0]
            if not parts <= set(stem.split("_")):
                continue
            rank = (40, -len(stem), key)
            if best is None or rank > best[0]:
                best = (rank, key)
        return best

    def _diffuses_by_material_name(self, rdm_path):
        """Diffuse paths aligned to the RDM material slots (empty = unresolved)."""
        pair = self.entries.get(rdm_path.lower())
        if not pair:
            return []
        data = self._read_bytes(pair[0], pair[1])
        names = self._rdm_material_names(data)
        if not names:
            return []
        return self._local_material_diffuses(rdm_path, names)

    def _rdm_env(self, temp_dir=""):
        env = os.environ.copy()
        if temp_dir:
            # rdm4's DDS converter writes into env::temp_dir(); parallel
            # conversions must not share it or they overwrite each other.
            env["TMP"] = temp_dir
            env["TEMP"] = temp_dir
            env["TMPDIR"] = temp_dir
        extra_dirs = []
        if self.texconv:
            extra_dirs.append(os.path.dirname(self.texconv))
        tools_dir = os.path.join(ROOT, "tools")
        tool_dirs = [os.path.join(tools_dir, "bin"), tools_dir]
        if os.path.isdir(tools_dir):
            extra_dirs.extend(folder for folder in tool_dirs if os.path.isdir(folder))
        if extra_dirs:
            env["PATH"] = os.pathsep.join(extra_dirs) + os.pathsep + env.get("PATH", "")
        return env

    def _material_records_for(self, cfg_path, rdm_path, trace_id=""):
        # Load the shipped 117 material declaration schema (.fxm) before CFG
        # material records are interpreted; it is cached on the archive.
        archive = self.__dict__.get("_archive")
        if archive is not None and hasattr(archive, "material_schema"):
            archive.material_schema(
                getattr(getattr(self, "app", None), "install_path", "") or None)
        leaf = posixpath.basename(rdm_path).lower()
        leaf_stem = leaf.rsplit(".", 1)[0]
        leaf_nolod = re.sub(r"_lod\d+$", "", leaf_stem)
        text = self._read_entry(cfg_path) if cfg_path else ""
        if text:
            low_text = text.lower()
            if leaf and any(candidate in low_text for candidate in (
                    leaf, leaf_stem + ".fbx", leaf_nolod + ".fbx",
                    leaf_nolod + ".rdm", leaf_nolod + "_lod0")):
                _game = str(getattr(getattr(self, "app", None), "game", "") or "")
                _root = (getattr(getattr(self, "app", None), "install_path", "")
                         or None)
                records = cfg_text.material_records(
                    text, rdm_path,
                    schema=self.archive.material_schema(_root),
                    game=_game, install_root=_root)
                if records:
                    for record in records:
                        record["material_source_cfg"] = cfg_path
                    return records
            else:
                _dbg("materials", "RDM and FBX stem absent from owner cfg",
                     trace_id=trace_id, rdm=rdm_path, cfg=cfg_path, leaf=leaf)

        mesh_dir = posixpath.dirname(rdm_path.replace("\\", "/"))
        cfg_dir = (posixpath.dirname(mesh_dir)
                   if posixpath.basename(mesh_dir).lower() == "rdm"
                   else mesh_dir)
        candidates = sorted(key for key in self._keys_under(cfg_dir, ".cfg")
                            if posixpath.dirname(key) == cfg_dir)
        exact_matches = []
        for candidate in candidates:
            candidate_text = self._read_entry(candidate)
            if not candidate_text or not self._cfg_references_rdm(
                    candidate, candidate_text, rdm_path):
                continue
            _game = str(getattr(getattr(self, "app", None), "game", "") or "")
            _root = (getattr(getattr(self, "app", None), "install_path", "")
                     or None)
            records = cfg_text.material_records(
                candidate_text, rdm_path,
                schema=self.archive.material_schema(_root),
                game=_game, install_root=_root)
            if records:
                exact_matches.append((candidate, records))

        if len(exact_matches) == 1:
            source_cfg, records = exact_matches[0]
            for record in records:
                record["material_source"] = "CFG"
                record["material_source_cfg"] = source_cfg
            _dbg("materials", "exact sibling CFG material records resolved",
                 trace_id=trace_id, rdm=rdm_path, owner_cfg=cfg_path,
                 material_cfg=source_cfg, records=len(records))
            return records
        if len(exact_matches) > 1:
            _dbg("materials", "ambiguous exact sibling CFG material records",
                 trace_id=trace_id, rdm=rdm_path, owner_cfg=cfg_path,
                 candidates=[candidate for candidate, _records in exact_matches])
            return []

        _dbg("materials", "no cfg material records matched",
             trace_id=trace_id, rdm=rdm_path, cfg=cfg_path)
        return []

    _patch_glb_materials = staticmethod(glb_materials.patch_glb_materials)

    def _converted_material_records(self, model_path, cfg_hint, material_overrides,
                                    trace_id):
        """The CFG material records a converted part's materials are patched from."""
        if material_overrides:
            records = [dict(items) for items in material_overrides]
        elif cfg_hint:
            records = self._material_records_for(cfg_hint, model_path, trace_id=trace_id)
        else:
            return []
        def is_shipped(record):
            return any(self._resolve_cfg_diffs(
                record.get("material_source_cfg") or cfg_hint, [record["diffuse"]]))
        for rule in (null_texture_117, null_texture_1800):
            rule.mark(self._game_id(), records, is_shipped)
        return records

    def _twin_materials(self, rdm_path, cfg_path, own):
        """``(diffuses, records)`` of the one entry *own* (model_twins) names."""
        root = getattr(getattr(self, "app", None), "install_path", "") or None
        records = cfg_text.material_records(
            self._read_entry(cfg_path) or "", rdm_path,
            schema=self.archive.material_schema(root), game=self._game_id(),
            install_root=root, chunk=own.block)
        for record in records:
            record["material_source_cfg"] = cfg_path
        diffuses = ["" if record["enabled"] == "0" else record["diffuse"]
                    for record in records]
        return self._resolve_cfg_diffs(cfg_path, diffuses), records

    def _patch_converted_glb(self, glb_path, rdm_data, model_path, cfg_hint,
                             material_overrides, trace_id):
        from rdm_glb_colors import (
            add_rdm_c4b_channels_to_glb,
        )

        records = self._converted_material_records(
            model_path, cfg_hint, material_overrides, trace_id)
        try:
            from rdm_multimesh import meta_count as rdm_meta_count
            if rdm_meta_count(rdm_data) > 1:
                # Multi-Meta RDMs were split; each piece got its C4b
                # streams before the merge (see _c4b_piece_hook).
                preserved_color_attributes = ()
            else:
                preserved_color_attributes = add_rdm_c4b_channels_to_glb(
                    glb_path, rdm_data)
        except (OSError, ValueError, struct.error) as exc:
            preserved_color_attributes = ()
            _dbg_exception(
                "rdm4", exc, trace_id=trace_id, path=model_path, cfg=cfg_hint,
                stage="preserve source C4b vertex data")
        if preserved_color_attributes:
            _dbg("rdm4", "source C4b streams preserved as custom GLB attributes",
                 trace_id=trace_id, path=model_path, cfg=cfg_hint,
                 attributes=preserved_color_attributes,
                 render_mapping="not inferred")

        self._patch_glb_materials(
            glb_path, records, model_path=model_path, cfg_path=cfg_hint,
            trace_id=trace_id,
            mirror_x=package_glb.uses_anno_1800_mesh_mirror(
                getattr(getattr(self, "app", None), "game", "")),
            texture_loader=self._load_material_texture_png,
            game=str(getattr(getattr(self, "app", None), "game", "")),
            install_root=(getattr(getattr(self, "app", None), "install_path", "")
                          or None))
        return records

    def _diffuse_png(self, key):
        """Full-size PNG of the archive texture *key* for a part's base colour
        (rdm4 embedded the same), decoded in memory and shared by every part
        of a package; b"" when it does not decode."""
        archive, entry = self.entries[key]

        def decode():
            try:
                image, _width, _height = _open_image(
                    self._read_bytes(archive, entry), "", os.path.splitext(key)[1] or ".dds")
                image = image.convert("RGBA" if "A" in image.getbands() else "RGB")
                return rust_png.written(image)
            except Exception as exc:  # noqa: BLE001 - the slot falls back untextured
                _dbg_exception("materials", exc, action="decode diffuse texture", texture=key)
                return b""

        return _DIFFUSE_PNGS.fetch((archive, key), decode)

    def _part_glb(self, path, data, rdm, pngs, skinned, cfg_hint, material_overrides,
                  trace_id, for_preview=False):
        """``(glb_io.Glb, material records)`` of a parsed RDM with its base
        colour pictures, materials patched from the CFG, as the rdm4 path did.

        *for_preview*: textures stay the DDS the game ships, which only this
        app's viewer reads; exports get PNG copies.
        """
        records = self._converted_material_records(
            path, cfg_hint, material_overrides, trace_id)
        game = str(getattr(getattr(self, "app", None), "game", ""))
        if for_preview and any(vertex_animation_117.drawn(game, rec) for rec in records):
            rdm = rdm_mesh.parse(data, pieces=True, tangents=False)
        doc, binary = rdm_glb.build(
            data, pngs, skinned=skinned and rdm.skeleton is not None, rdm=rdm)
        doc, binary = glb_materials.patch_glb_document(
            doc, binary, records, model_path=path, cfg_path=cfg_hint,
            trace_id=trace_id, mirror_x=package_glb.uses_anno_1800_mesh_mirror(game),
            texture_loader=(self._load_material_texture if for_preview
                            else self._load_material_texture_png),
            game=game, standard_maps=not for_preview)
        return glb_pieces.made(doc, binary), records

    def _convert_rdm_in_memory(self, path, archive, entry, cfg_hint="",
                               diffuse_override=None, material_overrides=(), trace_id="",
                               skinned=False, for_preview=False):
        """Convert one RDM to a part GLB in memory: ``(glb_io.Glb, source
        texture slots)``. The viewer's path (docs/shared/rules/AGENT_PRINCIPLES.md 2.7):
        rdm_glb lays the GLB out as rdm4 does, nothing touches the disk.
        ``skinned`` keeps the skeleton; a mesh without one converts static."""
        started = time.perf_counter()
        data = self._read_bytes(archive, entry)
        rdm = rdm_mesh.parse(data, tangents=not for_preview)
        diffs = (list(diffuse_override) if diffuse_override is not None
                 else self._model_diffuses(path, cfg_hint=cfg_hint))
        slots = min(len(diffs), rdm_glb.material_slots(rdm))
        default_key = self._engine_texture_key("default_model_diffuse_0.dds")
        keys, substituted = [], 0
        for image_path in diffs[:slots]:
            key = image_path.lower() if image_path else ""
            if key not in self.entries:
                # Slots bind by position: a skipped one would shift every later texture.
                substituted += 1
                key = default_key
            if not key:
                _dbg("convert", "engine default texture missing; converting untextured",
                     trace_id=trace_id, path=path)
                keys = []
                break
            keys.append(key)
        pngs = [(for_preview and self._preview_texture(key)) or self._diffuse_png(key)
                for key in keys]
        if any(not png for png in pngs):
            # rdm4 dropped every texture when one failed (geometry-only retry).
            _dbg("convert", "a diffuse did not decode; converting untextured",
                 trace_id=trace_id, path=path,
                 failed=[key for key, png in zip(keys, pngs) if not png])
            pngs = []
        if substituted:
            _dbg("convert", "texture slots defaulted", trace_id=trace_id,
                 path=path, slots=len(pngs), substituted=substituted)
        glb, records = self._part_glb(
            path, data, rdm, pngs, skinned, cfg_hint, material_overrides, trace_id,
            for_preview=for_preview)
        _dbg("convert", "in-memory convert done", trace_id=trace_id, path=path,
             ms=round((time.perf_counter() - started) * 1000, 1), glb_bytes=len(glb.binary),
             meshes=len(rdm.meshes), source_texture_slots=len(pngs),
             skinned=skinned and rdm.skeleton is not None,
             shaders=[rec.get("shader") for rec in records][:8],
             cutout=sum(1 for rec in records if rec.get("cutout")))
        return glb, len(pngs)

    def _convert_rdm_to_glb(self, path, archive, entry, folder, cfg_hint="",
                            diffuse_override=None, material_overrides=(), trace_id="",
                            cancel_check=None, skinned=False):
        """Convert one RDM to a GLB. ``skinned`` keeps its skeleton (``-s``)
        so a package part can play its own clip; rdm4 refuses some rigs, and
        then the part converts static."""
        started = time.perf_counter()
        data = self._read_bytes(archive, entry)
        source = os.path.join(folder, "model.rdm")
        glb = os.path.join(folder, "model.glb")
        with open(source, "wb") as fh:
            fh.write(data)
        diffs = (list(diffuse_override) if diffuse_override is not None
                 else self._model_diffuses(path, cfg_hint=cfg_hint))
        texture_files = []
        substituted = 0
        default_key = self._engine_texture_key("default_model_diffuse_0.dds")
        for image_path in diffs:
            key = image_path.lower() if image_path else ""
            if key not in self.entries:
                # rdm4 binds -t files by position: a skipped slot would shift every later texture
                substituted += 1
                key = default_key
            if not key:
                _dbg("rdm4", "engine default texture missing; converting untextured",
                     trace_id=trace_id, path=path)
                texture_files = []
                break
            image_archive, image_entry = self.entries[key]
            image_bytes = self._read_bytes(image_archive, image_entry)
            image_file = os.path.join(
                folder, f"tex{len(texture_files)}" + (os.path.splitext(key)[1] or ".dds"))
            with open(image_file, "wb") as fh:
                fh.write(image_bytes)
            texture_files.append(image_file)
        if substituted:
            _dbg("rdm4", "texture slots defaulted", trace_id=trace_id,
                 path=path, slots=len(texture_files),
                 substituted=substituted)
        command = [self.rdm4, "-i", source, "-o", glb, "--force"]
        for tex in texture_files:
            command += ["-t", tex]
        if skinned:
            command.append("-s")
        _dbg("rdm4", "convert start", path=path, bytes=len(data),
             trace_id=trace_id, source_texture_slots=len(texture_files), cfg=cfg_hint,
             tool=self.rdm4, args=command[1:], cwd=folder, timeout_s=90)
        try:
            def run_one(cmd):
                return run_cancellable(
                    cmd, cancel_check=cancel_check, timeout=90, cwd=folder,
                    env=self._rdm_env(folder), creationflags=no_window_flags())

            # Shared textures are encoded by rdm4 once, then reused.
            converted, _pieces = run_rdm4_pieces(
                command, lambda cmd: rdm4_textures.run_with_cached_textures(
                    cmd, run_one, log=lambda tag, msg, **f: _dbg(tag, msg, trace_id=trace_id,
                                                                   path=path, **f)),
                piece_hook=_c4b_piece_hook)
            if _pieces > 1:
                _dbg("rdm4", "multi-mesh rdm split and merged", trace_id=trace_id,
                     path=path, meshes=_pieces,
                     glb_bytes=os.path.getsize(glb) if os.path.isfile(glb) else 0)
        except ConversionCanceled:
            _dbg("rdm4", "convert canceled", trace_id=trace_id, path=path)
            raise
        except Exception as exc:  # noqa: BLE001
            _dbg_exception(
                "rdm4", exc, trace_id=trace_id, path=path, cfg=cfg_hint,
                tool=self.rdm4, args=command[1:], cwd=folder, timeout_s=90,
                expected_output=glb, stage="converter subprocess")
            raise
        if not os.path.isfile(glb) and skinned:
            _dbg("rdm4", "skinned conversion failed; converting static",
                 trace_id=trace_id, path=path,
                 output=(converted.stderr or converted.stdout or "")[-300:])
            return self._convert_rdm_to_glb(
                path, archive, entry, folder, cfg_hint=cfg_hint,
                diffuse_override=diffuse_override,
                material_overrides=material_overrides, trace_id=trace_id,
                cancel_check=cancel_check, skinned=False)
        if not os.path.isfile(glb):
            primary_output = (converted.stderr or converted.stdout or "")[-400:]
            _dbg("rdm4", "convert failed", trace_id=trace_id,
                 path=path, code=converted.returncode, tool=self.rdm4,
                 args=command[1:], cwd=folder, timeout_s=90,
                 expected_output=glb, output=primary_output)
            # Some models assert in rdm4's material/texture export. Preserve the
            # geometry with a no-texture retry instead of dropping the part.
            fallback = [self.rdm4, "-i", source, "-o", glb, "--force"]
            fallback_result = None
            fallback_error = ""
            try:
                fallback_result, _pieces = run_rdm4_pieces(
                    fallback, lambda cmd: subprocess.run(
                        cmd, cwd=folder, capture_output=True, text=True, errors="replace",
                        timeout=90, env=self._rdm_env(folder),
                        creationflags=no_window_flags()),
                    piece_hook=_c4b_piece_hook)
            except Exception as exc:  # noqa: BLE001
                fallback_error = f"{type(exc).__name__}: {exc}"
                _dbg_exception(
                    "rdm4", exc, trace_id=trace_id, path=path, cfg=cfg_hint,
                    tool=self.rdm4, args=fallback[1:], cwd=folder, timeout_s=90,
                    expected_output=glb, stage="geometry-only fallback")
            if os.path.isfile(glb):
                _dbg("rdm4", "geometry fallback", trace_id=trace_id, path=path,
                     glb_bytes=os.path.getsize(glb), tool=self.rdm4,
                     args=fallback[1:], cwd=folder,
                     returncode=(fallback_result.returncode if fallback_result else None))
                self._patch_converted_glb(
                    glb, data, path, cfg_hint, material_overrides, trace_id)
                return glb, 0
            fallback_output = (
                fallback_error
                or ((fallback_result.stderr or fallback_result.stdout or "")[-400:]
                    if fallback_result is not None else "fallback did not run"))
            fallback_code = (
                fallback_result.returncode if fallback_result is not None else "exception")
            raise ValueError(
                f"RDM4 produced no GLB for {path}; textured conversion exit "
                f"{converted.returncode}: {primary_output}; geometry-only fallback "
                f"exit {fallback_code}: {fallback_output}")
        records = self._patch_converted_glb(
            glb, data, path, cfg_hint, material_overrides, trace_id)
        _dbg("rdm4", "convert done", trace_id=trace_id, path=path,
             code=converted.returncode,
             ms=round((time.perf_counter() - started) * 1000, 1),
             glb_bytes=os.path.getsize(glb), source_texture_slots=len(texture_files),
             shaders=[rec["shader"] for rec in records][:8],
             cutout=sum(1 for rec in records if rec["cutout"]))
        return glb, len(texture_files)

    def _owner_cfg_for_rdm(self, rdm_path):
        """Find the CFG that directly names an RDM/FBX, preferring its folder."""
        parent = posixpath.dirname(rdm_path)
        leaf = posixpath.basename(rdm_path).lower()
        stem = leaf.rsplit(".", 1)[0]
        stem_nolod = re.sub(r"_lod\d+$", "", stem)
        roots = [posixpath.dirname(parent),
                 posixpath.dirname(posixpath.dirname(parent))]
        cached = self.__dict__.setdefault("_owner_cfg_cache", {})
        cache_key = (id(self.entries), len(self.entries), rdm_path)
        if cache_key in cached:
            return cached[cache_key]
        result = self._owner_cfg_for_rdm_uncached(parent, leaf, stem_nolod, roots)
        if not result:
            result = self._owner_cfg_by_name(rdm_path, stem_nolod)
        if not result and "/animations/" not in rdm_path.lower():
            result = self._owner_cfg_by_reference(rdm_path)
        cached[cache_key] = result
        return result

    def _owner_cfg_by_reference(self, rdm_path):
        """The first CFG anywhere whose <FileName> names this mesh.

        Some meshes are dressed only by a differently named CFG in another
        tree (117: camels/rdm/well_water_02.rdm by props/well/well_egypt_01.cfg,
        sons_of_cacus shield by the cavalry CFG).  Shared animation clips are
        left out: they are named by dozens of unit CFGs, none of them "the"
        owner.
        """
        mesh = _mesh_reference_stem(rdm_path)
        owners = self._cfg_reference_index().get(mesh, ())
        _dbg("owner", "owner cfg by reference" if owners else "no cfg references mesh",
             path=rdm_path, cfg=owners[0] if owners else "", referencing=len(owners))
        return owners[0] if owners else ""

    def _cfg_reference_index(self):
        """Mesh stem -> sorted data/ CFGs that name it, built once per entries
        table (~13k CFGs in 117, about a second)."""
        stamp = (id(self.entries), len(self.entries))
        index = self.__dict__.get("_cfg_reference")
        if index is not None and index[0] == stamp:
            return index[1]
        started = time.perf_counter()
        refs, unreadable = {}, 0
        for key in self.entries:
            if not key.endswith(".cfg") or key.startswith("shared/"):
                continue
            try:
                text = self._read_entry(key).lower()
            except Exception:  # noqa: BLE001 - one unreadable CFG must not stop the index
                unreadable += 1
                continue
            for mesh in _CFG_MESH_REF_RE.findall(text):
                refs.setdefault(_mesh_reference_stem(mesh), set()).add(key)
        built = {mesh: sorted(cfgs) for mesh, cfgs in refs.items()}
        self._cfg_reference = (stamp, built)
        _dbg("owner", "cfg reference index built", meshes=len(built), unreadable=unreadable,
             ms=round((time.perf_counter() - started) * 1000, 1))
        return built

    def _owner_cfg_by_name(self, rdm_path, stem_nolod):
        """A same-named CFG anywhere that names this exact mesh path.

        117 keeps some building meshes apart from their CFGs: the sanctuary
        temple mesh lives in roman/buildings/public/sanctuary/rdm/ while the
        CFGs that dress it sit in library/modular_level_kits/<island>/, so the
        folder search above found nothing and the roof rendered white.  Only
        a CFG that spells out the full mesh path counts, so a namesake in an
        unrelated folder is never picked.
        """
        mesh_stem = _mesh_reference_stem(rdm_path)
        wanted = (mesh_stem + ".fbx", mesh_stem + ".rdm", mesh_stem + "_lod0")
        candidates = self._cfgs_named(stem_nolod + ".cfg")
        candidates.sort(key=lambda key: (key.startswith("shared/"), key))
        for cfg_key in candidates:
            low = self._read_entry(cfg_key).lower()
            if any(needle in low for needle in wanted):
                _dbg("owner", "owner cfg found by name", path=rdm_path, cfg=cfg_key,
                     candidates=len(candidates))
                return cfg_key
        _dbg("owner", "no owner cfg", path=rdm_path, same_named=len(candidates))
        return ""

    def _cfgs_named(self, basename):
        """Every .cfg key whose file name is *basename*, from an index built
        once per entries table."""
        stamp = (id(self.entries), len(self.entries))
        index = self.__dict__.get("_cfg_name_index")
        if index is None or index[0] != stamp:
            names = {}
            for key in self.entries:
                if key.endswith(".cfg"):
                    names.setdefault(posixpath.basename(key), []).append(key)
            index = (stamp, names)
            self._cfg_name_index = index
        return list(index[1].get(basename.lower(), ()))

    def _cfgs_under(self, root):
        """Every .cfg key below folder *root*."""
        return self._keys_under(root, ".cfg")

    def _keys_under(self, root, suffix):
        """Every key ending in *suffix* below folder *root*, from a folder
        index built once per entries table and suffix.  A linear scan of
        ~440k keys per lookup made one 784-part package spend seconds in
        str.startswith."""
        # The parts of a package all ask at once: one thread builds it.
        with self.__dict__.setdefault("_folder_key_lock", threading.Lock()):
            return list(self._folder_keys(suffix).get(root, ()))

    def _folder_keys(self, suffix):
        """_keys_under's index: folder -> the keys below it."""
        stamp = (id(self.entries), len(self.entries))
        indexes = self.__dict__.setdefault("_folder_key_index", {})
        index = indexes.get(suffix)
        if index is None or index[0] != stamp:
            folders = {}
            for key in self.entries:
                if not key.endswith(suffix):
                    continue
                folder = posixpath.dirname(key)
                while folder:
                    folders.setdefault(folder, []).append(key)
                    folder = posixpath.dirname(folder)
            index = (stamp, folders)
            indexes[suffix] = index
        return index[1]

    def _owner_cfg_for_rdm_uncached(self, parent, leaf, stem_nolod, roots):
        for root in roots:
            cfgs = self._cfgs_under(root)
            cfgs.sort(key=lambda key: ("lod0" not in key, key))
            for cfg_key in cfgs:
                low = self._read_entry(cfg_key).lower()
                if (leaf in low or (stem_nolod + ".fbx") in low
                        or (stem_nolod + ".rdm") in low
                        or (stem_nolod + "_lod0") in low):
                    return cfg_key
        only = self._cfgs_under(roots[0])
        if len(only) == 1:
            return only[0]
        return ""

    def _owner_prop_for_rdm(self, rdm_path, trace_id=""):
        """The .prp whose mesh is this RDM, as ``(prp, diffuse paths, material records)``.

        Prop meshes (barrels, grass "Decal Detail" cards, ...) are named by a
        .prp, not a CFG, so a lone RDM preview of one had no materials: the
        grass cards of a silo's decal detail showed a guessed opaque texture
        instead of their alpha-cut grass. Returns None when no prop owns it.
        """
        key = rdm_path.lower()
        cached = self.__dict__.setdefault("_owner_prop_cache", {})
        cache_key = (id(self.entries), len(self.entries), key)
        if cache_key in cached:
            return cached[cache_key]
        parent = posixpath.dirname(key)
        leaf = posixpath.basename(key)
        needles = (leaf.encode("utf-8"), leaf.encode("utf-16-le"))
        found = None
        for root in (posixpath.dirname(parent), posixpath.dirname(posixpath.dirname(parent))):
            for prp in sorted(self._keys_under(root, ".prp")):
                pair = self.entries.get(prp)
                try:
                    raw = self._read_bytes(pair[0], pair[1]).lower() if pair else b""
                except Exception as exc:  # noqa: BLE001 - one unreadable prop must not stop the search
                    _dbg_exception("props", exc, trace_id=trace_id, prp=prp,
                                   action="scan prop for owned mesh", path=rdm_path)
                    continue
                if not any(needle in raw for needle in needles):
                    continue
                for mesh, diffuses, records in self._prop_assets(prp):
                    if mesh.lower() == key:
                        found = (prp, list(diffuses or ()), list(records or ()))
                        break
                if found:
                    break
            if found:
                break
        found = found or self._referencing_prop(key)
        _dbg("props", "owner prop for rdm", trace_id=trace_id, path=rdm_path,
             prp=found[0] if found else "", materials=len(found[2]) if found else 0)
        cached[cache_key] = found
        return found

    def _lone_mesh_materials(self, rdm_path, rdm, cfg_hint="", trace_id="", number=None):
        """``(source prop, diffuse paths, material records, note)`` of a mesh
        previewed on its own, or None when a CFG dresses it.

        *number* names the CFG's MODEL entry whose clothes it wears, when the
        CFG shows the mesh in several (model_twins). Else the prop that names the mesh wins; a mesh nothing names falls back to
        the texture its own file carries (mesh_own_material).
        """
        if number is not None:
            diffuses, records = self._twin_materials(
                rdm_path, cfg_hint,
                model_twins.entry_materials(self._read_entry(cfg_hint) or "", number))
            return "", diffuses, records, ""
        if (cfg_hint and self._cfg_names_mesh(cfg_hint, rdm_path)
                or self._cfg_reference_index().get(_mesh_reference_stem(rdm_path))):
            return None
        prop = self._owner_prop_for_rdm(rdm_path, trace_id=trace_id)
        if prop:
            return (*prop, f"materials from prop {posixpath.basename(prop[0])}")
        own = mesh_own_material.find(
            rdm_path, rdm, self._texture_users(), self._shipped_materials())
        _dbg("materials", "mesh file's own textures", trace_id=trace_id, path=rdm_path,
             named=rdm.textures, shipped=own.diffuses if own else (),
             donors=own.donors if own else ())
        return ("", own.diffuses, own.records, own.note) if own else None

    def _lone_mesh_overrides(self, path, archive, entry, cfg_hint, trace_id, number=None):
        """The diffuse and material arguments _convert_rdm_to_glb takes for a
        mesh on its own ({} when a CFG dresses it or nothing is known)."""
        try:
            rdm = rdm_mesh.parse(self._read_bytes(archive, entry))
            lone = self._lone_mesh_materials(path, rdm, cfg_hint, trace_id, number)
        except Exception as exc:  # noqa: BLE001 - convert without these materials
            _dbg_exception("props", exc, trace_id=trace_id, path=path,
                           action="find materials of a lone mesh")
            return {}
        if not lone:
            return {}
        return {"diffuse_override": lone[1],
                "material_overrides": tuple(tuple(sorted(r.items())) for r in lone[2])}

    def _cfg_names_mesh(self, cfg_path, rdm_path):
        """Whether the CFG names this mesh (any LOD), not just shares its folder."""
        wanted = posixpath.basename(_mesh_reference_stem(rdm_path))
        named = _CFG_MESH_REF_RE.findall(self._read_entry(cfg_path).lower())
        return any(posixpath.basename(_mesh_reference_stem(name)) == wanted for name in named)

    def _texture_users(self):
        """mesh_own_material.texture_users, built once per entries table."""
        stamp = (id(self.entries), len(self.entries))
        cached = self.__dict__.get("_texture_users_index")
        if cached is None or cached[0] != stamp:
            def read(path):
                try:
                    return self._entry_bytes(path)
                except Exception as exc:  # noqa: BLE001 - one unreadable file must not stop the index
                    _dbg_exception("materials", exc, path=path, action="index texture users")
                    return b""
            cached = (stamp, mesh_own_material.texture_users(self.entries, read))
            self._texture_users_index = cached
        return cached[1]

    def _shipped_materials(self):
        def exact(reference, ext):
            picked, fallback = self._pick_ref(reference, ext, with_confidence=True)
            return picked if picked and not fallback else ""

        def texture(reference):
            reference = reference.replace("\\", "/")
            picked = exact(reference, reference.rsplit(".", 1)[-1])
            if picked:
                return self._best_lod(picked)
            # The build moved some textures out of the artist's folder: the one
            # shipped file of that name is it; several of one name are not used.
            named = self._leaf_index().get(
                posixpath.splitext(posixpath.basename(reference.lower()))[0] + "_0.dds", ())
            return named[0] if len(named) == 1 else ""

        return mesh_own_material.Shipped(
            entries=self.entries, read=self._entry_bytes, resolve=texture,
            prop_assets=self._prop_assets, cfg_records=self._material_records_for,
            pick_mesh=lambda reference: exact(reference, "rdm"))

    def _referencing_prop(self, rdm_path):
        """_owner_prop_for_rdm's answer from any folder: the nearest .prp that
        names this mesh, or another LOD of it."""
        wanted = _mesh_reference_stem(rdm_path)
        for prp in mesh_own_material.nearest_first(
                self._prop_reference_index().get(wanted, ()), rdm_path):
            for mesh, diffuses, records in self._prop_assets(prp):
                if _mesh_reference_stem(mesh) == wanted:
                    return prp, list(diffuses or ()), list(records or ())
        return None

    def _prop_reference_index(self):
        """Mesh stem -> the .prp files that name it, built once per entries table."""
        stamp = (id(self.entries), len(self.entries))
        cached = self.__dict__.get("_prop_reference")
        if cached is None or cached[0] != stamp:
            index = {}
            for path in sorted(self.entries):
                if path.endswith(".prp"):
                    for mesh in _PROP_MESH_REF_RE.findall(self._read_entry(path)):
                        index.setdefault(_mesh_reference_stem(mesh), []).append(path)
            cached = (stamp, index)
            self._prop_reference = cached
        return cached[1]

    # -- animation-only RDMs -------------------------------------------
    #
    # 18.5% of the installed 1800 .rdm files (sampled: 80/80 under ``anims/``
    # and 14/80 elsewhere) are animation containers with no mesh record. rdm4
    # reads the mesh unconditionally and panics on them ("the input file is
    # not a rdm mesh"), so a preview has to classify the container first and
    # find the mesh the clipping animates.

    @staticmethod
    def _xml_animation_files(text):
        """The <Animations> <FileName> list, in CFG order."""
        section = re.search(r"<Animations>(.*?)</Animations>", text, re.S | re.I)
        if not section:
            return []
        names = []
        for block in cfg_text.config_blocks(section.group(1), "ANIMATION"):
            filename = re.search(r"<FileName>([^<]+)</FileName>", block, re.I)
            names.append(
                posixpath.basename(filename.group(1).replace("\\", "/")).lower()
                if filename else "")
        return names

    @classmethod
    def _cfg_animation_index(cls, text, rdm_leaf):
        """Index of an animation RDM in the CFG's <Animations> list, or None."""
        leaf = posixpath.basename(rdm_leaf.replace("\\", "/")).lower()
        for index, name in enumerate(cls._xml_animation_files(text)):
            if name == leaf:
                return index
        return None

    @classmethod
    def _cfg_model_animations(cls, text):
        """Per <Models> entry, the <Animations> RDM leaves declared inside it.

        anno-editor's parser keeps `<Animations>` on the model part itself
        (``formats/src/model.rs``, ``Part::animations``), and a sequence's
        ``AnimationID`` indexes *that part's* list — not one CFG-wide list.
        """
        section = re.search(r"<Models>(.*?)</Models>", text, re.S | re.I)
        if not section:
            return []
        lists = []
        for block in cfg_text.config_blocks(section.group(1), "MODEL"):
            names = []
            animations = re.search(r"<Animations>(.*?)</Animations>", block, re.S | re.I)
            if animations:
                for entry in cfg_text.config_blocks(animations.group(1), "ANIMATION"):
                    filename = re.search(r"<FileName>([^<]+)</FileName>", entry, re.I)
                    names.append(
                        posixpath.basename(filename.group(1).replace("\\", "/")).lower()
                        if filename else "")
            lists.append(names)
        return lists

    @classmethod
    def _cfg_animation_owner_index(cls, text, clip_leaf):
        """Index of the model whose own <Animations> list names this clip."""
        leaf = posixpath.basename(clip_leaf.replace("\\", "/")).lower()
        for index, names in enumerate(cls._cfg_model_animations(text)):
            if leaf in names:
                return index
        return None

    @staticmethod
    def _cfg_animation_model(text, animation_index, models):
        """<Sequences> TrackElement: AnimationID -> ModelID -> <Models> entry."""
        section = re.search(r"<Sequences>(.*?)</Sequences>", text, re.S | re.I)
        if not section:
            return ""
        for element in re.finditer(
                r"<TrackElement>(.*?)</TrackElement>", section.group(1), re.S | re.I):
            body = element.group(1)
            animation = re.search(r"<AnimationID>\s*(\d+)\s*</AnimationID>", body, re.I)
            model = re.search(r"<ModelID>\s*(\d+)\s*</ModelID>", body, re.I)
            if not animation or not model:
                continue
            if int(animation.group(1)) != animation_index:
                continue
            model_index = int(model.group(1))
            if 0 <= model_index < len(models):
                return models[model_index]
        return ""

    def _nearby_mesh_rdms(self, rdm_path):
        """Mesh RDMs in the asset folder, nearest root first (anim dirs skipped)."""
        parent = posixpath.dirname(rdm_path)
        roots = [posixpath.dirname(parent), parent]
        for root in roots:
            prefix = (root + "/") if root else ""
            found = []
            for key in self.entries:
                low = key.lower()
                if not low.startswith(prefix) or not low.endswith(".rdm"):
                    continue
                if low == rdm_path.lower():
                    continue
                if "/anim/" in low or "/anims/" in low or "/animations/" in low:
                    continue
                found.append(key)
            if found:
                return sorted(found)
        return []

    # Record names that belong to no asset: Max/Maya defaults and bone roots.
    _GENERIC_ANIMATION_STEMS = frozenset({
        "object", "polysurface", "group", "dummy", "bip01", "bip001", "bone",
        "bones", "root", "skin", "mesh", "node", "scene", "default", "body",
    })

    def _global_mesh_by_record(self, record_name, track_names=(), trace_id=""):
        """Best project-wide mesh whose name matches a reusable clip's record name.

        Shared clips (``shared_animations/``) sit away from the mesh they pose,
        so the nearby lookup cannot resolve them. Matching is deliberately
        conservative: exact stem, then prefix, then a *single* contains match,
        and generic exporter names are ignored. The caller marks the result
        unverified.
        """
        wanted = re.sub(r"[^a-z0-9]", "", self._stem_without_lod(
            str(record_name or "").strip()))
        if len(wanted) < 5 or wanted in self._GENERIC_ANIMATION_STEMS:
            return ""
        if wanted.startswith(("object0", "polysurface", "bip0", "group0", "bone")):
            return ""
        exact, prefix, contains = [], [], []
        unreadable = set()
        for key in self.entries:
            low = key.lower()
            if not low.endswith(".rdm") or "/anims/" in low or "/anim/" in low:
                continue
            stem = re.sub(r"[^a-z0-9]", "", self._stem_without_lod(
                posixpath.basename(low).rsplit(".", 1)[0]))
            if not stem:
                continue
            if stem == wanted:
                exact.append(key)
            elif stem.startswith(wanted) or wanted.startswith(stem):
                prefix.append(key)
            elif wanted in stem or stem in wanted:
                contains.append(key)
        for bucket, reason in ((exact, "exact name"), (prefix, "name prefix"),
                               (contains[:1] if len(contains) == 1 else [], "name part")):
            ordered = sorted(bucket, key=lambda path: (len(path), path))
            rigged = self._pick_rig_matched(ordered, track_names)
            for candidate in ([rigged] if rigged else []) + ordered:
                pair = self.entries.get(candidate.lower())
                if pair is None or _rdm_kind is None or candidate in unreadable:
                    continue
                try:
                    if _rdm_kind(self._read_bytes(pair[0], pair[1])) != _RDM_KIND_MESH:
                        continue
                except Exception as exc:  # noqa: BLE001 - archive read or RDM header parse; skip this candidate
                    unreadable.add(candidate)
                    _dbg("preview", "shared animation mesh candidate unreadable",
                         trace_id=trace_id, record=record_name, mesh=candidate,
                         error=f"{type(exc).__name__}: {exc}")
                    continue
                _dbg("preview", "shared animation matched a mesh by name",
                     trace_id=trace_id, record=record_name, mesh=candidate,
                     reason=reason, rig=bool(rigged))
                return candidate
        return ""

    @staticmethod
    def _stem_without_lod(name):
        return re.sub(r"[_-]?lod\d+$", "", name.lower())

    def _family_mesh_fallback(self, clip_path, record_name, track_names=(),
                              trace_id=""):
        """A related mesh for a reusable clip whose own name matches nothing.

        Shared clips are filed by family, not by asset: ``..._fan_idle_01_fan.rdm``
        poses a fan, ``m_resident_large_...`` poses a large male resident. The
        match is marked unverified in the preview note.
        """
        text = f"{clip_path} {record_name}".lower()

        def candidates(predicate):
            found = []
            for key in self.entries:
                low = key.lower()
                if not low.endswith(".rdm") or "/anim/" in low or "/anims/" in low:
                    continue
                if predicate(low):
                    found.append(key)
            found.sort(key=lambda path: (len(path), path))
            return found

        for token in ("horse", "fan", "organ", "balloon", "cannon", "cart", "wheel",
                      "barrel", "crane", "dog", "cat", "cow", "pig", "sheep"):
            # Whole-word match: "fan" must not select "fancy_hair".
            if not re.search(rf"(^|[^a-z]){token}([^a-z]|$)", text):
                continue

            def owns_token(low, token=token):
                if "lod0" not in low:
                    return False
                stem = posixpath.basename(low).rsplit(".", 1)[0]
                return re.search(rf"(^|[_-]){token}([_-]|$)", stem) is not None

            matches = candidates(owns_token)
            if matches:
                matches.sort(key=lambda path: (
                    0 if posixpath.basename(path).startswith(token) else 1,
                    len(path), path))
                rigged = self._pick_rig_matched(matches, track_names)
                chosen = rigged or matches[0]
                _dbg("preview", "shared animation matched a mesh family",
                     trace_id=trace_id, clip=clip_path, token=token,
                     mesh=chosen, rig=bool(rigged))
                return chosen, f"unverified {token} mesh"
        if "resident" in text or "patrizier" in text or "citizen" in text:
            female = bool(re.search(r"(^|/)f_|large_f|small_f|medium_f", text))
            male = bool(re.search(r"(^|/)m_|large_m|small_m|medium_m", text))
            size = next((token for token in ("large", "medium", "small")
                         if token in text), "")
            matches = candidates(
                lambda low: ("/inhabitants/residents/" in low and "lod0" in low
                             and (not size or size in low)
                             and (not female or "_f" in low)
                             and (not male or "_m" in low)))
            if not matches:
                matches = candidates(
                    lambda low: "/inhabitants/residents/" in low and "lod0" in low)
            if matches:
                rigged = self._pick_rig_matched(matches, track_names)
                chosen = rigged or matches[0]
                _dbg("preview", "shared animation matched a resident mesh",
                     trace_id=trace_id, clip=clip_path, mesh=chosen,
                     female=female, male=male, size=size, rig=bool(rigged))
                return chosen, "unverified resident mesh"
        return "", ""

    @staticmethod
    def _rig_matches(track_names, joint_names):
        """True when a clip's tracks name most of a mesh skeleton's joints."""
        tracks = [name for name in (track_names or ()) if name]
        joints = {name.lower() for name in (joint_names or ()) if name}
        if not tracks or not joints:
            return False
        hits = sum(1 for name in tracks if name.lower() in joints)
        return hits >= max(1, int(len(tracks) * 0.6))

    def _rig_compatible(self, path, track_names):
        if skeleton_joints is None or not track_names:
            return False
        pair = self.entries.get(str(path).lower())
        if pair is None:
            return False
        try:
            names, _parents = skeleton_joints(self._read_bytes(pair[0], pair[1]))
        except Exception:  # noqa: BLE001 - a broken mesh just is not rig-verified
            return False
        return self._rig_matches(track_names, names)

    def _pick_rig_matched(self, candidates, track_names, limit=8):
        for path in candidates[:limit]:
            if self._rig_compatible(path, track_names):
                return path
        return ""

    def _rig_reason(self, target, track_names, reason):
        if reason.startswith("unverified") and self._rig_compatible(
                target, track_names):
            return reason[len("unverified "):] + " · rig-compatible"
        return reason

    @classmethod
    def _match_mesh_by_stem(cls, candidates, record_name):
        """Best mesh whose name matches the animation's record name."""
        if not record_name:
            return ""
        wanted = cls._stem_without_lod(record_name)
        scored = []
        partial = []
        for path in candidates:
            stem = posixpath.basename(path).rsplit(".", 1)[0]
            normalized = cls._stem_without_lod(stem)
            exact = normalized == wanted
            related = (normalized.startswith(wanted) or wanted.startswith(normalized))
            if not exact and not related:
                if len(wanted) >= 5 and (wanted in normalized or normalized in wanted):
                    partial.append(path)
                continue
            scored.append((
                0 if exact else 1,
                0 if stem.lower().endswith("_lod0") else 1,
                0 if normalized.startswith(wanted) else 1,
                len(stem),
                path,
            ))
        if scored:
            return sorted(scored)[0][-1]
        # One unambiguous partial match still beats "no mesh" (organ -> barrel_organ).
        if len(partial) == 1:
            return partial[0]
        return ""

    def _animation_owner_model(self, rdm_path, cfg_hint="", trace_id=""):
        """The mesh an animation-only RDM animates.

        Returns ``(model_path, cfg_path, reason)``; ``model_path`` is empty when
        no plausible mesh exists (shared, reusable clips).
        """
        if _rdm_kind is None:
            return "", "", ""
        pair = self.entries.get(str(rdm_path).lower())
        if pair is None:
            return "", "", ""
        try:
            kind = _rdm_kind(self._read_bytes(pair[0], pair[1]))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("preview", exc, trace_id=trace_id,
                           action="classify rdm before conversion", path=rdm_path)
            return "", "", ""
        if kind != _RDM_KIND_ANIMATION:
            return "", "", ""
        cfg_candidates = []
        for cfg in (cfg_hint, self._owner_cfg_for_rdm(rdm_path)):
            if cfg and cfg.lower() not in cfg_candidates:
                cfg_candidates.append(cfg.lower())
        for cfg_key in cfg_candidates:
            text = self._read_entry(cfg_key)
            if not text:
                continue
            models = cfg_text.cfg_model_meshes(cfg_key, text)
            if not any(models):
                models = [path for _kind, path, _transform
                          in self._cfg_model_rows(cfg_key, text)]
            # The engine's own binding: the clip sits in one model's <Animations>.
            owner_index = self._cfg_animation_owner_index(text, rdm_path)
            if owner_index is not None and owner_index < len(models) and models[owner_index]:
                return self._best_lod(models[owner_index]), cfg_key, "cfg animation list"
            index = self._cfg_animation_index(text, rdm_path)
            if index is not None:
                target = self._cfg_animation_model(text, index, models)
                if target:
                    return self._best_lod(target), cfg_key, "cfg sequence"
                models = [mesh for mesh in models if mesh]
                if len(models) == 1:
                    return self._best_lod(models[0]), cfg_key, "cfg single model"
                if models:
                    # No sequence names this clip: the first model still owns
                    # the folder (portraits and single-model CFGs look like this).
                    return self._best_lod(models[0]), cfg_key, "cfg first model"
            elif len(models) == 1:
                return self._best_lod(models[0]), cfg_key, "cfg single model"
        # A clip folder's CFG often does not list the clip (its <Animations> may
        # only name the base loops) but does name the mesh it moves:
        # factory_11_elevator_down -> factory_11_elevator_lod0.
        asset_dir = posixpath.dirname(rdm_path)
        if posixpath.basename(asset_dir).lower() in ("anim", "anims", "animations"):
            asset_dir = posixpath.dirname(asset_dir)
        stem = self._stem_without_lod(posixpath.basename(rdm_path).rsplit(".", 1)[0])
        best = ("", "", 0)
        for cfg_key in sorted(
                key for key in self._cfgs_under(asset_dir)
                if key.count("/") == asset_dir.count("/") + 1):
            text = self._read_entry(cfg_key)
            if not text:
                continue
            for kind_name, model, _transform in self._cfg_model_rows(cfg_key, text):
                if kind_name != "model":
                    continue
                model_stem = self._stem_without_lod(
                    posixpath.basename(model).rsplit(".", 1)[0])
                if stem.startswith(model_stem) and len(model_stem) > best[2]:
                    best = (model, cfg_key, len(model_stem))
        if best[0]:
            return self._best_lod(best[0]), best[1], "folder model name"
        candidates = self._nearby_mesh_rdms(rdm_path)
        record = ""
        track_names = ()
        try:
            clip = parse_animation(self._read_bytes(pair[0], pair[1]))
            record = clip.record_name
            track_names = tuple(track.name for track in getattr(clip, "tracks", ())
                                if track.name)
        except Exception:  # noqa: BLE001 - a broken clip still gets a candidate list
            record = ""
        target = self._match_mesh_by_stem(candidates, record)
        if target:
            return target, (cfg_candidates[0] if cfg_candidates else ""), "animation record"
        if len(candidates) == 1:
            return candidates[0], "", "only mesh in folder"
        # Reusable clips live far from the mesh they pose; try a project-wide
        # name match, then the clip's own family, and prefer the candidate whose
        # skeleton the clip's tracks actually name.
        target = self._global_mesh_by_record(record, track_names, trace_id=trace_id)
        if target:
            return target, (cfg_candidates[0] if cfg_candidates else ""), \
                self._rig_reason(target, track_names, "unverified name match")
        target, reason = self._family_mesh_fallback(
            rdm_path, record, track_names, trace_id=trace_id)
        if target:
            return (target, (cfg_candidates[0] if cfg_candidates else ""),
                    self._rig_reason(target, track_names, reason))
        _dbg("preview", "animation rdm has no owner mesh", trace_id=trace_id,
             path=rdm_path, record=record, candidates=len(candidates))
        return "", (cfg_candidates[0] if cfg_candidates else ""), ""

    @staticmethod
    def _animation_only_message(rdm_path, cfg_path, candidates, trace_id=""):
        low = rdm_path.lower()
        lines = [
            "This .rdm is an animation clip (its RDM root has no mesh record), "
            "so rdm4 cannot convert it into geometry.",
        ]
        if "/shared_animation" in low:
            lines.append(
                "It is a reusable shared clip that plays on other assets' meshes, "
                "so there is no single mesh to preview.")
        elif cfg_path:
            lines.append(f"Owning cfg: {cfg_path}")
        if candidates and "/shared_animation" not in low:
            shown = ", ".join(posixpath.basename(path) for path in candidates[:8])
            lines.append(f"Meshes in this asset folder: {shown}")
            lines.append("Open one of those .rdm files, or open the asset's .cfg for the "
                         "complete package.")
        elif not candidates:
            lines.append("No mesh was found in this asset folder; the clip is probably a "
                         "shared animation played on other assets.")
        if trace_id:
            lines.append(f"Diagnostic trace: {trace_id}")
        return "\n".join(lines)

    @staticmethod
    def _clean_anno_xml(text):
        text = re.sub(r"<(/?!\w+)\s+\[\w+\](?=[^>]*>)", r"<\1", text)
        text = re.sub(r"[\x00-\x1f\x7f-\x9f]", "", text)
        text = text.replace(";", "")
        # Anno's authoring XML uses </> to close the current simple element.
        text = re.sub(r"<(\w+)([^>]*)>([^<]*)</>", r"<\1\2>\3</\1>", text)
        return text

    def _prop_material_records(self, prp_path, material_nodes, prop_type, vertex_format=""):
        game = str(getattr(getattr(self, "app", None), "game", "") or "")
        install_root = (getattr(getattr(self, "app", None), "install_path", "")
                        or None)
        schema = (self.archive.material_schema(install_root)
                  if hasattr(self, "archive") else None)
        effect = (glb_materials.prop_shader(game, prop_type,
                                            install_root=install_root)
                  if game else None)
        return prop_assets.prop_material_records(
            prp_path, material_nodes, prop_type, vertex_format,
            resolve_refs=self._resolve_cfg_diffs, schema=schema,
            effect_path=(effect[2] if effect else ""))

    def _prop_assets_from_root(self, prp_path, root, status):
        return prop_assets.prop_assets_from_root(
            prp_path, root, status, pick_ref=self._pick_ref,
            resolve_refs=self._resolve_cfg_diffs)

    def _prop_mesh_pick(self, prp_path, mesh, status):
        return prop_assets.prop_mesh_pick(prp_path, mesh, status, pick_ref=self._pick_ref)

    def _prop_source(self):
        """The archive view prop reading needs; built per call because a rescan swaps entries."""
        game = str(getattr(getattr(self, "app", None), "game", "") or "")
        install_root = (getattr(getattr(self, "app", None), "install_path", "")
                        or None)
        schema = (self.archive.material_schema(install_root)
                  if hasattr(self, "archive") else None)
        effect_for = (lambda prop_type: ((glb_materials.prop_shader(
            game, prop_type, install_root=install_root) or ("", "", ""))[2]))
        return prop_assets.PropSource(
            entries=self.entries, read_bytes=self._read_bytes, pick_ref=self._pick_ref,
            resolve_refs=self._resolve_cfg_diffs, filedb=self.filedb,
            trace_id=getattr(self, "_active_preview_trace", ""),
            schema=schema, effect_for=effect_for if game == "1800" else None)

    def _prop_assets(self, prp_path):
        """Resolve a .prp to (mesh, diffuse paths, source material records) tuples."""
        return prop_assets.read_prop_assets(
            prp_path, self._prop_source(), self._prop_asset_cache, self._prop_mesh_status)

    def _prop_meshes(self, prp_path):
        return [asset[0] for asset in self._prop_assets(prp_path)]

    def _collect_cfg_package_nodes(self, cfg_path, include_props=True, max_depth=8,
                                   max_instances=None, trace_id="", before_people=None,
                                   cancel_check=None):
        """Everything the package of *cfg_path* places, as ``(rdm, owner, world, diffuses,
        records)``. *before_people*: called with what is placed so far and the number of
        people to come, once those are planned; *cancel_check* may end it among them."""
        if max_instances is None:
            max_instances = PACKAGE_MAX_PLACEMENTS
        started = time.perf_counter()
        identity = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        instances = []
        self._package_decal_specs = getattr(self, "_package_decal_specs", {})
        trace = []
        components = []
        game = str(getattr(getattr(self, "app", None), "game", ""))
        # The viewer's sequence pick for this package (None = the game's
        # default play); it decides which parts the engine draws.
        choice = getattr(self, "_sequence_choice", None)
        picked_sequence = choice[1] if choice and choice[0] == cfg_path.lower() else None
        if picked_sequence is None:
            picked_sequence = self._scripted_sequence(cfg_path, trace_id)
        if picked_sequence is None:
            picked_sequence = self._asset_default_sequence(cfg_path, trace_id)
        prop_variations = (model_random.PropVariations(cfg_path)
                           if game == "1800" else None)
        # The sequence id the child files of the object being walked play.
        package_state = [self._package_state(cfg_path, picked_sequence)]
        apply_visibility = [True]  # off for the rerun of a package it would empty
        # Bit raised everywhere on the rerun of a package its gameplay
        # conditions would empty (cfg_text.fallback_state), and what the
        # hidden parts wait for.
        fallback_bits = [0]
        hidden_needs = []
        # (depth, sequence ids) of the feedback actor being walked: its CFG
        # holds every prop the person can carry (protest sign, fishing rod,
        # buckets...) and the engine shows only those the playing sequences
        # animate (actor_prop_models).
        actor_played = [None]
        # (runs, length, lead) of that actor's script (actor_sounds.sequence_runs).
        actor_script = [((), 0.0, 0.0)]

        def freeze_material_records(records):
            return tuple(tuple(sorted(record.items())) for record in (records or ()))

        def variation_enabled(container):
            match = re.search(
                r"<VariationEnabled>\s*([^<]+)", container, re.I)
            if not match:
                return False, None
            value = match.group(1).strip()
            try:
                enabled = float(value) != 0.0
            except ValueError:
                enabled = value.lower() in ("true", "yes")
            probability = re.search(
                r"<VariationProbability>\s*([^<]+)", container, re.I)
            try:
                percent = int(probability.group(1)) if probability else None
            except ValueError:
                percent = None
            return enabled, percent

        def record_component(kind, requested, resolved, status, owner_cfg,
                             depth, block, *, world=None, diffuse_paths=None,
                             source_prop="", prop_materials=None,
                             resolution_evidence_cfg="", raised=None):
            transform = package_glb.orient_components(block, raised) if block else None
            frozen_materials = freeze_material_records(prop_materials)
            component = {
                "kind": kind,
                "requested_path": requested,
                "resolved_path": resolved or "",
                "resolution_status": status,
                "source_cfg": owner_cfg,
                "resolution_evidence_cfg": resolution_evidence_cfg,
                "source_prop": source_prop,
                "depth": depth,
                "local_transform": transform,
                "entry": cfg_entry.of(block, raised),
                "diffuse_paths": tuple(diffuse_paths or ()),
                "prop_materials": tuple(prop_materials or ()),
                "placement_index": None,
                "conversion_status": "not applicable",
            }
            if world is not None:
                component["world_position"] = tuple(world[12:15])
                component["world_matrix"] = tuple(world)
            if resolved and resolved.lower().endswith(".rdm"):
                component["conversion_key"] = package_glb.instance_key(
                    resolved, owner_cfg, diffuse_paths, frozen_materials)
                component["conversion_status"] = "pending"
            components.append(component)
            return component

        def note_limit(curr_cfg, depth, reason):
            trace.append(("limit", curr_cfg, depth, reason))

        # placement index -> {"chain": moving/linked frames above and at it}
        rigs = {}
        # placement index -> the height it stands above its root's ground.
        model_raises = {}
        # placement index -> the number of the MODEL entry it is: entries that
        # share a mesh play clips of their own (model_twins).
        model_numbers = {}
        place_lists = {}        # CFG -> the places of each of its MODEL entries
        places = {}             # placement -> its own of those
        model_people = {}       # placement -> the feedback actor it belongs to
        # (cfg, ModelID) -> its first placement: the host a particle's
        # BONELINK_TRANSFORM names (_hang_particles_on_joints).
        model_hosts = {}
        # Models that are not drawn: (cfg, ModelID, world).
        hidden_models = []
        # CFGs whose playing sequence sets DisableEffects -> its id: their
        # models' day glow is off (package_glb.disable_day_glow).
        effects_off_cfgs = {}
        # (cfg, world) of every CFG the walk places, for its .fc actors, and
        # placement index -> the sequence a feedback actor plays.
        placed_cfgs = []
        actor_sequences = {}
        placed_actors = []  # actor_effects.PlacedActor of each feedback actor
        sizes = self._unit_scales()
        # What the sizes of an object mounted on this one go by.
        carrier = sizes.measure("", self._read_entry(cfg_path) or "", package_glb.IDENTITY)
        # A scene (scene_layout): (first instance index, asset cfg) at each
        # scene asset, and the asset each placed CFG belongs to.
        scene_marks = []
        placed_roots = []
        placed_grounds = []     # of each placed CFG: the ground's height seen from it
        placed_shares = []      # of each placed CFG: how far it moves with the ground
        placed_depths = []      # of each placed CFG: how many files hold it
        # The user's ground, and how each part follows it.
        level = terrain_adapt.Terrain(self._picked_ground(cfg_path), slot=self._on_slot(cfg_path))
        shares = live_ground.Shares(level.height, limits=self._ground_limits(cfg_path))
        own_parts = shares.own

        def framed(blk, parent_mat, world, chain, model_placements=None, timeline=None,
                   state=None, measure=None):
            """*chain* extended by this entry's own motion, bone link, change of
            stance and sequence gate (cfg_text.condition_gate under *timeline*, the
            entry's CFG's playing sequence); a FILE's children inherit it.
            *state* is *timeline*, or what stands in for one; *measure* what the
            sizes of the whole object go by (unit_scale.Table.measure)."""
            link = package_glb.entry_rig(blk, transform_steps.first_shown(blk, state))[0]
            if link is not None:
                chain = chain + ({"kind": "bone", "host_model": link.model,
                                  "host": (model_placements or {}).get(link.model),
                                  "link": link, "parent": parent_mat},)
            if game == "117" and any(entry["kind"] == "bone" for entry in chain):
                chain = chain + ({"kind": "steps", "world": world, "configs":
                                  package_glb.placing_configs(
                                      blk, transform_steps.first_shown(blk, state))},)
            switch = package_glb.placement_switch(parent_mat, blk, world, state)
            if switch is not None:
                chain = chain + (switch,)
            chain = chain + tuple(package_glb.motion_links(
                blk, world, timeline, transform_steps.first_shown(blk, state), measure))
            return chain + entry_gates(blk, timeline)

        def entry_gates(blk, timeline):
            """The gate links of one entry: its sequence's and its time of day's."""
            return tuple(gate for gate in (cfg_text.condition_gate(blk, timeline),
                                           cfg_text.day_night_gate(blk))
                         if gate is not None)

        def place(chain):
            if chain:
                rigs[len(instances)] = {"chain": chain}

        def note_share(ground, follows, chain=()):
            """How far the last placement moves with the picked ground."""
            shares.note(len(instances), ground, follows)
            shares.hang(len(instances), chain)

        texture_notes_seen = set()
        texture_blocks_seen = set()     # (cfg, MODEL block) already looked at

        def note_unshipped_diffuses(curr_cfg, block, depth):
            # A diffuse the game does not ship is drawn as zeros
            # (null_texture_117, null_texture_1800); say so instead of
            # reporting the package as complete (1800 aqua_farm_module_colony01_01
            # names a test_data/ texture for its walkway).
            if (curr_cfg, block) in texture_blocks_seen:
                return
            texture_blocks_seen.add((curr_cfg, block))
            for record in cfg_text.material_records(block):
                if record["enabled"] == "0" or not record["diffuse"]:
                    continue
                target = core._resolve_blender_ref(curr_cfg, record["diffuse"])
                key = (curr_cfg.lower(), target.lower(), record["name"])
                if key in texture_notes_seen:
                    continue
                texture_notes_seen.add(key)
                if not self._pick_ref(target, target.rsplit(".", 1)[-1]):
                    named = record["diffuse"].replace("\\", "/")  # as the CFG names it
                    trace.append(("texture", named, depth,
                                  f"{UNSHIPPED_TEXTURE}: material {record['name']!r} in "
                                  f"{curr_cfg}; the game samples zeros there"))

        def note_places(curr_cfg, model_id, depth):
            """Everywhere the last placement, MODEL *model_id* of its CFG, is
            drawn: a figure of an audience has many places (audience_117)."""
            if game != audience_117.GAME:
                return
            if curr_cfg not in place_lists:
                place_lists[curr_cfg], notes = self._places_beside(curr_cfg, trace_id)
                trace.extend(("audience", curr_cfg, depth, note) for note in notes)
            own = place_lists[curr_cfg]
            if model_id < len(own) and own[model_id]:
                places[len(instances)] = own[model_id]

        cfg_texts = {}  # one archive read + inflate per CFG for this walk

        def place_prop(picked, component, block, world, owner_cfg, depth, chain, ground,
                       follows):
            """Place every mesh of the .prp *picked*; False at the placement cap.
            *follows*: *ground* decides its height."""
            prop_assets = self._prop_assets(picked)
            if not prop_assets and not self._prop_mesh_status.get(picked.lower(), []):
                if not self.filedb:
                    prp_status = "PRP not expanded: FileDBReader is unavailable"
                else:
                    prp_status = "PRP resolved but no meshes were decoded; see diagnostics"
                component["resolution_status"] = prp_status
                trace.append(("prop decode", picked, depth, prp_status))
            for mesh_target, mesh_status in self._prop_mesh_status.get(picked.lower(), []):
                trace.append(("prop mesh", mesh_target, depth + 1, mesh_status))
                resolved_mesh = (mesh_status.split(": ", 1)[1]
                                 if mesh_status.startswith("UNVERIFIED ")
                                 else "")
                record_component(
                    "prop_mesh_ref", mesh_target, resolved_mesh, mesh_status,
                    owner_cfg, depth + 1, block, world=world,
                    source_prop=picked)
            for prop_mesh, prop_diffs, prop_materials in prop_assets:
                if len(instances) >= max_instances:
                    note_limit(owner_cfg, depth,
                               f"SKIPPED prop meshes at placement cap {max_instances}")
                    return False
                frozen_materials = freeze_material_records(prop_materials)
                instances.append((
                    prop_mesh, owner_cfg, world, prop_diffs, frozen_materials))
                if not (follows or ground.carried):
                    own_parts.add(len(instances))
                place(chain)
                note_share(ground, follows, chain)
                prop_component = record_component(
                    "prop_mesh", prop_mesh, prop_mesh, "resolved from PRP",
                    owner_cfg, depth + 1, block, world=world,
                    diffuse_paths=prop_diffs, source_prop=picked,
                    prop_materials=prop_materials)
                prop_component["placement_index"] = len(instances)
                prop_component["entry"] = component["entry"]
            return True

        def place_decal_detail(block, index, parent_mat, owner_cfg, depth, chain, ground):
            """Place the grass mesh of one ground decal; False at the cap."""
            target = decal_details_1800.prop_path(owner_cfg, block, index)
            if not target:
                return True
            picked = target if target.lower() in self.entries else ""
            world = package_glb.mul_mat4(parent_mat, decal_details_1800.placement(block))
            world[13] += ground.height - parent_mat[13]     # it stands on the terrain
            status = picked or "MISSING"
            trace.append(("decal detail", target, depth, status))
            component = record_component("decal_detail", target, picked, status,
                                         owner_cfg, depth, block, world=world)
            return not picked or place_prop(picked, component, block, world, owner_cfg,
                                            depth, chain, ground, True)

        def playing(text, number):
            """What an actor's CFG plays under sequence *number*, with the
            state of its whole script (state_clock.scripted)."""
            timeline = cfg_text.playing_sequence(text, number)
            runs, length, lead = actor_script[0]
            if timeline is None or not runs:
                return timeline
            played = {run[2]: cfg_text.playing_sequence(text, run[2]) for run in runs}
            return state_clock.scripted(timeline, runs, played, length, lead)

        def walk(curr_cfg, parent_mat, depth, chain=(), sequence=None, ground=level, above=None,
                 whole=None, handed=0, measure=None):
            """Place *curr_cfg*; *sequence* (a feedback actor's) overrides the
            picked sequence for it and its children. *ground* is the
            terrain_adapt.Terrain under it, *above* the state of the CFG it is a
            FILE of, *whole* the object that it is a part of (None: itself),
            *handed* the draw flags that FILE hands on (sail_steps_117), *measure*
            the unit_scale.Table.measure of *whole*, or of what it is mounted on."""
            if depth > max_depth:
                note_limit(curr_cfg, depth, f"SKIPPED: maximum CFG depth {max_depth} reached")
                return
            if len(instances) >= max_instances:
                note_limit(curr_cfg, depth,
                           f"SKIPPED: package placement cap {max_instances} reached")
                return
            requested_cfg = curr_cfg
            if whole is None:
                whole = curr_cfg
                measure = sizes.measure(whole, self._read_entry(whole) or "", parent_mat, measure)
            engine_cfg = self._engine_cfg_path(curr_cfg)
            using_shared_cfg = engine_cfg.lower() != curr_cfg.lower()
            if using_shared_cfg:
                curr_cfg = engine_cfg
                trace.append((
                    "resolver", requested_cfg, depth,
                    f"Anno 117 engine CFG: using baked shared/ copy {curr_cfg}"))
            text = cfg_texts.get(curr_cfg)
            if text is None:
                text = cfg_texts[curr_cfg] = self._cfg_as_placed(curr_cfg)
            if using_shared_cfg:
                trace.append((
                    "cfg", requested_cfg, depth,
                    "ok" if requested_cfg.lower() in self.entries
                    else "redirected to shared copy"))
                if text:
                    trace.append(("cfg", curr_cfg, depth, "ok"))
            else:
                trace.append(("cfg", curr_cfg, depth, "ok" if text else "missing"))
            if not text:
                return
            if sequence is None:
                placed_cfgs.append((curr_cfg, parent_mat))
                placed_depths.append(depth)
                placed_grounds.append(ground.height - parent_mat[13])
                placed_shares.append(ground.share)
                placed_roots.append(scene_marks[-1][1] if scene_marks else None)
            if sequence is not None:
                timeline = playing(text, sequence)
            elif depth and game == "1800" and package_state[0] is not None:
                timeline = sequence_models.child_sequence(text, package_state[0])
            else:
                timeline = cfg_text.playing_sequence(text, picked_sequence)
            timeline = state_clock.under(timeline, above)
            state = fallback_bits[0]
            if not state and timeline is not None and sequence is None:
                state = cfg_text.standing_state(text, timeline, game)
                if state:
                    trace.append(("visibility", curr_cfg, depth,
                                  f"SHOWN in state {state}: sequence {timeline['id']} shows "
                                  "none of its models, they wait on gameplay conditions"))
                    _dbg("package", "object stands in its lowest state", trace_id=trace_id,
                         cfg=curr_cfg, state=state, sequence=timeline["id"])
            if state:
                timeline = state_clock.under(timeline, state_clock.steady(state))
            # 1. Models & Clothes
            model_blocks = []
            model_placements = {}
            for sec_tag, cfg_type in (("Models", "MODEL"), ("Clothes", "CLOTH")):
                section = cfg_text.cfg_section(text, sec_tag)
                if section is None:
                    continue
                model_id = -1
                for blk in cfg_text.config_blocks(section, cfg_type):
                    model_id += 1
                    # The model's own FileName, never an <Animations> clip's:
                    # an empty model FileName means the block has no mesh.
                    model_file = model_block_filename(blk)
                    if not model_file:
                        continue
                    target = core._resolve_blender_ref(curr_cfg, model_file)
                    ext = target.rsplit(".", 1)[-1] if "." in target else "rdm"
                    picked, confidence = self._pick_ref(
                        target, ext, with_confidence=True)
                    evidence_cfg = ""
                    if picked and picked.lower().endswith(".bfg"):
                        status = "UNSUPPORTED BFG"
                        trace.append(("model", target, depth, "UNSUPPORTED BFG"))
                        if confidence:
                            trace.append(("resolver", target, depth,
                                          f"UNVERIFIED {confidence}: {picked}"))
                    else:
                        evidence_cfg = (
                            self._verified_sibling_cfg_relocation(
                                curr_cfg, target, picked, source_text=text)
                            if picked and confidence and ext.lower() == "rdm"
                            else "")
                        if picked:
                            if evidence_cfg:
                                status = (
                                    f"VERIFIED sibling CFG relocation: {picked} "
                                    f"(evidence: {evidence_cfg})")
                                trace.append((
                                    "resolver", target, depth,
                                    f"VERIFIED matching sibling CFG {evidence_cfg}: {picked}"))
                            else:
                                status = (
                                    f"UNVERIFIED {confidence}: {picked}"
                                    if confidence else picked)
                        else:
                            status = "MISSING"
                        trace.append(("model", target, depth, status))
                        if not picked and confidence:
                            trace.append(("resolver", target, depth,
                                          f"UNVERIFIED {confidence}; candidate rejected"))
                    component = record_component(
                        cfg_type.lower(), target, picked, status,
                        curr_cfg, depth, blk,
                        resolution_evidence_cfg=evidence_cfg)
                    if picked and picked.lower().endswith(".rdm"):
                        model_blocks.append((picked, blk, component,
                                             model_id if cfg_type == "MODEL" else None))
                        note_unshipped_diffuses(curr_cfg, blk, depth)

            non_uneven = {p.lower().replace("_uneven.rdm", ".rdm")
                          for p, _blk, _component, _id in model_blocks
                          if "_uneven" not in p.lower()}
            looks = model_twins.own_materials(
                text, [(picked, blk) for picked, blk, _component, _id in model_blocks])
            linked_models = []
            sequence_id = timeline["id"] if timeline else None
            raised = timeline.get("conditions", 0) if timeline else None
            unplayed = set()
            if actor_played[0] is None and apply_visibility[0]:
                unplayed = sequence_models.unplayed_models(text, timeline)
            put_away = set()
            if actor_played[0] is not None and depth == actor_played[0][0]:
                put_away = sequence_models.put_away_models(text, actor_played[0][1])
            playing_state = timeline
            if raised is None and game == "117":
                # 117 walls and ornaments play nothing but gate their intact
                # piece (32) and die_* wreck stages (64/128/256) on gameplay
                # state: show the intact state (cfg_text.fallback_state).
                state = cfg_text.fallback_state(
                    cfg_text.visibility_need(block)
                    for block in re.findall(r"<Transformer>.*?</Transformer>", text, re.S))
                if state:
                    sequence_id, raised = -1, state
                    playing_state = state_clock.steady(state)

            def stance(block):
                """The condition bits *block* is placed under."""
                return transform_steps.first_shown(block, playing_state)

            if timeline and timeline.get("disable_effects"):
                effects_off_cfgs[curr_cfg.lower()] = timeline["id"]
            def own_reason(block, model_id):
                """Why MODEL or CLOTH *block* is not drawn by itself, or ""."""
                # A part the timeline shows and hides is kept and gated per
                # frame (framed adds its gate link); the union would decide
                # it once for the whole loop.
                hidden = (cfg_text.model_hidden_reason(block, sequence_id, raised)
                          if apply_visibility[0]
                          and cfg_text.condition_gate(block, timeline) is None else "")
                hidden = hidden or variant_flags_117.hidden_reason(
                    block, whole, self._variant_mask)
                if not hidden and model_id is not None and model_id in put_away:
                    hidden = (f"feedback actor prop: other sequences use model {model_id}, "
                              "none the actor plays does")
                if not hidden and model_id is not None and model_id in unplayed:
                    hidden = (f"other sequences use model {model_id}, "
                              f"{sequence_id} plays no clip on it")
                return hidden

            undrawn = joint_hosts.undrawn(
                {number: block for _picked, block, _component, number in model_blocks
                 if number is not None},
                {number: own_reason(block, number)
                 for _picked, block, _component, number in model_blocks
                 if number is not None}, stance)
            for (picked, blk, component, model_id), own_look in zip(model_blocks, looks):
                low_p = picked.lower()
                if "_uneven" in low_p and low_p.replace("_uneven", "") in non_uneven:
                    component["resolution_status"] = (
                        "SKIPPED: duplicate _uneven variant; base model is present")
                    trace.append(("model", component["requested_path"], depth,
                                  component["resolution_status"]))
                    continue
                own_hidden = own_reason(blk, model_id)
                blows_by_itself = False
                if game == sail_steps_117.GAME and model_id is None:
                    flags = sail_steps_117.draw_flags(blk, stance(blk), handed)
                    blows_by_itself = sail_steps_117.blows_by_itself(blk, flags)
                    if apply_visibility[0] and not own_hidden:
                        own_hidden = sail_steps_117.hidden_reason(
                            flags, functools.partial(self._first_mesh, picked))
                hidden = own_hidden or joint_hosts.away(blk, undrawn, stance)
                if hidden:
                    # The engine does not draw this part in the playing
                    # sequence (the 1800 airship's destruction hulls drew
                    # over the intact ship). Picking the sequence that shows
                    # it in the viewer rebuilds the package with it.
                    component["resolution_status"] = f"HIDDEN by sequence: {hidden}"
                    if own_hidden:
                        hidden_needs.append(cfg_text.visibility_need(blk))
                    trace.append(("model", component["requested_path"], depth,
                                  component["resolution_status"]))
                    if model_id is not None:
                        hidden_models.append((
                            curr_cfg.lower(), model_id,
                            package_glb.place(parent_mat, blk, stance(blk))))
                    continue
                if len(instances) >= max_instances:
                    component["resolution_status"] = (
                        f"SKIPPED: package placement cap {max_instances} reached")
                    note_limit(curr_cfg, depth, component["resolution_status"])
                    return
                component["local_transform"] = package_glb.orient_components(blk, stance(blk))
                component["entry"] = cfg_entry.of(blk, stance(blk))
                if blows_by_itself:
                    component["entry"][sail_steps_117.OWN_WIND] = True
                owner = (cfg_text.cfg_field(blk, "ConfigType") or "").strip().upper()
                world, follows = package_glb.stood(parent_mat, blk, owner, stance(blk),
                                                   ground, game)
                instances.append((picked, curr_cfg, world, None, own_look or ()))
                component["conversion_key"] = package_glb.instance_key(
                    picked, curr_cfg, None, own_look)
                if not (follows or ground.carried):
                    own_parts.add(len(instances))
                note_share(ground, follows)
                if model_id is not None:
                    model_numbers[len(instances)] = model_id
                    note_places(curr_cfg, model_id, depth)
                    model_placements[model_id] = len(instances)
                    model_hosts.setdefault((curr_cfg.lower(), model_id), len(instances))
                linked_models.append((len(instances), blk, world, model_id))
                if game == "1800" and timeline and timeline.get("clips"):
                    # Its clip follows the package's sequence, not the default
                    # its own CFG would pick (a feedback actor's replaces it).
                    actor_sequences[len(instances)] = feedback_actors.ActorPlayback(sequence_id)
                raised_by = terrain_adapt.height_above(
                    owner, game, world, package_glb.own_height(blk, stance(blk)), ground, follows)
                if raised_by:
                    model_raises[len(instances)] = raised_by
                component["placement_index"] = len(instances)
                component["world_position"] = tuple(world[12:15])
                component["world_matrix"] = tuple(world)

            for placement, blk, world, model_id in linked_models:
                own = framed(blk, parent_mat, world, chain, model_placements, timeline,
                             playing_state, measure)
                clip_gate = (sequence_models.clip_gate(text, timeline, model_id)
                             if actor_played[0] is None
                             and apply_visibility[0] else None)
                if clip_gate is not None:
                    own = own + (clip_gate,)
                if own:
                    rigs[placement] = {"chain": own}
                shares.hang(placement, own)

            # 2070 replaces some Model entries with instanced trees/plants.
            instancing = cfg_text.cfg_section(text, "InstancingModels")
            if instancing is not None:
                for blk in cfg_text.config_blocks(instancing, "INSTANCING_MODEL"):
                    fn_m = re.search(r"<InstancingModel>([^<]+)</InstancingModel>", blk, re.I)
                    if not fn_m:
                        continue
                    target = core._resolve_blender_ref(curr_cfg, fn_m.group(1).strip())
                    picked, confidence = self._pick_ref(
                        target, "rdm", with_confidence=True)
                    if picked and picked.lower().endswith(".bfg"):
                        status = "UNSUPPORTED BFG"
                    elif not picked:
                        status = (f"UNVERIFIED {confidence}; candidate rejected"
                                  if confidence else "MISSING")
                    else:
                        status = f"UNVERIFIED {confidence}: {picked}" if confidence else picked
                    trace.append(("instancing model", target, depth, status))
                    if not picked and confidence:
                        trace.append(("resolver", target, depth,
                                      f"UNVERIFIED {confidence}; candidate rejected"))
                    component = record_component(
                        "instancing_model", target, picked, status,
                        curr_cfg, depth, blk)
                    if not picked or picked.lower().endswith(".bfg"):
                        continue
                    if len(instances) >= max_instances:
                        component["resolution_status"] = (
                            f"SKIPPED: package placement cap {max_instances} reached")
                        note_limit(curr_cfg, depth, component["resolution_status"])
                        return
                    world = package_glb.place(parent_mat, blk, stance(blk))
                    instances.append((picked, curr_cfg, world, None, ()))
                    place(chain)
                    component["placement_index"] = len(instances)
                    component["world_position"] = tuple(world[12:15])
                    component["world_matrix"] = tuple(world)

            # Terrain decals are procedural textured planes, not RDM models.
            # Blender imports these from <Decals>; include them in the package
            # GLB so the viewer shows the same ground/terrain patch.
            decals = cfg_text.cfg_section(text, "Decals")
            if decals is not None:
                for index, blk in enumerate(cfg_text.config_blocks(decals, "DECAL")):
                    if not blk.strip():
                        continue
                    # A decal runs its steps like a MODEL: one that fails hides it
                    # and its details (1800 0x141c9d590, 117 0x142323ff0, analysed).
                    hidden = (cfg_text.model_hidden_reason(blk, sequence_id, raised)
                              if apply_visibility[0]
                              and cfg_text.condition_gate(blk, timeline) is None else "")
                    if hidden:
                        hidden_needs.append(cfg_text.visibility_need(blk))
                    hidden = (hidden or joint_hosts.away(blk, undrawn, stance)
                              or variant_flags_117.hidden_reason(blk, whole, self._variant_mask))
                    if hidden:
                        status = f"HIDDEN by sequence: {hidden}"
                        record_component("decal", "", "", status, curr_cfg, depth, blk)
                        trace.append(("decal", "", depth, status))
                        continue
                    if (include_props and game == "1800"
                            and not place_decal_detail(blk, index, parent_mat, curr_cfg,
                                                       depth, chain, ground)):
                        return
                    if len(instances) >= max_instances:
                        note_limit(curr_cfg, depth,
                                   f"SKIPPED: package placement cap {max_instances} reached")
                        return
                    _root = (getattr(getattr(self, "app", None), "install_path", "")
                             or None)
                    _archive = self.__dict__.get("_archive")
                    _schema = (_archive.material_schema(_root)
                               if _archive is not None
                               and hasattr(_archive, "material_schema") else None)
                    spec = package_glb.decal_spec(
                        curr_cfg, blk, schema=_schema, game=game,
                        install_root=_root)
                    if package_glb.decal_draws_nothing(spec):
                        # Detail-only decals (reed and wheat fields) carry the
                        # engine's transparent placeholder: they only scatter
                        # grass details, and drawn they were a grey sheet.
                        # With cOpacity 0 they were a white one (food_cheese).
                        reason = ("decal is invisible (cOpacity 0)" if spec["invisible"]
                                  else "engine transparent placeholder")
                        _dbg("package", "decal that draws nothing skipped",
                             cfg=curr_cfg, diffuse=spec.get("diffuse", ""), reason=reason)
                        trace.append(("decal", spec.get("diffuse", ""), depth,
                                      f"SKIPPED: {reason}"))
                        continue
                    if spec.get("diffuse") and not self._decal_picture(spec):
                        # The game does not ship the picture (117 granite_blocks: a white
                        # sheet). Both games sample zeros then (null_texture_117,
                        # null_texture_1800). Zero alpha: nothing to see.
                        named = spec["diffuse"].replace("\\", "/")
                        status = f"{UNSHIPPED_TEXTURE}: ground plane in {curr_cfg}; not drawn"
                        _dbg("package", "decal without its picture skipped",
                             cfg=curr_cfg, diffuse=named, reason="the game does not ship it")
                        trace.append(("texture", named, depth, status))
                        continue
                    world = package_glb.mul_mat4(parent_mat, package_glb.decal_matrix(blk, stance(blk)))
                    if package_glb.decal_on_terrain(blk):
                        world[13] = ground.height
                    key = f"__decal__:{len(instances)}:{curr_cfg.lower()}"
                    self._package_decal_specs[key] = spec
                    component = record_component(
                        "decal", spec.get("diffuse", ""), "",
                        f"generated {spec.get('type', 'Terrain')} plane",
                        curr_cfg, depth, blk, world=world, raised=stance(blk))
                    component["conversion_status"] = "generated"
                    instances.append((key, curr_cfg, world, None, ()))
                    # One its sequence shows and hides is gated per frame, like a MODEL.
                    place(chain + entry_gates(blk, timeline))
                    note_share(ground, package_glb.decal_on_terrain(blk))
                    component["placement_index"] = len(instances)
                    trace.append(("decal", spec.get("diffuse", ""), depth,
                                  component["resolution_status"]))

            if not include_props or depth >= max_depth:
                if include_props and depth >= max_depth:
                    note_limit(curr_cfg, depth, f"SKIPPED child CFG walk at depth limit {max_depth}")
                return
            # 2. Placed child CFGs in <Files> and <PropContainers>
            prop_blocks = []
            files = cfg_text.cfg_section(text, "Files")
            if files is not None:
                prop_blocks.extend(
                    ("file", block, "", "")
                    for block in cfg_text.config_blocks(files, "FILE"))
            prop_text = cfg_text.cfg_section(text, "PropContainers")
            if prop_text is not None:
                if game == "1800":
                    containers = cfg_text.config_blocks(prop_text, "PROPCONTAINER")
                else:
                    containers = []
                if containers:
                    # Anno 1800 only: no 117 file has a VariationEnabled one.
                    for container in containers:
                        enabled, probability = variation_enabled(container)
                        props_sub = re.search(r"<Props>(.*?)</Props>", container, re.S | re.I)
                        prop_items = (cfg_text.config_blocks(props_sub.group(1), "PROP")
                                      if props_sub
                                      else cfg_text.config_blocks(container, "PROP"))
                        # The container's own Transformer gates every PROP in
                        # it (IslandEditor ParticleGate: "a gated container
                        # holds back its PROPs"). 1800 battle_cruiser: floating
                        # boards whose COLOR_TRANSFORM is alpha 0 under 64/256
                        # were drawn around the intact ship.
                        header = re.sub(r"<Props\b[^>]*>.*?</Props>", "", container,
                                        flags=re.S | re.I)
                        # An enabled container is a list the game picks one
                        # PROP from (agriculture_colony01_01's "Sombrero":
                        # hat_01..11 with hat_09/10 listed 3 more times as
                        # weights), or none (model_random.PropVariations).
                        picked = (prop_variations.pick(curr_cfg, probability, len(prop_items))
                                  if enabled else None)
                        for position, block in enumerate(prop_items):
                            reason = ("" if not enabled or position == picked else
                                      "SKIPPED PROP of a VariationEnabled PropContainer: "
                                      + ("the roll shows none of them" if picked is None
                                         else "the roll picked another")
                                      + f"; VariationProbability={probability}")
                            prop_blocks.append(
                                ("prop_container", block, reason, header))
                else:
                    # Preserve the existing generic walk for other games and
                    # legacy/incomplete XML without typed PROPCONTAINER nodes.
                    prop_blocks.extend(
                        ("prop_container", block, "", "")
                        for block in cfg_text.config_blocks(prop_text, "PROP")
                        or re.split(r"(?=<Config>\s*<ConfigType>PROP</ConfigType>)",
                                    prop_text, flags=re.I))
            for component_kind, blk, skip_reason, header in prop_blocks:
                if len(instances) >= max_instances:
                    note_limit(curr_cfg, depth,
                               f"SKIPPED child references at placement cap {max_instances}")
                    return
                fn_m = re.search(r"<FileName>([^<]+)</FileName>", blk, re.I)
                if not fn_m:
                    continue
                raw = fn_m.group(1).strip()
                target = core._resolve_blender_ref(curr_cfg, raw)
                low_t = target.lower()
                if low_t.endswith(".rdp") or "/effects/" in low_t or "/lights/" in low_t:
                    status = non_mesh_skip_status(low_t)
                    trace.append(("file/prop", target, depth, status))
                    record_component(
                        component_kind, target, "", status, curr_cfg, depth, blk)
                    continue
                ext = target.rsplit(".", 1)[-1] if "." in target else "cfg"
                # A PROPCONTAINER's own <Transformer> frames every PROP in it,
                # outer first: its ORIENTATION_TRANSFORM places them (1800:
                # 3,811 containers with a non-identity one, 2,867 of them with
                # every PROP at 0) and its BONELINK_TRANSFORM hangs them on a
                # joint (a hat on bone 9 of a walker). Only its gates were read:
                # props stood at the CFG origin, hats at the walkers' feet.
                # 1800's rule (package_glb.prop_container_frame); a 117 container
                # turns each PROP into a FILE of its own (0x1423208b9).
                container_rule = bool(header) and self._game_id() == "1800"
                container_frame = (package_glb.prop_container_frame(header, stance(header))
                                   if container_rule else None)
                frame = (parent_mat if container_frame is None
                         else package_glb.mul_mat4(parent_mat, container_frame))
                if container_rule:
                    frame, _uneven = package_glb.uneven_ground(
                        parent_mat, header, stance(header), frame, ground)
                if component_kind == "file":
                    world, follows = package_glb.stood(frame, blk, "FILE", stance(blk),
                                                       ground, game)
                else:
                    world, follows = package_glb.stood_prop(frame, header, blk, stance(blk),
                                                            ground)
                # Hidden the way a MODEL is (model_hidden_reason): a FILE or
                # PROP the playing sequence never raises (the Clipper's flags
                # need 64; its death sequence 1005 raises 69632), unless the
                # timeline gates it per frame (framed); and pyro_ship_03's
                # burning wrecks, shown on a damaged ship alone.
                sequence_reason = next((
                    cfg_text.model_hidden_reason(gated, sequence_id, raised)
                    for gated in (header, blk)
                    if gated and not skip_reason and apply_visibility[0]
                    and cfg_text.condition_gate(gated, timeline) is None
                    and cfg_text.model_hidden_reason(gated, sequence_id, raised)), "")
                carrier_reason = "" if skip_reason or sequence_reason else (
                    joint_hosts.away(header, undrawn, stance)
                    or joint_hosts.away(blk, undrawn, stance))
                left_out = "" if skip_reason else (
                    (cfg_text.damage_hidden_reason(header) if header else "")
                    or cfg_text.damage_hidden_reason(blk)
                    or variant_flags_117.hidden_reason(blk, whole, self._variant_mask))
                if sequence_reason:
                    hidden_needs.extend(cfg_text.visibility_need(gated)
                                        for gated in (header, blk) if gated)
                hidden_status = (f"HIDDEN by sequence: {sequence_reason or carrier_reason}"
                                 if sequence_reason or carrier_reason
                                 else f"HIDDEN: {left_out}" if left_out else "")
                if skip_reason or hidden_status:
                    trace.append(("hidden" if hidden_status else "prop variation",
                                  target, depth, skip_reason or hidden_status))
                    component = record_component(
                        component_kind, target, "", skip_reason or hidden_status,
                        curr_cfg, depth, blk, world=world)
                    if skip_reason:
                        component["variation_status"] = skip_reason
                    continue
                picked, confidence = self._pick_ref(
                    target, ext, with_confidence=True)
                engine_pick = (
                    self._engine_cfg_path(picked)
                    if picked and picked.lower().endswith(".cfg") else picked)
                shared_evidence = (
                    engine_pick
                    if picked and engine_pick.lower() != picked.lower() else "")
                if picked and picked.lower().endswith(".bfg"):
                    status = "UNSUPPORTED BFG"
                    trace.append(("file/prop", target, depth, "UNSUPPORTED BFG"))
                    if confidence:
                        trace.append(("resolver", target, depth,
                                      f"UNVERIFIED {confidence}: {picked}"))
                    record_component(
                        component_kind, target, picked, status,
                        curr_cfg, depth, blk)
                    continue
                if picked:
                    if shared_evidence and not confidence:
                        status = f"Anno 117 engine shared CFG: {engine_pick}"
                    else:
                        status = (
                            f"UNVERIFIED {confidence}: {picked}"
                            if confidence else picked)
                        if shared_evidence:
                            status += f"; engine shared CFG: {engine_pick}"
                else:
                    status = "MISSING"
                trace.append(("file/prop", target, depth, status))
                if shared_evidence:
                    trace.append((
                        "resolver", target, depth,
                        f"Anno 117 engine CFG: using baked shared/ copy {shared_evidence}"))
                if not picked and confidence:
                    trace.append(("resolver", target, depth,
                                  f"UNVERIFIED {confidence}; candidate rejected"))
                component = record_component(
                    component_kind, target, engine_pick, status,
                    curr_cfg, depth, blk,
                    world=world, raised=stance(blk),
                    resolution_evidence_cfg=shared_evidence)
                if container_rule:
                    component["entry"] = cfg_entry.within(
                        component["entry"], header, stance(header))
                if not picked:
                    continue
                component["world_position"] = tuple(world[12:15])
                component["world_matrix"] = tuple(world)
                # The container's bone link, motion and gates, then the PROP's.
                outer_chain = (framed(header, parent_mat, frame, chain, model_placements,
                                      timeline, playing_state, measure)
                               if container_rule else chain)
                own_chain = framed(blk, parent_mat, world, outer_chain, model_placements,
                                   timeline, playing_state, measure)
                if header and not container_rule:
                    own_chain = own_chain + entry_gates(header, timeline)
                if picked.lower().endswith(".cfg"):
                    below = (package_glb.ground_below(blk, stance(blk), ground, follows)
                             if component_kind == "file" else ground)
                    in_scene = curr_cfg.lower() == scene_layout.SCENE_CFG
                    if in_scene:
                        scene_marks.append((len(instances), picked))
                        package_state[0] = self._package_state(
                            picked, self._asset_default_sequence(picked, trace_id))
                    walk(picked, world, depth + 1, own_chain, sequence, below,
                         *(() if in_scene else (playing_state, whole, (
                             sail_steps_117.draw_flags(blk, stance(blk), handed)
                             if game == sail_steps_117.GAME else 0), measure)))
                elif picked.lower().endswith(".rdm"):
                    instances.append((picked, curr_cfg, world, None, ()))
                    place(own_chain)
                    note_share(ground, follows, own_chain)
                    component["placement_index"] = len(instances)
                elif picked.lower().endswith(".prp"):
                    if not place_prop(picked, component, blk, world, curr_cfg, depth,
                                      own_chain, ground, follows):
                        return

        def mount_turrets():
            """The asset's Attacker turrets on the CFG's .ifo turret dummies
            (turret_mounts); not in the CFG, so the walk never saw them."""
            if game != "1800" or not include_props:
                return
            for turret, block, dummy in self._package_turret_mounts(cfg_path, trace_id):
                world = package_glb.orient_matrix(block)
                picked, _confidence = self._pick_ref(turret, "cfg", with_confidence=True)
                record_component("turret", turret, picked or "",
                                 f"mounted on .ifo dummy {dummy}" if picked else "MISSING",
                                 cfg_path, 1, block, world=world)
                trace.append(("turret", turret, 1, picked and f"on {dummy}" or "MISSING"))
                if picked:
                    walk(picked, world, 1,
                         ground=terrain_adapt.Terrain(world[13]), measure=carrier)

        def mount_ship():
            """The hull pieces and modules of a 117 modular ship; they are in
            its asset, not in the CFG (ship_modules_117)."""
            if game != ship_modules_117.GAME:
                return
            pieces, notes = self._package_ship_pieces(cfg_path, trace_id)
            hosts = [(model, placement) for (_cfg, model), placement in model_hosts.items()]
            joint_names = self._joint_names(instances)
            for piece in pieces:
                chain = ship_modules_117.bone_chain(piece, hosts, joint_names)
                if piece.bone and not chain:
                    notes.append(f"{piece.place}: stands still, no joint {piece.bone}")
                picked, _confidence = self._pick_ref(piece.cfg, "cfg", with_confidence=True)
                component = record_component("ship piece", piece.cfg, picked or "",
                                             piece.place if picked else "MISSING",
                                             cfg_path, 1, "", world=piece.world)
                component["carrier"] = ship_modules_117.carrier(chain, piece.bone)
                trace.append(("ship piece", piece.cfg, 1, piece.place if picked else "MISSING"))
                if picked:
                    walk(picked, piece.world, 1, chain,
                         ground=terrain_adapt.Terrain(piece.world[13]), measure=carrier)
            trace.extend(("ship piece", cfg_path, 1, f"INCOMPLETE: {note}") for note in notes)

        def seat_audience():
            """The crowds in the stands of a 117 race track; they are in its
            asset, on dummies of the CFG's .ifo (audience_117)."""
            if game != audience_117.GAME or not include_props:
                return
            seated, notes = self._package_audience(cfg_path, trace_id)
            for crowd, block, dummy in seated:
                world = package_glb.orient_matrix(block)
                picked, _confidence = self._pick_ref(crowd, "cfg", with_confidence=True)
                record_component("audience", crowd, picked or "",
                                 f"on .ifo dummy {dummy}" if picked else "MISSING",
                                 cfg_path, 1, block, world=world)
                trace.append(("audience", crowd, 1, f"on {dummy}" if picked else "MISSING"))
                if picked:
                    walk(picked, world, 1, ground=terrain_adapt.Terrain(world[13]),
                         measure=carrier)
            trace.extend(("audience", cfg_path, 1, note) for note in notes)

        def mount_parts():
            mount_turrets()
            mount_ship()
            seat_audience()

        def place_feedback_actors():
            """The workers and animals each placed CFG's .fc puts on it
            (feedback_actors), walked like child CFGs playing their own
            sequence and carrying the loop they play (annoFeedback)."""
            # Its people are not among the objects whose probe grids count.
            self._package_probe_cfgs = [
                probe_scene.PlacedCfg(path, tuple(world), depth, ground)
                for (path, world), depth, ground in zip(
                    placed_cfgs, placed_depths, placed_grounds)]
            if not include_props:
                return
            owners = list(zip(placed_cfgs, placed_roots, placed_grounds, placed_shares))
            planned = [self._feedback_actor_cfgs(owner_cfg, trace_id, cfg_path, seen)
                       for (owner_cfg, _world), _root, seen, _share in owners]
            if before_people is not None and instances:
                publish()
                before_people(list(instances), sum(
                    actor_cfg is not None for actors in planned for actor_cfg, *_rest in actors))
            for place, (((owner_cfg, owner_world), root, seen, owner_share), actors) in enumerate(
                    zip(owners, planned)):
                night_of = self._people_nights(owner_cfg, cfg_path, place, trace_id)
                for actor_cfg, actor, note in actors:
                    if cancel_check is not None and cancel_check():
                        return
                    if actor_cfg is None:
                        trace.append(("feedback", owner_cfg, 1, note))
                        continue
                    world = package_glb.mul_mat4(owner_world, actor.matrix)
                    share = 1.0 if actor.on_ground else owner_share
                    if owner_share != 1.0 and shares.exact:
                        shares.exact = feedback_spawn_1800.moves_as_one(
                            self._feedback_document(owner_cfg, trace_id))
                    record_component("feedback actor", actor_cfg, actor_cfg, note,
                                     owner_cfg, 1, "", world=world)
                    first = len(instances) + 1
                    # Two actors share a CFG, so each has hosts of its own.
                    package_hosts = dict(model_hosts)
                    model_hosts.clear()
                    first_hidden = len(hidden_models)
                    if root is not None:
                        scene_marks.append((len(instances), root))
                    sequence = actor.clip_sequence if actor.clip_sequence > 0 else None
                    person = place, actor.config, actor.index
                    if prop_variations is not None:
                        prop_variations.person = person
                    actor_played[0] = (1, feedback_actors.played_sequences(actor))
                    actor_script[0] = actor_sounds.script_runs(actor.timeline)
                    state, package_state[0] = package_state[0], None
                    # The building's stand-in bit is not up on its people.
                    fallback, fallback_bits[0] = fallback_bits[0], 0
                    try:
                        walk(actor_cfg, world, 1, (), sequence,
                             terrain_adapt.Terrain(world[13], carried=True,
                                                   share=share, moves=share))
                    finally:
                        actor_played[0] = None
                        if prop_variations is not None:
                            prop_variations.person = None
                        actor_script[0] = ((), 0.0, 0.0)
                        package_state[0] = state
                        fallback_bits[0] = fallback
                    model_people.update(
                        dict.fromkeys(range(first, len(instances) + 1), person))
                    playback = None
                    size = sizes.record(actor_cfg, self._read_entry(actor_cfg), world)
                    hosts = joint_hosts.Hosts(model_hosts, instances, model_numbers, first,
                                              hidden_models[first_hidden:])
                    model_hosts.update(package_hosts)
                    if (sequence is not None or actor.timeline is not None
                            or size is not None):
                        playback = feedback_actors.ActorPlayback(
                            sequence, actor.timeline, size, owner_world, night_of(actor))
                    placed_actors.append(actor_effects.PlacedActor(
                        actor_cfg, owner_world, world, playback, hosts, size, share))
                    if playback is not None:
                        for placement in range(first, len(instances) + 1):
                            actor_sequences[placement] = playback

        def publish():
            """Tell the build and the window what is placed so far. They get copies:
            the people are walked while the building is already on the screen."""
            self._package_rigs = dict(rigs)
            self._package_model_raises = dict(model_raises)
            self._package_model_numbers = dict(model_numbers)
            self._package_model_people = dict(model_people)
            self._package_places = dict(places)
            self._package_ground = shares
            self._package_actor_sequences = dict(actor_sequences)
            self._package_actors = list(placed_actors)
            self._package_fallback = scene_markers.Fallback(fallback_bits[0], apply_visibility[0])
            self._package_scene_marks = list(scene_marks)
            # Model placements only (no PRP diffs): the engine's effects bit is
            # model instance data (CModelConfig::BuildInstanceData).
            self._package_glow_off = {
                package_glb.instance_key(rdm, owner, diffs, overrides):
                    effects_off_cfgs[owner.lower()]
                for rdm, owner, _world, diffs, overrides in instances
                if diffs is None and owner.lower() in effects_off_cfgs}
            self._package_model_hosts = joint_hosts.Hosts(
                model_hosts, instances, model_numbers, hidden=hidden_models)
            self._last_dep_trace = list(trace)
            self._last_package_components = list(components)
            self._last_package_components_cfg = cfg_path.lower()
            self._last_package_placements = [
                item for item in components if item.get("placement_index") is not None]
            self._last_package_placements_cfg = cfg_path.lower()

            def count(starts):
                return sum(1 for _k, _t, _d, status in trace if status.startswith(starts))
            self._last_dep_counts = {
                "cfg": sum(1 for k, *_ in trace if k == "cfg"),
                "targets": len(trace),
                "missing": sum(1 for _k, _t, _d, status in trace if status == "MISSING"),
                "instances": len(instances), "capped": len(instances) >= max_instances,
                "unsupported": count("UNSUPPORTED BFG"), "unverified": count("UNVERIFIED"),
                "depth_limited": sum(1 for kind, _target, _depth, status in trace
                                     if kind == "limit" and "depth limit" in status.lower()),
                "prop_decode_failed": sum(1 for kind, *_ in trace if kind == "prop decode"),
                "missing_textures": sum(
                    1 for kind, _t, _d, status in trace
                    if kind == "texture" and status.startswith(UNSHIPPED_TEXTURE))}
            self._dep_reports[cfg_path.lower()] = dict(self._last_dep_counts)

        apply_visibility[0] = True
        walk(cfg_path, identity, 0)
        mount_parts()
        # The emptiness test below looks at the object's own parts only:
        # feedback actors placed first kept 117 roman_tower_02 "non-empty",
        # so its hidden tower never fell back to shown (archers in mid-air).
        def rerun_root(bits, visibility):
            """Walk the root again with *bits* raised (or no visibility)."""
            for collected in (instances, trace, components, rigs, model_hosts,
                              hidden_models, placed_cfgs, placed_roots, placed_grounds,
                              placed_shares, placed_depths, own_parts, shares.of, scene_marks,
                              hidden_needs, model_raises, model_numbers, model_people,
                              places):
                collected.clear()
            if prop_variations is not None:
                prop_variations.restart()
            actor_sequences.clear()
            placed_actors.clear()
            fallback_bits[0] = bits
            apply_visibility[0] = visibility
            walk(cfg_path, identity, 0)
            mount_parts()

        def all_hidden():
            return not instances and any(
                str(component.get("resolution_status", "")).startswith("HIDDEN")
                for component in components)

        actors_placed = False
        if all_hidden():
            # Every part waits on a condition the default play never raises
            # (117 wall tower states, quest crowds, turrets, start-invisible
            # effects): an empty preview shows nothing. Raise the lowest
            # needed bit first (the intact tower, not its wreck stages);
            # still empty, show them all, and say why.
            hidden_count = sum(1 for component in components
                               if str(component.get("resolution_status", "")).startswith("HIDDEN"))
            state = cfg_text.fallback_state(hidden_needs)
            if state:
                rerun_root(state, True)
            still_empty = not state or all_hidden()
            if still_empty:
                # Its people may be all there is to see: 1800
                # starting_group_elder_female hides its one part, the plate a
                # click selects the group by, and stands 57 people there.
                place_feedback_actors()
                actors_placed = True
            shown_all = still_empty and not instances
            if shown_all:
                rerun_root(0, False)
                actors_placed = False
                trace.append(("visibility", cfg_path, 0,
                              f"SHOWN: all {hidden_count} part(s) are hidden by the playing "
                              "sequence in game; shown here so the package is not empty"))
            elif still_empty:
                trace.append(("visibility", cfg_path, 0,
                              f"KEPT HIDDEN: all {hidden_count} own part(s), as in game; "
                              "its people are shown"))
            else:
                trace.append(("visibility", cfg_path, 0,
                              f"SHOWN: all {hidden_count} part(s) wait on gameplay conditions; "
                              f"shown in state {state}, the lowest one they need"))
            _dbg("package", "sequence visibility ignored: package would be empty",
                 trace_id=trace_id, cfg=cfg_path, hidden=hidden_count, state=state,
                 all_shown=shown_all)
        if not actors_placed:
            place_feedback_actors()
        if len(instances) >= max_instances:
            note_limit(cfg_path, 0,
                       f"PACKAGE CAPPED at {max_instances} placements; further components may remain")
        publish()
        component_kinds = Counter(
            item.get("kind", "unknown") for item in components)
        placement_kinds = Counter(
            item.get("kind", "unknown") for item in components
            if item.get("placement_index") is not None)
        trace_kinds = Counter(kind for kind, *_rest in trace)
        _dbg("package", "collect nodes", trace_id=trace_id, cfg=cfg_path,
             max_instances=max_instances, max_depth=max_depth,
             **{name: self._last_dep_counts[name] for name in (
                 "instances", "missing", "unsupported", "missing_textures", "unverified",
                 "capped", "prop_decode_failed")},
             ms=round((time.perf_counter() - started) * 1000, 1),
             component_rows=len(components),
             component_kinds=dict(component_kinds),
             placement_kinds=dict(placement_kinds),
             trace_kinds=dict(trace_kinds),
             variation_skipped=sum(
                 1 for row in trace if row[0] == "prop variation"
                 and str(row[3]).startswith("SKIPPED")))
        return instances

    def _collect_cfg_scene_markers(self, cfg_path, max_depth=scene_markers.MAX_DEPTH,
                                   effects=False, **placed):
        """Lights and particles across a CFG tree (see scene_markers.collect_scene_markers)."""
        if "sequence_id" not in placed:
            placed["sequence_id"] = self._package_sequence(cfg_path)
        return scene_markers.collect_scene_markers(
            cfg_path, read_entry=self._cfg_as_placed, engine_cfg_path=self._engine_cfg_path,
            measure=self._unit_scales().measure,
            max_depth=max_depth, effects=effects, variant_mask=self._variant_mask,
            hand_down=self._game_id() == "1800", game=self._game_id(), **placed)

    def _effect_only_box(self, cfg_path, trace_id=""):
        """The box to frame *cfg_path* by when its tree holds particle effects,
        else None. Asked for a package whose walk placed no mesh."""
        if not self._draws_particle_effects():
            return None
        try:
            found = self._collect_cfg_scene_markers(
                cfg_path, effects=True, ground=self._picked_ground(cfg_path),
                **self._as_placed())["particles"]
            box = effect_only.own_box(cfg_text.normalize_cfg(self._read_entry(cfg_path) or ""))
        except Exception as exc:  # noqa: BLE001 - shown as an object without effects
            _dbg_exception("effects", exc, trace_id=trace_id, cfg=cfg_path,
                           stage="look for effects without a model")
            return None
        if found:
            _dbg("effects", "object of effects alone", trace_id=trace_id, cfg=cfg_path,
                 effects=len(found), box=box or "NOT FOUND")
        return box if found else None

    def _shows_effects_alone(self):
        """Whether the open CFG has effects to play and no model."""
        path = self.current_cfg_path
        return bool(path) and path.lower() == getattr(self, "_effect_only_cfg", "")

    def _as_placed(self):
        """What the package walk decided that its lights and effects have to
        follow: its stand-in state and the turrets and ship pieces it mounted."""
        mounted = [(item["resolved_path"], list(item["world_matrix"]), item.get("carrier"))
                   for item in getattr(self, "_last_package_components", None) or ()
                   if item.get("kind") in ("turret", "ship piece") and item.get("resolved_path")]
        return {"fallback": getattr(self, "_package_fallback", None), "mounted": mounted}

    def _joint_names(self, instances):
        """``names(placement)``: the RDM joints of a placement of *instances*."""
        found = {}

        def names(placement):
            source = instances[placement - 1][0].lower()
            if source not in found:
                pair = self.entries.get(source)
                data = self._read_bytes(*pair) if pair else b""
                found[source] = skeleton_joints(data or b"")[0] if skeleton_joints else []
            return found[source]
        return names

    def _actor_effects(self, instances, trace_id="", dark=None):
        """The effects of the package's feedback actors (actor_effects). *dark*:
        a set that gets each (cfg, sequence) under which no lamp burns."""
        found = []
        joint_names = self._joint_names(instances)
        log = self._effect_log(trace_id)
        without = set()  # (cfg, sequence) under which no effect runs
        skipped = Counter()
        for actor in getattr(self, "_package_actors", None) or ():
            def plan(sequence, actor=actor):
                if (actor.cfg, sequence) in without:
                    return []
                markers = self._collect_cfg_scene_markers(
                    actor.cfg, effects=True, sequence_id=sequence,
                    world=actor.world, actor=True, skipped=skipped)
                particles = markers["particles"]
                if dark is not None and not markers["lights"]:
                    dark.add((actor.cfg, sequence))
                if not particles:
                    without.add((actor.cfg, sequence))
                    return []
                state = sequence_models.package_state(
                    cfg_text.normalize_cfg(self._read_entry(actor.cfg) or ""), sequence)
                particle_playback.plan_runs(particles, self._read_entry, state, log=log)
                running = [record for record in particles
                           if record["run"]["mode"] != particle_playback.RUN_OFF]
                if not running:
                    # The plan follows from the CFG and the sequence alone.
                    without.add((actor.cfg, sequence))
                    return []
                particle_playback.hang_on_joints(
                    running, actor.hosts, joint_names, log=log)
                return [record for record in running
                        if record["run"]["mode"] != particle_playback.RUN_OFF]
            records = actor_effects.collect(actor, plan)
            if actor.size is not None:
                for record in records:
                    record["unitScale"] = actor.size
            for record in records:
                record[live_ground.EXTRA] = actor.ground_share
            found.extend(records)
        scene_markers.log_skipped(skipped)
        return found

    def _actor_lights(self, instances, trace_id="", dark=()):
        """The lamps of the package's feedback actors (actor_lamps). *dark*: every
        (cfg, sequence) already known to have none burning (_actor_effects)."""
        found = []
        without = set(dark)
        skipped = Counter()
        for actor in getattr(self, "_package_actors", None) or ():
            def plan(sequence, actor=actor):
                if (actor.cfg, sequence) in without:
                    return []
                found = self._collect_cfg_scene_markers(
                    actor.cfg, sequence_id=sequence, world=actor.world, actor=True,
                    skipped=skipped)
                if not found["lights"]:
                    without.add((actor.cfg, sequence))
                self._hang_lights_on_joints(found, instances, trace_id, actor.hosts)
                return found["lights"]
            records = actor_effects.collect(actor, plan)
            for record in records:
                if actor.size is not None:
                    record["unitScale"] = actor.size
                record[live_ground.EXTRA] = actor.ground_share
            found.extend(records)
        scene_markers.log_skipped(skipped)
        return found

    def _unit_scales(self):
        """The open game's table of how large objects are drawn (unit_scale)."""
        game = self._game_id()
        found = getattr(self, "_unit_scale_table", None)
        if found is None or found.game != str(game):
            found = self._unit_scale_table = unit_scale.table(game, self._read_entry)
        return found

    @staticmethod
    def _effect_log(trace_id):
        return lambda message, **fields: _dbg("effects", message, trace_id=trace_id, **fields)

    def _probe_volume(self, cfg_path, trace_id=""):
        """``(Volume, ProbeRules)`` of the package just walked: the game's soft
        darkening around it (probe_scene). None: a number was NOT FOUND, or it
        is a ship."""
        try:
            rules = probe_scene.rules(self._game_id())
            if rules is None:
                return None
            index, *_rest = self._asset_guid_index_for_game(trace_id)
            if probe_scene.without_ground([
                    record.get("template") for record in
                    _asset_records(index, cfg_path, self._game_id())]):
                return None
            started = time.perf_counter()
            log = functools.partial(_dbg, "lighting", trace_id=trace_id, cfg=cfg_path)
            grids = probe_scene.grids(
                getattr(self, "_package_probe_cfgs", None) or (), rules,
                lambda path: cfg_text.normalize_cfg(self._read_entry(path) or ""),
                self._entry_bytes, log)
            volume = probe_volume.build(grids, rules)
            log("probe volume", grids=len(grids), size=volume.size, layers=volume.layers,
                ms=round((time.perf_counter() - started) * 1000, 1))
            return volume, rules
        except Exception as exc:  # noqa: BLE001 - shown without the darkening
            _dbg_exception("lighting", exc, trace_id=trace_id, cfg=cfg_path,
                           stage="add up the probe grids")
            return None

    def _draws_particle_effects(self) -> bool:
        """Particle effects render for Anno 1800 and 117 (particle_117 for
        how 117 draws them)."""
        return str(getattr(getattr(self, "app", None), "game", "")) in ("1800", "117")

    def _playing_sequence_name(self, cfg_path, trace_id=""):
        """"Work Attack 1" for the sequence the viewer shows, "" for none."""
        text = cfg_text.normalize_cfg(self._read_entry(cfg_path) or "")
        sequence = cfg_text.playing_sequence(text, self._package_sequence(cfg_path, trace_id))
        return (sequence_names.sequence_name(sequence["id"], *self._sequence_name_tables())
                if sequence else "")

    def _phase_effects(self, cfg_path, ifo, trace_id=""):
        """Lights and particles the volcano phase that plays the shown sequence
        switches on at the package's markers *ifo* (phase_effects_117)."""
        boxes = (ifo or {}).get("boxes", ())
        if self._game_id() != phase_effects_117.GAME or not any(
                box.get("tags") for box in boxes):
            return {}
        if ifo.get("mirrored"):
            boxes = ifo_markers.mirror_x(ifo)["boxes"]      # back to the game's side
        name = self._playing_sequence_name(cfg_path, trace_id)
        self._asset_movement_values("speed")        # reads assets.xml once

        def log(message, **fields):
            _dbg("effects", message, trace_id=trace_id, **fields)

        def plan(markers):
            particle_playback.plan_runs(markers["particles"], self._read_entry, None, log=log)
        return phase_effects_117.collect(
            boxes, self._phase_tables[self._game_id()], name,
            phase_effects_117.collector(self._cfg_as_placed, self._engine_cfg_path), plan, log)

    def _lava_scene(self, cfg_path, trace_id=""):
        """The lava rivers around the open volcano or of the open River asset
        (lava_scene_117), or None."""
        if self._game_id() != phase_effects_117.GAME:
            return None

        def log(message, **fields):
            _dbg("lava", message, trace_id=trace_id, cfg=cfg_path, **fields)
        try:
            guids = set(self._cfg_guids(cfg_path, trace_id))
            self._asset_movement_values("speed")        # reads assets.xml once
            tables = self._phase_tables[phase_effects_117.GAME]
            if not guids & (tables.rivers | tables.volcanoes):
                return None
            kept = self.__dict__.get("_lava_finder")
            if kept is None or kept[0] is not self.entries:
                kept = self._lava_finder = self.entries, lava_scene_117.Finder(
                    [path for path in self.entries if path.endswith(".a7m")],
                    lambda path: self._read_bytes(*self.entries[path]),
                    self._read_entry, tables)
            return kept[1].scene(guids, self._playing_sequence_name(cfg_path, trace_id), log)
        except Exception as exc:  # noqa: BLE001 - the model still shows without its lava
            _dbg_exception("lava", exc, trace_id=trace_id, cfg=cfg_path, stage="lava rivers")
            return None

    def _plan_particle_runs(self, cfg_path, scene_markers_found, trace_id=""):
        """Decide how each collected 1800 emitter runs under the playing sequence."""
        state_id = sequence_models.package_state(
            cfg_text.normalize_cfg(self._read_entry(cfg_path) or ""),
            self._package_sequence(cfg_path, trace_id))
        particle_playback.plan_runs(
            scene_markers_found.get("particles") or [], self._read_entry, state_id,
            log=lambda message, **fields: _dbg("effects", message, trace_id=trace_id,
                                                **fields))

    def _hang_particles_on_joints(self, scene_markers_found, instances, trace_id=""):
        """Name the host placement and joint of each joint-hung 1800 emitter.

        A particle's BONELINK_TRANSFORM names its CFG's MODEL by ``ModelID``
        and the joint by ``BoneID`` (an index into that model's RDM skeleton)
        or ``BoneHash``; the viewer poses the emitter with that joint
        (particle_assets.follow_joints).
        """
        hosts = getattr(self, "_package_model_hosts", {}) or {}
        particle_playback.hang_on_joints(
            scene_markers_found.get("particles") or [], hosts, self._joint_names(instances),
            log=self._effect_log(trace_id))

    def _hang_lights_on_joints(self, scene_markers_found, instances, trace_id="",
                               hosts=None):
        """Resolve each BONELINK light to its host placement and joint name.

        1800 lights use BoneID (heavy_01/02 forge lights, harbor and elevator
        lamps); 117 lights use BoneHash. The viewer binds the own transform to
        the host rig's joint and places the light on every posed frame.
        *hosts*: a feedback actor's own (None: the package's).
        A light of a held file (``heldLink``) hangs on its holder's joint. One
        whose model is not drawn is left out (joint_hosts).
        """
        if hosts is None:
            hosts = getattr(self, "_package_model_hosts", {}) or {}
        names_of = {}
        dark = set()

        def joint_names(placement):
            pair = self.entries.get(instances[placement - 1][0].lower())
            data = self._read_bytes(*pair) if pair else b""
            return list(skeleton_joints(data or b"")[0]) if skeleton_joints else []

        for light in scene_markers_found.get("lights") or ():
            held = light.get("heldLink")
            if held:
                key = (str(held["cfg"]).lower(), held["model"])
                placement = joint_hosts.placement(
                    hosts, key, light.pop(joint_hosts.WORLD, None))
                if placement == joint_hosts.NOT_DRAWN:
                    dark.add(id(light))
                    continue
                name = particle_playback.joint_name(
                    joint_names(placement), held["joint"],
                    package_glb.bone_hash) if placement is not None else None
                if name:
                    light["joint"] = {"placement": placement, "name": name}
                continue
            link_data = light.get("boneLink")
            if not isinstance(link_data, dict):
                continue
            try:
                link = package_glb.BoneLink(
                    model=int(link_data.get("model")),
                    hash=(int(link_data["hash"]) if link_data.get("hash") is not None else None),
                    bone=(int(link_data["bone"]) if link_data.get("bone") is not None else None),
                    skeleton=int(link_data.get("skeleton") or 0))
            except (TypeError, ValueError):
                continue
            key = (str(light.get("cfg", "")).lower(), link.model)
            placement = joint_hosts.placement(hosts, key, light.pop(joint_hosts.WORLD, None))
            if placement == joint_hosts.NOT_DRAWN:
                dark.add(id(light))
                continue
            name = None
            if placement is not None:
                if placement not in names_of:
                    names_of[placement] = joint_names(placement)
                names = names_of[placement]
                if link.hash is not None:
                    name = next((n for n in names if n and package_glb.bone_hash(n) == link.hash),
                                None)
                elif link.bone is not None and 0 <= link.bone < len(names):
                    name = names[link.bone]
            if not name:
                _dbg("anim", "light joint unresolved", trace_id=trace_id,
                     cfg=light.get("cfg", ""), name=light.get("name", ""),
                     model=link.model, bone=link.bone, bone_hash=link.hash,
                     reason=("host model is not placed" if placement is None
                             else "joint not in host"))
                continue
            light["joint"] = {"placement": placement, "name": name}
            _dbg("anim", "light hung on joint", trace_id=trace_id,
                 cfg=light.get("cfg", ""), name=light.get("name", ""),
                 placement=placement, joint=name)
        if dark:
            _dbg("anim", "lights left out: their model is not drawn", trace_id=trace_id,
                 count=len(dark))
            scene_markers_found["lights"] = [
                light for light in scene_markers_found["lights"] if id(light) not in dark]

    def _effect_files(self, trace_id=""):
        """How particle_assets.load_emitters reads the open game's effects."""
        game = str(getattr(getattr(self, "app", None), "game", "1800"))
        # One cache per game: the two games' archive paths are separate worlds.
        cache = self.__dict__.setdefault("_particle_effect_caches", {}).setdefault(
            game, particle_assets.EffectCache())

        def read_bytes(path):
            pair = self.entries.get(path)
            return self._read_bytes(pair[0], pair[1]) if pair else None

        def decode_texture(key):
            data = read_bytes(key)
            if not data:
                return None
            try:
                return decode_image(data, None, suffix=os.path.splitext(key)[1],
                                    keep_alpha=True)
            except Exception as exc:  # noqa: BLE001 - one bad texture skips one material
                _dbg_exception("effects", exc, trace_id=trace_id, texture=key)
                return None

        return {"read_bytes": read_bytes, "decode_texture": decode_texture, "cache": cache,
                "resolve_texture": lambda source: self._pick_ref(source, "dds") or "",
                "game": game}

    def _load_fire(self):
        """The fire of the open game for the slicing tool's burning hole (burn_fire)."""
        return self._load_own(burn_fire, "burning hole")

    def _load_dust(self):
        """The open game's dust for the floors of the exploded view (floor_dust)."""
        return self._load_own(floor_dust, "dust of the floors")

    def _load_own(self, module, what):
        """``(kind -> its fires, EffectSet)`` of the SOURCES of *module* (burn_fire.loaded)."""
        def note(message, **fields):
            _dbg("effects", message, **fields)
        try:
            files = self._effect_files()
            wanted = module.records(
                files["game"], lambda path: self._read_entry(self._engine_cfg_path(path)))
            for kind, sources in module.SOURCES.get(files["game"], {}).items():
                if len(wanted.get(kind, ())) < len(sources):
                    note("effect skipped", level="WARN", reason=f"NOT FOUND for the {what}",
                         kind=kind)
            records = [record for fires in wanted.values() for fire in fires for record in fire]
            found = particle_assets.load_emitters(records, log=note, **files)
            for effect in {id(own.effect): own.effect for own in found.emitters}.values():
                effect.make_ready()
        except Exception as exc:  # noqa: BLE001 - the tool works without its effect
            _dbg_exception("effects", exc, stage=what)
            return {}, None
        return burn_fire.loaded(wanted, found.emitters), found

    def _load_debris(self):
        """The open game's debris for floors that land (debris.Kind), read once for a game."""
        game = str(self._effect_files()["game"])
        kept = self.__dict__.setdefault("_debris_of", {})
        if game not in kept:
            kept[game] = debris.load(self, game, lambda message, **fields: _dbg(
                "effects", message, **fields))
        return kept[game]

    def _load_artillery(self):
        """The open game's gun for the Show menu (artillery.Artillery), read once for a game;
        None when a part of it is NOT FOUND: then nobody is seen who fires."""
        game = str(self._game_id())
        kept = self.__dict__.setdefault("_artillery_of", {})
        if game not in kept:
            loads = {own.GAME: own for own in (artillery_1800, artillery_117)}.get(game)
            try:
                kept[game] = loads and loads.load(
                    self, self._read_bytes(*self.entries[loads.ASSETS]),
                    lambda message, **fields: _dbg("effects", message, **fields))
            except Exception as exc:  # noqa: BLE001 - the shells still come
                _dbg_exception("effects", exc, stage="artillery")
                kept[game] = None
        return kept[game]

    def _load_ground_marks(self):
        """The open game's pictures of what a collapse leaves on the ground, read once."""
        game = str(self._effect_files()["game"])
        kept = self.__dict__.setdefault("_ground_marks_of", {})
        if game not in kept:
            kept[game] = ground_marks.load(self, game, lambda message, **fields: _dbg(
                "effects", message, **fields))
        return kept[game]

    def _load_archers(self):
        """The volley.Troop that lights the slicing tool's burning hole (Anno 117)."""
        try:
            return troop_117.load(self, lambda message, **fields: _dbg(
                "effects", message, **fields))
        except Exception as exc:  # noqa: BLE001 - the hole burns without them
            _dbg_exception("effects", exc, stage="archers of the burning hole")
            return None

    def _load_particle_effects(self, model, cfg_path, trace_id=""):
        """The package's runnable 1800 effects with their textures (an EffectSet)."""
        files = self._effect_files(trace_id)
        started = time.perf_counter()
        left_out = []

        def note(message, **fields):
            if message == "effect skipped":
                left_out.append(str(fields.get("reason")))
            _dbg("effects", message, trace_id=trace_id, **fields)

        found = particle_assets.load_emitters(
            getattr(model, "anno_particles", None) or [], log=note, **files)
        particle_assets.follow_joints(
            found, getattr(model, "skin", None), getattr(model, "skin_parts", None),
            log=lambda message, **fields: _dbg("effects", message, trace_id=trace_id,
                                                **fields))
        _dbg("effects", "package effects ready", trace_id=trace_id, cfg=cfg_path,
             emitters=len(found.emitters), textures=len(found.images),
             entries=len(getattr(model, "anno_particles", None) or ()),
             ms=round((time.perf_counter() - started) * 1000, 1))
        if getattr(model, "effect_box", None):
            self._prepare_effects_alone(model, found, left_out, trace_id)
        return found

    @staticmethod
    def _repeat_pieces(model):
        """Broken pieces without a timeline fly again, in step with their dust."""
        takes = getattr(model, "piece_seconds", 0.0)
        if takes > 0.0:
            emitters = getattr(getattr(model, "particle_effects", None), "emitters", ())
            model.piece_repeat = effect_only.replay(
                emitters, effect_only.whole_rounds(emitters, takes))
            model.effect_note = (
                f"flies apart once in the game; repeated here every {model.piece_repeat:.1f} s")

    @staticmethod
    def _prepare_effects_alone(model, found, left_out, trace_id=""):
        """Frame and repeat the effects of an object without a model, or say
        why it shows none (*left_out*: the reasons its entries were skipped)."""
        if found:
            repeats = effect_only.replay(found.emitters)
            seen = effect_only.seen_box(found)
            model.effect_box = seen or model.effect_box
            model.effect_note = (f"plays once in the game; repeated here every {repeats:.1f} s"
                                 if repeats else "")
            _dbg("effects", "effects alone framed", trace_id=trace_id, box=model.effect_box,
                 measured=seen is not None, repeats=round(repeats, 3))
        elif effect_only.waits_for_sequence(model.anno_particles):
            model.effect_note = "its effects play in another sequence: pick one"
        else:
            raise ValueError(f"{NOTHING_TO_DRAW}: this object is particle effects without a "
                             f"model, and none of them shows ({'; '.join(sorted(set(left_out)))}).")

    def _feedback_document(self, cfg_path, trace_id=""):
        """The .fc beside *cfg_path* (or beside its data/ copy for a 117
        shared/ CFG) as a feedback_actors.Document, or None. Cached."""
        cache = self.__dict__.setdefault("_feedback_documents", {})
        key = cfg_path.lower()
        if (self._game_id(), key) in cache:
            return cache[self._game_id(), key]
        document = None
        candidates = [feedback_actors.fc_path(cfg_path)]
        if key.startswith("shared/"):
            candidates.append("data/" + candidates[0][len("shared/"):])
        path = next((c for c in candidates if c and c in self.entries), "")
        if path:
            try:
                text = fc_codec.read_fc(self._read_bytes(*self.entries[path]))
                document = feedback_actors.read(text.decode("utf-8", "replace"))
            except Exception as exc:  # noqa: BLE001 - one bad .fc only loses its actors
                _dbg("feedback", "fc unreadable", trace_id=trace_id, path=path, error=str(exc))
        cache[self._game_id(), key] = document
        return document

    def _feedback_actor_cfgs(self, owner_cfg, trace_id="", package="", ground=0.0):
        """``(actor cfg or None, placement, note)`` for each actor the .fc
        beside *owner_cfg* places, for the *package* being built (which may
        no longer be the one that is open).

        *placement* is a ``feedback_actors.Actor``: its matrix positions the
        actor, ``clip_sequence`` names the sequence its part plays and
        ``timeline`` is the loop the viewer plays (walks, turns, show/hide).
        """
        document = self._feedback_document(owner_cfg, trace_id)
        if document is None or not document.configs:
            return []
        index, _status, _path, _archive = self._asset_guid_index_for_game(trace_id)
        by_guid = self._feedback_variations(index)
        states = self.__dict__.setdefault("_feedback_states_seen", {})
        package = (package or getattr(self, "current_cfg_path", "") or "").lower()
        seen = states.setdefault(package, set())
        for config in document.configs:
            seen.update(key for key in config.loops
                        if 0 <= key < len(feedback_actors.SEQUENCE_TYPES))
        state = self._feedback_state_type(owner_cfg, document, package)
        if self._picked_feedback_state(package) is None:
            self.__dict__.setdefault("_feedback_states_played", {}).setdefault(package, state)
        plan = self._feedback_plan(document, state, owner_cfg, by_guid, trace_id, ground)
        found = []
        for actor in plan.actors:
            variations = by_guid.get(str(actor.guid)) or ()
            if not variations:
                found.append((None, actor,
                              f"SKIPPED feedback actor: GUID {actor.guid} has no model CFG"))
                continue
            _number, cfg = variations[feedback_actors.variation_index(
                actor.variation, len(variations))]
            found.append((cfg, actor,
                          f"feedback actor {actor.index} of config {actor.config}, at "
                          f"{actor.dummy or 'the object origin'}, sequence {actor.sequence_id}"
                          f"{'' if actor.plans_movement else ' (stands still)'}"))
        _dbg("feedback", "actors planned", trace_id=trace_id, cfg=owner_cfg,
             state=feedback_actors.SEQUENCE_TYPES[state],
             actors=len(plan.actors), placed=sum(1 for cfg, *_ in found if cfg),
             timelines=sum(1 for _cfg, actor, *_ in found
                           if actor.timeline is not None),
             waiting=getattr(plan, "waiting", 0), jumps=getattr(plan, "jumps", 0),
             skipped=[reason for _number, reason in plan.skipped][:8])
        return found

    def _people_nights(self, owner_cfg, package, place, trace_id=""):
        """``night_of(actor)``: when somebody whom the .fc beside *owner_cfg*, the *place*-th
        object of *package*, puts there is out (night_people.Night; None: always)."""
        document = self._feedback_document(owner_cfg, trace_id)
        if document is None:
            return lambda _actor: None
        # What stands inside a building is no object of its own to the game.
        guids = self._cfg_guids(owner_cfg, trace_id) or self._cfg_guids(package, trace_id)
        self._feedback_states()                     # reads assets.xml once
        table = self._night_tables[self._game_id()]

        def night_of(actor):
            if document.configs[actor.config].is_always_visible_actor:
                return None
            lot = table.lot(package.lower(), place, actor.config, actor.index)
            return table.night(guids[0] if guids else None, actor.guid, lot)
        return night_of

    def _feedback_plan(self, document, state, owner_cfg, by_guid, trace_id="", ground=0.0):
        """The actors *owner_cfg*'s .fc *document* places in *state*: planned
        by the game's own decoded rules; on 1800, an exe whose numbers are NOT
        FOUND leaves the older feedback_actors.plan. *ground*: the ground's
        height seen from the object."""
        if self._game_id() == feedback_sources_1800.GAME:
            plan = feedback_sources_1800.plan(self, document, state, owner_cfg, by_guid,
                                              trace_id, ground)
            if plan is not None:
                return plan
        else:
            plan = feedback_sources_117.plan(self, document, state, owner_cfg, by_guid, ground)
            # Never the older plan: that one follows Anno 1800's rules.
            return plan if plan is not None else feedback_actors.Plan(
                [], [(0, "NOT FOUND: a number of Anno117.exe or its sequence events")])
        _dbg("feedback", "numbers NOT FOUND in the exe: older plan used",
             trace_id=trace_id, cfg=owner_cfg, game=self._game_id())
        return feedback_actors.plan(
            document, state,
            sequence_seconds=lambda guid, variation, sequence: self._feedback_sequence_seconds(
                by_guid, guid, variation, sequence, trace_id),
            walk_speed=self._actor_forward_speeds().get,
            walk_acceleration=self._actor_accelerations().get,
            walk_motion=self._actor_walk_motion(),
            turn_speed=self._movement_numbers("turn_in_place").get,
            sequence_speed=lambda guid, variation, sequence: self._feedback_sequence_speed(
                by_guid, guid, variation, sequence))

    # Where each game keeps an asset's movement values: (asset folder,
    # property, {kind: field}). Each game's names are what its own descriptor
    # reads: 1800 0x14402c010, 117 0x14456d220.
    _MOVEMENT_FIELDS = {
        "1800": ("data/config/export/main/asset/", "Walking",
                 {"speed": "ForwardSpeed", "acceleration": "Acceleration",
                  "deceleration": "Deceleration", "turn_radius": "TurnRadius",
                  "turn_slowdown": "TurnDeceleration", "turn_in_place": "TurnSpeedInPlace",
                  "turn_speed": "TurnSpeed", "turn_movement": "TurnMovement",
                  "curve_density": "CurveSegmentDensity",
                  "force_primitive": "ForcePrimitiveMovement"}),
        "117": ("data/base/config/export/", "Movement",
                {"speed": "BaseSpeed", "acceleration": "Acceleration",
                 "deceleration": "Deceleration", "turn_radius": "TurnCornerRadius",
                 "turn_slowdown": "TurnDecelerationFactor",
                 "turn_in_place": "SpotTurnRotationSpeed", "turn_speed": "RotationSpeed",
                 "turn_movement": "RotateWhileMovingFactor"}),
    }

    def _actor_forward_speeds(self):
        """``{guid: base walk speed}``: sub_14402c010 sets a walker's speed to
        SpeedFactorF x the asset's ``Walking/ForwardSpeed`` (1800)."""
        return self._movement_numbers("speed")

    def _actor_accelerations(self):
        """``{guid: walk Acceleration}``, the start-up ramp sub_141c17090
        applies (same property in both games)."""
        return self._movement_numbers("acceleration")

    def _actor_walk_motion(self):
        """``guid -> (Deceleration, TurnRadius, TurnDeceleration)`` or None:
        the braking and corner values sub_141c17090 plans a walk with
        (117: TurnCornerRadius, TurnDecelerationFactor)."""
        tables = [self._movement_numbers(kind)
                  for kind in ("deceleration", "turn_radius", "turn_slowdown")]

        def motion(guid):
            values = [table.get(guid) for table in tables]
            return None if None in values else (abs(values[0]), values[1], values[2])
        return motion

    def _movement_numbers_cached(self, kind):
        cache = self.__dict__.setdefault("_movement_number_tables", {})
        key = (self._game_id(), kind)
        if key not in cache:
            cache[key] = self._movement_numbers(kind)
        return cache[key]

    def _movement_numbers(self, kind):
        numbers = {}
        for guid, value in self._asset_movement_values(kind).items():
            try:
                numbers[guid] = float(value)
            except (TypeError, ValueError):
                continue
        return numbers

    def _asset_movement_values(self, kind):
        """``{guid: value}`` of one movement field for the open game's assets,
        read once from the game's XML.

        The value is the asset's own, else its BaseAssetGUID parent's, else
        its template's (templates.xml), else the property default
        (properties.xml DefaultValues). Inhabitant and LandAnimal set no
        speed, so feedback people and animals walk at the default.
        """
        game = self._game_id()
        cache = self.__dict__.setdefault("_movement_values", {})
        if (game, kind) in cache:
            return cache[(game, kind)]
        fields = self._MOVEMENT_FIELDS.get(game)
        if fields is None or kind not in fields[2]:
            cache[(game, kind)] = {}
            return cache[(game, kind)]
        folder, prop, names = fields
        value_in = _section_value_reader(prop, names[kind])
        default = value_in(self._small_game_xml(game, folder + "properties.xml"))
        by_template = {}
        for name, block in _template_blocks(self._small_game_xml(game, folder + "templates.xml")):
            value = value_in(block)
            if value is not None:
                by_template[name] = value
        assets = self._movement_assets(game, folder, prop)
        parent = {key: base for key, (_, base, _) in assets.items() if base is not None}
        template_of = {key: template for key, (template, _, _) in assets.items()}
        own = {}
        for key, (_, _, sections) in assets.items():
            value = value_in(sections) if sections else None
            if value is not None:
                own[key] = value

        def resolve(key, depth=0):
            if key in own:
                return own[key]
            if key in parent and depth < 16:
                return resolve(parent[key], depth + 1)
            return by_template.get(template_of.get(key, ""))

        table = {}
        for key in template_of:
            value = resolve(key)
            if value is None:
                value = default
            if value is not None:
                table[key] = value
        cache[(game, kind)] = table
        self.__dict__.setdefault("_asset_parent_cache", {})[game] = parent
        _dbg("assets", "movement values", kind=kind, game=game, assets=len(table),
             default=default, own=len(own), templates=len(by_template))
        return table

    def _movement_assets(self, game, folder, prop):
        """``{guid: (template, BaseAssetGUID or None, its <prop> sections)}``
        of the game's assets.xml, split once for every movement field (each
        field used to rescan all ~96k asset blocks: about 10 s per field on
        1800)."""
        cache = self.__dict__.setdefault("_movement_asset_cache", {})
        if (game, prop) not in cache:
            path = folder + "assets.xml"
            fields = self._MOVEMENT_FIELDS.get(game)
            if fields is not None and fields[:2] == (folder, prop):
                self._assets_xml_pass(game, path)
            else:
                cache[(game, prop)] = _movement_asset_split(self._asset_xml(path), prop)
        return cache[(game, prop)]

    def _asset_parents(self):
        """``{guid: BaseAssetGUID}`` of the open game's assets (read with the
        movement values, which parse the same assets.xml pass)."""
        self._asset_movement_values("speed")
        return self.__dict__.get("_asset_parent_cache", {}).get(self._game_id(), {})

    def _feedback_variations(self, index):
        """``{guid: variations}`` for feedback actors, with an asset that has
        no Object/Variations of its own taking its BaseAssetGUID parent's.

        Assets such as production_worker_free_area (102433, parent 1000155)
        inherit their model from the parent asset, as the engine's asset
        inheritance does; without this 16 1800 actors were skipped.
        """
        by_guid = _variations_by_guid(index or {})
        parents = self._asset_parents()
        inherited = 0
        for guid, parent in parents.items():
            if str(guid) in by_guid:
                continue
            seen = 0
            while parent is not None and str(parent) not in by_guid and seen < 16:
                parent, seen = parents.get(parent), seen + 1
            if parent is not None and str(parent) in by_guid:
                by_guid[str(guid)] = by_guid[str(parent)]
                inherited += 1
        _dbg("feedback", "variations inherited", count=inherited)
        return by_guid

    def _feedback_sequence_seconds(self, by_guid, guid, variation, sequence, trace_id=""):
        """Wall seconds one pass of *sequence* takes on a feedback actor (its
        model CFG's clip, run at the sequence's Speed; without a skeletal clip,
        the sequence's own CFG length), or None when the CFG lacks it.

        A count-based play element lasts count x this (BRDI/BRDO vfunc2):
        1800 13,420 and 117 11,706 such elements used a 2 s stand-in.
        """
        variations = by_guid.get(str(guid)) or ()
        if not variations:
            return None
        _number, cfg = variations[feedback_actors.variation_index(variation, len(variations))]
        cache = self.__dict__.setdefault("_feedback_seconds_cache", {})
        key = (self._game_id(), cfg.lower(), int(sequence))
        if key in cache:
            return cache[key]
        seconds = None
        try:
            text = self._read_entry(cfg) or ""
            models = [path for kind_name, path, _transform
                      in self._cfg_model_rows(cfg, text) if kind_name == "model"]
            if models:
                clip, _clip_path, timing = self._model_animation_clip(
                    models[0], cfg, trace_id=trace_id, sequence=int(sequence))
                if clip is not None:
                    from rdm_skin import sequence_length
                    speed = float((timing or {}).get("speed") or 1.0)
                    seconds = sequence_length(timing, clip) / (speed if speed > 0.0 else 1.0)
            if not seconds:
                # No skeletal clip (a rigid fountain, a condition-only
                # sequence): the sequence still exists and lasts its own
                # length, so a count-based step plays count x that, not 0.
                seconds = _cfg_sequence_seconds(text, int(sequence))
        except Exception as exc:  # noqa: BLE001 - the 2 s stand-in stays, logged
            _dbg_exception("feedback", exc, trace_id=trace_id, cfg=cfg,
                           sequence=sequence, stage="feedback sequence length")
        cache[key] = seconds if seconds and seconds > 0.0 else None
        return cache[key]

    def _feedback_sequence_speed(self, by_guid, guid, variation, sequence):
        """The <Speed> of *sequence* in a feedback actor's model CFG, or None.

        A walk with SpeedFactorF 0 moves at this factor (see
        feedback_actors._speed_factor).
        """
        variations = by_guid.get(str(guid)) or ()
        if not variations:
            return None
        _number, cfg = variations[feedback_actors.variation_index(variation, len(variations))]
        cache = self.__dict__.setdefault("_feedback_speed_cache", {})
        key = (self._game_id(), cfg.lower())
        if key not in cache:
            try:
                text = self._read_entry(cfg) or "" if cfg in self.entries else ""
                cache[key] = {row["id"]: row["speed"] for row in cfg_text.cfg_sequences(text)}
            except Exception as exc:  # noqa: BLE001 - the factor falls back to 1, logged
                _dbg_exception("feedback", exc, cfg=cfg, stage="feedback sequence speed")
                cache[key] = {}
        return cache[key].get(int(sequence))

    def _package_turret_mounts(self, cfg_path, trace_id=""):
        """``[(turret cfg, placement block, dummy)]`` for *cfg_path*'s asset
        (turret_mounts.mounts), or [] when it has none or data is missing."""
        try:
            index, status, _path, _archive = self._asset_guid_index_for_game(
                trace_id=trace_id)
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path,
                           stage="turret asset lookup")
            return []
        records = (index or {}).get(cfg_path.lower()) if status == "ready" else None
        turrets = turret_mounts.asset_turrets(cfg_path, records)
        if not turrets:
            return []
        pair = self.entries.get((posixpath.splitext(cfg_path)[0] + ".ifo").lower())
        if not pair:
            _dbg("package", "turrets without an ifo", trace_id=trace_id, cfg=cfg_path)
            return []
        try:
            text = self._expand_anno_xml_closers(
                self._read_bytes(*pair).decode("utf-8", "replace"))
            found = turret_mounts.mounts(text, list(turrets))
        except (ifo_markers.IfoParseError, OSError) as exc:
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path,
                           stage="turret dummies")
            return []
        _dbg("package", "turret mounts", trace_id=trace_id, cfg=cfg_path,
             turrets=len(turrets), mounted=len(found))
        return found

    def _places_beside(self, cfg_path, trace_id=""):
        """``(places per MODEL, notes)`` from the .bfg beside *cfg_path*
        (audience_117.places)."""
        data = self._read_entry_bytes(posixpath.splitext(cfg_path)[0] + ".bfg")
        if not data:
            return [], []
        try:
            found, tinted = audience_117.places(data)
        except (filedb_tree.BadFile, struct.error) as exc:
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path, stage="places")
            return [], [f"places not readable: {exc}"]
        if any(found):
            _dbg("package", "figures drawn at places", trace_id=trace_id, cfg=cfg_path,
                 figures=sum(map(bool, found)), places=sum(map(len, found)) // 48)
        return found, [f"NOT DRAWN: the colours of {tinted} places"] if tinted else []

    def _place_levels(self, model, trace_id=""):
        """The simpler meshes of the people of *model* (crowd_levels_117), or None."""
        people = gl_place_levels.sources(model)
        if self._game_id() != crowd_levels_117.GAME or not people:
            return None
        rules = crowd_levels_117.rules()
        if rules is None:
            return None
        figures, failed = {}, {}
        for path in {model.material_info[material]["model_path"].lower()
                     for material in people}:
            try:
                figures[path] = crowd_levels_117.figure(self._read_entry_bytes, path, rules)
            except (rdm_mesh.RdmError, struct.error, TypeError) as exc:
                failed[path] = f"{type(exc).__name__}: {exc}"
        figures = {path: figure for path, figure in figures.items() if figure}
        _dbg("package", "simpler meshes of the people", trace_id=trace_id,
             figures=len(figures), failed=failed)
        return crowd_levels_117.Chooser(rules, figures) if figures else None

    def _package_audience(self, cfg_path, trace_id=""):
        """``(seated, notes)``: the crowds of *cfg_path*'s asset, a full house
        (audience_117.full_house)."""
        try:
            index, status, _path, _archive = self._asset_guid_index_for_game(trace_id=trace_id)
            records = _asset_records(index, cfg_path, self._game_id()) if status == "ready" else ()
            stands = next((record["stands"] for record in records
                           if record.get("stands")), ())
            if not stands:
                return [], []
            seated, missing = audience_117.full_house(
                self._sibling_ifo(cfg_path)
                or self._sibling_ifo(cfg_twins.source_name(cfg_path, self._game_id())), stands)
        except (ifo_markers.IfoParseError, OSError) as exc:
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path, stage="audience")
            return [], [f"audience not seated: {exc}"]
        _dbg("package", "audience seated", trace_id=trace_id, cfg=cfg_path,
             stands=len(seated), missing=missing)
        return seated, [f"NOT SEATED: no place or crowd for {name}" for name in missing]

    def _package_ifo_markers(self, cfg_path, trace_id=""):
        """Dummies, hit boxes and blockers from the CFG's sibling .ifo, in the
        package's (X-mirrored for 1800/117) space; None when there is none.
        A scene's are every asset's, moved to where it stands (one
        IFO overlay for the whole scene)."""
        if str(cfg_path).lower() == scene_layout.SCENE_CFG:
            merged = scene_layout.merged_markers(
                (self._package_ifo_markers(entry.cfg, trace_id), entry)
                for entry in self._scene_entries())
            if merged is not None:
                merged["mirrored"] = self._scene_mirrored()
                merged["path"] = scene_layout.SCENE_CFG
                _dbg("scene", "scene ifo markers", trace_id=trace_id,
                     **ifo_markers.summary(merged))
            return merged
        ifo_path = posixpath.splitext(cfg_path)[0] + ".ifo"
        # 117 ships it beside the data/ CFG, not beside the shared/ copy.
        pair = (self.entries.get(ifo_path.lower())
                or self.entries.get(cfg_twins.source_name(ifo_path, self._game_id())))
        if not pair:
            _dbg("scene", "no ifo for package", trace_id=trace_id, cfg=cfg_path)
            return None
        try:
            text = self._read_bytes(*pair).decode("utf-8", "replace")
            markers = ifo_markers.parse_ifo(self._expand_anno_xml_closers(
                ifo_markers.drop_repeated_tags(text)))
        except (ifo_markers.IfoParseError, OSError) as exc:
            _dbg_exception("scene", exc, trace_id=trace_id, ifo=ifo_path,
                           stage="parse ifo markers")
            return None
        if package_glb.uses_anno_1800_mesh_mirror(getattr(getattr(self, "app", None), "game", "")):
            markers = ifo_markers.mirror_x(markers)
            markers["mirrored"] = True
        markers["path"] = ifo_path
        _dbg("scene", "ifo markers", trace_id=trace_id, ifo=ifo_path,
             **ifo_markers.summary(markers))
        return markers

    def _decal_picture(self, spec):
        """The game file of a decal's colour picture, "" when the game ships none."""
        target = core._resolve_blender_ref(spec["owner_cfg"], spec["diffuse"])
        ext = target.rsplit(".", 1)[-1] if "." in target else "dds"
        return self._pick_ref(target, "dds") or self._pick_ref(target, ext) or ""

    def _write_decal_glb(self, spec, folder, index):
        """A textured 2x2 decal plane as a small self-contained GLB: a glb_io.Glb
        when *folder* is None, else written there and its path returned."""
        positions = (-1.0, 0.0, -1.0, 1.0, 0.0, -1.0,
                     1.0, 0.0, 1.0, -1.0, 0.0, 1.0)
        normals = (0.0, 1.0, 0.0) * 4
        uvs = (0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0)
        indices = (0, 1, 2, 0, 2, 3)
        bin_parts = []

        def add_floats(values, kind, count):
            data = struct.pack("<" + "f" * len(values), *values)
            offset = sum(len(part) for part in bin_parts)
            padding = (-offset) % 4
            if padding:
                bin_parts.append(b"\x00" * padding)
            at = sum(len(part) for part in bin_parts)
            bin_parts.append(data)
            views.append({"buffer": 0, "byteOffset": at, "byteLength": len(data)})
            accessors.append({
                "bufferView": len(views) - 1, "componentType": 5126,
                "count": len(values) // count, "type": kind})
            return len(accessors) - 1

        views = []
        accessors = []
        pos_acc = add_floats(positions, "VEC3", 3)
        normal_acc = add_floats(normals, "VEC3", 3)
        uv_acc = add_floats(uvs, "VEC2", 2)
        index_data = struct.pack("<6H", *indices)
        while sum(len(part) for part in bin_parts) % 2:
            bin_parts.append(b"\x00")
        index_at = sum(len(part) for part in bin_parts)
        bin_parts.append(index_data)
        views.append({"buffer": 0, "byteOffset": index_at,
                      "byteLength": len(index_data)})
        accessors.append({"bufferView": len(views) - 1, "componentType": 5123,
                          "count": len(indices), "type": "SCALAR"})
        index_acc = len(accessors) - 1

        material = {
            "name": "Anno decal",
            "doubleSided": True,
            "pbrMetallicRoughness": {
                "baseColorFactor": [*spec.get("color", (1.0, 1.0, 1.0)),
                                    float(spec.get("opacity", 1.0))],
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0,
            },
        }
        images = []
        textures = []
        samplers = []
        if spec.get("diffuse"):
            picked = self._decal_picture(spec)
            pair = self.entries.get(picked.lower()) if picked else None
            if pair:
                try:
                    raw = self._read_bytes(pair[0], pair[1])
                    if folder is None and shipped_picture.goes_as_shipped(raw):
                        image_data = raw
                    else:
                        image = decode_image(
                            raw, (MATERIAL_TEXTURE_MAX_SIDE, MATERIAL_TEXTURE_MAX_SIDE),
                            suffix=os.path.splitext(picked)[1], bg_rgb=(0, 0, 0),
                            keep_alpha=True, upscale=False)
                        image_data = rust_png.written(image)
                    while sum(len(part) for part in bin_parts) % 4:
                        bin_parts.append(b"\x00")
                    image_at = sum(len(part) for part in bin_parts)
                    bin_parts.append(image_data)
                    views.append({"buffer": 0, "byteOffset": image_at,
                                  "byteLength": len(image_data)})
                    images.append({"bufferView": len(views) - 1,
                                   "mimeType": shipped_picture.mime_type(image_data)})
                    samplers.append({"magFilter": 9729, "minFilter": 9987,
                                     "wrapS": 10497, "wrapT": 10497})
                    textures.append({"source": 0, "sampler": 0})
                    material["pbrMetallicRoughness"]["baseColorTexture"] = {"index": 0}
                    # Decals fade out through alpha; drawn opaque, their
                    # transparent texels show as black speckles and a black
                    # rectangle around the ground patch.
                    material["alphaMode"] = "BLEND"
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception("decal", exc, action="decode decal texture",
                                   owner_cfg=spec.get("owner_cfg", ""),
                                   texture=picked)

        if float(spec.get("opacity", 1.0)) < 1.0:
            material["alphaMode"] = "BLEND"  # cDiffuseOpacity fades the colour
        # Blender previews read the alpha contract from extras (Blender keeps
        # no glTF alphaMode); without it a blended decal drew opaque there.
        material["extras"] = {"annoRda": {
            "alphaMode": material.get("alphaMode", "OPAQUE"), "decal": True,
            # The viewer's decal path (polygon offset over the ground it lies
            # on, no shadow); without a shader name it drew as a model.
            "shaderName": "decal",
            "terrainDecal": str(spec.get("type") or "Terrain").strip().lower() == "terrain"}}
        binary = b"".join(bin_parts)
        doc = {
            "asset": {"version": "2.0", "generator": "anno-rda-extract"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"name": "DECAL", "mesh": 0}],
            "meshes": [{"primitives": [{
                "attributes": {"POSITION": pos_acc, "NORMAL": normal_acc,
                               "TEXCOORD_0": uv_acc},
                "indices": index_acc, "material": 0}]}],
            "accessors": accessors,
            "bufferViews": views,
            "buffers": [{"byteLength": len(binary)}],
            "materials": [material],
        }
        if package_glb.uses_anno_1800_mesh_mirror(
                getattr(getattr(self, "app", None), "game", "")):
            doc["nodes"].append({
                "name": "Anno1800MirrorX", "scale": [-1.0, 1.0, 1.0],
                "children": [0],
            })
            doc["scenes"] = [{"nodes": [1]}]
        if images:
            doc.update({"images": images, "textures": textures, "samplers": samplers})
        records = spec.get("records") or ()
        if records:
            game = str(getattr(getattr(self, "app", None), "game", "") or "")
            install_root = (getattr(getattr(self, "app", None), "install_path", "")
                            or None)
            patch_loader = getattr(self, "_load_material_texture" if folder is None
                                   else "_load_material_texture_png", None)
            doc, binary = glb_materials.patch_glb_document(
                doc, binary, records, model_path="",
                cfg_path=spec.get("owner_cfg", ""),
                texture_loader=patch_loader, game=game,
                install_root=install_root, standard_maps=folder is not None)
            material = doc["materials"][0]
            extra = (material.setdefault("extras", {})
                     .setdefault("annoRda", {}))
            if str(spec.get("type") or "Terrain").strip().lower() == "terrain":
                extra["terrainDecal"] = True
            if not extra.get("shaderName"):
                extra["shaderName"] = "decal"
            extra["decalAspect"] = float(spec.get("aspect", 1.0))
            # patch_glb_document writes the glTF default alpha 1.0 for
            # decal_pbr; the engine decal alpha stays diffuse.a * the decal's opacity.
            color = spec.get("color", (1.0, 1.0, 1.0))
            opacity = min(1.0, max(0.0, float(spec.get("opacity", 1.0))))
            pbr = material.setdefault("pbrMetallicRoughness", {})
            pbr["baseColorFactor"] = [
                round(min(1.0, max(0.0, float(value))), 6)
                for value in color[:3]] + [round(opacity, 6)]
            if "metallicRoughnessTexture" in pbr and extra.get("metallic") is None:
                # Matches RDM parts: the Anno metal map drives metalness (the
                # viewer reads the map luma at u_metallic=1.0).
                pbr["metallicFactor"] = 1.0
            if opacity < 1.0 or material.get("alphaMode") == "BLEND":
                material["alphaMode"] = "BLEND"
        if folder is None:
            return glb_pieces.made(doc, binary)
        out = os.path.join(folder, f"decal_{index}.glb")
        os.makedirs(folder, exist_ok=True)
        glb_io.write_glb_file(out, doc, binary)
        return out

    def _actor_part_sequences(self, instances):
        """``{part key: sequence ids}`` the feedback actors placing it play."""
        plays = {}
        for placement, playback in (getattr(self, "_package_actor_sequences", {}) or {}).items():
            if not 0 < placement <= len(instances):
                continue
            rdm_path, owner_cfg, _world, diffs, material_overrides = instances[placement - 1]
            key = package_glb.instance_key(rdm_path, owner_cfg, diffs, material_overrides)
            found = plays.setdefault(key, set())
            if playback.sequence is not None:
                found.add(playback.sequence)
            if playback.timeline is not None:
                found.update(playback.timeline.sequences())
        return plays

    def _part_model_numbers(self, instances):
        """``{part key: MODEL entry numbers}`` of the placements each part serves."""
        numbers = {}
        placed = getattr(self, "_package_model_numbers", {}) or {}
        for placement, (rdm, owner, _world, diffs, overrides) in enumerate(instances, 1):
            numbers.setdefault(package_glb.instance_key(rdm, owner, diffs, overrides),
                               set()).add(placed.get(placement))
        return numbers

    def _moves_in_sequence(self, rdm_path, owner_cfg, sequence, model=None):
        """True when *sequence* (None: the CFG's default play) plays a clip on
        the model, the CFG's entry number *model* when that is known."""
        try:
            clip = self._model_animation_clip(rdm_path, owner_cfg, sequence=sequence,
                                              model=model)[0]
        except Exception as exc:  # noqa: BLE001 - a broken clip leaves the part static
            _dbg_exception("package", exc, stage="clip of a package part", path=rdm_path,
                           cfg=owner_cfg, sequence=sequence)
            return False
        return clip is not None and bool(clip.tracks)

    def _package_merge_options(self, cfg_path, instances, size):
        """What merge_glb_instances needs to know of the package that was collected
        last; *size*: how large it is drawn (unit_scale)."""
        package_rigs = getattr(self, "_package_rigs", {}) or {}
        merge_options = {"rigs": package_rigs} if package_rigs else {}
        if size is not None:
            merge_options["size"] = size
        raises = getattr(self, "_package_model_raises", {}) or {}
        if raises:
            merge_options["raises"] = raises
        numbers = getattr(self, "_package_model_numbers", {}) or {}
        if numbers:
            merge_options["models"] = numbers
        places = getattr(self, "_package_places", {}) or {}
        if places:
            merge_options["places"] = places
        entries = cfg_entry.by_placement(getattr(self, "_last_package_components", None))
        if entries:
            merge_options["entries"] = entries
        randoms = model_random.for_instances(
            getattr(getattr(self, "app", None), "game", ""), cfg_path, instances,
            getattr(self, "_package_model_numbers", None),
            getattr(self, "_package_model_people", None))
        if randoms:
            merge_options["randoms"] = randoms
        prop_numbers = prop_colors_1800.for_instances(
            getattr(getattr(self, "app", None), "game", ""), cfg_path, instances,
            getattr(self, "_package_model_numbers", None),
            getattr(self, "_package_model_people", None))
        if prop_numbers:
            merge_options["prop_numbers"] = prop_numbers
        ground = getattr(self, "_package_ground", None)
        if ground:
            merge_options["ground"] = ground
        glow_off = getattr(self, "_package_glow_off", {}) or {}
        if glow_off:
            merge_options["glow_off"] = glow_off
        actor_sequences = getattr(self, "_package_actor_sequences", {}) or {}
        if actor_sequences:
            merge_options["sequences"] = actor_sequences
        return merge_options

    def _show_first_stage(self, show, parts, cfg_path, size, trace_id, instances, people):
        """Show the building when *people* of it are still to come and those are many;
        without it the whole package comes at once. *instances*: all but the people."""
        if not first_stage.worth_it(people):
            return
        started = time.perf_counter()
        try:
            instances, self._last_package_lod_levels = self._apply_package_lod(
                instances, self._package_lod_for(cfg_path), cfg_path, trace_id)
            parts.look_for(instances)
            first = first_stage.FirstStage(
                show, instances, getattr(self, "_package_rigs", {}) or {}, parts.skinned)
            parts.convert(first.keys)
            if first.fits(parts.converted):
                first.show(parts.converted, package_glb.uses_anno_1800_mesh_mirror(self._game_id()),
                           self._package_merge_options(cfg_path, instances, size), trace_id)
            _dbg("package", "first stage", trace_id=trace_id, cfg=cfg_path, people=people,
                 parts=len(first.keys), ms=round((time.perf_counter() - started) * 1000, 1))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("package", exc, trace_id=trace_id, cfg=cfg_path, stage="first stage")

    def _build_cfg_package_glb(self, cfg_path, folder, include_props=True, cancel_check=None,
                               trace_id="", say=None, timelines=None, show_first=None):
        """Build a CFG's package GLB: ``(glb, placed, unique, textures)``.

        Parts convert in memory (rdm_glb). With *folder* None (the viewer)
        nothing is written and ``glb`` is the package's glb_io.Glb; else the
        package is written there (Blender, Export) and ``glb`` is its path.
        *timelines*: a feedback_timeline.KeptTimelines to keep the people's
        ways in; GlbModel then needs it to open the package.
        *show_first*: gets the GLB of what stands still, as soon as that is
        there, when the package has a crowd (first_stage).
        """
        started = time.perf_counter()
        self._last_package_glb_info = {}
        self._package_decal_specs = {}
        self._set_feedback_record(cfg_path)
        say = say or (lambda *_step: None)
        say(load_steps.FIND)
        _dbg("package", "build start", trace_id=trace_id, cfg=cfg_path, props=include_props)
        size = self._unit_scales().record(cfg_path, self._read_entry(cfg_path) or "",
                                          package_glb.orient_matrix(""))
        parts = package_parts.PackageParts(self, cfg_path, folder, trace_id, cancel_check, say,
                                           _dbg, _dbg_exception)
        instances = self._collect_cfg_package_nodes(
            cfg_path, include_props=include_props, trace_id=trace_id, cancel_check=cancel_check,
            before_people=show_first and functools.partial(
                self._show_first_stage, show_first, parts, cfg_path, size, trace_id))
        if cancel_check is not None and cancel_check():
            _dbg("package", "build canceled", trace_id=trace_id, cfg=cfg_path, stage="collect")
            return None, 0, 0, 0
        # Effects are drawn by the viewer alone; files for Blender need a mesh.
        effect_box = (self._effect_only_box(cfg_path, trace_id)
                      if folder is None and not instances else None)
        if not instances and effect_box is None:
            from package_debug import (
                empty_copy_reason, empty_package_reason, missing_parts_reason,
                non_mesh_children_reason, unshipped_models_reason,
            )
            cfg_source = self._read_entry(cfg_path) or ""
            components = getattr(self, "_last_package_components", ())
            reason = (empty_package_reason(cfg_source)
                      or empty_copy_reason(cfg_source, self._read_entry(
                          self.archive.engine_cfg_path(cfg_path)) or "")
                      or non_mesh_children_reason(components)
                      or unshipped_models_reason(
                          cfg_source, lambda path: path in self.archive.entries)
                      or missing_parts_reason(components))
            if reason:
                _dbg("package", "nothing to draw", trace_id=trace_id, cfg=cfg_path,
                     reason=reason)
                raise ValueError(reason)
            raise ValueError("CFG package contains no convertible .rdm models "
                             "(Debug lists what was skipped or missing).")
        instances, self._last_package_lod_levels = self._apply_package_lod(
            instances, self._package_lod_for(cfg_path), cfg_path, trace_id)
        self._package_scene_assets = self._scene_assets_of_parts(instances)
        self._package_placement_count = len(instances)
        parts.look_for(instances)
        parts.convert()
        unique_glbs, convert_errors = parts.converted, parts.errors
        if cancel_check is not None and cancel_check():
            _dbg("package", "build canceled", trace_id=trace_id, cfg=cfg_path, stage="merge",
                 done=len(unique_glbs))
            return None, 0, 0, 0
        placed_keys = [
            package_glb.instance_key(rdm_path, owner_cfg, diffs, material_overrides)
            for rdm_path, owner_cfg, _world, diffs, material_overrides in instances]
        placed = sum(1 for key in placed_keys if key in unique_glbs)
        convert_failed = sum(1 for key in placed_keys if key in convert_errors)
        expected_unique = parts.wanted
        if getattr(self, "_last_package_components_cfg", "") == cfg_path.lower():
            for component in getattr(self, "_last_package_components", []):
                key = component.get("conversion_key")
                if key is None:
                    continue
                if key in convert_errors:
                    component["conversion_status"] = (
                        f"FAILED: {convert_errors[key]}")
                elif key in parts:
                    component["conversion_status"] = parts.outcomes.get(key, "converted")
                else:
                    component["conversion_status"] = "not attempted (component not placed)"
        for key, error in convert_errors.items():
            self._last_dep_trace.append(("convert", key[0], 0,
                                         f"CONVERT FAILED: {error[:200]}"))
        partial = bool(convert_errors or self._last_dep_counts.get("missing")
                       or self._last_dep_counts.get("unsupported")
                       or self._last_dep_counts.get("capped")
                       or self._last_dep_counts.get("depth_limited")
                       or self._last_dep_counts.get("prop_decode_failed"))
        self._last_dep_counts.update({
            "unique": expected_unique,
            "converted_unique": len(unique_glbs),
            "placed": placed,
            "convert_failed": convert_failed,
            "failed_models": len(convert_errors),
            "conversions_complete": not bool(convert_errors),
            "partial": partial,
        })
        self._dep_reports[cfg_path.lower()] = dict(self._last_dep_counts)
        if convert_errors:
            _dbg("package", "build partial", trace_id=trace_id, cfg=cfg_path,
                 instances=len(instances), placed=placed, unique=expected_unique,
                 converted_unique=len(unique_glbs), failed_models=len(convert_errors),
                 convert_failed=convert_failed,
                 failures=[(key[0], error) for key, error in sorted(
                     convert_errors.items(), key=lambda item: item[0][0])])
        if not unique_glbs and effect_box is None:
            if convert_errors:
                first_key, first_error = sorted(
                    convert_errors.items(), key=lambda item: item[0][0])[0]
                raise ValueError(
                    f"No package geometry could be displayed: {len(convert_errors)} "
                    f"model conversion(s) failed. First failure: "
                    f"{first_key[0]}: {first_error}")
            raise ValueError("None of the models in this CFG package converted cleanly.")
        pkg_glb = None if folder is None else os.path.join(folder, "package.glb")
        merge_started = time.perf_counter()
        say(load_steps.JOIN)
        ifo = self._package_ifo_markers(cfg_path, trace_id)
        try:
            effects = self._draws_particle_effects()
            scene_markers = self._collect_cfg_scene_markers(
                cfg_path, effects=effects, ground=self._picked_ground(cfg_path),
                **self._as_placed())
            if effects:
                self._plan_particle_runs(cfg_path, scene_markers, trace_id)
                self._hang_particles_on_joints(scene_markers, instances, trace_id)
                phase = self._phase_effects(cfg_path, ifo, trace_id)
                for kind, records in phase.items():
                    scene_markers[kind] = [*scene_markers[kind], *records]
                if size is not None:
                    for record in scene_markers["particles"]:
                        record["unitScale"] = size
                dark = set()
                scene_markers["particles"] = [*scene_markers["particles"],
                                              *self._actor_effects(instances, trace_id, dark)]
            self._hang_lights_on_joints(scene_markers, instances, trace_id)
            if effects:
                if size is not None:
                    for record in scene_markers["lights"]:
                        record["unitScale"] = size
                scene_markers["lights"] = [*scene_markers["lights"],
                                           *self._actor_lights(instances, trace_id, dark)]
            for records in scene_markers.values():
                self._package_ground.mark(records)
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("scene", exc, trace_id=trace_id, cfg=cfg_path,
                           stage="collect CFG lights/particles")
            scene_markers = {"lights": [], "particles": []}
        light_count = len(scene_markers.get("lights") or ())
        particle_count = len(scene_markers.get("particles") or ())
        self._last_dep_counts["scene_lights"] = light_count
        self._last_dep_counts["scene_particles"] = particle_count
        if light_count or particle_count:
            _dbg("scene", "markers collected", trace_id=trace_id, cfg=cfg_path,
                 lights=light_count, particles=particle_count)
        mirror_1800 = package_glb.uses_anno_1800_mesh_mirror(
            getattr(getattr(self, "app", None), "game", ""))
        if mirror_1800:
            # Placements are conjugated by the X mirror (M * P * M), so their
            # lights and particles must move with them: unmirrored they sat on
            # the far side (workshop_07: a light 0.69 m from any lamp post,
            # 0.22 m mirrored; two lights on one post, one post without).
            scene_markers = package_glb.mirror_scene_markers(scene_markers)
        if ifo:
            scene_markers["ifo"] = ifo
        if effect_box is not None:
            scene_markers[effect_only.SCENE_KEY] = (
                effect_only.mirrored(effect_box) if mirror_1800 else effect_box)
        merge_options = self._package_merge_options(cfg_path, instances, size)
        if timelines is not None:
            merge_options["timelines"] = timelines
        merged, total_textures = package_glb.merge_glb_instances(
            unique_glbs, instances, pkg_glb, trace_id=trace_id,
            scene_markers=scene_markers,
            mirror_1800=mirror_1800,
            **merge_options)
        if pkg_glb is None:
            pkg_glb = merged
        merge_ms = round((time.perf_counter() - merge_started) * 1000, 1)
        if debug_tools is not None:
            verify_started = time.perf_counter()
            info = debug_tools.verify_glb(pkg_glb)
            self._last_package_glb_info = dict(info)
            _dbg("verify", "package glb", trace_id=trace_id, cfg=cfg_path,
                 verify_ms=round((time.perf_counter() - verify_started) * 1000, 1),
                 merge_ms=merge_ms, **info)
            if not info.get("ok") or (info.get("triangles", 0) <= 0 and effect_box is None):
                raise ValueError(f"package GLB verification failed: {info}")
            merged_placements = info.get("package_placements_merged")
            if merged_placements is not None:
                merged_placements = int(merged_placements)
                merge_omitted = max(0, placed - merged_placements)
                self._last_dep_counts["glb_merged_placements"] = merged_placements
                self._last_dep_counts["glb_omitted_placements"] = merge_omitted
                if merge_omitted:
                    partial = True
                    placed = merged_placements
                    self._last_dep_counts["placed"] = placed
                    self._last_dep_counts["partial"] = True
                    self._last_dep_trace.append((
                        "verify", cfg_path, 0,
                        f"GLB merge omitted {merge_omitted} converted placement(s); "
                        f"{merged_placements}/{merged_placements + merge_omitted} "
                        "placement roots reached Blender"))
                    omitted_indices = {
                        item.get("placementIndex")
                        for item in info.get("package_omission_examples", [])
                        if isinstance(item, dict)
                        and isinstance(item.get("placementIndex"), int)
                    }
                    for component in self._last_package_components:
                        if (component.get("placement_index") in omitted_indices
                                and not str(component.get(
                                    "conversion_status", "")).startswith("FAILED:")):
                            component["conversion_status"] = (
                                "OMITTED: converted GLB had no package scene root")
                    _dbg(
                        "verify", "package placement mismatch",
                        trace_id=trace_id, cfg=cfg_path,
                        converted_placements=merged_placements + merge_omitted,
                        merged_placements=merged_placements,
                        omitted_placements=merge_omitted,
                        examples=info.get("package_omission_examples", []))
                    self._dep_reports[cfg_path.lower()] = dict(self._last_dep_counts)
        self._last_dep_counts["glb_texture_objects"] = total_textures
        self._dep_reports[cfg_path.lower()] = dict(self._last_dep_counts)
        _dbg("package", "build done", trace_id=trace_id, cfg=cfg_path, instances=len(instances),
             placed=placed, convert_failed=convert_failed, partial=partial,
             unique=expected_unique, converted_unique=len(unique_glbs),
             failed_models=len(convert_errors), glb_texture_objects=total_textures,
             glb_bytes=(len(pkg_glb.binary) if folder is None else os.path.getsize(pkg_glb)),
             ms=round((time.perf_counter() - started) * 1000, 1))
        return pkg_glb, placed, expected_unique, total_textures

    @staticmethod
    def _validate_rendered_png(png_path, size):
        """Reject a PNG Blender wrote but that is truncated, blank or wrongly sized."""
        from PIL import Image, ImageStat

        try:
            with Image.open(png_path) as image:
                image.verify()
        except Exception as exc:  # noqa: BLE001
            raise ValueError(
                f"Blender wrote an unreadable PNG ({type(exc).__name__}: {exc})") from exc
        try:
            with Image.open(png_path) as image:
                image.load()
                width, height = image.size
                expected = (max(640, min(2560, int(size[0]))),
                            max(480, min(1920, int(size[1]))))
                if (width, height) != expected:
                    raise ValueError(
                        f"unexpected PNG size {width}x{height}; expected "
                        f"{expected[0]}x{expected[1]}")
                statistics = ImageStat.Stat(image.convert("RGB"))
                if max(statistics.stddev) < 1.0:
                    raise ValueError("render is a flat/blank image")
                if "A" in image.getbands() and image.getchannel("A").getbbox() is None:
                    raise ValueError("render has no visible pixels (fully transparent)")
        except ValueError:
            raise
        except Exception as exc:  # noqa: BLE001
            raise ValueError(
                f"Blender preview PNG failed validation "
                f"({type(exc).__name__}: {exc})") from exc

    def _render_glb_to_png(self, glb_path, png_path, size, *, trace_id="",
                           asset_path="", timeout=180, render_kind="model"):
        command = [
            self.blender, "-b", "--factory-startup", "--python",
            os.path.join(HERE, "render_model.py"), "--",
            glb_path, png_path, str(size[0]), str(size[1]),
        ]
        cwd = os.getcwd()
        context = {
            "trace_id": trace_id,
            "asset": asset_path or glb_path,
            "render_kind": render_kind,
            "tool": self.blender,
            "args": command[1:],
            "cwd": cwd,
            "timeout_s": timeout,
            "expected_output": png_path,
            "size": tuple(size),
        }
        _dbg("render", "Blender render start", **context)
        started = time.perf_counter()
        render_env = os.environ.copy()
        render_env["ANNO_RDA_TRACE_ID"] = trace_id
        render_env["ANNO_RDA_ASSET"] = asset_path or glb_path
        render_env["ANNO_RDA_RENDER_KIND"] = render_kind
        render_env[blender_shader_rules.ROCKS_ENV] = blender_shader_rules.rock_shaders(
            getattr(getattr(self, "app", None), "game", ""))
        try:
            rendered = subprocess.run(
                command, capture_output=True, text=True, errors="replace", timeout=timeout,
                env=render_env, creationflags=no_window_flags())
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("render", exc, stage="Blender subprocess", **context)
            raise

        stderr_tail = (rendered.stderr or "")[-800:]
        stdout_tail = (rendered.stdout or "")[-800:]
        output_exists = os.path.isfile(png_path)
        png_bytes = os.path.getsize(png_path) if output_exists else 0
        result_context = {
            **context,
            "returncode": rendered.returncode,
            "png_bytes": png_bytes,
            "ms": round((time.perf_counter() - started) * 1000, 1),
        }
        _dbg("render", "Blender render finished", **result_context)
        if rendered.returncode != 0 or png_bytes <= 0:
            _dbg("render", "Blender render failed",
                 **result_context, output_exists=output_exists,
                 stderr_tail=stderr_tail, stdout_tail=stdout_tail)
            code_text = (f"exit code {rendered.returncode}"
                         if rendered.returncode != 0
                         else "reported success (exit 0)")
            output_text = (
                "produced no PNG" if not output_exists
                else "produced an empty PNG" if png_bytes <= 0
                else "produced a PNG but reported failure")
            raise ValueError(
                f"Blender {code_text} while rendering {asset_path or glb_path}; "
                f"{output_text}. stderr: {stderr_tail or '(empty)'}; "
                f"stdout: {stdout_tail or '(empty)'}")
        try:
            self._validate_rendered_png(png_path, size)
        except ValueError as exc:
            _dbg("render", "Blender PNG validation failed", **result_context,
                 error=str(exc))
            raise ValueError(
                f"Blender produced an invalid preview PNG for "
                f"{asset_path or glb_path}: {exc}") from exc
        return rendered

    def _package_render_cache_paths(self, cfg_path, size):
        """Disk cache for a complete package's static Blender render.

        Blender caches compiled shader binaries; this is the same idea for the
        expensive package build + Blender render.  The key includes the archive
        fingerprint and the renderer/builder source stamps, so a game patch or
        a code change invalidates old images.
        """
        fingerprint = getattr(self, "_asset_cache_fingerprint", "")
        if not fingerprint:
            return None
        folder = _cache_folder()
        if not folder:
            return None
        try:
            # A static render depends on the GLB build (CONVERSION_MODULES) and
            # on the Blender scripts; a fix in any of them must re-render.
            sources = (__file__, *(os.path.join(HERE, name) for name in (
                "render_model.py", "open_model.py", "blender_preview_utils.py",
                "blender_rock_stone.py", "node_program.py", "hlsl_nodes.py",
                "terrain_stone_nodes.py",
                *CONVERSION_MODULES)))
            stamp = "|".join(str(os.stat(path).st_mtime_ns)
                             for path in sources if os.path.isfile(path))
        except OSError:
            stamp = ""
        tool = ""
        if self.rdm4:
            try:
                stat = os.stat(self.rdm4)
                tool = f"{stat.st_size}:{stat.st_mtime_ns}"
            except OSError:
                tool = self.rdm4
        lod = self._package_lod_for(cfg_path)
        state = self._picked_feedback_state(cfg_path)
        if cfg_path.lower() == scene_layout.SCENE_CFG:
            return None     # a scene changes with every move
        sequence, ground = self._sequence_picked_for(cfg_path), self._picked_ground(cfg_path)
        ship = self._picked_ship(cfg_path)
        key = "|".join((fingerprint, cfg_path.lower(), str(tuple(size)),
                        stamp, tool, "package-render-v1")
                       + (() if lod is None else (f"lod={lod}",))
                       + (() if sequence is None else (f"sequence={sequence}",))
                       + ((f"ground={ground}",) if ground else ())
                       + (() if state is None else (f"state={state}",))
                       + (() if ship is None else (f"ship={ship}",)))
        digest = hashlib.sha1(key.encode("utf-8", "replace")).hexdigest()
        target = os.path.join(folder, "renders")
        try:
            os.makedirs(target, exist_ok=True)
        except OSError:
            return None
        return (os.path.join(target, digest + ".png"),
                os.path.join(target, digest + ".json"))

    def _read_package_render_cache(self, png_path, json_path, size):
        if not (os.path.isfile(png_path) and os.path.isfile(json_path)):
            return None
        try:
            self._validate_rendered_png(png_path, size)
            with open(json_path, encoding="utf-8") as fh:
                meta = json.load(fh)
            if not isinstance(meta, dict):
                return None
            with open(png_path, "rb") as fh:
                image = decode_image(
                    fh.read(), size, suffix=".png",
                    bg_rgb=_hex_to_rgb(self.colors.get("bg", BG)))
            detail = str(meta.get("detail") or "Complete 3D package (cached)")
            package_cfgs = [str(value) for value in meta.get("package_cfgs", [])]
            return image, detail, package_cfgs
        except Exception as exc:  # noqa: BLE001
            _dbg("package", "disk render cache rejected", png=png_path,
                 error=f"{type(exc).__name__}: {exc}")
            for path in (png_path, json_path):
                try:
                    os.remove(path)
                except OSError:
                    pass
            return None

    def _write_package_render_cache(self, cfg_path, size, png_bytes, detail,
                                    package_cfgs):
        paths = self._package_render_cache_paths(cfg_path, size)
        if paths is None or not png_bytes:
            return
        png_path, json_path = paths
        try:
            with open(png_path, "wb") as fh:
                fh.write(png_bytes)
            payload = {
                "cfg": cfg_path,
                "size": list(size),
                "detail": detail,
                "package_cfgs": list(package_cfgs or []),
            }
            temp = f"{json_path}.{os.getpid()}.tmp"
            with open(temp, "w", encoding="utf-8") as fh:
                json.dump(payload, fh)
            os.replace(temp, json_path)
            folder = os.path.dirname(png_path)
            files = sorted(
                (os.path.join(folder, name) for name in os.listdir(folder)
                 if name.endswith(".png")),
                key=lambda path: os.path.getmtime(path), reverse=True)
            for old in files[200:]:
                try:
                    os.remove(old)
                except OSError:
                    pass
        except OSError as exc:
            _dbg("package", "could not write disk render cache",
                 png=png_path, error=str(exc))

    def _load_cfg_package_model(self, token, cfg_path, size=(1440, 1080), trace_id=""):
        started = time.perf_counter()
        cache_key = ("pkg", cfg_path.lower(), size, 2, self._picked_feedback_state(cfg_path),
                     self._package_lod_for(cfg_path), self._sequence_picked_for(cfg_path),
                     self._picked_ground(cfg_path), self._picked_ship(cfg_path),
                     tuple(self._scene_entries()) if cfg_path.lower() == scene_layout.SCENE_CFG
                     else ())
        previous_package_trace = getattr(self, "_last_dep_trace", None)
        cached = self.model_cache.get(cache_key)
        if cached is not None:
            _dbg("package", "render cache hit", trace_id=trace_id, cfg=cfg_path)
            counts = self._dep_reports.get(cfg_path.lower(), self._last_dep_counts)
            label = "PARTIAL 3D package" if counts.get("partial") else "Complete 3D package"
            self.queue.put(("model", token, cfg_path, cached,
                            f"{label} (cached)"))
            return
        disk_cache = self._package_render_cache_paths(cfg_path, size)
        if disk_cache is not None:
            disk_cached = self._read_package_render_cache(*disk_cache, size)
            if disk_cached is not None:
                image, detail, package_cfgs = disk_cached
                self.model_cache[cache_key] = image
                _dbg("package", "disk render cache hit", trace_id=trace_id,
                     cfg=cfg_path, size=size)
                self.queue.put(("model", token, cfg_path, image, detail))
                if package_cfgs:
                    self._start_asset_guid_lookup(cfg_path, package_cfgs, trace_id)
                return
        if not self.rdm4 or not self.blender:
            self.queue.put(("model", token, cfg_path, None,
                            "3D preview needs Blender + rdm4."))
            return
        try:
            with tempfile.TemporaryDirectory(prefix="anno-pkg-", ignore_cleanup_errors=True) as folder:
                glb, inst_count, unique_count, tex_count = self._build_cfg_package_glb(
                    cfg_path, folder, include_props=True,
                    cancel_check=lambda: token != self.preview_token,
                    trace_id=trace_id)
                if glb is None or token != self.preview_token:
                    _dbg("package", "render canceled", trace_id=trace_id,
                      cfg=cfg_path, token=token)
                    return
                package_cfgs = list(dict.fromkeys(
                    target for kind, target, _depth, status in self._last_dep_trace
                    if kind == "cfg" and status == "ok"))
                _dbg("package", "render glb ready", trace_id=trace_id, cfg=cfg_path,
                     glb_bytes=os.path.getsize(glb), instances=inst_count,
                     unique=unique_count, glb_texture_objects=tex_count)
                png = os.path.join(folder, "package.png")
                self._render_glb_to_png(
                    glb, png, size, trace_id=trace_id, asset_path=cfg_path,
                    timeout=180, render_kind="complete package")
                with open(png, "rb") as fh:
                    png_bytes = fh.read()  # also stored in the render cache below
                image = decode_image(
                    png_bytes, size, suffix=".png",
                    bg_rgb=_hex_to_rgb(self.colors.get("bg", BG)))
            if token != self.preview_token:
                _dbg("package", "render stale dropped", trace_id=trace_id, cfg=cfg_path)
                return
            counts = self._dep_reports.get(cfg_path.lower(), self._last_dep_counts)
            partial = bool(counts.get("partial"))
            if not partial:
                self.model_cache[cache_key] = image
            _dbg("package", "render done", trace_id=trace_id, cfg=cfg_path,
                 partial=partial,
                 image=f"{image.width}x{image.height}",
                 ms=round((time.perf_counter() - started) * 1000, 1))
            if len(self.model_cache) > 24:
                self.model_cache.pop(next(iter(self.model_cache)))
            parts = counts.get("instances", inst_count)
            scene_bits = ""
            if counts.get("scene_lights") or counts.get("scene_particles"):
                scene_bits = (
                    f" · {counts.get('scene_lights', 0)} CFG lights"
                    f" / {counts.get('scene_particles', 0)} CFG particles in GLB"
                    f" (Orbit only; static Blender ignores them)")
            detail = (f"{'PARTIAL' if partial else 'Complete'} 3D package "
                      f"(rdm4 + Blender)   |   "
                      f"{inst_count}/{parts} placed parts ({unique_count} unique) · "
                      f"{tex_count} GLB texture objects"
                      f" · {counts.get('missing', 0)} missing"
                      f" · {counts.get('unsupported', 0)} unsupported"
                      f" · {counts.get('convert_failed', 0)} conversion-failed placements"
                      f" ({counts.get('failed_models', 0)} models){scene_bits}")
            if not partial:
                self._write_package_render_cache(
                    cfg_path, size, png_bytes, detail, package_cfgs)
            self.queue.put(("model", token, cfg_path, image, detail))
            if package_cfgs:
                self._start_asset_guid_lookup(cfg_path, package_cfgs, trace_id)
        except Exception as exc:  # noqa: BLE001
            built_trace = getattr(self, "_last_dep_trace", None)
            has_current_package_state = (
                getattr(self, "_last_package_components_cfg", "") == cfg_path.lower()
                and built_trace is not previous_package_trace)
            counts = self._dep_reports.get(
                cfg_path.lower(), self._last_dep_counts) if has_current_package_state else {}
            partial = bool(counts.get("partial"))
            _dbg_exception("preview", exc, trace_id=trace_id,
                           stage=("partial package static render" if partial
                                  else "complete package render"),
                           path=cfg_path, partial=partial)
            label = "PARTIAL package" if partial else "Complete package"
            reason = (str(exc) if str(exc).startswith(NOTHING_TO_DRAW)
                      else f"{label} static render failed: {exc}")
            self.queue.put(("model", token, cfg_path, None,
                            f"{reason}\nDiagnostic trace: {trace_id}"))

    def _prepare_picture(self, token, model, path, animation=None, timing=None):
        """Work out on this loading thread what the first picture of *model*
        needs (first_picture), so that the window does not stand still for it."""
        shown = getattr(self, "mesh_viewer", None)
        if shown is not None and getattr(shown, "model", None) is model:
            return      # posing it here would move it under the viewer
        import first_picture
        started = time.perf_counter()
        took = first_picture.prepare(
            model, animation, timing,
            world=getattr(getattr(self, "_viewer_shading", None), "world", ""),
            cancelled=lambda: token != getattr(self, "preview_token", token),
            failed=lambda step, exc: _dbg_exception(
                "preview", exc, path=path, action=f"prepare the first picture: {step}"))
        _dbg("preview", "first picture prepared", path=path, steps=took,
             ms=round((time.perf_counter() - started) * 1000, 1))

    def _put_first_stage(self, token, cfg_path, trace_id, shared, glb):
        """Hand the still parts of a package to the 3D view, and go on once they
        are drawn."""
        if token != self.preview_token:
            return
        model = GlbModel(glb, trace_id=trace_id, asset_path=cfg_path, **shared)
        model.first_stage = True
        model.feedback_record = self._feedback_record(cfg_path)
        model.probes = self._probe_volume(cfg_path, trace_id)
        model.lod_info = {"levels": self._last_package_lod_levels,
                          "current": self._package_lod_for(cfg_path)}
        self._prepare_picture(token, model, cfg_path, None)
        self.queue.put(("mesh", token, cfg_path, model, dict(model.embedded_textures),
                        first_stage.NOTE, None))
        first_stage.wait_until_drawn(lambda: self.mesh_viewer, model,
                                     lambda: token != self.preview_token)

    @quick_load.undisturbed()
    def _load_cfg_package_mesh(self, token, cfg_path, trace_id="", in_stages=False):
        """Load a package for the 3D view. *in_stages*: one with a crowd shows its
        building first (first_stage)."""
        started = time.perf_counter()
        if GlbModel is None or MeshViewer is None:
            self.queue.put(("mesh", token, cfg_path, None, MESH_VIEWER_UNAVAILABLE))
            return
        cache_key = self._package_mesh_cache_key(cfg_path)
        cached = self._package_mesh_cache_get(cache_key)
        if cached is not None:
            cached.preview_trace_id = trace_id
            self._set_feedback_record(cfg_path, *getattr(cached, "feedback_record", ()))
            _dbg("preview", "package mesh memory cache hit", trace_id=trace_id, path=cfg_path,
                 triangles=len(cached.triangles))
            animation = (self._package_animation(cached, cfg_path)
                         if getattr(cached, "skin_parts", None) is not None else None)
            self._prepare_picture(token, cached, cfg_path, animation)
            self.queue.put(("mesh", token, cfg_path, cached,
                            dict(getattr(cached, "embedded_textures", {})),
                            getattr(cached, "effect_note", ""), animation))
            return
        try:
            def say(step, done=0, total=0):
                self.queue.put(("load_step", token, step, done, total))
            # In memory: viewing writes nothing to disk (AGENT_PRINCIPLES 2.7).
            timelines = feedback_timeline.KeptTimelines()
            # One copy of the pictures and of the building's corners for both steps.
            shared = ({"pictures": shared_parts.PartStore(), "kept": kept_corners.KeptCorners()}
                      if in_stages else {})
            glb, inst_count, unique_count, _ = self._build_cfg_package_glb(
                cfg_path, None, include_props=True, say=say,
                cancel_check=lambda: token != self.preview_token,
                trace_id=trace_id, timelines=timelines,
                **({"show_first": functools.partial(
                    self._put_first_stage, token, cfg_path, trace_id, shared)} if in_stages else {}))
            if glb is None or token != self.preview_token:
                return
            package_cfgs = list(dict.fromkeys(
                target for kind, target, _depth, status in self._last_dep_trace
                if kind == "cfg" and status == "ok"))
            say(load_steps.READ)
            model = GlbModel(glb, trace_id=trace_id, asset_path=cfg_path,
                             timelines=timelines, **shared)
            del glb     # what follows takes long and needs the memory
            shared.clear()
            model.place_levels = self._place_levels(model, trace_id)
            model.feedback_record = self._feedback_record(cfg_path)
            model.probes = self._probe_volume(cfg_path, trace_id)
            model.lod_info = {"levels": self._last_package_lod_levels,
                              "current": self._package_lod_for(cfg_path)}
            if self._draws_particle_effects():
                model.load_fire = self._load_fire
                model.load_dust = self._load_dust
                model.load_debris = self._load_debris
                model.load_artillery = self._load_artillery
                model.load_ground_marks = self._load_ground_marks
                if self._game_id() == archers_117.GAME:
                    model.load_archers = self._load_archers
                model.lava = self._lava_scene(cfg_path, trace_id)
                model.particle_effects = self._load_particle_effects(
                    model, cfg_path, trace_id)
                model.unit_sized |= actor_effects.needs_eye(
                    emitter.record for emitter in getattr(model.particle_effects, "emitters", ()))
                if model.lava is not None and not model.triangles:
                    model.effect_box = lava_scene_117.box(model.lava)
                    model.effect_note = lava_scene_117.NOTE
            if token != self.preview_token:
                _dbg("package", "mesh parse stale dropped", trace_id=trace_id, cfg=cfg_path)
                return
            counts = self._dep_reports.get(cfg_path.lower(), self._last_dep_counts)
            partial = bool(counts.get("partial"))
            if partial:
                _dbg("cache", "partial package mesh not cached",
                     trace_id=trace_id, cfg=cfg_path,
                     convert_failed=counts.get("convert_failed", 0),
                     missing=counts.get("missing", 0),
                     unsupported=counts.get("unsupported", 0),
                     prop_decode_failed=counts.get("prop_decode_failed", 0),
                     capped=bool(counts.get("capped")),
                     depth_limited=bool(counts.get("depth_limited")))
            else:
                self._package_mesh_cache_put(cache_key, model)
            _dbg("preview", "package mesh parsed", trace_id=trace_id, path=cfg_path,
                 parts=inst_count, unique=unique_count,
                 partial=partial, triangles=len(model.triangles),
                 ms=round((time.perf_counter() - started) * 1000, 1))
            # The clips are read here, not on the window's thread.
            animation = (self._package_animation(model, cfg_path)
                         if getattr(model, "skin_parts", None) is not None else None)
            if animation is None:
                self._repeat_pieces(model)
            self._prepare_picture(token, model, cfg_path, animation)
            self.queue.put(("mesh", token, cfg_path, model,
                            dict(getattr(model, "embedded_textures", {})),
                            getattr(model, "effect_note", ""), animation))
            if package_cfgs:
                self._start_asset_guid_lookup(cfg_path, package_cfgs, trace_id)
        except Exception as exc:  # noqa: BLE001
            if str(exc).startswith(NOTHING_TO_DRAW):
                _dbg("preview", "nothing to draw", trace_id=trace_id, path=cfg_path,
                     reason=str(exc))
            else:
                _dbg_exception("preview", exc, trace_id=trace_id, stage="package mesh",
                               path=cfg_path)
            self.queue.put(("mesh", token, cfg_path, None,
                            f"{exc}\nDiagnostic trace: {trace_id}"))

    def _load_model(self, token, path, archive, entry, size=(1440, 1080),
                    cfg_hint="", trace_id="", number=None):
        started = time.perf_counter()
        try:
            path, archive, entry, _data, note, _clip = self._resolve_preview_rdm(
                path, archive, entry, cfg_hint, trace_id)
        except AnimationClipSelected as clip:
            self.queue.put(("model", token, path, None, str(clip)))
            return
        except ValueError as exc:  # animation-only RDM with no mesh nearby
            self.queue.put(("model", token, path, None, str(exc)))
            return
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("preview", exc, trace_id=trace_id,
                           stage="read selected rdm", path=path)
            self.queue.put(("model", token, path, None,
                            f"3D preview failed: {exc}\nDiagnostic trace: {trace_id}"))
            return
        lone = self._lone_mesh_overrides(path, archive, entry, cfg_hint, trace_id, number)
        diffs = (lone["diffuse_override"] if lone
                 else self._model_diffuses(path, cfg_hint=cfg_hint))
        cache_key = (path, tuple(diffs), size, 4, number)
        cached = self.model_cache.get(cache_key)
        if cached is not None:
            _dbg("preview", "standalone render cache hit", trace_id=trace_id, path=path)
            self.queue.put(("model", token, path, cached,
                            f"3D render (cached)   |   {len(diffs)} source texture slots"))
            return
        if not self.rdm4 or not self.blender:
            self.queue.put(("model", token, path, None,
                            "3D preview needs Blender + rdm4."))
            return
        try:
            with tempfile.TemporaryDirectory(prefix="anno-model-") as folder:
                glb, tex_count = self._convert_rdm_to_glb(
                    path, archive, entry, folder, cfg_hint=cfg_hint, trace_id=trace_id,
                    **lone)
                if token != self.preview_token:
                    return
                png = os.path.join(folder, "model.png")
                self._render_glb_to_png(
                    glb, png, size, trace_id=trace_id, asset_path=path,
                    timeout=120, render_kind="standalone model")
                with open(png, "rb") as fh:
                    image = decode_image(
                        fh.read(), size, suffix=".png",
                        bg_rgb=_hex_to_rgb(self.colors.get("bg", BG)))
            if token != self.preview_token:
                _dbg("package", "render stale dropped", trace_id=trace_id,
                     model=path, cfg=cfg_hint)
                return
            self.model_cache[cache_key] = image
            _dbg("package", "render done", trace_id=trace_id, model=path, cfg=cfg_hint,
                 image=f"{image.width}x{image.height}",
                 ms=round((time.perf_counter() - started) * 1000, 1))
            if len(self.model_cache) > 24:
                self.model_cache.pop(next(iter(self.model_cache)))
            detail = f"3D render via rdm4 + Blender   |   {tex_count} source texture slots"
            if note:
                detail = f"{note}   |   {detail}"
            self.queue.put(("model", token, path, image, detail))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("preview", exc, trace_id=trace_id, stage="Blender model render",
                           path=path, cfg=cfg_hint)
            self.queue.put(("model", token, path, None,
                            f"3D preview failed: {exc}\nDiagnostic trace: {trace_id}"))

    # The idle sequence 117 and 1800 objects play when nothing else sets one
    # (anno-editor `src/island/motion.rs`, `IDLE`).

    def _package_animation(self, model, cfg_path):
        """One PackageAnimation over a package's animated parts, or None.

        Every placed part keeps the clip and timing its own CFG gives it. A
        feedback actor's part instead gets one clip window per step of its
        .fc loop (walk/idle/turn), so it animates the sequence it is in
        rather than one clip for the whole loop.
        """
        try:
            from rdm_skin import PackageAnimation
        except Exception:  # noqa: BLE001
            return None
        parts = {}
        for index, part in enumerate(model.skin_parts):
            source = part.get("source") or ""
            if not source:
                continue
            try:
                clip, timing = self._package_part_animation(
                    source, part.get("cfg") or cfg_path, part)
            except Exception as exc:  # noqa: BLE001 - this part stays in bind pose
                _dbg("ui", "package part clip failed", part=source, error=str(exc))
                continue
            if clip is not None and clip.tracks:
                parts[index] = (clip, timing or {})
        periods = list(getattr(model, "motion_periods", None) or ())
        rigid = len(getattr(getattr(model, "skin", None), "rigid", ()) or ())
        feedback = len(getattr(model, "_feedback_parts", None) or ())
        _dbg("ui", "package animation", cfg=cfg_path,
             parts=len(model.skin_parts), animated=len(parts), motions=rigid,
             feedback=feedback)
        if not parts and not rigid and not periods and not feedback:
            return None
        return PackageAnimation(parts, extra_lengths=periods)

    def _package_part_animation(self, source, cfg, part):
        """``(clip, timing)`` one package part plays; feedback steps first."""
        steps = part.get("steps") or ()
        if steps:
            prepared = self._feedback_step_timing(source, cfg, steps, part.get("model"))
            if prepared is not None:
                return prepared
        clip, _path, timing = self._model_animation_clip(
            source, cfg, sequence=part.get("sequence"), model=part.get("model"))
        return clip, timing

    def _feedback_step_timing(self, source, cfg, steps, model=None):
        """``(clip, timing)`` with one clip window per .fc step, or None.

        The actor's loop is a list of timed steps (feedback_actors.Timeline);
        each step that plays a sequence gets that sequence's clip for its
        window, which is what ``rdm_skin.sequence_pose`` switches between.
        """
        cache = self.__dict__.setdefault("_feedback_clip_cache", {})
        loaded, windows = {}, []
        loop = 0.0
        for step in steps:
            at = float(step.get("at") or 0.0)
            duration = float(step.get("duration") or 0.0)
            loop = max(loop, at + duration)
            sequence = int(step.get("sequence") or -1)
            if sequence <= 0 or duration <= 0.0:
                continue
            key = (cfg.lower(), source.lower(), sequence, model)
            if key not in cache:
                cache[key] = self._model_animation_clip(source, cfg, sequence=sequence,
                                                        model=model)
            clip, path, timing = cache[key]
            if clip is None or not clip.tracks:
                continue
            loaded[sequence] = path
            # The window plays the whole sequence on its own clock: every clip,
            # its <Speed>, and a wrap at the sequence's length, where its
            # sounds wrap too (engine node clock 0x141dbb960).
            windows.append({"clip": clip, "raw": path, "start": at, "sequence": sequence,
                            "since": float(step.get("since", at)),
                            "end": at + duration, "timing": timing,
                            "scale": float((timing or {}).get("scale") or 1.0), "loops": 0})
        if not windows:
            return None
        windows.sort(key=lambda entry: entry["start"])
        timing = {"looped": True, "length": loop, "speed": 1.0,
                  "lead": float(steps[0].get("lead") or 0.0),
                  "starts": [entry["start"] for entry in windows],
                  **(self._crossfade() if "lead" in steps[0] else {}),
                  "scale": windows[0]["scale"], "clips": windows,
                  "live_pose": timing.get("live_pose"),
                  "unused": feedback_actors.unused_windows(
                      steps, self._prop_use(source, cfg, model))}
        _dbg("ui", "feedback step clips", cfg=cfg, model=source, steps=len(steps),
             windows=len(windows), loop=round(loop, 2), sequences=len(loaded))
        return windows[0]["clip"], timing

    def _crossfade(self):
        """How long a new sequence of an actor fades in, and from which weight
        (clip_crossfade)."""
        if self._game_id() == feedback_sources_117.GAME:
            numbers = feedback_constants_117.constants()     # it starts at nothing
            return {"blend": numbers.crossfade_ms / numbers.milliseconds}
        numbers = feedback_constants_1800.constants()
        return {"blend": numbers.crossfade_ms / numbers.milliseconds,
                "blend_floor": numbers.blend_floor}

    def _prop_use(self, source, cfg, model=None):
        """``sequence -> bool``: False when *cfg* has the sequence and only
        others use *source*, its entry number *model* when that is known
        (a tool that stays away, sequence_models)."""
        text = self._read_entry(cfg) or ""
        index = self._cfg_model_index(cfg, text, source) if model is None else model

        def uses(sequence):
            return index not in sequence_models.put_away_models(text, {sequence})
        return uses

    def _cfg_model_index(self, cfg, text, model_path):
        """Which of the CFG's MODEL entries *model_path* is, or None."""
        target = posixpath.normpath(str(model_path).replace("\\", "/")).lower()
        return next((index for index, path in enumerate(cfg_text.cfg_model_meshes(cfg, text))
                     if path and posixpath.normpath(path.replace("\\", "/")).lower() == target),
                    None)

    def _model_animation_clip(self, model_path, cfg_hint="", trace_id="", sequence=None,
                              model=None):
        """Clip, its file and the engine timing a CFG plays on one of its
        models; *sequence* (a feedback actor's) replaces the picked one.
        *model* is the entry's number: without it the first one that uses the
        mesh answers, which may be another person's (model_twins)."""
        if parse_animation is None or not getattr(self, "entries", None):
            return None, "", {}
        cfg = cfg_hint or self._owner_cfg_for_rdm(model_path)
        if not cfg:
            return None, "", {}
        text = self._read_entry(cfg)
        if not text or "<Animations>" not in text:
            return None, "", {}
        model_index = (self._cfg_model_index(cfg, text, model_path) if model is None
                       else model)
        if model_index is None:
            return None, "", {}
        raw, timing = self._cfg_default_animation(
            text, model_index, self._picked_sequence() if sequence is None else sequence)
        if not raw:
            return None, "", {}
        loaded = {}
        clips = []
        for entry in timing.get("clips") or [{"raw": raw}]:
            key = entry["raw"].lower()
            if key not in loaded:
                loaded[key] = self._load_cfg_clip(cfg, entry["raw"], trace_id)
            clip, candidate = loaded[key]
            if clip is None or not clip.tracks:
                _dbg("anim", "clip unavailable", trace_id=trace_id, cfg=cfg,
                     model=model_path, clip=entry["raw"],
                     reason="not found" if clip is None else "no tracks")
                continue
            clips.append(dict(entry, clip=clip, path=candidate))
        if not clips:
            return None, "", {}
        timing = dict(timing, clips=clips)
        _dbg("preview", "cfg default animation attached", trace_id=trace_id,
             cfg=cfg, model=model_path, clip=clips[0]["path"],
             tracks=len(clips[0]["clip"].tracks), clips=len(clips),
             sequence=timing.get("sequence"), alone=timing.get("alone", False))
        return clips[0]["clip"], clips[0]["path"], timing

    def _load_cfg_clip(self, cfg, raw, trace_id=""):
        """Parse an animation a CFG names: ``(clip, archive path)`` or ``(None, "")``."""
        resolved = core._resolve_blender_ref(cfg, raw)
        candidates = [resolved, posixpath.join(posixpath.dirname(cfg), raw)]
        if str(getattr(getattr(self, "app", None), "game", "")) == "117":
            # Anno 117 only: half its CFG animation references name the
            # artist's .fbx (house_cat_walk_01.fbx); the archives ship the
            # converted .rdm beside it. Looking up the literal .fbx missed
            # and left those models in their bind pose. 1800 names no .fbx.
            candidates += [c[:-4] + ".rdm" for c in list(candidates)
                           if c.lower().endswith(".fbx")]
        for candidate in candidates:
            pair = self.entries.get(candidate.lower())
            if pair is None:
                continue
            try:
                return self._parsed_clip(candidate, pair), candidate
            except Exception as exc:  # noqa: BLE001 - a clip is optional
                _dbg_exception("preview", exc, trace_id=trace_id,
                               action="read cfg animation", cfg=cfg, clip=candidate)
        relocated = self._relocated_clip(resolved)
        if relocated:
            pair = self.entries.get(relocated.lower())
            try:
                clip = self._parsed_clip(relocated, pair)
            except Exception as exc:  # noqa: BLE001 - a clip is optional
                _dbg_exception("preview", exc, trace_id=trace_id,
                               action="read relocated cfg animation", cfg=cfg,
                               clip=relocated)
            else:
                _dbg("anim", "animation resolved by file name", trace_id=trace_id,
                     cfg=cfg, reference=raw, path=relocated)
                return clip, relocated
        return None, ""

    def _parsed_clip(self, path, pair):
        """The animation file at *path*, read once for all its parts: the
        same walk moves many people. Nothing writes to a read clip."""
        clips = self.__dict__.setdefault("_parsed_clips", OrderedDict())
        key = (pair[0], path.lower())
        clip = clips.get(key)
        if clip is None:
            clip = clips[key] = self._played_clip(self._read_bytes(pair[0], pair[1]))
            while len(clips) > PARSED_CLIPS_KEPT:
                clips.pop(next(iter(clips)), None)
        return clip

    def _played_clip(self, data):
        """The clip in *data* with the keys the open game plays (117 makes its own)."""
        clip = parse_animation(data)
        if self._game_id() != clip_resample_117.GAME:
            return clip
        return clip_resample_117.resampled(clip, clip_resample_117.step_ms())

    def _relocated_clip(self, resolved):
        """The shipped .rdm of the same name in another folder, or "".

        117 CFGs keep naming the artist's folder after the build moved the
        clip (lean/combat -> normal/cavalry, roman/units/wildlife ->
        library/wildlife/birds). The literal path is dead, but the clip
        ships; the archive's basename rule takes the closest unambiguous
        folder, never a looser name guess.
        """
        if not resolved.lower().endswith((".rdm", ".fbx")):
            return ""
        target = posixpath.splitext(resolved)[0] + ".rdm"
        try:
            return self.archive.pick_relocated(target, ".rdm")
        except Exception as exc:  # noqa: BLE001 - resolution is best effort
            _dbg_exception("anim", exc, action="resolve relocated animation",
                           path=resolved)
            return ""

    @staticmethod
    def _animation_clip_facts(data):
        """Duration / track count / rate / record name, when the clip parses."""
        if parse_animation is None:
            return {}
        try:
            clip = parse_animation(data)
        except Exception:  # noqa: BLE001 - a broken clip still deserves the panel
            return {}
        return {
            "duration": round(clip.duration, 2),
            "tracks": len(clip.tracks),
            "sample_rate": clip.sample_rate,
            "record": clip.record_name,
        }

    def _resolve_preview_rdm(self, path, archive, entry, cfg_hint="", trace_id=""):
        """Read a selected RDM, redirecting animation clips to their owner mesh.

        Returns ``(path, archive, entry, data, note, clip)``; ``clip`` is the
        parsed animation when the selected file was one, so the viewer can play
        it on the resolved mesh. Raises ``AnimationClipSelected`` when the file
        is an animation container and no mesh can be found for it; rdm4 would
        otherwise panic with a Rust backtrace.
        """
        data = self._read_bytes(archive, entry)
        kind = _rdm_kind(data) if _rdm_kind is not None else ""
        if kind == _RDM_KIND_UNKNOWN:
            # Shipped stubs exist (1800: two files of 271/340 B with neither a
            # mesh nor an animation); rdm4 panics on them with a backtrace.
            _dbg("preview", "rdm holds no mesh and no animation", trace_id=trace_id,
                 path=path, size=len(data))
            raise ValueError(f"{posixpath.basename(path)} holds no mesh and no animation "
                             f"({len(data)} B: an empty or damaged RDM), so there is nothing to show")
        if kind != _RDM_KIND_ANIMATION:
            return path, archive, entry, data, "", None
        clip = None
        if parse_animation is not None:
            try:
                clip = self._played_clip(data)
            except Exception as exc:  # noqa: BLE001 - redirect still helps
                _dbg_exception("preview", exc, trace_id=trace_id,
                               action="parse animation clip", path=path)
        owner, cfg_path, reason = self._animation_owner_model(
            path, cfg_hint, trace_id)
        if owner and owner.lower() != path.lower():
            pair = self.entries.get(owner.lower())
            if pair:
                note = (f"animation clip {posixpath.basename(path)} → showing "
                        f"{posixpath.basename(owner)} ({reason}"
                        + (f", playing {len(clip.tracks)} tracks"
                           if clip is not None and clip.tracks else "")
                        + ")")
                _dbg("preview", "animation rdm redirected to its mesh",
                     trace_id=trace_id, path=path, mesh=owner, cfg=cfg_path,
                     reason=reason, tracks=len(clip.tracks) if clip else 0)
                return (owner, pair[0], pair[1],
                        self._read_bytes(pair[0], pair[1]), note, clip)
        candidates = self._nearby_mesh_rdms(path)
        facts = self._animation_clip_facts(data)
        _dbg("preview", "animation rdm has no mesh to preview", trace_id=trace_id,
             path=path, cfg=cfg_path, candidates=len(candidates), **facts)
        raise AnimationClipSelected(
            self._animation_only_message(path, cfg_path, candidates, trace_id),
            facts)

    def _load_mesh(self, token, path, archive, entry, cfg_hint="", trace_id="",
                   number=None):
        started = time.perf_counter()
        if GlbModel is None or MeshViewer is None:
            self.queue.put(("mesh", token, path, None, MESH_VIEWER_UNAVAILABLE))
            return
        try:
            path, archive, entry, data, note, clip = self._resolve_preview_rdm(
                path, archive, entry, cfg_hint, trace_id)
        except AnimationClipSelected as clip_info:
            # Not a failure: the file holds animation data only, so show what it
            # is instead of a mesh-preview error.
            self.queue.put(("animation_info", token, path, clip_info.summary,
                            str(clip_info)))
            return
        except ValueError as exc:  # animation-only RDM with no mesh nearby
            self.queue.put(("mesh", token, path, None, str(exc)))
            return
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("preview", exc, trace_id=trace_id,
                           stage="read selected rdm", path=path)
            self.queue.put(("mesh", token, path, None,
                            f"{exc}\nDiagnostic trace: {trace_id}"))
            return
        lone = None
        timing = {}
        if clip is None:
            # A plain model selected from a CFG plays that CFG's idle clip.
            clip, clip_path, timing = self._model_animation_clip(
                path, cfg_hint, trace_id, model=number)
            if clip is not None:
                note = (f"playing {len(clip.tracks)} tracks from "
                        f"{posixpath.basename(clip_path)}")
        if clip is not None and _rdm_has_skeleton is not None:
            try:
                skinned_mesh = _rdm_has_skeleton(data)
            except Exception:  # noqa: BLE001 - treat unreadable skeletons as absent
                skinned_mesh = False
            if not skinned_mesh:
                # Ships and other rigid meshes carry no skeleton: no clip can
                # pose their vertices, and rdm4's skin export would panic.
                note = ("this mesh is rigid (no skeleton), so its clip cannot "
                        "pose it; showing the static mesh")
                clip = None
        try:
            # In memory (rdm_glb): viewing writes nothing to disk (AGENT_PRINCIPLES 2.7).
            convert_started = time.perf_counter()
            try:
                rdm = rdm_mesh.parse(data, tangents=False)
            except rdm_mesh.RdmError as exc:
                _dbg("convert", "standalone conversion rejected the rdm",
                     trace_id=trace_id, path=path, reason=str(exc))
                raise ValueError(
                    f"this .rdm does not read: {exc}\n\nOpen the asset's .cfg for the "
                    "package preview, or use Open in Blender.") from exc
            try:
                lone = self._lone_mesh_materials(path, rdm, cfg_hint, trace_id, number)
            except Exception as exc:  # noqa: BLE001 - preview without these materials
                _dbg_exception("props", exc, trace_id=trace_id, path=path,
                               action="find materials of a lone mesh")
            if clip is not None and rdm.skeleton is None:
                clip = None
                note = ("this model's skeleton does not read; "
                        "showing the static mesh")
            prop_records = tuple(
                tuple(sorted(record.items())) for record in lone[2]
            ) if lone else ()
            glb, _records = self._part_glb(
                path, data, rdm, (), clip is not None, cfg_hint, prop_records, trace_id,
                for_preview=True)
            _dbg("convert", "standalone conversion finished", trace_id=trace_id,
                 path=path, skin=clip is not None, glb_bytes=len(glb.binary),
                 ms=round((time.perf_counter() - convert_started) * 1000, 1))
            model = GlbModel(glb, trace_id=trace_id, asset_path=path)
            model.source_meta_pieces = len(rdm.meshes)
            model.material_source = lone[3] if lone else ""
            if lone and lone[3]:
                note = f"{note} · {lone[3]}" if note else lone[3]
            _dbg("preview", "mesh parsed", trace_id=trace_id, path=path,
                 triangles=len(model.triangles),
                 joints=len(model.skin) if getattr(model, "skin", None) else 0,
                 clip_tracks=len(clip.tracks) if clip is not None else 0,
                 ms=round((time.perf_counter() - started) * 1000, 1))
            self._prepare_picture(token, model, path, clip, timing)
            self.queue.put(("mesh", token, path, model, {}, note, clip, timing))
            textures = self._mesh_textures(
                path, cfg_hint=cfg_hint, trace_id=trace_id,
                diffuses=lone[1] if lone else None)
            if textures:
                self.queue.put(("mesh_textures", token, path, textures))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("preview", exc, trace_id=trace_id, stage="standalone mesh",
                           path=path)
            self.queue.put(("mesh", token, path, None,
                            f"{exc}\nDiagnostic trace: {trace_id}"))
            return
        try:
            # Read here, off the window's thread, for the first "Game Night".
            self._day_settings()
        except Exception as exc:  # noqa: BLE001 - the mesh is shown already
            _dbg_exception("lighting", exc, trace_id=trace_id, action="read the game's clock")

    def _log_model_health(self, path, model, textures, clip=None, note=""):
        """Run debug_tools.model_health off the UI thread and log it.

        Every preview gets one `[health]` line with its warnings, so a model
        that looks wrong (untextured, faceted, player-blue, broken clip) shows
        why in debug.log and in the diagnostics report."""
        if debug_tools is None or model is None:
            return
        token = self.preview_token
        textures = dict(textures or {})

        def work():
            # Beside the first picture it would hold that up for seconds.
            first_stage.wait_until_drawn(lambda: getattr(self, "mesh_viewer", None), model,
                                         lambda: token != self.preview_token)
            try:
                health = debug_tools.model_health(model, textures, clip, note,
                                                  pause=triangle_census.Rests())
            except Exception as exc:  # noqa: BLE001 - diagnostics only
                _dbg_exception("health", exc, path=path)
                return
            if token != self.preview_token:
                return
            self._last_model_health = health
            _dbg("health", "model check", path=path,
                 trace_id=getattr(model, "preview_trace_id", ""),
                 warnings=len(health["warnings"]), **health["facts"])
            for warning in health["warnings"][:40]:
                _dbg("health", "warning" if (level := debug_tools.health_level(warning)) == "WARN"
                     else "shipped as is", path=path, issue=warning, level=level)
            if debug_tools.is_verbose() or health["warnings"]:
                for row in health["materials"][:64]:
                    _dbg("health", "material", path=path, **{
                        key: value for key, value in row.items() if value not in ("", None)})

        threading.Thread(target=work, daemon=True, name="model-health").start()

    def _mesh_textures(self, path, cfg_hint="", trace_id="", diffuses=None):
        started = time.perf_counter()
        textures = {}
        if diffuses is None:
            diffuses = self._model_diffuses(path, cfg_hint=cfg_hint)
        for index, image_path in enumerate(diffuses):
            if not image_path:
                continue
            pair = self.entries.get(image_path.lower())
            if not pair:
                continue
            try:
                data = self._read_bytes(pair[0], pair[1])
                image = decode_image(
                    data, (MATERIAL_TEXTURE_MAX_SIDE, MATERIAL_TEXTURE_MAX_SIDE),
                    suffix=os.path.splitext(image_path)[1],
                    keep_alpha=True, upscale=False)
                textures[index] = image
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("texture", exc, trace_id=trace_id, path=path,
                               diffuse=image_path)
                continue
        _dbg("texture", "standalone material textures loaded", trace_id=trace_id,
             path=path, loaded=len(textures),
             ms=round((time.perf_counter() - started) * 1000, 1))
        return textures

    def _hint_controls(self):
        """The mouse controls over the picture, the first times it is used."""
        shown = self.app.settings.get("controls_hint_shown", 0)
        if (getattr(self, "_controls_hinted", False) or not isinstance(shown, int)
                or shown >= CONTROLS_HINTS):
            return
        self._controls_hinted = True
        self.app.settings["controls_hint_shown"] = shown + 1
        self.mesh_viewer.show_hint(VIEWER_HELP, 9000)

    def _no_mesh_part(self):
        """Take the name of the part that was selected away again."""
        self.action_hint.configure(text=VIEWER_HELP)
        if getattr(self.app, "proc", None) is None:
            self.app.status.configure(text="")

    def _mesh_part(self, material):
        model = getattr(self.mesh_viewer, "model", None)
        info = (getattr(model, "material_info", {}) or {}).get(material, {})
        name = (info.get("material_name")
                or (getattr(model, "material_names", {}) or {}).get(material)
                or f"material {material + 1}")
        name = html.unescape(name)      # the CFG is XML: &lt;Default Material&gt;
        details = [name]
        rdm_material_index = info.get("rdm_material_index")
        cfg_material_index = info.get("cfg_material_index")
        if rdm_material_index is not None and cfg_material_index is not None:
            details.append(
                f"RDM group {rdm_material_index + 1} → "
                f"CFG material {cfg_material_index + 1} "
                f"(LOD {info.get('material_lod')})")
        shader = info.get("shader_id")
        if shader is not None and shader >= 0:
            details.append(
                f"ShaderID {shader}"
                + (f" ({info['shader_name']})" if info.get("shader_name") else ""))
        if info.get("material_source") == "PRP":
            details.append(f"PRP {info.get('prop_type') or 'material'}")
        preserved_c4b_attributes = info.get(
            "preserved_vertex_color_attributes", ())
        missing_c4b_streams = info.get("missing_vertex_color_streams", ())
        if preserved_c4b_attributes:
            role = info.get("vertex_data_role", "")
            details.append(f"C4b vertex data: {role}" if role
                           else "C4b vertex data kept, engine use unknown")
        elif missing_c4b_streams:
            details.append(
                "RDM4 omitted C4b stream(s) "
                + "/".join(str(index) for index in missing_c4b_streams))
        if info.get("vertex_format") and "C4b" in info["vertex_format"]:
            details.append(f"source format {info['vertex_format']}")
        uninterpreted_prp_fields = info.get("uninterpreted_prp_fields", ())
        if uninterpreted_prp_fields:
            details.append(
                f"PRP not drawn: {', '.join(uninterpreted_prp_fields)}")
        ignored_prp_fields = info.get("ignored_prp_fields", ())
        if ignored_prp_fields:
            details.append(
                f"PRP ignored by engine: {', '.join(ignored_prp_fields)}")
        scene_prp_fields = info.get("scene_prp_fields", ())
        if scene_prp_fields:
            details.append(f"{len(scene_prp_fields)} game-scene PRP setting(s)")
        if info.get("disable_revive_distance"):
            details.append("DisableReviveDistance (engine material flag)")
        diffuse_fields = {
            "cPropDiffuseTex", "cModelDiffTex", "cClothDiffTex",
        }
        if "boundMaterialTextures" in info:
            unbound_prp_textures = list(info.get("unboundMaterialTextures") or ())
        else:
            unbound_prp_textures = [
                reference for reference in info.get("prp_texture_references", ())
                if reference and reference[0] not in diffuse_fields
            ]
        if unbound_prp_textures:
            fields = ", ".join(str(reference[0]) for reference in unbound_prp_textures[:4])
            details.append(
                f"{len(unbound_prp_textures)} material texture ref(s) not bound"
                + (f" ({fields})" if fields else ""))
        if info.get("cutout"):
            details.append("cutout volume")
        alpha_mode = info.get("alpha_mode")
        if alpha_mode and alpha_mode != "OPAQUE":
            details.append(alpha_mode)
        if alpha_mode == "MASK" and info.get("alpha_cutoff") is not None:
            details.append(f"alpha cutoff {info['alpha_cutoff']:.3f}")
        if info.get("double_sided"):
            details.append("double-sided")
        diffuse_color = info.get("diffuse_color")
        if diffuse_color:
            details.append(
                "diffuse × (" + ", ".join(f"{value:.3f}" for value in diffuse_color) + ")")
        model_path = info.get("model_path") or ""
        if model_path:
            details.append(posixpath.basename(model_path))
        diffuse_path = info.get("diffuse_path") or ""
        if diffuse_path:
            details.append(posixpath.basename(diffuse_path))
        # One place, one short line: which part of which file, as the Parts list
        # calls them. All the rest is in the tooltip and in the list's Details.
        shown = list(dict.fromkeys(filter(None, (
            part_title(model, material) or name, file_title(model_path)))))
        try:
            part = {"text": "Selected: " + " · ".join(shown), "detail": " · ".join(details)}
            self.action_hint.configure(**part)
            if (hasattr(self, "details_var") and not self.details_var.get()
                    and getattr(self.app, "proc", None) is None):
                self.app.status.configure(**part)
        except tk.TclError:
            pass
        _dbg("selection", "mesh material inspected",
             trace_id=getattr(model, "preview_trace_id", ""),
             material_index=material, material_name=name, shader_id=shader,
             rdm_material_index=rdm_material_index,
             cfg_material_index=cfg_material_index,
             material_lod=info.get("material_lod"),
             model_path=model_path, cfg_path=info.get("cfg_path", ""),
             diffuse_path=diffuse_path, alpha=info.get("alpha_mode"),
             alpha_cutoff=info.get("alpha_cutoff"),
             double_sided=info.get("double_sided"),
             material_source=info.get("material_source"),
             prop_type=info.get("prop_type"),
             cutout=bool(info.get("cutout", False)))

    def _stage_cfg_bundle_for_blender(self, cfg_path, rda_root, quality="high"):
        """Stage a complete editable Anno .cfg/.ifo/.fc/.rdm/.dds/.prp bundle for io_annocfg."""
        entries = getattr(self, "entries", None) or {}
        if not cfg_path or not entries:
            return "", 0
        norm_root = cfg_path.replace("\\", "/").lstrip("/").lower()
        if str(getattr(getattr(self, "app", None), "game", "")) == "117":
            engine = self._engine_cfg_path(norm_root)
            if engine.lower() != norm_root and engine.lower() in entries:
                norm_root = engine.lower()
        if norm_root not in entries:
            alt = ("shared/" + norm_root[5:]) if norm_root.startswith("data/") else (
                "data/" + norm_root[7:] if norm_root.startswith("shared/") else "")
            if alt in entries:
                norm_root = alt
            else:
                return "", 0

        pending = [norm_root]
        seen_cfg = set()
        pending_prp = []
        seen_prp = set()
        missing_refs = []

        def _staging_failed(source_key, target, reason, exc=None):
            """Record a file that could not be read or decoded, so the bundle
            report says why parts are missing instead of dropping them."""
            detail = f"{reason}: {type(exc).__name__}: {exc}" if exc else reason
            missing_refs.append((source_key, target, f"failed ({detail})"))
            if exc is not None:
                _dbg_exception("blender", exc, action=reason, cfg=cfg_path,
                               source=source_key, path=target)
            else:
                _dbg("blender", "staging step failed", action=reason, cfg=cfg_path,
                     source=source_key, path=target)
        staged_keys = {}  # disk_rel_lower -> archive_entry_key

        def _pick_keys(target, ext):
            picked = core._deps_pick_all(entries, target, ext, quality)
            if not picked:
                relocated = self._pick_ref(target, ext)
                if relocated:
                    picked = [relocated]
            if not picked and target.startswith("data/"):
                picked = core._deps_pick_all(entries, "shared/" + target[5:], ext, quality)
            elif not picked and target.startswith("shared/"):
                picked = core._deps_pick_all(entries, "data/" + target[7:], ext, quality)
            return picked

        def _register(archive_key, logical_key=""):
            # Keep the exact archive path AND (when a data/ reference resolved to shared/
            # or vice versa) also mirror under the logical path expected by io_annocfg.
            norm_arch = archive_key.replace("\\", "/").lstrip("/")
            staged_keys.setdefault(norm_arch.lower(), (norm_arch, archive_key))
            if logical_key:
                norm_log = logical_key.replace("\\", "/").lstrip("/")
                staged_keys.setdefault(norm_log.lower(), (norm_log, archive_key))
            if archive_key.lower().endswith(".prp") and archive_key.lower() not in seen_prp:
                pending_prp.append(archive_key.lower())

        _TEXTURE_EXTS = {"dds", "tga", "png", "psd", "tif", "tiff", "bmp",
                         "jpg", "jpeg"}

        def _register_texture_family(target, picked):
            """Carry every shipped LOD of a referenced texture.

            io_annocfg derives ``stem_<quality>.dds`` from the CFG path, so a bundle
            that only carries the app's current quality breaks as soon as Blender's
            texture-quality preference differs.
            """
            stems = set()
            for path in (target, picked):
                stem = path.rsplit(".", 1)[0]
                stems.add(stem)
                stems.add(re.sub(r"_\d+$", "", stem))
            for stem in stems:
                for suffix in (".dds", "_0.dds", "_1.dds", "_2.dds", "_3.dds"):
                    candidate = stem + suffix
                    if candidate in entries:
                        _register(candidate)
                for suffix in (".tga", ".png", ".psd", ".tif", ".tiff", ".bmp"):
                    candidate = stem + suffix
                    if candidate in entries:
                        _register(candidate)

        def _scan_refs(source_key, text):
            for raw, ext in core._blender_refs(text):
                target = core._resolve_blender_ref(source_key, raw)
                if not target:
                    continue
                picked_keys = _pick_keys(target, ext)
                if not picked_keys:
                    missing_refs.append((source_key, target, ext))
                    continue
                for picked in picked_keys:
                    logical = picked
                    if target.startswith("data/") and picked.startswith("shared/"):
                        logical = "data/" + picked[7:]
                    _register(picked, logical)
                    if ext in _TEXTURE_EXTS:
                        _register_texture_family(target, picked)
                    if (ext in ("cfg", "ifo", "fc", "cf7", "xml", "prp", "bfg")
                            and picked != target and target not in entries):
                        # The CFG names a relocated/legacy path; keep the bytes at
                        # the referenced path too so io_annocfg finds it verbatim.
                        _register(picked, target)
                    if ext == "cfg":
                        pending.append(picked)

        while pending:
            key = pending.pop()
            if key in seen_cfg or key not in entries:
                continue
            seen_cfg.add(key)
            _register(key)
            stem = key[:-4]
            for side in (".ifo", ".fc", ".cf7", ".xml", ".bfg", ".prp"):
                cand = stem + side
                if cand in entries:
                    _register(cand)
                elif cand.startswith("data/") and ("shared/" + cand[5:]) in entries:
                    _register("shared/" + cand[5:], cand)
                elif cand.startswith("shared/") and ("data/" + cand[7:]) in entries:
                    _register("data/" + cand[7:], cand)
            try:
                text = self._read_entry(key)
            except Exception as exc:  # noqa: BLE001 - any archive/decode error
                _staging_failed(key, key, "read cfg to scan its references", exc)
                continue
            _scan_refs(key, text)

        # Also decode referenced .prp files (text or binary FileDB) so prop meshes
        # and shared prop atlases (e.g. Anno 1800 prop_atlas_4k_*.dds) are staged.
        filedb = getattr(self, "filedb", "") or find_filedb("")
        if pending_prp:
            with tempfile.TemporaryDirectory(prefix="anno-stage-prp-") as prp_tmp:
                while pending_prp:
                    prp_key = pending_prp.pop()
                    if prp_key in seen_prp or prp_key not in entries:
                        continue
                    seen_prp.add(prp_key)
                    pair = entries.get(prp_key)
                    if not pair:
                        continue
                    try:
                        raw_prp = self._read_bytes(pair[0], pair[1])
                    except Exception as exc:  # noqa: BLE001 - any archive error
                        _staging_failed(prp_key, prp_key, "read prp to scan its props", exc)
                        continue
                    prp_text = raw_prp.decode("utf-8", "replace").lstrip()
                    if prp_text.startswith("<"):
                        rock = "" if self._game_id() != "1800" else "".join(
                            f"<Tex>{path}</Tex>"
                            for path in terrain_stone_nodes.default_textures(prp_text))
                        _scan_refs(prp_key, prp_text + rock)
                    elif filedb and os.path.isfile(filedb):
                        try:
                            src = os.path.join(prp_tmp, f"p_{len(seen_prp)}.prp")
                            xml_out = os.path.join(prp_tmp, f"p_{len(seen_prp)}.xml")
                            with open(src, "wb") as fh:
                                fh.write(raw_prp)
                            res = subprocess.run(
                                [filedb, "fctohex", "-y", "-f", src],
                                capture_output=True, text=True, errors="replace", timeout=30,
                                creationflags=no_window_flags())
                            if res.returncode == 0 and os.path.isfile(xml_out):
                                with open(xml_out, "r", encoding="utf-8", errors="replace") as fh:
                                    _scan_refs(prp_key, fh.read())
                            else:
                                _staging_failed(
                                    prp_key, prp_key,
                                    f"FileDBReader fctohex exit {res.returncode}: "
                                    f"{(res.stderr or res.stdout or '').strip()[:200]}")
                        except Exception as exc:  # noqa: BLE001 - tool, timeout or scan error
                            _staging_failed(prp_key, prp_key, "decode binary prp", exc)
                            continue
                    else:
                        _staging_failed(prp_key, prp_key,
                                        "binary prp not decoded: FileDBReader not found")

        written = 0
        for _rel_low, (rel_path, archive_key) in staged_keys.items():
            pair = entries.get(archive_key)
            if not pair:
                continue
            try:
                blob = self._read_bytes(pair[0], pair[1])
            except Exception as exc:  # noqa: BLE001 - any archive error
                _staging_failed(archive_key, rel_path, "read file to stage it", exc)
                continue
            dest = os.path.join(rda_root, *rel_path.split("/"))
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with open(dest, "wb") as fh:
                fh.write(blob)
            written += 1

        staged_cfg = os.path.join(rda_root, *norm_root.split("/"))
        if missing_refs:
            report = os.path.join(rda_root, "_staging_missing.txt")
            try:
                with open(report, "w", encoding="utf-8") as fh:
                    for source, target, ext in missing_refs:
                        fh.write(f"{source}\t{target}\t{ext}\n")
            except OSError as exc:
                _dbg("blender", "could not write staging report", path=report,
                     error=str(exc))
            _dbg("blender", "staging bundle incomplete",
                 cfg=cfg_path, missing=len(missing_refs),
                 examples=[target for _source, target, _ext in missing_refs[:8]],
                 report=report)
        return (staged_cfg if os.path.isfile(staged_cfg) else ""), written

    def open_blender_project(self, path=None):
        """Show a saved Blender project (its GLB) in the viewer; Open in Blender reopens its .blend."""
        if not path:
            from tkinter import filedialog
            start = os.path.dirname(self._blender_save_path("x"))
            path = filedialog.askopenfilename(
                parent=self, title="Open Blender project",
                initialdir=start if os.path.isdir(start) else os.path.expanduser("~"),
                filetypes=[("Anno Blender project", "*.anno-project.json *.blend"),
                           ("All files", "*.*")])
        if not path:
            return
        stem = path[:-len(".anno-project.json")] if path.endswith(".anno-project.json") else os.path.splitext(path)[0]
        blend, glb, manifest_path = stem + ".blend", stem + ".glb", stem + ".anno-project.json"
        manifest = {}
        manifest_warning = ""
        try:
            with open(manifest_path, encoding="utf-8") as fh:
                manifest = json.load(fh)
            if not isinstance(manifest, dict):
                raise ValueError(f"expected a JSON object, got {type(manifest).__name__}")
        except FileNotFoundError:
            manifest = {}
        except (OSError, ValueError) as exc:
            manifest = {}
            manifest_warning = (f"project manifest {os.path.basename(manifest_path)} is unreadable "
                                f"({type(exc).__name__}) — game check and saved GLB name skipped")
            _dbg("project", "project manifest unreadable; opening without it", path=manifest_path,
                 error=f"{type(exc).__name__}: {exc}", level="WARN")
        if manifest.get("glb"):
            glb = os.path.join(os.path.dirname(stem), manifest["glb"])
        game = str(getattr(self.app, "game", ""))
        if manifest.get("game") and manifest["game"] != game:
            self.status_var.set(f"this project belongs to Anno {manifest['game']}: choose that game first")
            _dbg("project", "project game mismatch", path=blend, project_game=manifest["game"], game=game,
                 level="WARN")
            return
        warning_suffix = f" · {manifest_warning}" if manifest_warning else ""
        if not os.path.isfile(blend):
            self.status_var.set(f"the Blender project was not found: {blend}{warning_suffix}")
            return
        self.preview_token += 1
        token = self.preview_token
        trace_id = f"project-{token}"
        self._open_project = {"blend": blend, "glb": glb, "manifest": manifest, "token": token}
        label = f"project {os.path.basename(blend)}"
        self._new_preview_trace("open project", blend, token) if hasattr(self, "_new_preview_trace") else None
        self._set_preview_title(label, blend) if hasattr(self, "_set_preview_title") else None
        _dbg("project", "open Blender project", path=blend, glb=glb, game=game,
             source=manifest.get("source", ""), saves=manifest.get("saves", 0))
        if not os.path.isfile(glb) or GlbModel is None:
            self.status_var.set(f"{label}: no preview GLB yet (save it once in Blender) — Open in Blender reopens it"
                                f"{warning_suffix}")
            return
        self.status_var.set(f"loading {label}…{warning_suffix}")

        def work():
            try:
                try:
                    import blender_project
                    fixed = blender_project.fix_glb_alpha(glb)
                    if fixed:
                        _dbg("project", "project GLB alpha fixed (ghost walls)", path=glb, materials=fixed)
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception("project", exc, path=glb, action="fix GLB alpha")
                model = GlbModel(glb, trace_id=trace_id, asset_path=manifest.get("source", "") or blend)
                self._attach_project_compare(model, manifest.get("source", ""), token, trace_id)
                note = (f"Blender project · {manifest.get('saves', '?')} save(s) · last {manifest.get('saved_at', '?')}"
                        f" · Open in Blender reopens {os.path.basename(blend)}{warning_suffix}")
                self._prepare_picture(token, model, blend)
                self.queue.put(("mesh", token, blend, model,
                                dict(getattr(model, "embedded_textures", {})), note))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("project", exc, path=glb)
                self.queue.put(("mesh", token, blend, None, f"project preview failed: {exc}"))

        threading.Thread(target=work, daemon=True).start()

    def _attach_project_compare(self, edited, source, token, trace_id=""):
        """Load the asset the project came from and diff it with the edit
        (project_diff); both models then carry ``compare`` for the viewer's
        Original/Edited switch.  Any failure only skips the comparison."""
        if not source or not source.lower().endswith(".cfg"):
            return
        started = time.perf_counter()
        try:
            import project_diff
            original = copy.copy(     # the cached model itself carries no comparison
                self._package_mesh_cache_get(self._package_mesh_cache_key(source)))
            if original is None:
                with tempfile.TemporaryDirectory(prefix="anno-pkg-compare-",
                                                 ignore_cleanup_errors=True) as folder:
                    glb, _inst, _unique, _ = self._build_cfg_package_glb(
                        source, folder, include_props=True,
                        cancel_check=lambda: token != self.preview_token,
                        trace_id=trace_id)
                    if glb is None:
                        return
                    original = GlbModel(glb, trace_id=trace_id, asset_path=source)
            diff = project_diff.diff_models(original, edited)
            compare = {"original": original, "edited": edited, "diff": diff,
                       "showing": "edited", "source": source}
            edited.compare = compare
            original.compare = compare
            changed = [r for r in diff["rows"] if r["status"] != "same"]
            _dbg("project", "project compared with original", trace_id=trace_id, source=source,
                 original_triangles=diff["original_triangles"],
                 edited_triangles=diff["edited_triangles"], delta=diff["delta"],
                 lost=diff["lost"], added=diff["added"], duplicates_merged=diff["duplicates_merged"],
                 geometry_comparable=diff["geometry_comparable"],
                 changed_materials=len(changed),
                 lost_by=diff["lost_by_material"][:5],
                 ms=round((time.perf_counter() - started) * 1000, 1))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("project", exc, path=source, action="compare with original")

    def toggle_project_compare(self):
        """Swap the viewer between the edited project and its original,
        keeping the camera where it is."""
        viewer = getattr(self, "mesh_viewer", None)
        compare = getattr(getattr(viewer, "model", None), "compare", None)
        if not compare:
            return
        import project_diff
        compare["showing"] = "original" if compare["showing"] == "edited" else "edited"
        model = compare[compare["showing"]]
        project = getattr(self, "_open_project", None) or {}
        path = project.get("blend") or compare["source"]
        _dbg("project", "compare view switched", showing=compare["showing"],
             triangles=len(model.triangles))
        self.queue.put(("mesh", self.preview_token, path, model,
                        dict(getattr(model, "embedded_textures", {})),
                        f"showing {compare['showing'].upper()} · " + " · ".join(
                            project_diff.summary_lines(compare["diff"])[:2]),
                        None, {}))

    def _launch_blender_project(self, blend, trace_id=""):
        folder = tempfile.mkdtemp(prefix="anno-blender-project-")
        try:
            env, _mode = self._blender_env(folder, trace_id, os.path.basename(blend), "", blend)
            env.pop("ANNO_RDA_SAVE_BLEND", None)  # it already has its home
            command = [self.blender, blend, "--python", os.path.join(HERE, "open_project.py")]
            process = subprocess.Popen(command, env=env, creationflags=no_window_flags())
            self.viewer_proc = process
            _dbg("blender", "project reopened in Blender", trace_id=trace_id, pid=process.pid,
                 path=blend, args=command[1:])
            self.status_var.set(f"reopened {os.path.basename(blend)} in Blender — Ctrl+S saves it and "
                                "refreshes the preview here (Open Blender project)")

            def cleanup():
                try:
                    process.wait()
                finally:
                    _remove_browser_temp(folder, action="remove Blender project add-on copy",
                                         trace_id=trace_id)
            threading.Thread(target=cleanup, daemon=True).start()
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("blender", exc, stage="reopen project", path=blend)
            _remove_browser_temp(folder, action="remove failed project launch", trace_id=trace_id)
            self.status_var.set(f"Blender did not start: {exc}")

    def open_in_blender(self):
        trace_id = getattr(self, "_active_preview_trace", "")
        project = getattr(self, "_open_project", None)
        if project and project.get("token") == self.preview_token and self.blender:
            self._launch_blender_project(project["blend"], trace_id)
            return
        _dbg("action", "open in Blender requested", trace_id=trace_id)
        if not self.blender or not self.rdm4:
            self.status_var.set("Blender or rdm4 is missing: set it on the Tools tab")
            return
        is_complete, path, cfg_hint, number = self._resolve_3d_target()
        if not is_complete and (not path or not path.lower().endswith(".rdm")):
            self.status_var.set("select an object with a 3D model first")
            return
        archive = entry = None
        if not is_complete:
            pair = self.entries.get(path.lower())
            if not pair:
                self.status_var.set("this model is not in the open game")
                return
            archive, entry = pair
        self.status_var.set(
            f"preparing {self._shown_name(cfg_hint)} for Blender…"
            if is_complete else f"preparing {posixpath.basename(path)} for Blender…")

        def work():
            folder = tempfile.mkdtemp(prefix="anno-blender-")
            self.browser_tmp.append(folder)
            try:
                (glb, label_name, tex_count, texture_label,
                 staged_cfg, staged_rda) = self._prepare_for_blender(
                    is_complete, path, cfg_hint, archive, entry, folder, trace_id, number)
                if staged_cfg and staged_rda:
                    self.queue.put(
                        ("launch_blender", folder, glb, label_name, tex_count,
                         texture_label, trace_id, staged_cfg, staged_rda))
                else:
                    self.queue.put(
                        ("launch_blender", folder, glb, label_name, tex_count,
                         texture_label, trace_id))
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("blender", exc, trace_id=trace_id,
                               stage="prepare model for Blender",
                               cfg=cfg_hint if is_complete else "",
                               path=path if not is_complete else "")
                _remove_browser_temp(
                    folder, action="remove failed Blender staging directory",
                    trace_id=trace_id)
                self.queue.put(("launch_blender_err", str(exc)))

        threading.Thread(target=work, daemon=True).start()

    def _prepare_for_blender(self, is_complete, path, cfg_hint, archive, entry, folder,
                             trace_id="", number=None):
        """Stage the package / model exactly as Open in Blender does."""
        staged_cfg = ""
        staged_rda = ""
        if is_complete:
            staged_rda = os.path.join(folder, "rda")
            os.makedirs(staged_rda, exist_ok=True)
            staged_cfg, staged_files = self._stage_cfg_bundle_for_blender(
                cfg_hint, staged_rda, quality="high")
            _dbg("blender", "staged native CFG bundle for Blender",
                 trace_id=trace_id, cfg=cfg_hint, staged_cfg=staged_cfg,
                 staged_files=staged_files)
            glb, inst_count, _uniq, tex_count = self._build_cfg_package_glb(
                cfg_hint, folder, include_props=True)
            counts = self._dep_reports.get(cfg_hint.lower(), self._last_dep_counts)
            total_parts = counts.get("instances", inst_count)
            prefix = "PARTIAL package" if counts.get("partial") else "complete package"
            label_name = (
                f"{prefix} {posixpath.basename(cfg_hint)} "
                f"({inst_count}/{total_parts} parts placed)")
            texture_label = "GLB texture objects"
        else:
            target, target_archive, target_entry, _data, note, _clip = (
                self._resolve_preview_rdm(
                    path, archive, entry, cfg_hint, trace_id))
            glb, tex_count = self._convert_rdm_to_glb(
                target, target_archive, target_entry, folder, cfg_hint=cfg_hint,
                trace_id=trace_id, **self._lone_mesh_overrides(
                    target, target_archive, target_entry, cfg_hint, trace_id, number))
            label_name = posixpath.basename(target)
            if note:
                label_name = f"{label_name} ({note})"
            texture_label = "source texture slots"
        return glb, label_name, tex_count, texture_label, staged_cfg, staged_rda

    def blender_round_trip_check(self, paths, report_dir="", on_line=None, timeout=900):
        """Open each asset in background Blender exactly like Open in Blender,
        then check editing, saving, reopening and CFG export (blender_check.py).

        Returns a list of per-asset results; writes JSON + summary.md to *report_dir*.
        """
        say = on_line or (lambda _text: None)
        game = str(getattr(self.app, "game", ""))
        stamp = time.strftime("%Y%m%d-%H%M%S")
        report_dir = report_dir or os.path.join(ROOT, "logs", "blender-check", f"{stamp}-{game}")
        os.makedirs(report_dir, exist_ok=True)
        results = []
        if not self.blender:
            say("Blender is not configured")
            return results
        for path in [str(p).strip() for p in paths if str(p).strip()]:
            trace_id = f"blender-check-{len(results) + 1}"
            low = path.lower()
            is_complete = low.endswith(".cfg")
            archive = entry = None
            if not is_complete:
                pair = self.entries.get(low)
                if not pair:
                    results.append({"path": path, "ok": False, "problems": ["not in the archives"]})
                    continue
                archive, entry = pair
            folder = tempfile.mkdtemp(prefix="anno-blender-check-")
            stem = re.sub(r"[^A-Za-z0-9_.-]+", "_", posixpath.splitext(posixpath.basename(path))[0])
            report = os.path.join(report_dir, stem + ".json")
            started = time.perf_counter()
            entry_result = {"path": path, "game": game}
            try:
                say(f"staging {path}")
                (glb, label_name, _tex, _label, staged_cfg, staged_rda) = self._prepare_for_blender(
                    is_complete, path, path if is_complete else "", archive, entry, folder, trace_id)
                env, _mode = self._blender_env(folder, trace_id, label_name, glb, staged_cfg)
                env["ANNO_RDA_SAVE_BLEND"] = os.path.join(report_dir, "blends", stem + ".blend")
                env["ANNO_RDA_CHECK_REPORT"] = report
                env["ANNO_RDA_CHECK_EXPORT"] = os.path.join(report_dir, "export", stem)
                command = [self.blender, "--background", "--factory-startup",
                           "--python", os.path.join(HERE, "open_model.py"),
                           "--python", os.path.join(HERE, "blender_check.py"), "--", glb]
                if staged_cfg and staged_rda:
                    command += ["--cfg", staged_cfg, "--rda-dir", staged_rda]
                say(f"blender {path}")
                proc = subprocess.run(command, env=env, capture_output=True, text=True,
                                      encoding="utf-8", errors="replace", timeout=timeout,
                                      creationflags=no_window_flags())
                with open(os.path.join(report_dir, stem + ".blender.log"), "w", encoding="utf-8") as fh:
                    fh.write(proc.stdout or "")
                    fh.write(proc.stderr or "")
                if os.path.isfile(report):
                    with open(report, encoding="utf-8") as fh:
                        entry_result.update(json.load(fh))
                else:
                    entry_result.update({"ok": False, "problems": [
                        f"Blender wrote no report (exit {proc.returncode}); see {stem}.blender.log"]})
                entry_result["returncode"] = proc.returncode
            except subprocess.TimeoutExpired:
                entry_result.update({"ok": False, "problems": [f"Blender timed out after {timeout}s"]})
            except Exception as exc:  # noqa: BLE001
                _dbg_exception("blender-check", exc, path=path)
                entry_result.update({"ok": False, "problems": [f"{type(exc).__name__}: {exc}"]})
            finally:
                _remove_browser_temp(folder, action="remove Blender check staging", trace_id=trace_id)
            entry_result["seconds_total"] = round(time.perf_counter() - started, 1)
            level = "INFO" if entry_result.get("ok") else "ERROR"
            _dbg("blender-check", "round trip " + ("ok" if entry_result.get("ok") else "FAILED"),
                 path=path, game=game, problems=entry_result.get("problems", [])[:5],
                 warnings=entry_result.get("warnings", [])[:5],
                 import_mode=entry_result.get("import_mode", ""), level=level)
            say(f"{'OK  ' if entry_result.get('ok') else 'FAIL'} {path} "
                f"({entry_result['seconds_total']}s) {'; '.join(entry_result.get('problems', [])[:2])}")
            results.append(entry_result)
        lines = [f"# Blender round-trip check ({game}, {stamp})", "",
                 "| asset | result | import | objects | polys | images packed | export | problems |",
                 "|---|---|---|---|---|---|---|---|"]
        for r in results:
            opened = r.get("opened", {})
            export = r.get("checks", {}).get("export", "")
            export = "ok" if isinstance(export, dict) and export.get("bytes") else str(export)[:30]
            lines.append(f"| `{r['path']}` | {'OK' if r.get('ok') else 'FAIL'} | {r.get('import_mode', '')} | "
                         f"{opened.get('objects', '')} | {opened.get('polygons', '')} | "
                         f"{opened.get('packed_images', '')}/{opened.get('images', '')} | {export} | "
                         f"{'; '.join(r.get('problems', []))[:300]} |")
        with open(os.path.join(report_dir, "summary.md"), "w", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
        say(f"report: {os.path.join(report_dir, 'summary.md')}")
        _prune_blender_check_blends(os.path.dirname(report_dir))
        return results

    def _blender_save_path(self, asset):
        """<Output>/blender/<game>/<asset>.blend, never overwriting an earlier save."""
        game = str(getattr(getattr(self, "app", None), "game", "") or "game")
        out_dir = ""
        try:
            out_dir = (self.app.out_var.get() or "").strip()
        except (AttributeError, RuntimeError, tk.TclError) as exc:
            # No app/out_var, Tk torn down, or read from a worker thread
            # while the main loop is not running: use the default folder.
            _dbg("blender", "output folder unavailable; using default",
                 error=f"{type(exc).__name__}: {exc}")
        if not out_dir:
            out_dir = os.path.join(os.path.expanduser("~"), "Documents", "AnnoRDA")
        if not os.path.isabs(out_dir):
            out_dir = os.path.join(ROOT, out_dir)
        stem = os.path.splitext(os.path.basename(str(asset).split(" (", 1)[0]))[0]
        for prefix in ("complete package ", "PARTIAL package "):
            if stem.startswith(prefix):
                stem = stem[len(prefix):]
        stem = re.sub(r"[^A-Za-z0-9_.-]+", "_", stem).strip("._") or "anno_asset"
        folder = os.path.join(out_dir, "blender", game)
        candidate = os.path.join(folder, stem + ".blend")
        number = 2
        while os.path.exists(candidate):
            candidate = os.path.join(folder, f"{stem}-{number}.blend")
            number += 1
        return candidate

    def _blender_env(self, folder, trace_id, label_name, glb="", cfg_path=""):
        """Isolated add-on, tool paths and save path for a Blender run."""
        user_config_mode = "Blender default user config"
        env = os.environ.copy()
        # Never install into or modify the user's Blender profile. The
        # preview gets a throwaway config and its own add-on copy, so an
        # older/custom Blender installation stays exactly as the user set
        # it up.
        isolated_config = os.path.join(folder, "blender-config")
        isolated_scripts = os.path.join(folder, "blender-scripts")
        addon_target = os.path.join(isolated_scripts, "addons", "io_annocfg")
        os.makedirs(os.path.dirname(addon_target), exist_ok=True)
        shutil.copytree(
            os.path.join(ROOT, "tools", "blender-addons", "io_annocfg"),
            addon_target, dirs_exist_ok=True,
            ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
        os.makedirs(isolated_config, exist_ok=True)
        _seed_blender_userpref(self.blender, isolated_config)
        env["BLENDER_USER_CONFIG"] = isolated_config
        env["BLENDER_USER_SCRIPTS"] = isolated_scripts
        user_config_mode = "isolated add-on and config (user profile untouched)"
        _dbg("blender", "isolated add-on staged for viewer",
             trace_id=trace_id, addon=addon_target,
             config=isolated_config, scripts=isolated_scripts)
        env["ANNO_RDA_EXTRACT_DIR"] = ROOT
        numbers = model_random.count(self._game_id())
        if numbers:
            env["ANNO_RDA_MODEL_NUMBERS"] = str(numbers)
        env["ANNO_RDA_TRACE_ID"] = trace_id
        env["ANNO_RDA_ASSET"] = label_name
        env["ANNO_RDA_PREVIEW_FOCUS"] = "0"
        env["ANNO_RDA_GAME"] = str(getattr(getattr(self, "app", None), "game", "") or "")
        env.update(blender_shader_rules.environment(env["ANNO_RDA_GAME"]))
        if env["ANNO_RDA_GAME"] == "1800":
            env["ANNO_RDA_LIVE_POSE_MASK"] = str(clip_pose.live_pose_mask() or "")
        env["ANNO_RDA_SOURCE"] = str(getattr(self, "current_cfg_path", "") or label_name or "")
        save_blend = self._blender_save_path(cfg_path or label_name or glb)
        if save_blend:
            env["ANNO_RDA_SAVE_BLEND"] = save_blend
            _dbg("blender", "scene will be saved to", trace_id=trace_id, path=save_blend)
        if getattr(self, "filedb", ""):
            env["FILEDB_READER"] = self.filedb
        if getattr(self, "rdm4", ""):
            env["RDM4"] = self.rdm4
        if getattr(self, "texconv", ""):
            env["TEXCONV"] = self.texconv
        if hasattr(getattr(self, "app", None), "out_var"):
            try:
                out_dir = (self.app.out_var.get() or "").strip()
                if out_dir:
                    env["ANNO_RDA_OUTPUT_DIR"] = out_dir
            except (AttributeError, RuntimeError, tk.TclError) as exc:
                # Tk torn down or read off the main loop: Blender just
                # runs without ANNO_RDA_OUTPUT_DIR.
                _dbg("blender", "output folder unavailable for Blender env",
                     trace_id=trace_id, error=f"{type(exc).__name__}: {exc}")
        tools_dir = os.path.join(ROOT, "tools")
        tool_dirs = [os.path.join(tools_dir, "bin"), tools_dir]
        env["PATH"] = os.pathsep.join(
            folder for folder in tool_dirs if os.path.isdir(folder)
        ) + os.pathsep + env.get("PATH", "")
        return env, user_config_mode

    def _spawn_blender_viewer(self, folder, glb, label_name, tex_count,
                              texture_label, trace_id="", cfg_path="", rda_dir=""):
        command = []
        user_config_mode = "Blender default user config"
        try:
            env, user_config_mode = self._blender_env(folder, trace_id, label_name, glb, cfg_path)
            command = [
                self.blender, "--factory-startup",
                "--window-maximized",
                "--python", os.path.join(HERE, "open_model.py"), "--", glb,
            ]
            if cfg_path and rda_dir:
                command += ["--cfg", cfg_path, "--rda-dir", rda_dir]
            process = subprocess.Popen(
                command,
                env=env, creationflags=no_window_flags())
            self.viewer_proc = process
            _dbg("blender", "interactive viewer launched",
                 trace_id=trace_id, pid=process.pid, tool=self.blender,
                 args=command[1:], cwd=os.getcwd(), folder=folder,
                 path=glb, label=label_name,
                 user_config_mode=user_config_mode)
            self.status_var.set(
                f"opened {label_name} in Blender"
                + (f" · saves to {env['ANNO_RDA_SAVE_BLEND']}" if env.get("ANNO_RDA_SAVE_BLEND") else ""))
            if os.name == "nt":
                threading.Thread(
                    target=self._raise_viewer, args=(process.pid,), daemon=True).start()

            def cleanup():
                try:
                    returncode = process.wait()
                    if returncode not in (None, 0):
                        _dbg("blender", "interactive viewer exited nonzero",
                             trace_id=trace_id, pid=process.pid,
                             returncode=returncode, path=glb, label=label_name)
                        self.queue.put((
                            "blender_exit", trace_id, label_name,
                            returncode, glb, process.pid))
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception(
                        "blender", exc, action="wait for interactive viewer",
                        trace_id=trace_id, pid=process.pid, path=glb,
                        label=label_name)
                finally:
                    if self.viewer_proc is process:
                        self.viewer_proc = None
                    _remove_browser_temp(
                        folder, action="remove completed Blender viewer directory",
                        trace_id=trace_id)

            threading.Thread(target=cleanup, daemon=True).start()
        except Exception as exc:  # noqa: BLE001
            _dbg_exception(
                "blender", exc, stage="launch viewer", trace_id=trace_id,
                path=glb, label=label_name, tool=self.blender,
                args=command[1:], cwd=os.getcwd(), folder=folder,
                user_config_mode=user_config_mode)
            _remove_browser_temp(
                folder, action="remove failed Blender viewer directory",
                trace_id=trace_id)
            if folder in self.browser_tmp:
                self.browser_tmp.remove(folder)
            self.status_var.set(f"Blender did not start: {exc}")

    def _raise_viewer(self, pid):
        try:
            import ctypes
            from ctypes import wintypes
            user32 = ctypes.windll.user32
            found = []

            @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
            def callback(hwnd, _lparam):
                owner = wintypes.DWORD()
                user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
                if owner.value != pid or not user32.IsWindowVisible(hwnd):
                    return True
                length = user32.GetWindowTextLengthW(hwnd)
                title = ctypes.create_unicode_buffer(length + 1)
                user32.GetWindowTextW(hwnd, title, length + 1)
                if "Blender" in title.value:
                    found.append(hwnd)
                    return False
                return True

            for _ in range(80):
                found.clear()
                user32.EnumWindows(callback, 0)
                if found:
                    hwnd = found[0]
                    user32.ShowWindow(hwnd, 9)
                    user32.SetWindowPos(
                        hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040)
                    user32.SetForegroundWindow(hwnd)
                    return
                time.sleep(0.25)
        except Exception as exc:  # noqa: BLE001
            _dbg_exception(
                "blender", exc, action="raise interactive viewer window",
                pid=pid, platform=sys.platform)

    def stop_viewer(self):
        process = self.viewer_proc
        if process is not None:
            try:
                if process.poll() is None:
                    process.terminate()
            except OSError as exc:
                _dbg_exception("blender", exc, action="terminate interactive viewer",
                               pid=getattr(process, "pid", None))
            self.viewer_proc = None
        self.mesh_viewer = None

    def cleanup_tmp(self):
        self.archive.close_readers("close reader during browser cleanup")
        for item in self.browser_tmp:
            _remove_browser_temp(item, action="remove temporary browser output")
        self.browser_tmp.clear()

    def write_dependency_report(self):
        import datetime
        os.makedirs(os.path.join(ROOT, "logs"), exist_ok=True)
        target = os.path.join(ROOT, "logs", "dependencies-" +
                              datetime.datetime.now().strftime("%Y%m%d-%H%M%S") + ".txt")
        cfg_key = self.current_cfg_path.lower()
        package_counts = getattr(self, "_dep_reports", {}).get(cfg_key, {})
        package_matches_cfg = (
            getattr(self, "_last_package_components_cfg", "") == cfg_key)
        package_components = (
            getattr(self, "_last_package_components", [])
            if package_matches_cfg else [])
        if not package_counts and package_matches_cfg:
            package_counts = getattr(self, "_last_dep_counts", {})
        report_counts = package_counts if package_counts else (
            getattr(self, "_last_dep_counts", {}) if package_matches_cfg else {})
        counts_text = ", ".join(
            f"{key}={value}" for key, value in report_counts.items()
        ) or "not recorded for this CFG"
        lines = [f"cfg: {self.current_cfg_path}", f"counts: {counts_text}"]
        if "unique" in package_counts:
            lines.append(
                "package counts (parts / unique / missing / unsupported): "
                f"{package_counts.get('instances', 0)} / "
                f"{package_counts.get('unique', 0)} / "
                f"{package_counts.get('missing', 0)} / "
                f"{package_counts.get('unsupported', 0)}")
        else:
            lines.append("package counts: no package build recorded for this CFG")
        lines.append("")
        package_trace = (
            getattr(self, "_last_dep_trace", []) if package_matches_cfg else [])
        for kind, target_path, depth, status in package_trace:
            lines.append(f"{'  ' * int(depth)}{kind}: {target_path} -> {status}")
        if package_components:
            lines.extend([
                "",
                (f"package component/placement inventory "
                 f"({len(package_components)} rows; repeated placements preserved):"),
            ])

            def format_values(values):
                if values is None:
                    return "(not recorded)"
                return "(" + ", ".join(f"{float(value):.8g}" for value in values) + ")"

            for component in package_components:
                placement = component.get("placement_index")
                tag = (f"#{int(placement):03d}" if placement is not None
                       else "[reference]")
                requested = component.get("requested_path", "")
                resolved = component.get("resolved_path", "")
                winner = self.entries.get(resolved.lower()) if resolved else None
                archive = winner[0] if winner else "(not present in merged index)"
                lines.extend([
                    f"{tag} {component.get('kind', 'component')}",
                    f"  Resolution status: {component.get('resolution_status', 'unknown')}",
                    f"  Conversion status: {component.get('conversion_status', 'not recorded')}",
                    f"  Owner CFG: {component.get('source_cfg', '') or '(not recorded)'}",
                    f"  Requested path: {requested or '(none)'}",
                    f"  Resolved path: {resolved or '(none)'}",
                    f"  Winning archive: {archive}",
                ])
                evidence_cfg = component.get("resolution_evidence_cfg")
                if evidence_cfg:
                    lines.append(f"  Resolution evidence CFG: {evidence_cfg}")
                transform = component.get("local_transform") or {}
                if transform:
                    lines.extend([
                        f"  Local position: {format_values(transform.get('position'))}",
                        f"  Local rotation XYZW: {format_values(transform.get('rotation'))}",
                        f"  Local scale: {format_values(transform.get('scale'))}",
                    ])
                world_position = component.get("world_position")
                if world_position is not None:
                    lines.append(f"  World position: {format_values(world_position)}")
                source_prop = component.get("source_prop")
                if source_prop:
                    lines.append(f"  Source PRP: {source_prop}")
                diffuse_paths = [path for path in component.get("diffuse_paths", ()) if path]
                if diffuse_paths:
                    lines.append(f"  Diffuse textures: {', '.join(diffuse_paths)}")
                for index, material in enumerate(component.get("prop_materials", ())):
                    material_fields = [f"PRP material {index + 1}"]
                    if material.get("prop_type"):
                        material_fields.append(f"type={material['prop_type']}")
                    if material.get("alpha_mode"):
                        material_fields.append(f"alpha={material['alpha_mode']}")
                    if material.get("alpha_cutoff") is not None:
                        material_fields.append(
                            f"alpha_cutoff={float(material['alpha_cutoff']):.6g}")
                    if material.get("force_alpha_blend"):
                        material_fields.append("force_alpha_blend=True")
                    if material.get("double_sided") is not None:
                        material_fields.append(
                            f"double_sided={bool(material['double_sided'])}")
                    if material.get("vertex_format"):
                        material_fields.append(
                            f"vertex_format={material['vertex_format']}")
                    if material.get("color"):
                        material_fields.append(
                            "diffuse_color=" + format_values(material["color"]))
                    lines.append("  " + " · ".join(material_fields))
                    uninterpreted = material.get("uninterpreted_prp_fields", ())
                    if uninterpreted:
                        lines.append(
                            "    PRP settings not drawn: " + ", ".join(uninterpreted))
                    ignored = material.get("ignored_prp_fields", ())
                    if ignored:
                        lines.append(
                            "    PRP settings ignored by engine: " + ", ".join(ignored))
                    scene_only = material.get("scene_prp_fields", ())
                    if scene_only:
                        lines.append(
                            "    PRP settings for the game scene: " + ", ".join(scene_only))
                    for name, value in material.get("prp_settings", ()):
                        lines.append(f"    PRP {name}: {value}")
                    for name, requested, resolved in material.get(
                            "texture_references", ()):
                        if name in (
                                "cPropDiffuseTex", "cModelDiffTex", "cClothDiffTex"):
                            texture_status = (
                                "resolved diffuse slot" if resolved
                                else "unresolved diffuse slot")
                        else:
                            texture_status = (
                                "resolved, not bound by preview" if resolved
                                else "unresolved, not bound by preview")
                        lines.append(
                            f"    PRP texture {name}: {requested} -> "
                            f"{resolved or '(unresolved)'} [{texture_status}]")
                lines.append("")
        else:
            lines.extend(["", "package component/placement inventory: unavailable for this CFG"])
        with open(target, "w", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
        _dbg("package", "dependency report", path=target,
             missing=self._last_dep_counts.get("missing", 0))
        return target

    def _with_twins(self, cfg_path, models):
        """*models* with a name of its own for every entry of the CFG that
        shares a mesh but looks or moves differently (model_twins)."""
        text = self._read_entry(cfg_path) or ""
        meshes = [mesh and (self._pick_ref(mesh, "rdm", with_confidence=True)[0] or "")
                  for mesh in cfg_text.cfg_model_meshes(cfg_path, text)]
        twins = model_twins.choices(text, meshes)
        return [name for model in models for name in twins.get(model, (model,))]

    def _load_cfg(self, token, path, archive, entry, deep=False):
        started = time.perf_counter()
        try:
            if str(getattr(getattr(self, "app", None), "game", "")) == "117":
                engine = self._engine_cfg_path(path)
                if engine.lower() != path.lower() and engine.lower() in self.entries:
                    path = engine
            pending = [path.lower()]
            seen_cfg = set()
            images = []
            models = []
            image_seen = set()
            model_seen = set()
            animation_count = 0
            hidden_defaults = 0
            unsupported_models = set()
            unverified_refs = []
            ambiguous_refs = []
            unverified_seen = set()
            ambiguous_seen = set()
            while pending:
                cfg_path = pending.pop()
                if cfg_path in seen_cfg or cfg_path not in self.entries:
                    continue
                seen_cfg.add(cfg_path)
                cfg_archive, cfg_entry = self.entries[cfg_path]
                text = self._read_bytes(cfg_archive, cfg_entry)[:8_000_000]
                text = self._normalize_cfg(text.decode("utf-8", "replace"))
                animation_count += len(re.findall(
                    r"<ConfigType>\s*ANIMATION\s*</ConfigType>", text, re.I))
                for raw, ext in core._blender_refs(text):
                    target = core._resolve_blender_ref(cfg_path, raw)
                    picked, confidence = self._pick_ref(
                        target, ext, with_confidence=True)
                    if not picked:
                        ambiguous_key = (raw, target, confidence)
                        if confidence and ambiguous_key not in ambiguous_seen:
                            ambiguous_seen.add(ambiguous_key)
                            ambiguous_refs.append((raw, target, confidence))
                        continue
                    unverified_key = (target, picked, confidence)
                    if confidence and unverified_key not in unverified_seen:
                        unverified_seen.add(unverified_key)
                        unverified_refs.append((raw, target, picked, confidence))
                    if ext == "cfg":
                        if deep and picked not in seen_cfg:
                            pending.append(picked)
                    elif ext in ("rdm", "fbx"):
                        if picked.lower().endswith(".bfg"):
                            unsupported_models.add(picked)
                            continue
                        if picked not in model_seen:
                            model_seen.add(picked)
                            models.append(picked)
                    elif ext in ("dds", "png", "tga", "bmp", "jpg", "jpeg", "psd", "tif", "tiff"):
                        picked = self._best_lod(picked)
                        if is_engine_placeholder(picked):
                            hidden_defaults += 1
                            continue
                        if picked not in image_seen:
                            image_seen.add(picked)
                            images.append(picked)
            # ANIMATION sections reference clips (`anim/ship_01_idle.rdm`) with
            # the same <FileName> tag as meshes; they are not models to show.
            if _rdm_kind is not None:
                kept = []
                for model in models:
                    pair = self.entries.get(model.lower()) or self.entries.get(model)
                    try:
                        kind = (_rdm_kind(self._read_bytes(pair[0], pair[1]))
                                if pair and model.lower().endswith(".rdm") else "")
                    except Exception:  # noqa: BLE001 - keep it listed
                        kind = ""
                    if kind == _RDM_KIND_ANIMATION:
                        continue
                    kept.append(model)
                models = kept
            models.sort(key=lambda m: ("lod0" not in m, m))
            if not models:
                pkg_nodes = self._collect_cfg_package_nodes(
                    path, include_props=True, max_depth=8, max_instances=PACKAGE_MAX_PLACEMENTS)
                for node in pkg_nodes:
                    rdm_p = node[0]
                    if rdm_p not in model_seen:
                        model_seen.add(rdm_p)
                        models.append(rdm_p)
                models.sort(key=lambda m: ("lod0" not in m, m))
            models = self._with_twins(path, models)
            effects_alone = not models and self._effect_only_box(path) is not None
            if token != self.preview_token:
                return
            scope = "full closure (with nested props)" if deep else "this cfg only"
            detail = (
                f"{scope}   |   {len(seen_cfg)} cfg · {len(models)} models · "
                f"{len(images)} unique images"
                + (f" · {animation_count} animations" if animation_count else "")
                + (f"   |   {hidden_defaults} engine-default references filtered from thumbnails; "
                   "listed in Dependencies" if hidden_defaults else "")
                + (f"   |   {len(unsupported_models)} .bfg models unsupported"
                   if unsupported_models else "")
                + (f"   |   {len(unverified_refs)} path fallbacks unverified"
                   if unverified_refs else "")
                + (f"   |   {len(ambiguous_refs)} ambiguous fallback(s) rejected"
                   if ambiguous_refs else "")
            )
            _dbg("cfg", "parsed", path=path, cfgs=len(seen_cfg), models=len(models),
                 images=len(images), unverified_refs=len(unverified_refs),
                 ambiguous_refs=len(ambiguous_refs),
                 ms=round((time.perf_counter() - started) * 1000, 1))
            self.queue.put(("cfg_meta", token, path, len(images), detail, models, images,
                            effects_alone))
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("cfg", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                           path=path, archive=archive, stage="dependency preview")
            self.queue.put(("cfg_meta", token, path, 0, f"cfg preview failed: {exc}", [], []))

    # ------------------------------------------------------------ render
    def _clear_gallery(self):
        self.mesh_viewer = None
        self._gallery_again, self._rows_height = None, 0
        self._show_object_bar(True)
        card = getattr(self, "_message_card", None)
        if card is not None:
            card.destroy()
        self._message_card = None
        for child in self.gallery.winfo_children():
            child.destroy()
        self.gallery_photos = []
        self.photo = None
        self._text_preview_widget = None
        self._text_preview_scrollbar = None
        scrollbar = getattr(self, "preview_scrollbar", None)
        if scrollbar is not None:
            try:
                scrollbar.grid()
            except tk.TclError:
                pass
        # Clear any scroll offset/large gallery extent before placing a new
        # preview; otherwise a 3D mesh can appear clipped after a long gallery
        # or text preview was scrolled.
        self._reset_preview_canvas()

    def _loading_title(self, path):
        return f"Loading {self._shown_name(path)}…"

    def _says_loading(self, path):
        """Is the loading page of *path* up already?"""
        card = getattr(self, "_message_card", None)
        return (card is not None and bool(card.winfo_exists())
                and getattr(card, "title", "") == self._loading_title(path))

    def _show_loading(self, path):
        """One page from the click to the picture: the steps of a load share it."""
        if not self._says_loading(path):
            self._show_message(self._loading_title(path), "")
            self._message_card.title = self._loading_title(path)

    def _keep_loading_page(self):
        """Take the loading page out of _clear_gallery's reach, for _uncover."""
        card = getattr(self, "_message_card", None)
        if getattr(card, "waiting", None) is None or not card.winfo_exists():
            return None
        self._message_card = None
        return card

    def _uncover(self, card, viewer):
        """*card* lies over *viewer* until its first picture is there: starting
        the 3D view takes up to a second, and showed an empty room."""
        if (viewer is self.mesh_viewer and viewer.winfo_exists()
                and viewer._gl is None and not viewer._gl_failed):
            self.after(10, self._uncover, card, viewer)
        else:
            card.destroy()

    def _show_message(self, title, detail, *, show_browse=False, action=None, choices=()):
        self._clear_gallery()
        if getattr(self, "preview_scrollbar", None) is not None:
            try:
                self.preview_scrollbar.grid_remove()
            except tk.TclError:
                pass
        # On the canvas itself, not in the gallery: it then stays in the middle
        # when the window grows, also while the app starts.
        box = ttk.Frame(self.canvas, padding=(16, 12))
        box.place(relx=0.5, rely=0.5, anchor="center")
        ttk.Label(box, text=title, style="Title.TLabel", anchor="center",
                  justify="center").pack(fill="x")
        detail_lbl = ttk.Label(
            box, text=detail, style="Soft.TLabel",
            wraplength=560,
            anchor="center", justify="center")
        waits = title.endswith("…")
        if detail or show_browse or waits:      # room for a step: nothing moves then
            detail_lbl.pack(fill="x", pady=(6, 0))
        if waits:                       # show that it is still going
            busy = ttk.Progressbar(box, mode="indeterminate", length=220)
            busy.pack(pady=(12, 0))
            busy.start(15)
            box.waiting = (time.monotonic(), busy, detail_lbl)
        if action is not None:
            ttk.Button(box, text=action[0], style="CompactAccent.TButton",
                       command=action[1]).pack(pady=(12, 0))
        for number, (label, command) in enumerate(choices):
            ttk.Button(box, text=label, style="Compact.TButton", command=command).pack(
                fill="x", pady=(1 if number else 10, 1))
        if show_browse:
            self._show_object_bar(False)
            self._empty_detail_lbl = detail_lbl
            if getattr(self, "asset_drawer_open", False):
                detail_lbl.configure(
                    text=WELCOME_OPEN)
            self._empty_browse_btn = ttk.Button(
                box, text="Browse assets", style="CompactAccent.TButton",
                command=self.open_asset_drawer)
            if not getattr(self, "asset_drawer_open", False):
                self._empty_browse_btn.pack(pady=(12, 0))
            self._recent_box = ttk.Frame(box)
            self._recent_box.pack(pady=(18, 0))
            self._recent_buttons = []
            for title, rows in (("Favorites", self._favorites()), ("Recent", self._recent())):
                if not rows:
                    continue
                more = len(rows) - TILES if title == "Favorites" else 0
                heading = f"{title} · {more} more with Ctrl+K" if more > 0 else title
                ttk.Label(self._recent_box, text=heading, style="Soft.TLabel").pack(
                    anchor="w", pady=(8, 4))
                row = ttk.Frame(self._recent_box)
                row.pack(anchor="w")
                for path, name in rows[:TILES]:
                    shown = fit_middle(name, self._tile_pixels(TILE_SIZE[0])[0],
                                        tkfont.nametofont("TkDefaultFont").measure)
                    tile = ttk.Button(row, text=shown, style="Tile.TButton",
                                      command=lambda p=path, n=name: self.open_asset(p, n))
                    tile.pack(side="left", padx=(0, 8))
                    if shown != name:
                        ToolTip(tile, name, self.colors)
                    self._recent_buttons.append((path, tile))
            self._give_recent_icons()
        else:
            self._empty_detail_lbl = None
            self._empty_browse_btn = None
        self._message_card = box
        self._refresh_scrollregion()
        self.canvas.yview_moveto(0)

    def _show_text(self, text, info, path=""):
        self._clear_gallery()
        self.preview_info.configure(text=info)
        if getattr(self, "preview_scrollbar", None) is not None:
            self.preview_scrollbar.grid_remove()
        widget = tk.Text(
            self.gallery, bg=self.colors["log_bg"], fg=self.colors["fg"],
            insertbackground=self.colors["fg"], wrap="word", borderwidth=0,
            highlightthickness=0, font="TkFixedFont", height=30, width=1,
            padx=10, pady=8, spacing1=1, spacing3=1,
            selectbackground=self.colors["accent"],
            selectforeground=self.colors["accent_fg"])
        # A tab as wide as two spaces: at eight, deep XML left no room for text.
        widget.configure(tabs=(tkfont.nametofont("TkFixedFont").measure("  "),))
        self._text_find = text_find.FindBar(
            self.gallery, widget, text, self.colors, partial=PREVIEW_CUT in text[-400:])
        self._text_find.pack(side="bottom", fill="x")
        scrollbar = ttk.Scrollbar(
            self.gallery, orient="vertical", command=widget.yview)
        numbers = None
        if path and not info.startswith("binary preview") \
                and not text.startswith("Dependency summary for:"):
            numbers = text_page.LineNumbers(self.gallery, widget, self.colors)
            numbers.pack(side="left", fill="y")
        self._text_numbers = numbers

        def scrolled(first, last):
            scrollbar.set(first, last)
            if numbers is not None:
                numbers.later()

        widget.configure(yscrollcommand=scrolled)
        widget.pack(side="left", fill="both", expand=True)
        text_page.Links(widget, self.colors, lambda name: self._named_file(name, path),
                        lambda target: self.open_asset(target, posixpath.basename(target)),
                        lambda value: self._copy_text(value, "text"))
        scrollbar.pack(side="right", fill="y")
        self._text_preview_widget = widget
        self._text_preview_scrollbar = scrollbar
        for sequence in ("<MouseWheel>", "<Button-4>", "<Button-5>"):
            widget.bind(
                sequence,
                lambda event, target=widget: self._scroll_text_preview(event, target),
                add="+")
        self.canvas.itemconfigure(
            self.canvas_window, width=max(400, self.canvas.winfo_width()))
        widget.insert("1.0", text)
        self._text_preview_kind = "plain"
        self._text_preview_source = text
        dark = getattr(self.app, "theme", "dark") != "light"
        _style_xml = _is_xml_preview(path, text)
        if _style_xml:
            widget.configure(wrap="char")       # a long path stays beside its tag
        if _style_xml and len(text) <= 2_000_000:
            try:
                ranges = _apply_xml_syntax_highlighting(
                    widget, text, dark=dark)
                self._text_preview_kind = "xml"
                _dbg("ui", "XML syntax highlighted", path=path,
                     chars=len(text), ranges=ranges)
            except Exception as exc:  # noqa: BLE001 - plain text remains readable
                _dbg_exception("ui", exc, path=path, stage="XML syntax highlighting")
        elif spans := text_page.code_spans(path, text):
            _apply_xml_syntax_highlighting(widget, text, dark=dark, spans=spans)
            self._text_preview_kind = "code"
        elif text.startswith("Dependency summary for:"):
            self._format_dependency_text(widget, text, dark=dark)
            self._text_preview_kind = "deps"
            widget.configure(wrap="char")       # a path has no spaces to break at
        widget.configure(state="disabled")
        self.gallery.configure(
            width=max(200, self.canvas.winfo_width()),
            height=max(200, self.canvas.winfo_height()))
        self._refresh_scrollregion()
        self.canvas.yview_moveto(0)

    def _named_file(self, name, inside):
        """The shipped file a text calls *name*, or "": the path itself, the
        compiled twin of a source picture, or a path from the folder of the file
        *inside* which it stands. No guesses."""
        name = name.strip().replace("\\", "/")
        for wanted in (name, posixpath.normpath(posixpath.join(posixpath.dirname(inside), name))):
            if wanted.lower() == inside.lower():
                return ""
            if wanted.lower() in self.entries:
                return self.entries[wanted.lower()][1].path
            if wanted.lower().startswith("data/"):
                found, guess = self._pick_ref(
                    wanted, posixpath.splitext(wanted)[1].lower(), with_confidence=True)
                if found and not guess:
                    return found
        return ""

    @staticmethod
    def _scroll_text_preview(event, widget):
        if getattr(event, "num", None) == 4:
            units = -3
        elif getattr(event, "num", None) == 5:
            units = 3
        else:
            units = -3 if getattr(event, "delta", 0) > 0 else 3
        widget.yview_scroll(units, "units")
        return "break"

    @staticmethod
    def _format_dependency_text(widget, text, dark=True):
        """Style dependency sections and outcomes without altering source text."""
        if dark:
            palette = {
                "dep_title": "#e6ebf0",
                "dep_heading": "#e6ebf0",
                "dep_meta": "#9fb3c8",
                "dep_field": "#8593a3",
                "dep_component": "#89b4fa",
                "dep_warning": "#fab387",
                "dep_error": "#f38ba8",
                "dep_success": "#a6e3a1",
            }
        else:
            palette = {
                "dep_title": "#1d2731",
                "dep_heading": "#1d2731",
                "dep_meta": "#4a5968",
                "dep_field": "#5d6b7a",
                "dep_component": "#1d4f91",
                "dep_warning": "#9c5700",
                "dep_error": "#b42336",
                "dep_success": "#1b6b38",
            }
        try:
            for tag, foreground in palette.items():
                widget.tag_configure(tag, foreground=foreground)
            for tag in ("dep_title", "dep_heading"):
                widget.tag_configure(
                    tag, foreground=palette[tag], font=sized("TkFixedFont", 11, "bold"))
        except tk.TclError:
            return

        ranges = {tag: [] for tag in palette}
        offset = 0
        for line in text.splitlines(keepends=True):
            stripped = line.strip()
            tag = None
            if stripped.startswith("Dependency summary for:"):
                tag = "dep_title"
            elif stripped.startswith("Package build status:") and any(
                    state in stripped for state in ("PARTIAL", "FAILED")):
                tag = "dep_error"
            elif stripped.startswith("Package build status:"):
                tag = "dep_success"
            elif stripped.startswith(("Resolved entries ", "Unresolved /",
                                     "Unverified fallback resolutions ",
                                     "Ambiguous fallback not used ",
                                     "Package reference outcomes ",
                                     "Modder component/placement inventory ",
                                     "Asset registry identity links:")):
                tag = "dep_heading"
            elif any(state in stripped for state in (
                    "CONVERT FAILED", "conversion=FAILED:", "FAILED:",
                    "UNSUPPORTED BFG", "MISSING")):
                tag = "dep_error"
            elif "UNVERIFIED" in stripped or "unverified" in stripped.lower():
                tag = "dep_warning"
            elif ("Outcome: ok" in stripped
                  or stripped == "Conversion status: converted"):
                tag = "dep_success"
            elif stripped.startswith(("Scope:", "Resolved files:", "Package components:")):
                tag = "dep_meta"
            elif stripped.startswith((
                    "Archive:", "Requested:", "Target:", "Picked:", "Outcome:",
                    "Confidence:", "Source reference:", "Rejected candidate class:",
                    "Resolution status:", "Conversion status:", "Owner CFG:",
                    "Asset identity:", "Requested path:", "Resolved path:",
                    "Winning archive:", "Transform:", "Source PRP:", "Source:")):
                tag = "dep_field"
            elif stripped.startswith("#"):
                tag = "dep_error" if any(
                    state in stripped for state in ("FAILED", "MISSING", "UNSUPPORTED")) \
                    else "dep_component"
            if tag:
                start = offset
                end = offset + len(line.rstrip("\r\n"))
                if end > start:
                    ranges[tag].append((start, end))
            offset += len(line)

        to_index = _text_offset_indexer(text)
        for tag, spans in ranges.items():
            for start in range(0, len(spans), 256):
                indices = []
                for first, last in spans[start:start + 256]:
                    indices.extend((to_index(first), to_index(last)))
                if indices:
                    widget.tag_add(tag, *indices)

    def _make_thumb_tile(self, image, target, well_rgb):
        from PIL import Image
        # Clear around a wide or tall picture: the label's own colour, which
        # follows the theme, shows there.
        tile = Image.new("RGBA", (target, target), (*well_rgb, 0))
        scale = min(target / max(1, image.width), target / max(1, image.height))
        nw = max(1, int(round(image.width * scale)))
        nh = max(1, int(round(image.height * scale)))
        if (nw, nh) != image.size:
            resample = Image.Resampling.NEAREST if max(image.size) <= 64 and scale > 1 else Image.Resampling.LANCZOS
            resized = image.resize((nw, nh), resample)
        else:
            resized = image
        ox = (target - nw) // 2
        oy = (target - nh) // 2
        tile.paste(resized, (ox, oy))
        return tile

    def _display_gallery(self, items, total=None):
        from PIL import ImageTk
        self._clear_gallery()
        self.canvas.update_idletasks()      # the scroll bar is back and takes its room
        width = self._laid_width = self.canvas.winfo_width()
        height = self.canvas.winfo_height()
        if width < 200:
            width = 1100
        if height < 180:
            height = 600
        n = len(items)
        if n <= 48:
            columns = max(2, min(8, int(math.ceil(math.sqrt(max(1, n) * width / height)))))
        else:
            columns = max(2, min(8, width // 210))
        # Room for "Normal · 2048×2048": never more columns than fit.
        least = max(130, tkfont.Font(font=sized("TkDefaultFont", 8)).measure(
            "Normal · 2048×2048") + 32)
        columns = max(1, min(columns, (width - 10) // (least + 10)))
        gap = 10
        cell_outer_w = max(130, min(max(260, least), (width - gap * (columns + 1)) // columns))
        target = max(96, cell_outer_w - 14)

        if len(items) == 1:
            name, image, error, item_path = items[0]
            self.gallery.configure(
                width=max(200, self.canvas.winfo_width()),
                height=max(200, self.canvas.winfo_height()))
            cell = ttk.Frame(self.gallery, padding=8)
            cell.pack(anchor="center", expand=True)
            if image is not None:
                source = getattr(image, "anno_source", image.size)
                side = max(280, min(840, self.canvas.winfo_width() - 60,
                                    self.canvas.winfo_height() - 80))
                tile = self._make_thumb_tile(image, side, _hex_to_rgb(self.colors["log_bg"]))
                photo = ImageTk.PhotoImage(tile)
                self.gallery_photos.append(photo)
                ttk.Label(cell, image=photo).pack()
                caption_text = f"{name}   ({source[0]}×{source[1]})"
            else:
                ttk.Label(cell, text="no preview", style="Soft.TLabel").pack()
                caption_text = name
            caption = ttk.Label(cell, text=caption_text, style="Soft.TLabel")
            caption.pack(anchor="center", pady=(6, 0))
            self._bind_preview_scroll(caption)
            if error:
                ttk.Label(cell, text=error[:120], style="Soft.TLabel").pack(anchor="center")
            self._refresh_scrollregion()
            self.canvas.yview_moveto(0)
            return

        items = _by_texture_set(items)
        well_rgb = _hex_to_rgb(self.colors["log_bg"])
        panel_bg = self.colors["panel"]
        border_col = self.colors["border"]
        fg_col = self.colors["fg"]
        soft_col = self.colors["soft"]
        accent_col = self.colors["accent"]

        caption = sized("TkDefaultFont", 8)
        self._caption_font = tkfont.Font(font=caption)
        cards = []
        for index, (name, image, error, item_path) in enumerate(items):
            card = tk.Frame(
                self.gallery, bg=panel_bg,
                highlightbackground=border_col, highlightcolor=accent_col,
                highlightthickness=1, padx=6, pady=6)
            card.grid(row=index // columns, column=index % columns,
                      padx=4, pady=4, sticky="nsew")
            cards.append(card)
            self._bind_preview_scroll(card)

            if image is not None:
                source = getattr(image, "anno_source", image.size)
                tile = self._make_thumb_tile(image, target, well_rgb)
                photo = ImageTk.PhotoImage(tile)
                self.gallery_photos.append(photo)
                img_label = tk.Label(
                    card, image=photo, bg=self.colors["log_bg"],
                    borderwidth=0, cursor="hand2" if item_path else "")
                img_label.pack()
                self._bind_preview_scroll(img_label)
                if item_path:
                    img_label.bind(
                        "<Button-1>",
                        lambda _e, p=item_path: self._inspect_bundle_image(p))
                meta_text = f"{_texture_role(item_path or name)} · {source[0]}×{source[1]}"
            else:
                placeholder = tk.Label(
                    card, text="no preview", bg=self.colors["log_bg"], fg=soft_col,
                    width=max(12, target // 8), height=max(4, target // 18))
                placeholder.pack()
                self._bind_preview_scroll(placeholder)
                meta_text = "Not available"

            use_raw = bool(getattr(self, "raw_paths_var", None) and self.raw_paths_var.get())
            if not use_raw:
                game = getattr(getattr(self, "app", None), "game", "")
                pretty_tex = format_asset_display_name(item_path or name, game=game)
                pretty_tex = re.sub(r"\s*\([^)]+\)(?=$|\s*\[)", "", pretty_tex).strip() or name
            else:
                pretty_tex = name
            short_name = fit_middle(pretty_tex, target, self._caption_font.measure)
            title_lbl = tk.Label(
                card, text=short_name, bg=panel_bg, fg=fg_col,
                anchor="w", width=1, font=caption)
            title_lbl._is_meta_label = False
            title_lbl.pack(fill="x", pady=(5, 0))
            meta_lbl = tk.Label(
                card, text=meta_text, bg=panel_bg, fg=soft_col,
                anchor="w", width=1, font=caption)
            meta_lbl._is_meta_label = True
            meta_lbl.pack(fill="x")
            tip_cls = getattr(self.app, "tooltip_class", None)
            if tip_cls is not None and (item_path or name):
                tip_cls(title_lbl, item_path or name, self.colors)
            self._bind_preview_scroll(title_lbl)
            self._bind_preview_scroll(meta_lbl)
            if item_path:
                title_lbl.bind("<Button-1>", lambda _e, p=item_path: self._inspect_bundle_image(p))
                meta_lbl.bind("<Button-1>", lambda _e, p=item_path: self._inspect_bundle_image(p))
            if error:
                err_lbl = tk.Label(
                    card, text=error[:40], bg=panel_bg, fg=soft_col,
                    anchor="w", width=1, font=caption)
                err_lbl.pack(fill="x")

        rows_used = (len(items) + columns - 1) // columns
        if total is not None and total > len(items):
            ttk.Label(
                self.gallery,
                text=f"+ {total - len(items):,} more textures not shown",
                style="Soft.TLabel").grid(
                row=rows_used, column=0, columnspan=columns, sticky="w", pady=(8, 0))
        self.gallery.update_idletasks()
        self._rows_height = self.gallery.grid_bbox()[3] + 12
        self.gallery.configure(height=max(height, self._rows_height))
        self._refresh_scrollregion()
        self.canvas.yview_moveto(0)
        paths = [item[3] for item in items]
        grid = picture_grid.Cards(
            cards, columns, self.canvas, lambda: self.colors,
            lambda number: self._inspect_bundle_image(paths[number]) if paths[number] else None)
        cfg, left = getattr(self, "_picture_left", None) or ("", "")
        if left and cfg == self.current_cfg_path and left in paths:    # back from that picture
            grid.see(paths.index(left), middle=True)
            if not isinstance(self.focus_get(), (tk.Entry, ttk.Entry, tk.Text)):
                cards[paths.index(left)].focus_set()

    def _poll(self):
        self._poll_after_id = None
        if getattr(self, "_destroyed", False):
            return
        try:
            while True:
                event = self.queue.get_nowait()
                kind = event[0]
                if kind == "index_progress":
                    _, scan_gen, done, total, name = event
                    if scan_gen != self._scan_gen:
                        continue
                    if done < total:
                        far = f": {done} of {total}" if done else ""
                        self.status_var.set(f"reading the game's files{far}…")
                        self.count_label.configure(text=f"reading the game's files{far}…")
                    else:
                        self.status_var.set(name + "…")
                elif kind == "scan_ok":
                    _, scan_gen, readers, winner, refs, *scan_extra = event
                    if scan_gen != self._scan_gen:
                        for archive, reader in readers.items():
                            _close_archive_reader(
                                reader, action="close stale result reader",
                                archive=archive, path=getattr(reader, "path", ""))
                        continue
                    self._scan_done(readers, winner, refs,
                                    fingerprint=scan_extra[0] if scan_extra else "")
                elif kind == "game_identity":
                    _, key, identity, guids = event
                    if key != getattr(self, "_game_identity_key", None):
                        continue
                    self._game_identity = identity
                    self._guid_paths = guids
                    self._filter_cache = {}
                    self._give_recent_icons()
                    if getattr(self, "loaded", False):
                        self._filter_loaded()
                elif kind == "filtered":
                    _, scan_gen, rows, matched, folder_values = event
                    if scan_gen != self._scan_gen:
                        continue
                    self.scanning = False
                    self._set_rows(rows, matched, folder_values)
                elif kind == "name_clash":
                    _, leads, labels = event
                    if leads is getattr(self, "_group_leads", None):
                        self._name_clash = labels
                        self._refresh_list_labels()
                elif kind == "filter_err":
                    _, scan_gen, error = event
                    if scan_gen != self._scan_gen:
                        continue
                    self.scanning = False
                    self.status_var.set("the filter did not work")
                    self._clear_gallery()
                    self._set_preview_title("The filter did not work")
                    self.preview_info.configure(text=error)
                elif kind == "scan_err":
                    _, scan_gen, error = event
                    if scan_gen != self._scan_gen:
                        continue
                    self.scanning = False
                    self.count_label.configure(text="not loaded")
                    self.status_var.set("the game files could not be read")
                    ask.tell(self, "The game files could not be read", str(error))
                elif kind == "image":
                    _, token, path, image, detail = event
                    if token != self.preview_token:
                        continue
                    self.status_var.set("ready")
                    if image is None:
                        self._show_message("No preview", detail)
                    else:
                        self._clear_gallery()
                        if getattr(self, "preview_scrollbar", None) is not None:
                            try:
                                self.preview_scrollbar.grid_remove()
                            except tk.TclError:
                                pass
                        self.gallery.configure(
                            width=max(200, self.canvas.winfo_width()),
                            height=max(200, self.canvas.winfo_height()))
                        self._image_view = image_view.ImageView(
                            self.gallery, image, self.colors, solid=_alpha_is_data(path),
                            others=self._pictures_beside(path), show=self._inspect_bundle_image,
                            back=self._leave_picture if self.current_cfg_path else None)
                        self._image_view.place(x=0, y=0, relwidth=1.0, relheight=1.0)
                        info_prefix = archive_line(self, path)
                        if self.current_cfg_path:
                            info_prefix = posixpath.basename(path)
                        self.preview_info.configure(
                            text=f"{info_prefix}   |   {detail}")
                        _dbg("ui", "image shown", path=path,
                             shown=f"{image.width}x{image.height}")
                elif kind == "load_step":
                    if event[1] == self.preview_token:
                        self._show_load_step(*event[2:])
                elif kind == "mesh":
                    _, token, path, model, textures = event[:5]
                    note = event[5] if len(event) > 5 else ""
                    clip = event[6] if len(event) > 6 else None
                    timing = event[7] if len(event) > 7 else {}
                    if token != self.preview_token:
                        continue
                    self._mesh_note = note
                    if model is not None:   # seen before the window is busy with it
                        self._show_load_step(load_steps.DRAW)
                        self.update_idletasks()
                    self.status_var.set("ready")
                    if model is None:
                        text = str(textures)
                        self._failed_preview_token = token
                        _dbg("ui", "mesh error", path=path, error=text)
                        if (self._shows_current()
                                and first_stage.is_first(self.mesh_viewer.model)):
                            self.mesh_viewer.model.first_stage = False
                            self.status_var.set(first_stage.FAILED)
                            self.mesh_viewer.keep_hint(first_stage.FAILED)
                            continue        # what stands still stays
                        if text.startswith("rdm4 cannot"):
                            title = "Cannot preview this .rdm"
                        elif text.startswith(NOTHING_TO_DRAW):
                            title = NOTHING_TO_DRAW
                        else:
                            title = "Mesh preview failed"
                        self._show_message(title, text)
                        continue
                    first = first_stage.is_first(model)
                    shown = self._shown_now(path=path)
                    replaced = self.mesh_viewer
                    if replaced is not None and not (
                            replaced.winfo_exists() and self._viewer_shows == shown):
                        replaced = None
                    if replaced is not None and replaced.ground_held():
                        # The slider is in the user's hand: hand over after it.
                        self.after(100, lambda late=event: self.queue.put(late))
                        continue
                    cover = None
                    if replaced is None:
                        cover = self._keep_loading_page()
                        self._clear_gallery()
                    if getattr(self, "preview_scrollbar", None) is not None:
                        try:
                            self.preview_scrollbar.grid_remove()
                        except tk.TclError:
                            pass
                    if clip is None and getattr(model, "skin_parts", None) is not None:
                        clip = self._package_animation(model, path)
                        timing = {}
                    model.sequence_info = self._viewer_sequence_info(model, clip)
                    model.feedback_states = self._viewer_feedback_states(
                        self.current_cfg_path)
                    model.ship_choices = self._viewer_ship_choices(self.current_cfg_path)
                    model.scene_assets = (
                        getattr(self, "_package_scene_assets", None) or None
                        if (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG
                        else None)
                    model.scene_entries = (
                        self._scene_entries() if model.scene_assets else ())
                    quick_load.before_view()
                    self.mesh_viewer = MeshViewer(
                        self.gallery, model, textures,
                        on_select=self._mesh_part, colors=self.colors,
                        animation=clip, animation_timing=timing,
                        shading=self._viewer_shading, grid=self._viewer_grid)
                    quick_load.view_built(self.mesh_viewer)
                    open_history.let_through(self.mesh_viewer.canvas)
                    self.mesh_viewer.on_copy = self.copy_picture
                    self.mesh_viewer.game_lighting = self._game_lighting(self.current_cfg_path or path)
                    self.mesh_viewer.game_light_at = functools.partial(
                        self._game_lighting, self.current_cfg_path or path)
                    self.mesh_viewer.engine_files = (self._game_id(), self._entry_bytes)
                    try:
                        sounds = None
                        if first:       # the whole package brings them
                            pass
                        elif self._game_id() == "117":
                            import sounds_117 as sounds
                        elif self._game_id() == "1800":
                            import sounds_1800 as sounds
                        if sounds is not None:
                            sounds.attach_viewer(
                                self, self.mesh_viewer, self.current_cfg_path or path)
                        else:
                            self.mesh_viewer.set_sound_source(
                                None, f"no object sounds for Anno {self._game_id()}")
                    except Exception as exc:  # noqa: BLE001 - preview works without sound
                        _dbg_exception("sound", exc, path=path, stage="attach viewer sounds")
                    kept, self._view_to_restore = self._view_to_restore, None
                    if kept is not None and kept[0] != shown:
                        kept = None
                    if replaced is not None:    # as the user left it just now
                        kept = (shown, view_state.ViewState.of(replaced),
                                (kept is None or kept[2])
                                # The people begin when they are first seen.
                                and not first_stage.is_first(replaced.model))
                    if (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG:
                        # What joined the scene must be in the picture.
                        if self.__dict__.pop("_frame_scene", False) and kept is not None:
                            kept = (kept[0], kept[1].framed_anew(), kept[2])
                    self._viewer_shows = shown
                    if getattr(model, "compare", None):
                        self.mesh_viewer.on_compare = self.toggle_project_compare
                    if len((getattr(model, "lod_info", None) or {}).get("levels", ())) > 1:
                        self.mesh_viewer.on_lod = self.set_package_lod
                    if model.sequence_info:
                        self.mesh_viewer.on_sequence = self.set_sequence
                    if getattr(model, "feedback_states", None):
                        self.mesh_viewer.on_feedback_state = self.set_feedback_state
                    self.mesh_viewer.on_ship = self.set_ship
                    self.mesh_viewer.on_ground = self.set_ground
                    self.mesh_viewer.on_arrange_scene = self.arrange_scene
                    self.mesh_viewer.on_full_view = self.app.toggle_full_view
                    self.mesh_viewer.on_help = self.app.show_shortcuts
                    self.mesh_viewer.on_deselect = self._no_mesh_part
                    self.mesh_viewer.has_file = lambda file: file.lower() in self.entries
                    self.mesh_viewer.lods_of = (
                        lambda file: self._lod_variant(file.replace("\\", "/"), None)[1])
                    self.mesh_viewer.on_icon = self.give_icon_file
                    self.mesh_viewer.on_texture = self.give_texture
                    self.mesh_viewer.on_large_texture = self.give_large_texture
                    self.mesh_viewer.on_facts = functools.partial(
                        self._give_facts, self.current_cfg_path or path)
                    if self.full_view:
                        self.mesh_viewer.set_full_view(True)
                    self.mesh_viewer.on_scene_move = self.move_scene_asset
                    self.mesh_viewer.on_saved = functools.partial(
                        self.app.file_saved, what="Picture saved")
                    # Placed, not packed: the old view and the new share the room.
                    self.mesh_viewer.place(x=0, y=0, relwidth=1.0, relheight=1.0)
                    if cover is not None:
                        cover.lift()
                        self._uncover(cover, self.mesh_viewer)
                    if kept is not None:
                        kept[1].give(self.mesh_viewer, same_clock=kept[2])
                    self._hint_controls()
                    if replaced is not None:
                        view_state.swap(
                            replaced, self.mesh_viewer, self.after, kept[1], kept[2])
                    elif not isinstance(self.focus_get(), (tk.Entry, ttk.Entry, tk.Text)):
                        self.mesh_viewer.canvas.focus_set()
                    self.gallery.configure(
                        width=max(200, self.canvas.winfo_width()),
                        height=max(200, self.canvas.winfo_height()))
                    self.after(10, self._size_mesh_gallery)
                    self.after(250, self._size_mesh_gallery)
                    summary = self._mesh_preview_summary(path, model, textures, note)
                    self._set_preview_info(summary)
                    cfg_key = (self.current_cfg_path or path).lower()
                    counts = self._dep_reports.get(cfg_key, {})
                    if counts.get("partial"):
                        self._set_preview_title(
                            f"{self._short_preview_path(self.current_cfg_path or path)}  →  some parts missing",
                            self.current_cfg_path or path)
                        self._say_parts_missing()
                        self.action_hint.configure(
                            text=VIEWER_HELP)
                    else:
                        self.status_var.set("ready")
                        self.action_hint.configure(text=VIEWER_HELP)
                    if (self.current_cfg_path or "").lower() == scene_layout.SCENE_CFG:
                        budget = scene_layout.budget_text(
                            len(self._scene_entries()), len(model.triangles),
                            getattr(self, "_package_placement_count", 0),
                            PACKAGE_MAX_PLACEMENTS, getattr(model, "package_joints", 0),
                            GlbModel.PACKAGE_BONE_LIMIT)
                        _dbg("scene", "budget", text=budget)
                        self.status_var.set(budget + " · Shift+drag an asset to move it")
                        panel = getattr(self, "_scene_panel", None)
                        if panel is not None and panel.winfo_exists():
                            panel.shown()
                    if first:
                        self.status_var.set(first_stage.NOTE + "…")
                        self.mesh_viewer.keep_hint(first_stage.NOTE + "…")
                    elif replaced is None or first_stage.is_first(replaced.model):
                        self.mesh_viewer.tell_who_is_home()
                    if not first and (textures or getattr(model, "embedded_textures", None)):
                        # Standalone models get their textures in a later
                        # "mesh_textures" event; checking now would report
                        # every material as untextured.
                        self._log_model_health(path, model, textures, clip, note)
                    _dbg("ui", "mesh viewer created", path=path,
                         triangles=len(model.triangles),
                         textured_material_bindings=len(textures),
                         partial=bool(counts.get("partial")),
                         gallery=f"{self.gallery.winfo_width()}x{self.gallery.winfo_height()}")
                    if (not first and debug_tools is not None
                            and hasattr(debug_tools, "write_capture")):
                        # After GL start-up and the first frames, so shader
                        # and material lines land in this asset's trace.
                        self.after(3000, debug_tools.write_capture)
                    if not first:
                        quick_load.once_shown(self.after, self.mesh_viewer, replaced)
                    self.after(120, lambda p=path, m=model: _dbg(
                        "ui", "mesh viewer settled", path=p,
                        items=len(self.mesh_viewer.canvas.find_all())
                        if self.mesh_viewer is not None else -1,
                        gallery=f"{self.gallery.winfo_width()}x{self.gallery.winfo_height()}"))
                elif kind == "mesh_textures":
                    _, token, path, textures = event
                    if (token == self.preview_token and self.mesh_viewer is not None
                            and self.mesh_viewer.winfo_exists()):
                        self.mesh_viewer.textures = textures
                        self.mesh_viewer.render()
                        self._log_model_health(
                            path, self.mesh_viewer.model, textures,
                            getattr(self.mesh_viewer, "animation", None),
                            getattr(self, "_mesh_note", ""))
                        self._set_preview_info(
                            self._mesh_preview_summary(
                                path, self.mesh_viewer.model, textures,
                                getattr(self, "_mesh_note", "")))
                elif kind == "asset_guid_metadata":
                    _, cfg_path, cfg_paths, metadata, status, registry_path, archive = event
                    if (cfg_path.lower() != getattr(self, "current_cfg_path", "").lower()
                            or status in ("cancelled", "stale")):
                        continue
                    identity = self._asset_guid_summary(cfg_path)
                    if status != "ready":
                        identity = (f"asset GUID lookup {status}: {registry_path or 'registry unknown'}")
                    if (self.mesh_viewer is not None
                            and getattr(self.mesh_viewer.model, "source_path", "").lower()
                            == cfg_path.lower()):
                        summary = self._mesh_preview_summary(
                            cfg_path, self.mesh_viewer.model, self.mesh_viewer.textures,
                            getattr(self, "_mesh_note", ""))
                        if status != "ready":
                            summary += f" · {identity}"
                        self._set_preview_info(summary)
                    elif getattr(self, "model_view_mode", "") == "render":
                        current_info = self.preview_info.cget("text")
                        if identity and identity not in current_info:
                            self.preview_info.configure(
                                text=f"{current_info}   |   {identity}")
                    detail_lines = self._asset_guid_text_lines(
                        cfg_paths, metadata, status, registry_path, archive)
                    for child in self.gallery.winfo_children():
                        if not isinstance(child, tk.Text):
                            continue
                        existing = child.get("1.0", "end-1c")
                        if ("Dependency summary for:" in existing
                                and "Asset registry identity links:" not in existing):
                            child.configure(state="normal")
                            child.insert("end", "\n\n" + "\n".join(detail_lines))
                            child.configure(state="disabled")
                            self._refresh_scrollregion()
                            break
                    _dbg("guid", "asset identity metadata shown",
                         trace_id=getattr(self, "_active_preview_trace", ""),
                         cfg=cfg_path, status=status,
                         matched_cfgs=sum(1 for values in metadata.values() if values),
                         registry=registry_path, archive=archive)
                elif kind == "model":
                    _, token, path, image, detail = event
                    if token != self.preview_token:
                        continue
                    if getattr(self, "model_view_mode", "orbit") != "render":
                        _dbg("ui", "stale render event ignored", path=path)
                        continue
                    self.status_var.set("ready")
                    if image is None:
                        _dbg("ui", "render error", path=path, error=detail)
                        self._present_render_failure(path, detail)
                    else:
                        from PIL import ImageTk
                        self._clear_gallery()
                        if getattr(self, "preview_scrollbar", None) is not None:
                            try:
                                self.preview_scrollbar.grid_remove()
                            except tk.TclError:
                                pass
                        self.gallery.configure(
                            width=max(200, self.canvas.winfo_width()),
                            height=max(200, self.canvas.winfo_height()))
                        image = self._fit_preview(image)
                        photo = ImageTk.PhotoImage(image)
                        self.photo = photo
                        label = ttk.Label(self.gallery, image=photo)
                        label.pack(anchor="center", expand=True, pady=8)
                        self._bind_preview_scroll(label)
                        self._refresh_scrollregion()
                        self.preview_info.configure(text=detail)
                        package_cfg = self.current_cfg_path
                        partial_package = bool(
                            package_cfg
                            and path.lower() == package_cfg.lower()
                            and self._dep_reports.get(package_cfg.lower(), {}).get("partial"))
                        if partial_package:
                            self._set_preview_title(
                                f"{self._short_preview_path(package_cfg)}  →  some parts missing",
                                package_cfg)
                            self._say_parts_missing()
                            self.action_hint.configure(
                                text="Some parts are missing: More > Inspect > Dependencies "
                                     "lists them.")
                        else:
                            self.action_hint.configure(
                                text="Still picture by Blender. Live 3D lets you turn it.")
                        _dbg("ui", "render shown", path=path,
                             shown=f"{image.width}x{image.height}", detail=detail)
                elif kind == "text":
                    _, token, path, text, info = event
                    if token != self.preview_token:
                        continue
                    self.status_var.set("ready")
                    table = getattr(self, "_files_table", None)
                    if not text:
                        self._show_message("No text preview", info)
                    elif table is not None and table["token"] == token:
                        self._show_files()
                    else:
                        self._show_text(text, info, path=path)
                elif kind in ("sound", "bytes"):
                    _, token, path, *shown = event
                    if token != self.preview_token:
                        continue
                    self.status_var.set("ready")
                    (self._show_sound if kind == "sound" else self._show_no_preview)(path, *shown)
                elif kind == "grid":
                    _, token, items, total = event
                    if token != self.preview_token:
                        continue
                    self.status_var.set("ready")
                    self._display_gallery(items, total=total)
                elif kind == "cfg_meta":
                    _, token, path, total, detail, models, images = event[:7]
                    if token != self.preview_token:
                        continue
                    effects_alone = len(event) > 7 and event[7]
                    self._effect_only_cfg = path.lower() if effects_alone else ""
                    from_row = getattr(self, "_select_token", None) == token
                    self.status_var.set("ready")
                    self.current_cfg_path = path
                    self.current_cfg_models = list(models)
                    self.last_images = list(images)
                    self.current_bundle_items = None
                    self.current_bundle_detail = detail
                    self.current_bundle_total = total
                    _dbg("ui", "cfg meta", path=path, models=len(models),
                         images=len(images), detail=detail, token=token)
                    if models:
                        # Always the whole object, as in the game: a lone
                        # model lacks its smoke, lights, decals and its twins.
                        self.selected_cfg_model.set(COMPLETE_CFG_TOKEN)
                        self._start_cfg_package_preview(
                            path, mode=getattr(self, "model_view_mode", None))
                    elif effects_alone:     # nothing in it for Blender
                        self.selected_cfg_model.set(COMPLETE_CFG_TOKEN)
                        self._start_cfg_package_preview(path, mode="orbit")
                    else:
                        self.selected_cfg_model.set("")
                        self._show_cfg_bundle_view()
                    if from_row:    # still the preview that row started (_on_select)
                        self._select_token = self.preview_token
                elif kind == "cfg_thumbs":
                    _, token, cfg_root, items, failed = event
                    if token != self.preview_token or cfg_root != self.current_cfg_path:
                        continue
                    self.status_var.set("ready")
                    _dbg("ui", "cfg thumbnails", path=cfg_root, items=len(items),
                         failed=failed)
                    self.current_bundle_items = items
                    if failed and "failed to decode" not in self.current_bundle_detail:
                        self.current_bundle_detail += f"   |   {failed} failed to decode"
                    self.preview_info.configure(text=self.current_bundle_detail)
                    if items:
                        self._show_images()
                    else:
                        self._show_message(
                            "This object has no images",
                            "Its .cfg names none that the game holds.")
                elif kind == "animation_info":
                    _, token, path, facts, message = event
                    if token != self.preview_token:
                        continue
                    self.mesh_viewer = None
                    self.status_var.set("this file holds an animation, no model")
                    self._set_preview_title(
                        f"{self._short_preview_path(path)}  →  Animation clip", path)
                    lines = []
                    if facts:
                        detail = (
                            f"Duration {facts.get('duration', 0):.2f} s · "
                            f"{facts.get('tracks', 0)} joint tracks · "
                            f"{facts.get('sample_rate', 0)} samples/s")
                        if facts.get("record"):
                            detail += f" · record '{facts['record']}'"
                        lines.append(detail)
                    lines.append(str(message))
                    self._show_message("Animation clip", "\n".join(lines))
                elif kind == "export_glb_ok":
                    _, out_path, msg = event
                    self.status_var.set("ready")
                    self.app.file_saved(out_path, "Model exported")
                    if msg and ask.choose(self, "The model is exported", msg,
                                  (("Open folder", True), ask.CLOSE)):
                        core._open_path(os.path.dirname(out_path))
                elif kind == "export_glb_err":
                    _, err = event
                    self.status_var.set("the model was not exported")
                    ask.tell(self, "The model was not exported", str(err))
                elif kind == "launch_blender":
                    _, folder, glb, label_name, tex_count, texture_label, *extra = event
                    kwargs = {"trace_id": (extra[0] if extra else "")}
                    if len(extra) >= 3:
                        kwargs["cfg_path"] = extra[1]
                        kwargs["rda_dir"] = extra[2]
                    self._spawn_blender_viewer(
                        folder, glb, label_name, tex_count, texture_label, **kwargs)
                elif kind == "launch_blender_err":
                    _, err = event
                    self.status_var.set(f"Blender did not start: {err}")
                elif kind == "blender_exit":
                    _, trace_id, label_name, returncode, glb, pid = event
                    if (trace_id and trace_id
                            != getattr(self, "_active_preview_trace", "")):
                        continue
                    self.status_var.set(
                        f"Blender stopped with an error: {label_name}. "
                        "☰ > Help > Write a report has the details")
        except queue.Empty:
            pass
        finally:
            if not getattr(self, "_destroyed", False):
                try:
                    self._poll_after_id = self.after(80, self._poll)
                except tk.TclError:
                    self._poll_after_id = None

    def _present_render_failure(self, path, detail):
        self._failed_preview_token = getattr(self, "preview_token", 0)
        if str(detail).startswith(NOTHING_TO_DRAW):
            # An empty anchor CFG is not a failed render.
            self.status_var.set("nothing to draw in this file")
            self._show_message(NOTHING_TO_DRAW, detail)
            _dbg("ui", "nothing to draw displayed", path=path)
            return
        cfg_path = getattr(self, "current_cfg_path", "")
        is_package = bool(cfg_path and path.lower() == cfg_path.lower())
        counts = self._dep_reports.get(cfg_path.lower(), {}) if is_package else {}
        partial = bool(counts.get("partial"))
        if is_package:
            label = "some parts missing" if partial else "whole object"
            self._set_preview_title(
                f"{self._short_preview_path(cfg_path)}  →  {label} (render failed)",
                cfg_path)
        else:
            label = "PARTIAL model" if partial else "3D preview"
            self._set_preview_title(
                f"{self._short_preview_path(path)}  →  {label} (render failed)", path)

        if partial:
            self.status_var.set(
                "Blender could not render this; Live 3D still shows it")
            self.action_hint.configure(
                text="Live 3D still shows the parts that were found; "
                     "More > Inspect > Dependencies lists the others.")
            self._show_message("Blender could not render this", detail)
        else:
            self.status_var.set(
                "Blender could not render this; try Live 3D")
            self.action_hint.configure(
                text="Blender could not render this. Try Live 3D or More > Open in Blender.")
            self._show_message("Blender could not render this", detail)
        _dbg("ui", "render failure displayed", path=path,
             cfg=cfg_path if is_package else "", partial=partial)

    def load_grid(self):
        if not self.paths:
            return
        _dbg("action", "texture thumbnail grid requested",
             query=self.search_var.get().strip(), paths=len(self.paths))
        self.preview_token += 1
        token = self.preview_token
        self.current_cfg_path = ""
        self.current_cfg_models = []
        self._clear_preview_bar()
        listed = [path for path in self._listed_files()
                  if os.path.splitext(path)[1].lower() in IMAGE_EXTS]
        paths = listed[:24]
        if not paths:
            self._show_message("No images", "The list holds no pictures.")
            return
        self._clear_gallery()
        self._set_preview_title(
            f"First {len(paths)} of {len(listed):,} pictures" if len(listed) > len(paths)
            else f"{len(listed)} picture" + ("s" if len(listed) != 1 else ""))
        self.preview_info.configure(text="Click a picture to see it in full size.")
        self.status_var.set("loading images…")
        well_rgb = _hex_to_rgb(self.colors.get("log_bg", LOG_BG))

        def work():
            items = []
            for path in paths:
                if token != self.preview_token:
                    return
                pair = self.entries.get(path.lower())
                if not pair:
                    continue
                archive, entry = pair
                try:
                    path = self._best_lod(path)
                    pair = self.entries.get(path.lower()) or (archive, entry)
                    archive, entry = pair
                    data = self._read_bytes(archive, entry)
                    items.append((
                        posixpath.basename(path),
                        _decode_thumbnail(data, path, well_rgb),
                        "", path))
                except Exception as exc:  # noqa: BLE001
                    _dbg_exception("texture", exc, trace_id=getattr(self, "_active_preview_trace", ""),
                                   path=path, stage="thumbnail decode")
            self.queue.put(("grid", token, items, len(paths)))

        threading.Thread(target=work, daemon=True).start()

    # ------------------------------------------------------------ actions
    def _selection(self):
        """Selected files; a collapsed asset row stands for all its files."""
        picked = []
        seen = set()
        groups = getattr(self, "_group_members", None) or {}
        expanded = getattr(self, "_expanded_groups", set())
        indices = []
        for index in self.listbox.curselection():
            path = self._path_at(index)
            if path.startswith(LIST_HEADER_PREFIX):
                for lead in getattr(self, "_sections", {}).get(path, ()):
                    for item in groups.get(lead.lower(), (lead,)):
                        item = alias_target(item)
                        if item.lower() not in seen:
                            seen.add(item.lower())
                            picked.append(item)
                continue
            indices.append(index)
        for index in indices:
            path = self._path_at(index)
            low = path.lower()
            files = groups.get(low) if low not in expanded else None
            for item in files or (path,):
                item = alias_target(item)
                if item.lower() not in seen:
                    seen.add(item.lower())
                    picked.append(item)
        return picked

    def _picked_name(self):
        """What is selected, as the list shows it: one row may stand for many
        files (Bakery: 3 variants, 13 places to read from)."""
        rows = [self._path_at(index) for index in self.listbox.curselection()]
        if len(rows) != 1:
            return f"{len(rows)} objects"
        if rows[0].startswith(LIST_HEADER_PREFIX):
            return rows[0].split(":", 1)[1]
        return self._shown_name(alias_target(rows[0]))

    def debug_selected_package(self):
        """Write a JSON/text inventory of unresolved package pieces."""
        selection = self._selection()
        if not selection:
            self.status_var.set("select an object first")
            return
        cfg_path = next(
            (path for path in selection if path.lower().endswith(".cfg")), "")
        if not cfg_path:
            rdm_path = next(
                (path for path in selection if path.lower().endswith(".rdm")), "")
            cfg_path = self._owner_cfg_for_rdm(rdm_path) if rdm_path else ""
        if not cfg_path:
            self.status_var.set("no object uses this file; select an object")
            return
        trace_id = (debug_tools.new_trace("debug")
                    if debug_tools is not None else f"debug-{time.time_ns():x}")
        game = str(getattr(getattr(self, "app", None), "game", ""))
        if debug_tools is not None:
            debug_tools.begin_capture(cfg_path, trace=trace_id,
                                      action="package-debug", game=game,
                                      cfg=cfg_path)
            debug_tools.log("debug", "package debug begin", trace_id=trace_id,
                            cfg=cfg_path, game=game)
        self.status_var.set("writing the debug report…")
        try:
            from package_debug import build_report, format_report
            report = build_report(self, cfg_path, trace_id=trace_id)
            report["debugger_errors"] = []
            logs = os.path.join(ROOT, "logs")
            os.makedirs(logs, exist_ok=True)
            stem = re.sub(r"[^A-Za-z0-9_.-]+", "_",
                          posixpath.basename(cfg_path) or "package")
            stamp = time.strftime("%Y%m%d-%H%M%S")
            base = os.path.join(logs, f"package-debug-{stem}-{stamp}")
            summary = format_report(report)
            try:
                import anim_debug
                animation = anim_debug.build(self, cfg_path, trace_id=trace_id)
                report["animation"] = animation
                summary += "\n\n" + anim_debug.format_text(animation)
            except Exception as exc:  # noqa: BLE001 - keep the other debuggers
                _dbg_exception("debug", exc, action="animation debug", cfg=cfg_path,
                               trace_id=trace_id)
                report["debugger_errors"].append(
                    {"debugger": "animation", "error": f"{type(exc).__name__}: {exc}"})
                summary += f"\n\nAnimation debug FAILED: {exc}"
            try:
                import package_motion
                motion = package_motion.build(self, cfg_path, report,
                                              trace_id=trace_id)
                report["motion"] = motion
                summary += "\n\n" + package_motion.format_text(motion)
            except Exception as exc:  # noqa: BLE001 - keep the package report
                _dbg_exception("debug", exc, action="package motion debug",
                               cfg=cfg_path, trace_id=trace_id)
                report["debugger_errors"].append(
                    {"debugger": "motion", "error": f"{type(exc).__name__}: {exc}"})
                summary += f"\n\nMotion debug FAILED: {exc}"
            trace_path = ""
            if debug_tools is not None:
                debug_tools.update_capture(
                    debugger="package+animation+motion",
                    issues=(len(report.get("issues", ()))
                            + len((report.get("animation") or {}).get("issues", ()))
                            + len((report.get("motion") or {}).get("issues", ()))),
                    debugger_errors=len(report["debugger_errors"]),
                    report_text=base + ".txt", report_json=base + ".json")
                debug_tools.flush()
                trace_path = debug_tools.write_capture()
            report["trace_file"] = trace_path
            report["artifacts"] = {
                "text": base + ".txt", "json": base + ".json",
                "trace": trace_path,
            }
            if trace_path:
                head = summary.split("\n")
                head.insert(2, f"Trace file: {trace_path}")
                summary = "\n".join(head)
            with open(base + ".txt", "w", encoding="utf-8") as fh:
                fh.write(summary + "\n")
            with open(base + ".json", "w", encoding="utf-8") as fh:
                json.dump(report, fh, indent=2)
            if debug_tools is not None:
                debug_tools.log(
                    "debug", "package debug done", trace_id=trace_id,
                    cfg=cfg_path, issues=len(report.get("issues", ())),
                    debugger_errors=len(report["debugger_errors"]),
                    txt=base + ".txt", json=base + ".json", trace_file=trace_path)
            self.status_var.set(
                f"debug report written: {os.path.basename(base)}.txt")
            from report_dialog import show_report
            files = [base + ".txt", base + ".json"]
            if trace_path:
                files.append(trace_path)
            show_report(self, f"Package debug: {posixpath.basename(cfg_path)}",
                        summary, files=tuple(files), colors=self.colors)
        except Exception as exc:  # noqa: BLE001
            _dbg_exception("debug", exc, action="package debug report",
                           cfg=cfg_path, trace_id=trace_id)
            trace_path = ""
            if debug_tools is not None:
                debug_tools.log("debug", "package debug failed", trace_id=trace_id,
                                cfg=cfg_path, error=f"{type(exc).__name__}: {exc}")
                debug_tools.flush()
                trace_path = debug_tools.write_capture()
            self.status_var.set("the debug report was not made")
            ask.tell(self, "The debug report was not made",
                     f"{exc}" + (f"\n\nTrace: {trace_path}" if trace_path else ""))

    def _out(self):
        value = self.app.out_var.get().strip()
        if not value:
            if ask.choose(self, "No output folder is chosen yet",
                          "Extracted files are saved there.",
                          (("Choose folder…", True), ask.CANCEL)):
                self.app.browse_out()
                value = self.app.out_var.get().strip()
            return value or None
        return value

    def extract_deps(self):
        paths = self._selection()
        if not paths:
            self.status_var.set("select an object first")
            return
        targets = []
        for path in paths:
            target = path if path.lower().endswith(".cfg") else posixpath.dirname(path)
            if target and target not in targets:
                targets.append(target)
        if not targets:
            return
        out = self._out()
        if not out:
            return
        quality = self.quality_var.get()
        name = self._picked_name()
        while True:
            answer = ask.choose(
                self, f"Extract {name}?",
                f"With all models and textures it needs, into:\n{out}",
                (("Extract", "go"), ("Other folder…", "folder"), ask.CANCEL))
            if answer != "folder":
                break
            self.app.browse_out()
            out = self._out() or out
        if answer is None:
            return
        trace_id = (debug_tools.new_trace("dependency-extract")
                    if debug_tools is not None else "")
        _dbg("action", "dependency extraction requested", trace_id=trace_id,
             game=getattr(self.app, "game", ""), targets=targets, quality=quality, output=out)
        args = [*self.app.game_args(), "--out", out]
        for target in targets:
            args += ["--deps", target]
        args += ["--deps-quality", quality, "--progress", "json", *self.app.file_args()]
        self.app.start(args, f"extract {name}", out_dir=out, trace_id=trace_id,
                       show=targets[:1])      # the variants of a DLC lie far from it

    def extract_selected(self):
        paths = self._selection()
        if not paths:
            self.status_var.set("select one or more files first")
            return
        out = self._out()
        if not out:
            return
        trace_id = (debug_tools.new_trace("selected-extract")
                    if debug_tools is not None else "")
        handle = tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False, encoding="utf-8")
        with handle:
            handle.write("\n".join(paths) + "\n")
        self.browser_tmp.append(handle.name)
        args = [*self.app.game_args(), "--out", out, "--files-from", handle.name,
                "--progress", "json", *self.app.file_args()]
        _dbg("action", "selected file extraction requested", trace_id=trace_id,
             count=len(paths), examples=paths[:20], omitted=max(0, len(paths) - 20),
             output=out)
        self.app.start(args, f"extract {len(paths)} selected file{'' if len(paths) == 1 else 's'}",
                       out_dir=out, trace_id=trace_id, show=paths)

    def export_images(self):
        paths = self._selection()
        folder = posixpath.dirname(paths[0]) if paths else ""
        if not folder:
            chosen = self.folder_var.get()
            if not chosen.startswith("(all"):
                folder = chosen
        if not folder:
            self.status_var.set("select a file or a folder first")
            return
        out = self._out()
        if not out:
            return
        image_paths = []
        suffix = os.path.splitext(paths[0])[1].lower() if paths else ""
        if suffix == ".rdm" and paths:
            image_paths = [p for p in self._model_diffuses(paths[0]) if p]
        elif paths and suffix == ".cfg":
            image_paths = [p for p in self.last_images if p]
        elif paths and suffix in IMAGE_EXTS:
            image_paths = [paths[0]]
        elif self.last_images:
            image_paths = [p for p in self.last_images if p]
        args = [*self.app.game_args(), "--out", out,
                "--convert-to", self.image_format_var.get(),
                "--convert-alpha", self.image_alpha_var.get()]
        if self.texconv:
            args += ["--texconv", self.texconv]
        if image_paths:
            selection = tempfile.NamedTemporaryFile(
                "w", suffix=".txt", delete=False, encoding="utf-8")
            selection.write("\n".join(image_paths))
            selection.close()
            self.browser_tmp.append(selection.name)
            args += ["--files-from", selection.name]
        else:
            args += ["--ext", "dds", "--include", folder.rstrip("/") + "/"]
        if self.image_delete_var.get():
            args.append("--delete-dds")
        args += ["--progress", "json", *self.app.file_args()]
        trace_id = (debug_tools.new_trace("image-export")
                    if debug_tools is not None else "")
        _dbg("action", "image export requested", trace_id=trace_id, folder=folder,
             selected_images=len(image_paths), format=self.image_format_var.get(),
             alpha=self.image_alpha_var.get(), output=out,
             delete_source=self.image_delete_var.get())
        self.app.start(args, "export images", out_dir=out, trace_id=trace_id,
                       show=image_paths or [folder])

    def extract_all_assets(self):
        self.status_var.set("starting all object assets…")
        self.app.extract_blender_all()

    def custom_extraction(self):
        include = ""
        paths = self._selection()
        if paths:
            include = posixpath.dirname(paths[0]) + "/"
        self.app.show_custom(include)


# ---------------------------------------------------------------- custom (compat)
class CustomExtractPanel(ttk.Frame):
    """Standalone custom filters panel (kept for direct imports)."""

    def __init__(self, parent, app, include=""):
        super().__init__(parent)
        self.pack_propagate(False)
        self.app = app
        self.colors = getattr(app, "colors", None) or {
            "panel": PANEL, "fg": FG, "accent": ACCENT, "accent_fg": ACCENT_FG,
        }
        outer = ttk.Frame(self, padding=14)
        outer.pack(fill="both", expand=True)
        outer.columnconfigure(1, weight=1)
        outer.rowconfigure(1, weight=1)

        ttk.Label(outer, text="Profile").grid(row=0, column=0, sticky="nw", pady=4)
        self.profile_var = tk.StringVar(value="(none)")
        profiles = ttk.Combobox(outer, textvariable=self.profile_var, state="readonly",
                                values=["(none)", *core.PROFILE_ORDER])
        profiles.grid(row=0, column=1, sticky="ew", pady=4)
        drop_lists.explain(profiles, drop_lists.profile_notes(core.PROFILES))

        ttk.Label(outer, text="Include\none per line").grid(row=1, column=0, sticky="nw", pady=4)
        self.include_text = self._text(outer, 4)
        self.include_text.grid(row=1, column=1, sticky="nsew", pady=4)
        self.include_text.insert("1.0", include)

        ttk.Label(outer, text="Exclude\none per line").grid(row=2, column=0, sticky="nw", pady=4)
        self.exclude_text = self._text(outer, 2)
        self.exclude_text.grid(row=2, column=1, sticky="nsew", pady=4)

        filters = ttk.Frame(outer)
        filters.grid(row=3, column=0, columnspan=2, sticky="ew", pady=(8, 0))
        filters.columnconfigure(1, weight=1)
        filters.columnconfigure(3, weight=1)
        ttk.Label(filters, text="Extensions").grid(row=0, column=0, sticky="w")
        self.ext_var = tk.StringVar()
        ttk.Entry(filters, textvariable=self.ext_var).grid(row=0, column=1, sticky="ew", padx=(6, 12))
        ttk.Label(filters, text="Archives").grid(row=0, column=2, sticky="w")
        self.archive_var = tk.StringVar()
        ttk.Entry(filters, textvariable=self.archive_var).grid(row=0, column=3, sticky="ew", padx=(6, 0))

        self.changed_var = tk.BooleanVar(value=False)
        ttk.Checkbutton(outer, text="only files a patch added or replaced",
                        variable=self.changed_var).grid(row=4, column=0, columnspan=2,
                                                        sticky="w", pady=(10, 0))
        ttk.Label(outer,
                  text="Blank fields mean no restriction. Extensions: dds,cfg,rdm. "
                       "Archives: zz_patchfiles* or data_graphics.",
                  style="Soft.TLabel", wraplength=620).grid(
            row=5, column=0, columnspan=2, sticky="w", pady=(4, 8))

        buttons = ttk.Frame(outer)
        buttons.grid(row=6, column=0, columnspan=2, sticky="ew", pady=(8, 0))
        ttk.Button(buttons, text="Trial run", command=lambda: self._run(True)).pack(side="left")
        ttk.Button(buttons, text="Extract", command=lambda: self._run(False),
                   style="Accent.TButton").pack(side="left", padx=(6, 0))
        self.status = ttk.Label(outer, text="", style="Soft.TLabel")
        self.status.grid(row=7, column=0, columnspan=2, sticky="w", pady=(6, 0))

    def _text(self, parent, height):
        return tk.Text(
            parent, height=height, bg=self.colors["panel"], fg=self.colors["fg"],
            insertbackground=self.colors["fg"], borderwidth=0, highlightthickness=0,
            font="TkFixedFont", wrap="none",
            selectbackground=self.colors["accent"],
            selectforeground=self.colors["accent_fg"])

    def apply_theme(self, colors):
        self.colors = colors
        for widget in (self.include_text, self.exclude_text):
            widget.configure(
                bg=colors["panel"], fg=colors["fg"], insertbackground=colors["fg"],
                selectbackground=colors["accent"], selectforeground=colors["accent_fg"])

    def set_include(self, include):
        self.include_text.delete("1.0", "end")
        if include:
            self.include_text.insert("1.0", include)

    def _run(self, dry):
        out = self.app.out_var.get().strip()
        if not out:
            self.status.configure(text="Choose an output folder first.")
            return
        args = [*self.app.game_args(), "--out", out]
        profile = self.profile_var.get()
        if profile and profile != "(none)":
            args += ["--profile", profile]
        for widget, flag in ((self.include_text, "--include"),
                             (self.exclude_text, "--exclude")):
            for line in widget.get("1.0", "end").splitlines():
                line = line.strip()
                if line:
                    args += [flag, line]
        if self.ext_var.get().strip():
            args += ["--ext", self.ext_var.get().strip()]
        if self.archive_var.get().strip():
            args += ["--archives", self.archive_var.get().strip()]
        if self.changed_var.get():
            args.append("--changed-only")
        if dry:
            args.append("--dry-run")
        else:
            args += ["--progress", "json"]
        args += self.app.file_args()
        self.status.configure(text=("trial run started: nothing is saved" if dry else "extraction started")
                              + f"  ->  {out}")
        self.app.start(args, "trial run of my own selection" if dry else "extract my own selection",
                       out_dir=None if dry else out)



