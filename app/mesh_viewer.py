"""Dependency-free GLB mesh viewer for the asset preview.

Fast interactive orbit: during drag/zoom it renders backface-culled polygons at
high frame rates (with automatic LOD decimation on huge meshes), and once the
camera settles it renders a true Z-buffered, UV-textured, alpha-cutout image
on a background thread so there is zero Z-fighting or foliage-card clutter.
"""
from __future__ import annotations

import io
import math
import queue
import re
import sys
import threading
import time
from array import array
from itertools import chain, groupby
from operator import itemgetter
from pathlib import Path
import tkinter as tk
from tkinter import ttk

try:
    import debug_tools
except Exception:  # noqa: BLE001
    debug_tools = None

from PIL import Image, ImageStat, ImageTk

import actor_effects
import actor_lamps
import gl_surface
import glb_accessors
import glb_pieces
import ground_control
import ground_grid
import ifo_markers
import cfg_text
import columns
import banner_flaps
import corner_bones
import crowd_start
import day_fade
import kept_corners
import large_texture
import live_ground
import mesh_corners
import model_places
import model_triangles
from auto_hide_bar import AutoHideBar
from bar_rows import BarRows
from exploded_tool import PICTURE_EDGE, ExplodedTool
from one_line_label import OneLineLabel
from scrub_bar import ScrubBar, position
from tooltip import ToolTip
import popup_menu
import viewer_menu
import model_water_1800
import night_people
from scene_layout import nearest_copy
import owner_colour
import pose_steps
import pose_tables
from rdm_skin import mat_mul as _mat_mul
import screen_pace
import shader_rules
import slice_plane
import slice_tool
import speed_line
import material_colour
import shader_sources
import shared_geometry
import shipped_picture
import state_clock
import terrain_adapt
import effect_only
import exploded_focus
import frame_trace
import framing
import posed_extent
from framing import extent
import unit_scale
import session_winds
import studio_lighting
from studio_lighting import GAME_WORLDS, ShadingState
from studio_worlds import DEFAULT_WORLD, WORLDS as STUDIO_WORLDS
import terrain_stone_1800
import uv_transform
import vertex_animation_117
from gl_viewer import (ALPHA_FADE_ROLES, MATERIAL_MAP_ROLES, SPLAT_LAYER_ROLES,
                       SHADER_KINDS, SPLAT_NORMAL_ROLES,
                       WATER_ROLES, shader_kind)

BG = "#0f141b"
PANEL = "#161d26"
FG = "#d7dee8"
SOFT = "#9fb3c8"
ACCENT = "#3d7ea6"


def gloss_factor_ignored(shader_fx):
    """Whether the shipped effect ignores cGlossinessFactor (DISABLE_GLOSS_FACTOR
    define or no mention of the parameter), read from its source; None when the
    source is not installed/readable (NF reported by shader_sources)."""
    effect = str(shader_fx or "").strip()
    game = shader_sources.current_game()
    if not effect or not game:
        return None
    used = shader_sources.effect_uses_gloss_factor(game, effect)
    return None if used is None else not used


def specular_switches(shader_fx):
    """``(env_reflection, zero_gloss_fade)`` an effect's own switches give:
    BRDF_DISABLE_ENVMAP_REFLECTION drops the sky reflection (env 0) and
    BRDF_DISABLE_SPEC_ON_ZERO_GLOSS fades highlights and reflection out as gloss
    goes to 0 (fade > 0), each only where the game's lighting include handles
    the switch so. ``(1, 0.0)`` leaves the lighting as it is."""
    effect = str(shader_fx or "").strip()
    game = shader_sources.current_game()
    defines = shader_sources.effect_defines(game, effect) if effect and game else None
    if not defines:
        return 1, 0.0
    env = 1
    if ("BRDF_DISABLE_ENVMAP_REFLECTION" in defines
            and shader_sources.envmap_switch_honoured(game)):
        env = 0
    fade = 0.0
    if "BRDF_DISABLE_SPEC_ON_ZERO_GLOSS" in defines:
        fade = shader_sources.zero_gloss_fade(game) or 0.0
    return env, fade

_PALETTE = [
    (178, 146, 96), (120, 132, 143), (148, 108, 78),
    (92, 112, 98), (172, 160, 132), (130, 96, 84),
]


_IDENTITY = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
             0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)


def feedback_timeline(extras_data):
    """The feedback actor timeline a placement node carries, or None.

    Feedback actors (workers, walkers, animals) play a loop of walks, turns
    and show/hide steps; ``package_glb`` stores it as the node extra
    ``annoFeedback`` and this module replays it: feedback_timeline's
    EngineTimeline (1800) or the older feedback_actors.Timeline (117).
    """
    if not extras_data:
        return None
    from feedback_timeline import read_timeline
    try:
        return read_timeline(extras_data)
    except (AttributeError, IndexError, KeyError, TypeError, ValueError):
        _diag("viewer", "feedback timeline ignored", reason="unreadable extras")
        return None


def _prop_unused(played, elapsed):
    """True while the actor's current sequence does not use this prop
    (``timing["unused"]``, feedback_actors.unused_windows)."""
    timing = (played[1] if played else None) or {}
    windows = timing.get("unused")
    if not windows:
        return False
    from feedback_timeline import loop_clock
    length = float(timing.get("length") or 0.0)
    seconds = (loop_clock(max(elapsed, 0.0), length, timing.get("lead", 0.0))
               if length > 0.0 else elapsed)
    return any(start <= seconds < end for start, end in windows)


def back_face_normal_mode(effect, flips, double_sided):
    """How the shader treats the normal of a face seen from behind
    (gl_viewer ``u_normal_flip``), as the effect's shipped code does
    (shader_sources.back_face_turn): 2 turns it (``if (!isFrontFace)``; 117
    model_pbr.fxh:199 only with ``DOUBLE_SIDED`` + ``cFlipBackFaceNormal``), 1
    keeps the authored normal (1800 prop_plant.fx). Without readable effect
    code (a foreign glTF) the viewer turns it toward the camera (0).
    """
    game = shader_sources.current_game()
    turn = shader_sources.back_face_turn(game, effect) if effect and game else None
    if turn is None:
        return 0
    if turn == "flag":
        return 2 if flips and double_sided else 1
    return 2 if turn == "always" else 1


def feedback_roots(rig):
    """``([root joint slots], {slot: its base prefix})`` of one package skin.

    A placement's transform reaches its skin through the root joints'
    ``root_prefix`` (rdm_skin.SkinRig.from_gltf), so moving an actor means
    pre-multiplying that prefix instead of touching every joint matrix.
    """
    prefixes = getattr(rig, "root_prefix", None)
    if prefixes is None:
        return [], {}
    slots = [slot for slot in range(len(rig)) if rig.parents[slot] < 0]
    return slots, {slot: list(prefixes.get(slot, _IDENTITY)) for slot in slots}


def feedback_frame(extras):
    """``(F, F^-1)``: the space an actor walks in, in package space, or None.

    A timeline's delta moves the actor in its owner object's space, but the
    root prefix it multiplies is in package space. F is the owner's world
    matrix with the package's X mirror (package_glb.actor_node_extras). It
    cannot be told from the actor's placement: a model can bring a turn of its
    own (ORIENTATION_TRANSFORM: 117's horses and pigs, a quarter turn), and
    taking that for the owner's sent them walking sideways.
    """
    owner = extras.get("annoActorOwner")
    if not owner:
        return None
    from rdm_skin import mat_inverse
    return owner, mat_inverse(owner)


def _in_frame(delta, frame):
    """A timeline's *delta* in package space: it is in the frame of the
    actor's owner object, *frame* as feedback_frame gives it."""
    if delta is None or frame is None or not any(delta):
        return delta
    return _mat_mul(_mat_mul(frame[0], delta), frame[1])


def _whereabouts(timeline, elapsed, out):
    """``(opacity, delta)`` of an actor of whom the night leaves *out* (0 to 1)."""
    if out <= 0.0:
        return 0.0, [0.0] * 16
    opacity, delta = timeline.moment(elapsed) if timeline is not None else (1.0, None)
    return opacity * out, delta


def _unit_size(extras, known=None):
    """The UnitScale a package stores as ``annoUnitScale``, or None. Parts
    with the same record share the one in *known*."""
    record = extras.get("annoUnitScale")
    if not record:
        return None
    known = {} if known is None else known
    key = repr(record)
    if key not in known:
        known[key] = unit_scale.UnitScale(record)
    return known[key]


def bind_joint_lights(lights, skin, skin_parts, log=None):
    """Bind each BONELINK light to its host joint in the package rig.

    A light record resolved in ``_hang_lights_on_joints`` carries
    ``joint = {"placement", "name"}`` and its own ``local`` transform; the
    bind matrix mirrors ``particle_assets.follow_joints`` so the light sits at
    that joint's bind pose and follows its posed skinning matrix.
    """
    from rdm_skin import joint_seat
    rigs = list(getattr(skin, "rigs", None) or ())
    for light in lights:
        joint = light.get("joint")
        if not isinstance(joint, dict):
            continue
        placement = joint.get("placement")
        part = next((number for number, info in enumerate(skin_parts or ())
                     if info.get("placement") == placement), None)
        name = joint.get("name")
        if part is None or part >= len(rigs) or name not in rigs[part].names:
            if log is not None:
                log("light joint unresolved", cfg=light.get("cfg", ""),
                    name=light.get("name", ""), placement=placement, joint=name)
            continue
        own = list(light.get("local") or _IDENTITY)
        light["follow"] = joint_seat(skin, part, rigs[part].names.index(name), own)
        if log is not None:
            log("light follows joint", cfg=light.get("cfg", ""),
                name=light.get("name", ""), slot=light["follow"].slot, joint=name)
    return lights


def _mat_vec(m, p):
    x, y, z = p
    return (m[0] * x + m[4] * y + m[8] * z + m[12],
            m[1] * x + m[5] * y + m[9] * z + m[13],
            m[2] * x + m[6] * y + m[10] * z + m[14])


def _node_matrix(node):
    if "matrix" in node:
        return list(node["matrix"])
    tx, ty, tz = node.get("translation", [0, 0, 0])
    qx, qy, qz, qw = node.get("rotation", [0, 0, 0, 1])
    sx, sy, sz = node.get("scale", [1, 1, 1])
    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz
    return [
        (1 - 2 * (yy + zz)) * sx, (2 * (xy + wz)) * sx, (2 * (xz - wy)) * sx, 0,
        (2 * (xy - wz)) * sy, (1 - 2 * (xx + zz)) * sy, (2 * (yz + wx)) * sy, 0,
        (2 * (xz + wy)) * sz, (2 * (yz - wx)) * sz, (1 - 2 * (xx + yy)) * sz, 0,
        tx, ty, tz, 1,
    ]


def _hex_to_rgb(text):
    clean = (text or "#0f141b").lstrip("#")
    if len(clean) == 6:
        return (int(clean[0:2], 16), int(clean[2:4], 16), int(clean[4:6], 16))
    return (15, 20, 27)


try:
    import debug_tools as _debug_tools
except Exception:  # noqa: BLE001
    _debug_tools = None


# Blender camera keys. Top-row digits work too (Blender's "emulate numpad"),
# and the NumLock-off keysyms map to the same digits.
NUMPAD_KEYS = {
    **{d: d for d in "12345678"},
    **{f"kp_{d}": d for d in "12345678"},
    "kp_end": "1", "kp_down": "2", "kp_next": "3", "kp_left": "4",
    "kp_begin": "5", "kp_right": "6", "kp_home": "7", "kp_up": "8",
    "period": ".", "kp_decimal": ".", "kp_delete": ".",
}
ORBIT_STEP = math.radians(15.0)
PITCH_LIMIT = math.pi / 2
# Zoom range of the orbit camera. The camera may come within 2% of the
# model's radius of its centre (it used to stop at 115%, outside the model,
# so zoom past ~2.7x did nothing); gl_viewer uses the same distance. Zoom
# out reaches 310 radii (was 20), for fireworks that climb far above their
# platform (1800 firework_platform_04).
MIN_ZOOM = 0.01
MAX_ZOOM = 150.0
CLOSEST_DISTANCE = 0.02


def camera_distance(radius, zoom):
    """Orbit camera distance from the centre for a model of *radius*."""
    return radius * max(CLOSEST_DISTANCE, 3.1 / max(MIN_ZOOM, zoom))


def zoom_at(radius, distance):
    """The zoom at which ``camera_distance`` is *distance*."""
    return 3.1 * radius / max(1e-6, distance)


ROUGH = 64          # pixels a side: enough for the colour of dust, not for a drawing
FILLED = 0.84       # the share of the picture that a framed object takes
LOD_BEST = "Best"
SEQUENCE_DEFAULT = "Game default"
RENDER_FOLDER = Path.home() / "Pictures" / "Anno Asset Browser"
# Redraw-loop power saving.  A hidden viewer (other tab, minimised window) only
# polls for visibility, and water ripples (the only animation without a clip
# the user started) stop after this long without mouse or keyboard input over
# the viewer; moving the mouse over it starts them again.
POSED_ANYWAY = 5        # of a pose's key: all but the camera's place
HIDDEN_POLL_MS = 500
WATER_IDLE_SECONDS = 20.0
# Animation frame pacing: ticks aim at a fixed grid (_next_tick_delay), never
# closer than MIN_TICK_GAP_MS so mouse and keys still get the event loop
# between overrunning frames. The grid is the screen's (screen_pace.frame_ms), 8 ms at
# the most; measured with real Tk timers and 1 ms timer resolution on an 8 ms grid:
# 125 fps at 2-4 ms of work per frame, 99 fps at 6 ms. Windows' default ~15.6 ms timer
# step capped Tk at 64 fps.
# Water ripples (no clip playing) stay at 20 fps: a tester's fans ran loud
# while they re-rendered the scene (tests/test_viewer_idle_loop.py).
WATER_FRAME_MS = 50
MIN_TICK_GAP_MS = 2
_TIMER_RESOLUTION_MS = 1
_timer_resolution_raised = False


def _raise_timer_resolution():
    """Ask Windows for 1 ms timers once per process (Tk after() rounds up to
    the system timer step). Windows 10 2004+ applies it to this process only
    and ignores it while our windows are hidden; released at exit."""
    global _timer_resolution_raised
    if _timer_resolution_raised or sys.platform != "win32":
        return
    _timer_resolution_raised = True
    try:
        import atexit
        import ctypes
        winmm = ctypes.WinDLL("winmm")
        result = winmm.timeBeginPeriod(_TIMER_RESOLUTION_MS)
        atexit.register(winmm.timeEndPeriod, _TIMER_RESOLUTION_MS)
        _diag("viewer", "timer resolution raised", ms=_TIMER_RESOLUTION_MS,
              result=result)
    except (OSError, AttributeError) as exc:
        _diag("viewer", "timer resolution unchanged; animation stays near 64 fps",
              error=f"{type(exc).__name__}: {exc}")


def _paint_menu(menu, colors):
    """Apply the viewer's dark/light palette to a native Tk menu."""
    try:
        menu.configure(
            background=colors.get("panel", PANEL),
            foreground=colors.get("fg", FG),
            activebackground=colors.get("accent", ACCENT),
            activeforeground=colors.get("accent_fg", "#ffffff"),
            disabledforeground=colors.get("soft", SOFT),
            selectcolor=colors.get("fg", FG),
            borderwidth=1, relief="flat")
    except tk.TclError:
        pass


def _diag(tag, message, **fields):
    if _debug_tools is not None:
        try:
            _debug_tools.log(tag, message, **fields)
        except Exception:  # noqa: BLE001
            pass


def _diag_exception(tag, exc, **fields):
    if _debug_tools is not None:
        try:
            _debug_tools.exception(tag, (type(exc), exc, exc.__traceback__), **fields)
            return
        except Exception:  # noqa: BLE001
            pass
    _diag(tag, "exception", error=f"{type(exc).__name__}: {exc}", **fields)


def _det3(m):
    """Determinant of a column-major 4x4's upper 3x3 (sign = handedness)."""
    return (m[0] * (m[5] * m[10] - m[9] * m[6])
            - m[4] * (m[1] * m[10] - m[9] * m[2])
            + m[8] * (m[1] * m[6] - m[5] * m[2]))


WORLD_NAMES = (*GAME_WORLDS, *(name.title() for name in STUDIO_WORLDS))


def _normal_to_world(matrix, normal):
    """Rotate a normal by a column-major 4x4 (rotation/uniform scale) and
    normalise it."""
    x, y, z = float(normal[0]), float(normal[1]), float(normal[2])
    wx = matrix[0] * x + matrix[4] * y + matrix[8] * z
    wy = matrix[1] * x + matrix[5] * y + matrix[9] * z
    wz = matrix[2] * x + matrix[6] * y + matrix[10] * z
    length = (wx * wx + wy * wy + wz * wz) ** 0.5
    if length < 1e-8:
        return (0.0, 0.0, 0.0)
    return (wx / length, wy / length, wz / length)


_RETIRED_TK_VARIABLES = []


def _release_retired_tk_variables():
    """Runs on the Tk thread: drops retired viewer variables there."""
    _RETIRED_TK_VARIABLES.clear()


class _FrozenVar:
    """Read-only stand-in for a destroyed viewer's Tk variable."""

    def __init__(self, value):
        self._value = value

    def get(self):
        return self._value

    def set(self, value):
        self._value = value

    def trace_add(self, *_args, **_kwargs):
        return ""


# decal_pbr.fx: the one shader that calls ApplyUVTransformToDirectionTS.
DECAL_PBR_SHADER_ID = 1


def _uv_matrix(material, extra):
    """The UV transform of one glTF material (uv_transform.affine), or None.

    KHR_texture_transform wins: a GLB saved from Blender carries the user's
    edits there. The Anno record covers what that extension cannot store.
    """
    pbr = material.get("pbrMetallicRoughness") or {}
    for slot in (pbr.get("baseColorTexture"), material.get("normalTexture")):
        transform = ((slot or {}).get("extensions") or {}).get(uv_transform.GLTF_EXTENSION)
        if transform:
            return uv_transform.from_gltf(transform)
    record = extra.get("uvTransform")
    return uv_transform.affine(record) if isinstance(record, dict) else None


# A normal map whose red and green means are no higher holds no directions.
BLACK_MAP_MEAN = 4.0


class GlbModel:
    def __init__(self, path, trace_id="", asset_path="", timelines=None, pictures=None,
                 kept=None):
        """``path`` is a GLB file, its bytes or a glb_io.Glb, which becomes the model's
        (the viewer converts in memory, docs/shared/rules/AGENT_PRINCIPLES.md 2.7).
        ``timelines``: the
        feedback_timeline.KeptTimelines such a package was built with. ``kept``:
        the KeptCorners that both steps of loading a package share."""
        started = time.perf_counter()
        glb = glb_pieces.opened(path)
        doc, binary = glb.doc, glb.binary
        path = glb_pieces.label(path)
        self.source_path = asset_path or path
        self.glb_path = path
        self.preview_trace_id = trace_id
        if doc is None:
            raise ValueError("GLB has no JSON chunk")
        if timelines is not None:
            timelines.put_back(doc)
        parse_ms = (time.perf_counter() - started) * 1000

        views = doc.get("bufferViews", [])
        accessors = doc.get("accessors", [])
        accessor = glb_accessors.Accessors(accessors, views, binary)

        nodes = doc.get("nodes", [])
        scenes = doc.get("scenes", [])
        root_nodes = (scenes[doc.get("scene", 0)].get("nodes", [])
                      if scenes else range(len(nodes)))
        meshes = doc.get("meshes", [])

        # World matrix of every node, so a skinned part can tell whether the
        # joint that places it mirrors it (det < 0 flips triangle winding,
        # exactly as a mirrored node transform does below).
        world_of = {}

        def world_walk(index, parent):
            if index in world_of or not (0 <= index < len(nodes)):
                return
            world_of[index] = _mat_mul(parent, _node_matrix(nodes[index]))
            for child in nodes[index].get("children", []):
                world_walk(child, world_of[index])

        for root in root_nodes:
            world_walk(root, list(_IDENTITY))
        model_water_1800.place_boxes(doc, world_of)

        def skin_mirrors(skin_index):
            try:
                skin = doc.get("skins", [])[skin_index]
                joint = skin["joints"][0]
                sign = _det3(world_of.get(joint, _IDENTITY))
                if "inverseBindMatrices" in skin:
                    ibm = [float(v) for v in accessor(skin["inverseBindMatrices"])[0]]
                    sign *= _det3(ibm)
                return sign < 0.0
            except (IndexError, KeyError, TypeError, ValueError):
                return False

        visited = set()
        place_lists = (doc.get("asset", {}).get("extras") or {}).get(model_places.EXTRA) or ()

        def places_of(extras, matrix):
            number = extras.get(model_places.EXTRA)
            return None if number is None else model_places.Places(
                place_lists[number], matrix, extras.get(model_places.NUMBER))

        def walk(index, parent):
            if index in visited:
                return
            visited.add(index)
            node = nodes[index]
            matrix = _mat_mul(parent, _node_matrix(node))
            extras = node.get("extras") or {}
            if extras.get("annoRdaPackageInstance"):
                self._node_ground = tuple(extras.get(live_ground.EXTRA)
                                          or live_ground.KEEPS_HEIGHT)
                self._placement = extras.get("placementIndex", index)
                self._node_places = places_of(extras, matrix)
                self.part_entries[self._placement] = extras.get("annoEntry")
                if extras.get("annoBoneLink"):
                    self.part_hosts[self._placement] = extras["annoBoneLink"].get("host")
                if extras.get("annoFeedback"):
                    self.part_ways[self._placement] = (extras["annoFeedback"],
                                                       extras.get("annoActorOwner"))
            if "mesh" in node:
                # glTF ignores a skinned mesh node's transform: its vertices
                # are posed by the joints, which already carry the placement.
                offset = 0
                static_slot = None
                skinned = "skin" in node and self.skin is not None
                if skinned and self.skin_parts is not None:
                    part = part_of_skin.get(node["skin"])
                    if part is None:
                        skinned = False
                    else:
                        offset = self.skin.offsets[part]
                if self.skin_parts is not None and not skinned:
                    static_slot = node_slot.get(index, self.skin.static_slot)
                prim_matrix = list(_IDENTITY) if skinned else matrix
                mirrored = skinned and skin_mirrors(node["skin"])
                if mirrored:
                    self.mirrored_skinned_parts += 1
                for prim in meshes[node["mesh"]].get("primitives", []):
                    self._add_primitive(prim, prim_matrix, accessor, accessors,
                                        joint_offset=offset, static_slot=static_slot,
                                        mirrored=mirrored, skinned="skin" in node)
            for child in node.get("children", []):
                walk(child, matrix)

        self.surface = model_triangles.Surface()
        # Packages: how far each corner follows the ground (live_ground).
        self.corner_grounds = array("f")
        self._node_ground = live_ground.KEEPS_HEIGHT
        self._node_places = None    # model_places.Places of the placement being read
        # Which placement each run of triangles came from, and the placement
        # whose joint carries another one (model_parts).
        self.part_runs = []         # (first triangle, count, placement)
        self.part_hosts = {}
        self.part_entries = {}      # placement -> its CFG entry (cfg_entry.of)
        self.part_ways = {}         # placement -> its timeline, its owner's matrix (timetables)
        self._placement = None
        # Where the package's ground lies and how deep its foundation goes.
        self.ground = (doc.get("asset", {}).get("extras") or {}).get("annoGround")
        self.terrain_cutouts = []   # CUT_OUT_TERRAIN footprints: ((x, z), (x, z), (x, z))
        self.cloth_parts = []  # cloth primitives the viewer simulates (viewer_cloth)
        self.mirror_x = any((n.get("extras") or {}).get("annoRdaMirrorX") for n in nodes)
        self.mirrored_skinned_parts = 0  # rig-placed parts whose joint mirrors them
        self.materials = set()
        self.skin = None
        self.vertex_skin = []
        self.shared_runs = []       # shared_geometry.Run, in triangle order
        # Package GLBs: one rig per placed animated part (see
        # _build_package_rig); None for a single model.
        self.skin_parts = None
        self.rigid_actors = []
        self.motion_periods = []
        # True when ANIMATION_TRANSFORM alignment/spring needs a pose refresh
        # each render (camera/light/clock context, sub_141c8c110 per frame).
        self.dynamic_motion = False
        # Feedback actors replaying their .fc loop (see GlbModel.step_feedback_actors):
        # [(part, feedback_actors.Timeline, root slots, base prefixes, state)].
        self._feedback_parts = []
        # How large the main object is drawn (unit_scale.UnitScale), or None;
        # unit_sized: it, a part of it or one of its actors changes size with the camera.
        self._object_size = None
        self.unit_sized = False
        part_of_skin = {}
        # Mesh node -> palette slot of a package part that moves rigidly (an
        # ANIMATION_TRANSFORM) or rides a host joint (a BONELINK).
        node_slot = {}
        package = ((doc.get("asset") or {}).get("extras") or {}).get("annoRdaPackage")
        if package is not None and (doc.get("skins") or any(
                (n.get("extras") or {}).get(kind) for n in nodes
                for kind in ("annoMotion", "annoGate"))):
            def package_matrix_values(index):
                return [float(value) for row in accessor(index) for value in row]
            self._build_package_rig(doc, package_matrix_values, part_of_skin,
                                    trace_id, path, node_slot)
        elif doc.get("skins"):
            # `rdm4 -s` writes the RDM skeleton as a glTF skin: joint nodes
            # named after the RDM joints, parent-relative rest transforms and
            # inverse bind matrices. The clip's tracks match those names.
            from rdm_skin import SkinRig

            def matrix_values(index):
                return [float(value) for row in accessor(index) for value in row]

            try:
                self.skin = SkinRig.from_gltf(doc, matrix_values)
            except Exception as exc:  # noqa: BLE001 - preview stays in bind pose
                _diag_exception("viewer", exc, trace_id=trace_id, path=path,
                                stage="parse glTF skin")
                self.skin = None
        mat_list = doc.get("materials", [])
        self.material_names = {i: (m.get("name") or "") for i, m in enumerate(mat_list)}
        self.material_alpha = {i: (m.get("alphaMode") or "OPAQUE") for i, m in enumerate(mat_list)}
        self.material_alpha_cutoffs = {
            i: float(m.get("alphaCutoff", 0.5))
            for i, m in enumerate(mat_list) if m.get("alphaMode") == "MASK"
        }
        self.material_info = {}
        for i, material in enumerate(mat_list):
            extra = (material.get("extras") or {}).get("annoRda") or {}
            pbr = material.get("pbrMetallicRoughness") or {}
            factor = pbr.get("baseColorFactor")
            self.material_info[i] = {
                "material_name": extra.get("materialName") or self.material_names[i],
                "shader_id": extra.get("shaderId"),
                "shader_name": extra.get("shaderName", ""),
                "shader_effect": extra.get("shaderEffectPath") or extra.get("shaderFx", ""),
                "rdm_material_index": extra.get("rdmMaterialIndex"),
                "cfg_material_index": extra.get("cfgMaterialIndex"),
                "material_lod": extra.get("materialLod"),
                "model_path": extra.get("modelPath", ""),
                "cfg_path": extra.get("cfgPath", ""),
                "diffuse_path": extra.get("diffusePath", ""),
                "colour_not_shipped": bool(extra.get("colourNotShipped")),
                "diffuse_enabled": extra.get("diffuseEnabled"),
                "cutout": bool(extra.get("cutout", False)),
                "cutout_terrain": bool(extra.get("cutoutTerrain", False)),
                "cutout_water": bool(extra.get("cutoutWater", False)),
                "terrain_decal": bool(extra.get("terrainDecal", False)),
                "terrain_adapt": extra.get(terrain_adapt.MATERIAL_KEY) or "",
                "cloth": bool(extra.get("cloth", False)),
                "cloth_sim": extra.get("clothSim"),
                "plant_wind": extra.get("plantWind"),
                "pieces": extra.get("vertexAnimation"),
                "alpha_mode": self.material_alpha[i],
                "alpha_cutoff": self.material_alpha_cutoffs.get(i),
                "force_alpha_blend": bool(extra.get("forceAlphaBlend", False)),
                "double_sided": bool(material.get("doubleSided", False)),
                "material_source": extra.get("materialSource", ""),
                "prop_type": extra.get("propType", ""),
                "prp_settings": extra.get("prpSettings", {}),
                "vertex_format": extra.get("vertexFormat", ""),
                "preserved_vertex_color_attributes": tuple(
                    extra.get("preservedVertexColorAttributes", ())),
                "missing_vertex_color_streams": tuple(
                    extra.get("missingVertexColorStreams", ())),
                "vertex_color_interpretations": tuple(
                    extra.get("vertexColorInterpretations", ())),
                "vertex_color_mapping": extra.get("vertexColorMapping", ""),
                "uninterpreted_prp_fields": tuple(
                    extra.get("uninterpretedPrpFields", ())),
                "ignored_prp_fields": tuple(
                    extra.get("ignoredPrpFields", ())),
                "disable_revive_distance": bool(
                    extra.get("disableReviveDistance", False)),
                "scene_prp_fields": tuple(extra.get("scenePrpFields", ())),
                "force_z_pre_pass": bool(extra.get("forceZPrePass", False)),
                "vertex_data_role": extra.get("vertexDataRole", ""),
                "cam_dep_alpha": bool(extra.get("camDependentAlpha", False)),
                "plant_vertex_ao": bool(extra.get("plantVertexAO", False)),
                "material_blend": bool(extra.get("materialBlend", False)),
                "wind_ripples_vertex_color": bool(
                    extra.get("windRipplesVertexColor", False)),
                "wind_ripple": extra.get("windRipple"),
                "cloth_ripple": extra.get("clothRipple"),
                "uv_matrix": _uv_matrix(material, extra),
                "prp_texture_references": tuple(
                    tuple(reference)
                    for reference in extra.get("prpTextureReferences", ())),
                "factor": tuple(factor) if factor else None,
                **({"boundMaterialTextures": list(extra["boundMaterialTextures"]),
                    "unboundMaterialTextures": [
                        (f,) if isinstance(f, str) else tuple(f)
                        for f in extra.get("unboundMaterialTextures") or ()]}
                   if "boundMaterialTextures" in extra else {}),
                "diffuse_color": (material_colour.as_written(shader_sources.current_game(), factor[:3])
                                  if factor else None),
                "textured": "baseColorTexture" in pbr,
                "has_normal_map": "normalTexture" in material,
                "dye_mask_bound": "dyeMaskTexture" in extra,
                "multi_dye": bool(extra.get("multiDyeColors")),
            }
        scene_extra = (doc.get("asset", {}).get("extras") or {}).get("annoRdaScene") or {}
        self.anno_lights = [dict(light) for light in (scene_extra.get("lights") or [])]
        self.unit_sized |= actor_effects.needs_eye(self.anno_lights)
        if self.anno_lights and self.skin is not None and self.skin_parts:
            bind_joint_lights(
                self.anno_lights, self.skin, self.skin_parts,
                log=lambda message, **fields: _diag(
                    "viewer", message, trace_id=trace_id, path=path, **fields))
        self.anno_particles = list(scene_extra.get("particles") or [])
        # An object of effects alone: the box it is framed by.
        self.effect_box = scene_extra.get(effect_only.SCENE_KEY)
        self.lava = None        # Anno 117's lava rivers (gl_lava_117.LavaScene)
        self.anno_ifo = scene_extra.get("ifo") or None
        texture_started = time.perf_counter()
        self.embedded_textures, self.material_maps = self._load_embedded_textures(
            doc, views, binary, trace_id=trace_id, path=self.source_path, pictures=pictures)
        texture_ms = (time.perf_counter() - texture_started) * 1000
        self.material_surfaces = self._material_surfaces(
            doc, self.material_maps, trace_id=trace_id, path=self.source_path)
        self.material_factors = self._material_factors(doc)
        self.skipped = {"mode": 0, "no_position": 0, "bad_index": 0, "cutout": 0,
                        "places": 0}        # figures drawn once instead of at their places
        if self.skin_parts is not None:
            self.vertex_skin = shared_geometry.CornerSkins()
        mesh_started = time.perf_counter()
        self._world_cache = {}
        self.place_sources = {}     # material drawn at places -> (joint offset, turned over)
        self.mesh_sources = {}      # the same of every shared mesh with a skeleton
        self._first_runs = {}       # primitive -> its first Run and joint offset
        self._kept = kept and (kept, kept_corners.Marks(accessors, views, binary))
        try:
            for index in root_nodes:
                walk(index, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])
        finally:
            del self._world_cache  # per-load scratch; triangles keep what they use
            del self._first_runs, self._kept
            # They call themselves: the whole file would stay with them until
            # Python's search for unused objects runs, which rests meanwhile.
            walk = world_walk = None
        if self.cloth_parts:
            import viewer_cloth
            viewer_cloth.refine_parts(self)
        if "plant_tint_pending" in self.__dict__:
            import plant_wind_1800
            plant_wind_1800.apply_prop_tints(self, self.material_maps.get(PROP_TINT_ROLE))
        mesh_ms = (time.perf_counter() - mesh_started) * 1000
        mesh_nodes = [i for i, n in enumerate(nodes) if "mesh" in n]
        unvisited = [i for i in mesh_nodes if i not in visited]
        _diag("viewer", "glb parsed", trace_id=trace_id, path=self.source_path,
              glb_path=path,
              triangles=len(self.triangles), nodes=len(nodes), mirrored_skinned_parts=self.mirrored_skinned_parts,
              mesh_nodes=len(mesh_nodes), unvisited_mesh_nodes=len(unvisited),
              skipped_mode=self.skipped["mode"], skipped_no_position=self.skipped["no_position"],
              cutout_triangles=self.skipped["cutout"],
              drawn_once_instead_of_at_places=self.skipped["places"],
              bad_index_triangles=self.skipped["bad_index"], materials_used=len(self.materials),
              materials_total=len(mat_list))
        _diag("viewer", "glb load timing", trace_id=trace_id, path=self.source_path,
              glb_path=path,
              bytes=len(binary),
              parse_ms=round(parse_ms, 1), texture_decode_ms=round(texture_ms, 1),
              mesh_expand_ms=round(mesh_ms, 1), accessors_decoded=accessor.decoded,
              elapsed_ms=round((time.perf_counter() - started) * 1000, 1))
        triangles_of = self.surface.counts()
        for index in sorted(self.materials):
            if index in self.embedded_textures:
                continue
            tris = triangles_of[index]
            alpha = mat_list[index].get("alphaMode", "OPAQUE") if 0 <= index < len(mat_list) else ""
            if str(self.material_info.get(index, {}).get("shader_name", "")).lower() in ("liquid", "glass"):
                continue  # water / glass draw without a diffuse map on purpose
            # INFO, not a warning: a standalone model's CFG diffuse is
            # attached after this parse ("mesh_textures"); the model health
            # check reports a real UNTEXTURED gap once textures are final.
            _diag("viewer", "no embedded diffuse in GLB", trace_id=trace_id, path=path,
                  index=index, name=self.material_names.get(index, ""),
                  alpha=alpha, factor=self.material_factors.get(index), triangles=tris)
        if not self.triangles and not self.effect_box:
            if self.skipped["cutout"]:
                from package_debug import NOTHING_TO_DRAW
                raise ValueError(
                    f"{NOTHING_TO_DRAW}: this object only cuts a hole in the terrain or the "
                    f"water ({self.skipped['cutout']} cut-out triangles). It has no surface "
                    "of its own, in the game either.")
            raise ValueError("GLB contains no triangles")

    @property
    def triangles(self):
        """``(corners, texture corners or None, material)`` of every triangle."""
        return self.surface.view("triangles")

    @property
    def triangle_normals(self):
        """The normals at every triangle's corners, None for one without. The GPU
        viewer used to light every triangle flat from screen derivatives, which
        made low-poly units look blocky."""
        return self.surface.view("normals")

    @staticmethod
    def _load_embedded_textures(doc, views, binary, trace_id="", path="", pictures=None):
        """Base colour plus the normal / metallic-roughness material maps.

        Anno material textures are not glTF maps: the normal map is XY in RG
        with glossiness in alpha and glow in B (the bundled io_annocfg add-on
        rebuilds Z as ``sqrt(1 - x*x - y*y)``), and the metallic map is the
        metalness luma with ambient occlusion in alpha.  They are decoded as
        they are here; ``_material_surfaces`` records how the renderer has to
        read each channel.
        """
        result = {}
        maps = {role: {} for role in MATERIAL_MAP_ROLES}
        images = doc.get("images", [])
        textures = doc.get("textures", [])
        materials = doc.get("materials", [])
        if not images or not textures or not materials or not binary:
            return result, maps
        decoded_images = {}

        def image_index(ref):
            if not ref:
                return None
            tex_idx = ref.get("index")
            if tex_idx is None or not (0 <= tex_idx < len(textures)):
                return None
            img_idx = textures[tex_idx].get("source")
            if img_idx is None or not (0 <= img_idx < len(images)):
                return None
            return img_idx

        def decode_image(key):
            img_idx, limit = key
            bv_idx = images[img_idx].get("bufferView")
            if bv_idx is None or not (0 <= bv_idx < len(views)):
                return None
            bv = views[bv_idx]
            start = bv.get("byteOffset", 0)
            raw = binary[start:start + bv.get("byteLength", 0)]
            raw = bytes(raw) if pictures is None else pictures.intern(raw)
            if not limit and (shipped_picture.goes_as_shipped(raw)
                              or vertex_animation_117.picture(raw)):
                # The GL viewer uploads the block stream and mip chain
                # verbatim like the engine, without unpacking them.
                return shipped_picture.ShippedPicture(raw)
            try:
                image = Image.open(io.BytesIO(raw)).convert("RGBA")
            except Exception as exc:  # noqa: BLE001
                _diag_exception("viewer", exc, trace_id=trace_id,
                                path=path, image=img_idx)
                return None
            if limit and max(image.size) > limit:
                image.thumbnail((limit, limit), Image.LANCZOS)
            return image

        def slots(mat):
            """(map, texture ref, size limit) for every map a material binds."""
            pbr = mat.get("pbrMetallicRoughness") or {}
            extra = (mat.get("extras") or {}).get("annoRda") or {}
            wanted = [(None, pbr.get("baseColorTexture"), None),
                      ("normal", mat.get("normalTexture"), None),
                      ("metallic_roughness", pbr.get("metallicRoughnessTexture"), None),
                      ("occlusion", mat.get("occlusionTexture"), None)]
            anno_metal = extra.get("annoMetalTexture")
            if isinstance(anno_metal, int) and 0 <= anno_metal < len(textures):
                # The glTF slot holds a standard ORM texture for other tools; the
                # viewer reads the Anno map (luma metal, alpha AO) it was built from.
                wanted[2] = ("metallic_roughness", {"index": anno_metal}, None)
            anno_normal = extra.get("annoNormalTexture")
            if isinstance(anno_normal, int) and 0 <= anno_normal < len(textures):
                # Likewise the normal slot holds a glTF normal (Z rebuilt, no
                # alpha); the viewer reads the Anno map with gloss in alpha.
                wanted[1] = ("normal", {"index": anno_normal}, None)
            if extra.get("occlusionFromMetal"):
                wanted.pop(3)  # that occlusion is the metal alpha the viewer already uses
            # DYE_MASK_ENABLED materials bind their mask as a custom texture
            # index in extras.annoRda (glTF has no dye slot).  Its red channel
            # is how far the albedo takes the owner's dye colour.
            for kind, field in (("dye", "dyeMaskTexture"), ("glow", "glowMaskTexture"),
                                ("night_glow", "nightGlowTexture")):
                index = extra.get(field)
                if isinstance(index, int) and 0 <= index < len(textures):
                    # Full engine texture size: the viewer's sampler decodes up
                    # to 8K; a 1024 cap blurred dye/glow edges in close-ups.
                    wanted.append((kind, {"index": index}, None))
            # SPLAT_MAP_ENABLED grounds: the blend map plus one tiled diffuse
            # per mask channel (glb_materials.splat_textures).
            splat = extra.get("splat")
            if isinstance(splat, dict):
                index = splat.get("mapTexture")
                if isinstance(index, int) and 0 <= index < len(textures):
                    wanted.append(("splat_map", {"index": index}, None))
                for layer in splat.get("layers") or ():
                    index = layer.get("texture") if isinstance(layer, dict) else None
                    channel = layer.get("channel") if isinstance(layer, dict) else None
                    if (isinstance(index, int) and 0 <= index < len(textures)
                            and channel in (0, 1, 2, 3)):
                        wanted.append((SPLAT_LAYER_ROLES[channel], {"index": index}, None))
                    normal_index = (layer.get("normalTexture")
                                    if isinstance(layer, dict) else None)
                    if (isinstance(normal_index, int) and 0 <= normal_index < len(textures)
                            and channel in (0, 1, 2, 3)):
                        wanted.append((SPLAT_NORMAL_ROLES[channel],
                                       {"index": normal_index}, None))
            # ALPHA_TEXTURE_ENABLED decals: the fade texture and, for the
            # height-based fade, the height map (glb_materials.alpha_fade_textures).
            fade = extra.get("alphaFade")
            if isinstance(fade, dict):
                for role, slot in zip(ALPHA_FADE_ROLES, ("alphaTexture", "heightTexture")):
                    index = fade.get(slot)
                    if isinstance(index, int) and 0 <= index < len(textures):
                        wanted.append((role, {"index": index}, None))
            # cHeightMap parallax (model_pbr.fx PARALLAX_MAPPING_ENABLED) and
            # material blending (GetMaterialBlendFactor): the same red-channel
            # height sampler as the alpha fade's height map.
            height_map = extra.get("heightMapTexture")
            if isinstance(height_map, int) and 0 <= height_map < len(textures):
                wanted.append(("height_fade", {"index": height_map}, None))
            # 117 MATERIAL_BLEND_ENABLED second diffuse / normal layers.
            for role, slot in (("second_diffuse", "secondDiffuseTexture"),
                               ("second_normal", "secondNormalTexture"),
                               ("wind_ripple", "windRippleTexture")):
                index = extra.get(slot)
                if isinstance(index, int) and 0 <= index < len(textures):
                    wanted.append((role, {"index": index}, None))
            piece = extra.get("vertexAnimation")
            if isinstance(piece, dict):
                for role, slot in (("piece_position", "positionTexture"),
                                   ("piece_rotation", "rotationTexture")):
                    index = piece.get(slot)
                    if isinstance(index, int) and 0 <= index < len(textures):
                        wanted.append((role, {"index": index}, None))
            room = extra.get("windowInterior")
            if isinstance(room, dict):
                for role, slot in (("window_wall", "wallTexture"), ("window_mask", "maskTexture")):
                    index = room.get(slot)
                    if isinstance(index, int) and 0 <= index < len(textures):
                        wanted.append((role, {"index": index}, None))
            stone = extra.get("terrainStone")
            if isinstance(stone, dict):
                for role, (slot, _uniform) in terrain_stone_1800.TEXTURES.items():
                    index = stone.get(slot)
                    if isinstance(index, int) and 0 <= index < len(textures):
                        wanted.append((role, {"index": index}, None))
            # model_water.fx: flow map and the engine foam map
            # (glb_materials.water_settings).
            water = extra.get("water")
            if isinstance(water, dict):
                sheet = water.get("diffuseTexture")
                if isinstance(sheet, int) and 0 <= sheet < len(textures):
                    wanted[0] = (None, {"index": sheet}, None)
                for role, slot in zip(WATER_ROLES, ("flowTexture", "foamTexture", "noiseTexture",
                                                    "detailTexture", "detailNormalTexture")):
                    index = water.get(slot)
                    if isinstance(index, int) and 0 <= index < len(textures):
                        wanted.append((role, {"index": index}, None))
            # FARM_FIELD_WIND gusts sample the same engine noise (plant_wind_1800);
            # 117 plants also read cWindTex (plant_wind_117).
            for role, slot in (("water_noise", "noiseTexture"), ("plant_wind_gust", "gustTexture")):
                index = (extra.get("plantWind") or {}).get(slot)
                if isinstance(index, int) and 0 <= index < len(textures):
                    wanted.append((role, {"index": index}, None))
            # PROP_TINT_ENABLED map, sampled per corner on the CPU (not a GL map).
            index = ((extra.get("plantWind") or {}).get("propTint") or {}).get("texture")
            if isinstance(index, int) and 0 <= index < len(textures):
                wanted.append((PROP_TINT_ROLE, {"index": index}, None))
            return wanted

        requests = []
        for mat_index, mat in enumerate(materials):
            for kind, ref, limit in slots(mat):
                img_idx = image_index(ref)
                if img_idx is not None:
                    requests.append((mat_index, kind, (img_idx, limit)))
        # PNG decode and resampling release the GIL: decode the distinct
        # images in parallel (big packages carry 100+ textures).
        keys = list(dict.fromkeys(key for _mat, _kind, key in requests))
        if len(keys) > 2:
            from concurrent.futures import ThreadPoolExecutor
            try:
                with ThreadPoolExecutor(max_workers=min(8, len(keys))) as pool:
                    decoded_images.update(zip(keys, pool.map(decode_image, keys)))
            except RuntimeError:
                # Interpreter shutdown (or a torn-down pool) leaves no workers;
                # decode sequentially instead of aborting the whole texture load.
                decoded_images.update((key, decode_image(key)) for key in keys)
        else:
            decoded_images.update((key, decode_image(key)) for key in keys)
        for mat_index, kind, key in requests:
            image = decoded_images.get(key)
            if image is None:
                continue
            if kind is None:
                result[mat_index] = image
            else:
                maps.setdefault(kind, {})[mat_index] = image
        return result, maps

    # -- Anno material channels ----------------------------------------
    @staticmethod
    def _map_stats(image, size=64):
        """Per-channel mean and standard deviation of a downscaled copy."""
        if isinstance(image, shipped_picture.ShippedPicture):
            image = image.unpack()
        rgba = image.convert("RGBA")
        # The alpha apart, for every kind of map: Pillow blackens texels of
        # alpha 0 when it resizes RGBA, and a matt Anno normal map (gloss 0)
        # then passed for a black one. The shaders read the colour as stored.
        parts = (rgba.convert("RGB"), rgba.getchannel("A"))
        if rgba.size != (size, size):
            parts = [part.resize((size, size)) for part in parts]
        stats = [ImageStat.Stat(part) for part in parts]
        return ([float(value) for stat in stats for value in stat.mean],
                [float(value) for stat in stats for value in stat.stddev])

    @staticmethod
    def _clearly_not_black(image, level):
        """True when a small shipped mip level alone shows that the red or
        green mean of the whole texture is above *level*. The two differ
        a little (at most 10.4 of 255), so only one twice as high counts.
        Swept 2026-12-22 over every top-size normal map shipped: 3,409 of
        3,456 (1800) and 6,883 of 6,951 (117) decided this way, none wrong;
        the caller measures the others."""
        small = (image.small_copy(64) if isinstance(image, shipped_picture.ShippedPicture)
                 else None)
        return small is not None and max(ImageStat.Stat(small).mean[:2]) > 2.0 * level

    @staticmethod
    def _is_greyscale(means, stds):
        """True for Anno's metalness atlas: R, G and B carry the same mask."""
        return (max(means[:3]) - min(means[:3]) < 6.0
                and max(stds[:3]) - min(stds[:3]) < 6.0)

    @classmethod
    def _material_surfaces(cls, doc, maps, trace_id="", path=""):
        """Per-material renderer inputs derived from glTF plus the Anno PRP extras.

        Sources: io_annocfg's shader components (``shader_components.py``:
        ``cModelNormalTex`` alpha -> Glossiness, ``cGlossinessFactor`` default
        1.0, ``cMetallic`` metalness factor) and ``helpstrings.py``
        ("Normal XY, Glow in B and Glossiness in alpha"; metallic texture
        "alpha channel specifies ambient occlusion").
        """
        def number(value, default=None):
            try:
                return float(str(value).strip())
            except (TypeError, ValueError):
                return default

        def truthy(value):
            return str(value).strip().lower() not in ("", "0", "false", "no")

        normal_maps = maps.get("normal") or {}
        metal_maps = maps.get("metallic_roughness") or {}
        occlusion_maps = maps.get("occlusion") or {}
        dye_maps = maps.get("dye") or {}
        surfaces = {}
        # Package materials share their map images (one per distinct part
        # texture): measure each image once (the dam package: 0.71 s of
        # 64x64 resamples for ~100 distinct maps).
        measured = {}
        not_black = {}      # id(image) -> (image, _clearly_not_black)

        def clearly_not_black(image):
            found = not_black.get(id(image))
            if found is None or found[0] is not image:
                found = not_black[id(image)] = (
                    image, cls._clearly_not_black(image, BLACK_MAP_MEAN))
            return found[1]

        def map_stats(image):
            found = measured.get(id(image))
            if found is None or found[0] is not image:
                try:
                    stats = cls._map_stats(image)
                except Exception as exc:  # noqa: BLE001 - damaged: as if black
                    _diag_exception("viewer", exc, trace_id=trace_id, path=path,
                                    stage="measure material map")
                    stats = ([0.0] * 4, [0.0] * 4)
                found = measured[id(image)] = (image, stats)
            return found[1]

        for index, material in enumerate(doc.get("materials", [])):
            pbr = material.get("pbrMetallicRoughness") or {}
            material_extras = material.get("extras") or {}
            extra = material_extras.get("annoRda") or {}
            # A project .blend re-exported by Blender (io_annocfg) keeps the
            # Anno material XML/source keys but not the annoRda map extras:
            # its normalTexture is still the raw Anno RG+B-glow+A-gloss map and
            # its metallicRoughnessTexture the Anno metal map (RGB mask, AO
            # alpha when present), not glTF-packed maps.
            anno_export = bool(material_extras.get("anno_material_source_xml")
                               or material_extras.get("anno_material_shader_id"))
            anno_like = bool(extra) or anno_export
            prp = extra.get("prpSettings") or {}
            surface = {
                "has_normal": 0,
                "normal_alpha_gloss": 0,
                "has_mr": 0,
                "mr_packed": 0,
                "metallic": 0.0,
                "gloss": 0.0,
                "gloss_factor": 1.0,
                "env_reflection": 1,
                "zero_gloss_fade": 0.0,
                "ao_strength": 0.0,
                "has_ao": 0,
                "emissive": (0.0, 0.0, 0.0),
                "glass_reflectivity": 0.1,
                "has_dye": 0,
                "has_glow": 0,
                "cam_dep_alpha": 0,
                "plant_vertex_ao": 0,
                "plant_ao_intensity": 1.0,
                "plant_ao_on_albedo": 0.0,
                "dye": (0.0, 0.0, 0.0),
            }
            plant_wind = extra.get("plantWind") or {}
            if extra.get("camDependentAlpha") or plant_wind.get("camDepAlpha"):
                surface["cam_dep_alpha"] = 1
            if extra.get("plantVertexAO") or plant_wind.get("plantVertexAO"):
                surface["plant_vertex_ao"] = 1
                surface["plant_ao_intensity"] = number(
                    plant_wind.get("plantAOIntensity"), 1.0)
                surface["plant_ao_on_albedo"] = number(
                    plant_wind.get("plantAOOnAlbedo"), 0.0)
            if (extra.get("materialBlend") or plant_wind.get("materialBlend")) and \
                    (maps.get("second_diffuse") or {}).get(index) is not None:
                # model_common.fxh:670-681 + functions_pbr.fxh
                # GetMaterialBlendFactor: VertexColor.a + cMaterialBlendModifier,
                # optionally sharpened by (1 - cHeightMap.r).
                surface["material_blend"] = 1
                surface["material_blend_modifier"] = number(
                    extra.get("materialBlendModifier"), 0.0)
                surface["material_blend_normal"] = (
                    1 if (extra.get("materialBlendNormal") and
                          (maps.get("second_normal") or {}).get(index) is not None)
                    else 0)
                surface["material_blend_height"] = (
                    1 if (extra.get("materialBlendHeight") and
                          (maps.get("height_fade") or {}).get(index) is not None)
                    else 0)
            wind_ripple = extra.get("windRipple")
            if (isinstance(wind_ripple, dict) and
                    (maps.get("wind_ripple") or {}).get(index) is not None):
                # functions_environment.fxh ApplyWindRipplesVS/PS.
                surface["has_wind_ripple"] = 1
                surface["ripple_tiling"] = number(wind_ripple.get("tiling"), 0.2)
                surface["ripple_speed"] = number(wind_ripple.get("speed"), 1.0)
                surface["ripple_normal_intensity"] = number(
                    wind_ripple.get("normalIntensity"), 0.2)
                surface["ripple_mesh_intensity"] = number(
                    wind_ripple.get("meshIntensity"), 0.2)
                surface["ripple_vertex_color"] = (
                    1 if extra.get("windRipplesVertexColor") else 0)
            cloth_ripple = extra.get("clothRipple")
            if cloth_ripple and (maps.get("wind_ripple") or {}).get(index) is not None:
                surface["has_wind_ripple"] = 2      # cloth_ripples
                surface["ripple_tiling"] = cloth_ripple["tiling"]
                surface["ripple_speed"] = cloth_ripple["speed"]
                surface["ripple_normal_intensity"] = cloth_ripple["normalIntensity"]
                surface["ripple_scroll"] = cloth_ripple["scroll"]
            emissive_factor = material.get("emissiveFactor") or (0.0, 0.0, 0.0)
            try:
                emissive = tuple(max(0.0, float(value)) for value in emissive_factor[:3])
            except (TypeError, ValueError):
                emissive = (0.0, 0.0, 0.0)
            if len(emissive) == 3 and any(emissive):
                # glTF clamps emissiveFactor to 1, but the engine multiplies
                # Glow by the raw cEmissiveColor (default 2.0); the GLB extras
                # keep the unclamped colour. A zeroed emissiveFactor still
                # wins (DisableEffects day-glow sequences set it to 0).
                raw_emissive = extra.get("emissive")
                if isinstance(raw_emissive, (list, tuple)) and len(raw_emissive) >= 3:
                    try:
                        raw = tuple(max(0.0, float(value)) for value in raw_emissive[:3])
                        if any(raw):
                            # cEmissiveColor is stored gamma-encoded in the CFG;
                            # the engine converts it to linear (anno-editor
                            # model.rs Glow: "It is a gamma colour. The engine
                            # converts it to linear space"; the default 2
                            # stands in as GammaToLinear(2.0) = 2^2.2).
                            emissive = material_colour.linear(
                                shader_sources.current_game(), raw)
                    except (TypeError, ValueError):
                        pass
                surface["emissive"] = emissive
            glass_refl = extra.get("glassReflectivity")
            if glass_refl is None:
                glass_refl = prp.get("cGlassReflectivity")
            surface["glass_reflectivity"] = min(1.0, max(
                0.0, number(glass_refl, 0.1)))
            if dye_maps.get(index) is not None:
                owner = owner_colour.colour(shader_sources.current_game())
                if owner is not None:
                    surface["has_dye"] = 1
                    surface["dye"] = owner
                elif debug_tools is not None:
                    debug_tools.log("viewer", "owner colour NOT FOUND; part left undyed",
                                    level="WARN", code="NF-OWNER-COLOUR", material=index)
                multi = extra.get("multiDyeColors")
                if extra.get("multiDyeColumns") and not multi:
                    # The model's number was not readable: no colour at all,
                    # not the owner's.
                    surface.pop("has_dye", None)
                if isinstance(multi, list) and multi:
                    # MULTI_DYE: one raw palette colour per mask channel (at
                    # most two, model_common.fxh), not the owner colour.
                    channels = [tuple(min(1.0, max(0.0, number(value, 1.0)))
                                      for value in color[:3])
                                for color in multi[:2] if len(color) >= 3]
                    if channels:
                        surface["has_dye"] = 2
                        surface["dye_channels"] = len(channels)
                        surface["dye"] = channels[0]
                        surface["dye2"] = channels[-1]
                        surface["dye_columns"] = extra.get("multiDyeColumns")
            if (maps.get("glow") or {}).get(index) is not None:
                surface["has_glow"] = 1
            if (maps.get("night_glow") or {}).get(index) is not None:
                surface["has_night_glow"] = 1
                surface["night_glow_channel"] = int(
                    max(0, min(2, number(extra.get("nightGlowChannel"), 0))))
            room = extra.get("windowInterior")
            if isinstance(room, dict) and all(
                    (maps.get(role) or {}).get(index) is not None
                    for role in ("window_wall", "window_mask")):
                surface["window_room"] = room
            piece = extra.get("vertexAnimation")
            if isinstance(piece, dict) and all(
                    (maps.get(role) or {}).get(index) is not None
                    for role in ("piece_position", "piece_rotation")):
                surface["pieces"] = piece
            stone = terrain_stone_1800.surface(
                extra, lambda role: (maps.get(role) or {}).get(index) is not None)
            if stone:
                surface["stone"] = stone
            splat = extra.get("splat")
            if (isinstance(splat, dict)
                    and (maps.get("splat_map") or {}).get(index) is not None):
                enabled = [0.0] * 4
                normal_enabled = [0.0] * 4
                tiling = [1.0] * 4
                for layer in splat.get("layers") or ():
                    channel = layer.get("channel") if isinstance(layer, dict) else None
                    if (channel in (0, 1, 2, 3)
                            and (maps.get(SPLAT_LAYER_ROLES[channel]) or {}).get(index) is not None):
                        enabled[channel] = 1.0
                        tiling[channel] = number(layer.get("tiling"), 1.0)
                        if (maps.get(SPLAT_NORMAL_ROLES[channel]) or {}).get(index) is not None:
                            normal_enabled[channel] = 1.0
                if any(enabled):
                    surface["has_splat"] = 1
                    surface["splat_enabled"] = tuple(enabled)
                    surface["splat_tiling"] = tuple(tiling)
                    surface["splat_world"] = 1 if splat.get("worldTiling") else 0
                    surface["splat_mix"] = 1 if splat.get("mixAlbedo") else 0
                    surface["splat_normal_enabled"] = tuple(normal_enabled)
                    surface["splat_mix_normal"] = 1 if splat.get("mixNormal") else 0
            fade = extra.get("alphaFade")
            if (isinstance(fade, dict)
                    and (maps.get("alpha_fade") or {}).get(index) is not None):
                by_height = (maps.get("height_fade") or {}).get(index) is not None
                surface["has_alpha_fade"] = 2 if by_height else 1
                surface["fade_range"] = (number(fade.get("low"), 0.4),
                                         number(fade.get("high"), 1.0))
            surface["uv_scroll"] = number(extra.get("texScroll"), 0.0)
            surface["normal_flip"] = back_face_normal_mode(
                extra.get("shaderEffectPath") or extra.get("shaderFx", ""),
                extra.get("flipBackNormal"), material.get("doubleSided", False))
            parallax = extra.get("parallax")
            if (isinstance(parallax, dict)
                    and (maps.get("height_fade") or {}).get(index) is not None):
                surface["has_parallax"] = 1
                surface["parallax_scale"] = min(
                    6.0, max(0.0, number(parallax.get("scale"), 1.0)))
                surface["parallax_self_shadow"] = (
                    1 if parallax.get("self_shadow") else 0)
                surface["parallax_wrap"] = 1 if parallax.get("wrap") else 0
                if extra.get("shaderId") == DECAL_PBR_SHADER_ID:
                    surface["uv_direction"] = uv_transform.direction_matrix(
                        _uv_matrix(material, extra) or (1.0, 0.0, 0.0, 1.0))
                    surface["decal_aspect"] = number(extra.get("decalAspect"), 1.0)
            if isinstance(extra.get("uvTransform"), dict):
                surface["uv_normal"] = uv_transform.normal_matrix(extra["uvTransform"])
            water = extra.get("water")
            if isinstance(water, dict):
                surface["water"] = cls._water_surface(water, maps, index)
            normal = normal_maps.get(index)
            if normal is not None:
                # model_common.fxh (both games) always samples cModelNormalTex
                # under NORMAL_ENABLED and accumulates psBase.Gloss +=
                # normalSample.a. A neutral (128,128) normal map is valid and
                # can carry gloss only; only a uniformly black map (placeholder
                # or failed decode) would bend every normal to one direction.
                shipped_map = anno_like and clearly_not_black(normal)
                means, stds = (None, None) if shipped_map else map_stats(normal)
                if shipped_map or max(means[0], means[1]) > BLACK_MAP_MEAN:
                    surface["has_normal"] = 1
                    # Anno materials always read the normal map's alpha as
                    # gloss (cGlossiness/cGlossinessFactor are ignored by
                    # model_pbr/prop_simple_pbr). Foreign glTF normals carry no
                    # Anno gloss channel, so require real alpha variation there.
                    surface["normal_alpha_gloss"] = (
                        1 if anno_like or stds[3] > 4.0 else 0)
            metal = metal_maps.get(index)
            if metal is not None:
                means, stds = (None, None) if anno_like else map_stats(metal)
                surface["has_mr"] = 1
                # Anno metal maps are read as luma (metalness) with AO in
                # alpha, as the game's material and the Blender addon read
                # them. Reading a tinted Anno one as glTF-packed (B = metal,
                # G = roughness) made rusty wrecks and ship trims black metal.
                if anno_like or cls._is_greyscale(means, stds):
                    surface["mr_packed"] = 0
                    # functions_pbr.fxh InitPbr: aoFactor = metallicSample.a;
                    # functions_lighting_base.fxh applies it at full strength
                    # (Moderate_01.xml AOIntensity 1.0) to ambient/sun AO.
                    # A constant 1.0 alpha is a no-op, so Anno maps always use
                    # the full channel (the old 0.55 guess flattened crevices).
                    surface["ao_strength"] = (
                        1.0 if anno_like else (1.0 if stds[3] > 4.0 else 0.0))
                else:
                    # A foreign glTF (no Anno record): standard packing.
                    surface["mr_packed"] = 1
            occlusion = occlusion_maps.get(index)
            if occlusion is not None:
                _means, stds = map_stats(occlusion)
                if max(stds) > 2.0:
                    # SEPARATE_AO_TEXTURE / SPEC_OCCLUSION_TEX_ENABLED: a real
                    # occlusion map instead of the metallic texture's alpha.
                    surface["has_ao"] = 1
            metallic = number(prp.get("cMetallic"))
            if metallic is None and extra.get("metallic") is not None:
                metallic = number(extra.get("metallic"))
            if metallic is None:
                # The glTF factor alone is not trustworthy here: rdm4 leaves the
                # spec default (1.0 = fully metal) on materials the Anno CFG never
                # marked. Without a CFG value the map decides, and a material with
                # neither is a dielectric.
                metallic = 1.0 if surface["has_mr"] else 0.0
            surface["metallic"] = min(1.0, max(0.0, metallic))
            gloss = number(prp.get("cGlossiness"))
            if gloss is None and extra.get("glossiness") is not None:
                gloss = number(extra.get("glossiness"))
            shader_fx = str(extra.get("shaderFx") or "").strip().lower()
            if gloss is None and shader_fx == "cloth.fx" and not prp:
                # cloth.fx:659: without a normal map gloss = cGlossinessFactor
                # (the factor below multiplies this base value, like :644
                # gloss = normalMap.a * cGlossinessFactor with a normal map).
                gloss = 1.0
            surface["gloss"] = min(1.0, max(0.0, gloss if gloss is not None else 0.0))
            factor_text = prp.get("cGlossinessFactor")
            if factor_text is None:
                factor_text = extra.get("glossFactor")
            factor = number(factor_text, 1.0)
            if gloss_factor_ignored(shader_fx):
                # DISABLE_GLOSS_FACTOR / no cGlossinessFactor read in the
                # shipped effect source: the engine keeps the map's gloss.
                factor = 1.0
            surface["gloss_factor"] = min(2.0, max(0.0, factor))
            if truthy(prp.get("DISABLE_PLANT_GLOSSINESS", "")):
                surface["gloss_factor"] = 0.0
            surface["env_reflection"], surface["zero_gloss_fade"] = specular_switches(
                extra.get("shaderEffectPath") or shader_fx)
            surfaces[index] = surface
            if surface["has_normal"] or surface["has_mr"]:
                _diag("viewer", "material channels", trace_id=trace_id, path=path,
                      material=index, has_normal=surface["has_normal"],
                      alpha_gloss=surface["normal_alpha_gloss"],
                      has_metal=surface["has_mr"], packed=surface["mr_packed"],
                      metallic=surface["metallic"], gloss=surface["gloss"],
                      has_dye=surface["has_dye"])
        return surfaces

    @staticmethod
    def _water_surface(water, maps, index):
        """model_water.fx uniforms of one material (cfg_text.water_record).

        Values come from the CFG/shipped material schema; where a game's
        model_water.fx bakes a parameter as a shader literal (117
        cBaseReflectivity) that literal is read from the shipped effect.  A
        parameter neither declares is omitted (NF logged, no typed default)."""
        def number(name):
            value = water.get(name)
            if value is not None:
                try:
                    return float(value)
                except (TypeError, ValueError):
                    pass
            game = shader_sources.current_game()
            if game:
                literal = shader_sources.source_number(
                    game, "data/shaders/fx/model_water.fx",
                    rf"([-+]?[0-9]*\.?[0-9]+)\s*;\s*//\s*MATERIAL_CONSTANT\(\s*ModelWater\s*,\s*{re.escape(name)}\s*\)",
                    f"model_water {name}", raw=True)
                if literal is not None:
                    return literal
            if debug_tools is not None:
                debug_tools.log("viewer", f"water parameter {name} NOT FOUND; uniform left unset",
                                level="WARN", code="NF-MATERIAL-DEFAULT",
                                parameter=name, material=index)
            return None

        surface = {
            "flow": 1 if (maps.get("water_flow") or {}).get(index) is not None else 0,
            "foam_map": 1 if (maps.get("water_foam") or {}).get(index) is not None else 0,
            "noise_map": 1 if (maps.get("water_noise") or {}).get(index) is not None else 0,
            "small_waves": 1 if water.get("USE_SMALL_WAVE_TEXTURE") else 0,
            "game": shader_sources.current_game(),
            "diffuse": 1 if isinstance(water.get("diffuseTexture"), int) else 0,
            # model_water.fx:460-477: the diffuse alpha is the water's own.
            "alpha_is_water": 1 if water.get("cAlphaBlendsOpaque") is False else 0,
            "opaque_alpha": float(water.get("cOpaqueAlpha") or 0.0),
        }
        surface.update(model_water_1800.surface(water, maps, index))
        if water.get("flipbook"):
            surface["flipbook"] = tuple(water["flipbook"])
        if surface["small_waves"]:
            surface["wave_height"] = shader_rules.wave_height(surface["game"])
        # What colours the water: each game's shader has its own inputs.
        body = ((("absorption", "cAbsorption"), ("scattering", "cScattering"))
                if surface["game"] == "117" else (("depth", "cWaterDepth"),))
        for key, name in (*body, ("small_scale", "cSmallWaveTexScale"),
                          ("tex_scale", "cWaterTexScale"),
                          ("flow_speed", "cFlowSpeed"),
                          ("normal_intensity", "cFlowNormalIntensity"),
                          ("depth_fade", "cWaterDepthFade"),
                          ("reflectivity", "cBaseReflectivity"),
                          ("foam", "cWaterFoam"),
                          ("distortion", "cWaterDistortion"),
                          ("gloss_factor", "cGlossinessFactor")):
            value = number(name)
            if value is not None:
                surface[key] = value
        return surface

    @staticmethod
    def _material_factors(doc):
        result = {}
        for index, mat in enumerate(doc.get("materials", [])):
            factor = (mat.get("pbrMetallicRoughness") or {}).get("baseColorFactor")
            if factor and len(factor) == 4:
                result[index] = tuple(float(v) for v in factor)
        return result

    # The GPU skinning palette (gl_viewer.BONE_TEXTURE_LIMIT: an RGBA32F
    # texture of 1,024 rows x 256 bones). Past it a package plays static.
    # Lower limits froze crowds: 256 the 117 music_hall_crowd (417 joints),
    # 16,384 the 117 coliseum_no_event (29,649).
    PACKAGE_BONE_LIMIT = 256 * 1024

    def _build_package_rig(self, doc, matrix_values, part_of_skin, trace_id, path,
                           node_slot):
        """One composite rig over a package's skins and moving parts.

        Each skin belongs to one placed part; its placement instance (the
        node with ``annoRdaPackageInstance``) names the RDM and CFG whose clip
        drives it. Instances with ``annoMotion`` or ``annoGate`` get a rigid
        slot driven by their ANIMATION_TRANSFORMs, sequence gates and sizes;
        ``annoBoneLink`` ones ride their host's joint, and one with both does
        both. A feedback actor without a skeleton walks on a rigid slot too, and
        so does one that also moves by itself: its walk goes before that motion.
        Other static meshes bind to the composite's identity slot.
        """
        from rdm_skin import CompositeRig, SkinRig, motion_period, parents_of
        nodes = doc.get("nodes") or []
        sizes = {}      # one UnitScale per person, for all of its parts
        parent = parents_of(nodes)
        holders = {}    # skin -> the first node that carries it
        for index, node in enumerate(nodes):
            if node.get("skin") is not None:
                holders.setdefault(node["skin"], index)

        def instance_of(index):
            seen = set()
            while index is not None and index not in seen:
                seen.add(index)
                if (nodes[index].get("extras") or {}).get("annoRdaPackageInstance"):
                    return index
                index = parent.get(index)
            return None

        rigs = []
        parts = []
        feedback = []  # [(part, Timeline, root slots, their base prefixes)]
        for skin_index, skin in enumerate(doc.get("skins") or ()):
            try:
                rig = SkinRig.from_gltf(dict(doc, skins=[skin]), matrix_values, parent)
            except Exception as exc:  # noqa: BLE001 - this part stays static
                _diag_exception("viewer", exc, trace_id=trace_id, path=path,
                                stage="parse package skin", skin=skin_index)
                rig = None
            if rig is None or not len(rig):
                continue
            holder = holders.get(skin_index)
            instance = instance_of(holder) if holder is not None else None
            extras = (nodes[instance].get("extras") or {}) if instance is not None else {}
            part_of_skin[skin_index] = len(rigs)
            rigs.append(rig)
            timeline = feedback_timeline(extras.get("annoFeedback"))
            size, night = _unit_size(extras, sizes), night_people.of_extras(extras)
            parts.append({"skin": skin_index, "source": extras.get("sourceRdm", ""),
                          "cfg": extras.get("ownerCfg", ""), "night": night,
                          "placement": extras.get("placementIndex"),
                          "sequence": extras.get("annoSequence"),
                          "model": extras.get("annoModel"),
                          # The actor's steps on the viewer clock, so the browser
                          # can build one clip window per step
                          # (package_glb actor_node_extras, _feedback_step_timing).
                          "steps": timeline.cycle_extras() if timeline else ()})
            if any(way is not None for way in (timeline, size, night)):
                feedback.append((len(rigs) - 1, timeline) + feedback_roots(rig)
                                + (feedback_frame(extras), size, night))
        part_of_placement = {}
        for number, info in enumerate(parts):
            part_of_placement.setdefault(info.get("placement"), []).append(number)
        rigid = []
        rigid_instances = []
        linked = []
        # (rigid slot, Timeline, frame, night, size) of actors without a skeleton.
        walkers = []
        rigid_actors = []  # their CFG, steps and night, as in *parts* (actor_sounds)
        periods = [timeline.total_length for _part, timeline, *_rest in feedback
                   if timeline is not None and timeline.total_length]
        for index, node in enumerate(nodes):
            extras = node.get("extras") or {}
            if not extras.get("annoRdaPackageInstance"):
                continue
            skinned = bool(part_of_placement.get(extras.get("placementIndex")))
            walks = not skinned or bool(extras.get("annoMotion"))
            timeline = feedback_timeline(extras.get("annoFeedback")) if walks else None
            size = _unit_size(extras, sizes) if walks else None
            night = night_people.of_extras(extras) if walks else None
            changes = any(way is not None for way in (timeline, size, night))
            if changes:
                walkers.append((len(rigid), timeline, feedback_frame(extras), night, size))
            if timeline is not None and not skinned:
                rigid_actors.append({"cfg": extras.get("ownerCfg", ""), "night": night,
                                     "steps": timeline.cycle_extras()})
                if timeline.total_length:
                    periods.append(timeline.total_length)
            if extras.get("annoMotion") or extras.get("annoGate") or changes:
                rigid_instances.append(index)
                rigid.append((extras.get("annoMotion") or [], bool(extras.get("annoMirror")),
                              extras.get("annoGate") or []))
                clocks = [gate["clock"] for gate in extras.get("annoGate") or ()
                          if gate.get("clock")]
                for link in extras.get("annoMotion") or ():
                    if "switch" in link:
                        clocks.append(link["switch"]["clock"])
                        continue
                    if "size" in link:
                        continue
                    if link.get("gate"):
                        clocks.append(link["gate"]["clock"])
                    period = motion_period(link["motion"])
                    if period:
                        periods.append(min(period, 60.0))
                periods.extend(filter(None, map(state_clock.period, clocks)))
            if extras.get("annoBoneLink"):
                linked.append((index, extras["annoBoneLink"]))
        total = sum(len(rig) for rig in rigs) + len(rigid) + len(linked) + 1
        if total > self.PACKAGE_BONE_LIMIT:
            # Keep the skins; drop the rigid motions past the palette.
            keep = max(0, self.PACKAGE_BONE_LIMIT - 1 - len(linked)
                       - sum(len(rig) for rig in rigs))
            _diag("viewer", "package motions exceed the bone palette; some stay still",
                  trace_id=trace_id, path=path, motions=len(rigid), kept=keep)
            rigid, rigid_instances = rigid[:keep], rigid_instances[:keep]
            total = sum(len(rig) for rig in rigs) + len(rigid) + len(linked) + 1
        self.package_joints = total     # palette use, for the scene budget
        self.dynamic_motion = any(
            int((link.get("motion") or {}).get("alignment") or 0)
            or bool((link.get("motion") or {}).get("spring_enabled"))
            for chain, *_rest in rigid for link in chain)
        if (not rigs and not rigid) or total > self.PACKAGE_BONE_LIMIT:
            if rigs:
                _diag("viewer", "package skins exceed the bone palette; static",
                      trace_id=trace_id, path=path, joints=total,
                      limit=self.PACKAGE_BONE_LIMIT)
            part_of_skin.clear()
            return
        # BONELINK followers: (part, joint) of the host joint, per instance.
        followers, follower_instances = [], []
        for instance, link in linked:
            part = next((i for i, info in enumerate(parts)
                         if info.get("placement") == link.get("host")), None)
            if part is not None and link.get("joint") in rigs[part].names:
                followers.append((part, rigs[part].names.index(link["joint"]),
                                  int(link.get("motionsAbove") or 0)))
                follower_instances.append(instance)
                if instance in rigid_instances:
                    slot = rigid_instances.index(instance)
                    chain, mirrored, gates = rigid[slot]
                    rigid[slot] = (chain[int(link.get("motionsAbove") or 0):], mirrored,
                                   gates, len(followers) - 1)
        # A linked model can have its own skeleton (1800 turret soldiers, a
        # carrier's rider): its clip poses its own rig, and the host joint's
        # motion then carries the whole rig (linked_rigs multiplies the
        # follower delta into those bone matrices each frame).
        def carried_parts(instances):
            """``[(part, slot)]``: the skeletons each slot's placement holds."""
            return [(part, slot) for slot, instance in enumerate(instances)
                    for part in part_of_placement.get(
                        (nodes[instance].get("extras") or {}).get("placementIndex"), ())]
        linked_rigs = carried_parts(follower_instances)
        moved_rigs = carried_parts(rigid_instances)
        composite = CompositeRig(rigs, rigid, followers, linked_rigs, moved_rigs)

        def bind_meshes(root, slot):
            stack = [root]
            seen = set()
            while stack:
                index = stack.pop()
                if index in seen or not (0 <= index < len(nodes)):
                    continue
                seen.add(index)
                if "mesh" in nodes[index] and "skin" not in nodes[index]:
                    node_slot[index] = slot
                stack.extend(nodes[index].get("children") or ())

        # A placement with both takes its rigid slot, which hangs on the other.
        for number, instance in enumerate(follower_instances):
            bind_meshes(instance, composite.follower_base + number)
        for number, instance in enumerate(rigid_instances):
            bind_meshes(instance, composite.rigid_base + number)
        composite.fading_slots = self._fading_slots(doc, composite, node_slot, part_of_skin)
        followed = len(follower_instances)
        self.skin = composite
        self.skin_parts = parts
        self.rigid_actors = rigid_actors
        self.motion_periods = [min(period, 60.0) for period in periods]
        # Feedback actors: (part, timeline, root slots, base prefixes, state).
        self._feedback_parts = [
            (part, timeline, roots, base, {"delta": None, "eye": None, "frame": frame, "size": size,
                                         "night": night, "carried": False})
            for part, timeline, roots, base, frame, size, night in feedback]
        self._feedback_walkers = [entry for entry in walkers if entry[0] < len(rigid)]
        self.people = night_people.People(
            [state["night"] for _part, timeline, *_rest, state in self._feedback_parts if timeline]
            + [night for _slot, timeline, _frame, night, _size in self._feedback_walkers
               if timeline])
        self._size_objects(doc, composite)
        _diag("viewer", "package rig", trace_id=trace_id, path=path,
              parts=len(parts), joints=total, motions=len(rigid), followers=followed,
              linked_rigs=len(linked_rigs), moved_rigs=len(moved_rigs),
              rigid_actors=len(walkers), gated=sum(1 for entry in rigid if entry[2]),
              feedback_actors=len(feedback), unit_sized=self.unit_sized)

    @staticmethod
    def _fading_slots(doc, composite, node_slot, part_of_skin):
        """The rigid slots of *composite* whose meshes can all be half shown:
        decals, and meshes of a shader that dithers them."""
        game, dithers = shader_sources.current_game(), {}

        def fades(material):
            extras = (doc["materials"][material].get("extras") or {} if material is not None
                      else {}).get("annoRda") or {}
            if shader_kind({"shader_name": extras.get("shaderName")}) == SHADER_KINDS["decal"]:
                return True
            effect = extras.get("shaderEffectPath") or extras.get("shaderFx")
            if effect not in dithers:
                dithers[effect] = shader_sources.fades_by_dither(game, effect)
            return dithers[effect]

        carriers = dict(composite.carriers())
        found = {}
        for index, node in enumerate(doc["nodes"]):
            if index in node_slot:
                slot = node_slot[index] - composite.rigid_base
            else:
                kind, slot = carriers.get(part_of_skin.get(node.get("skin"))) or ("", None)
                if kind != "rigid" or "mesh" not in node:
                    continue
            found.setdefault(slot, []).extend(
                fades(prim.get("material")) for prim in doc["meshes"][node["mesh"]]["primitives"])
        return frozenset(slot for slot, meshes in found.items()
                         if slot < len(composite.rigid) and all(meshes))

    def _size_objects(self, doc, composite):
        """Note which bones of *composite* belong to feedback actors: the
        rest is the main object, which the camera sizes on its own."""
        self._object_size = _unit_size(doc["asset"].get("extras") or {})
        self.unit_sized = self._object_size is not None or any(
            entry[-1]["size"] is not None for entry in self._feedback_parts) or any(
            entry[-1] is not None for entry in self._feedback_walkers) or any(
            "size" in link for chain, *_rest in composite.rigid for link in chain)
        actors = {part for part, *_rest in self._feedback_parts}
        slots = {composite.rigid_base + slot for slot, *_rest in self._feedback_walkers}
        for part in actors:
            start = composite.offsets[part]
            slots.update(range(start, start + len(composite.rigs[part])))
        slots.update(composite.follower_base + number
                     for number, (part, *_joint) in enumerate(composite.followers)
                     if part in actors)
        composite.actor_slots = frozenset(slots)
        # A skeleton on an actor's joint goes where that joint goes, and one on a
        # walking slot where that slot goes.
        walking = {("rigid", slot) for slot, *_rest in self._feedback_walkers}
        carried = {part for part, slot in composite.linked_rigs
                   if composite.followers[slot][0] in actors}
        carried.update(part for part, carrier in composite.carriers() if carrier in walking)
        for part, *_rest, state in self._feedback_parts:
            state["carried"] = part in carried

    def _add_terrain_cutout(self, prim, matrix, accessor, attrs):
        """Keep a CUT_OUT_TERRAIN volume's triangles (world XZ) as a footprint:
        never drawn, but terrain decals must not paint inside it."""
        target = self.terrain_cutouts
        positions = [_mat_vec(matrix, position) for position in accessor(attrs["POSITION"])]
        indices = ([value[0] for value in accessor(prim["indices"])] if "indices" in prim
                   else list(range(len(positions))))
        for i in range(0, len(indices) - 2, 3):
            corners = indices[i:i + 3]
            if max(corners) < len(positions):
                target.append(
                    tuple((positions[c][0], positions[c][2]) for c in corners))

    def step_feedback_actors(self, elapsed, animated, eye=None, day=1.0):
        """Move each feedback actor to where its .fc loop is *elapsed* in, and
        size it and the main object for the camera *eye* (unit_scale.Eye). *day*:
        how far the day has come, which sends some of them home (night_people).

        The actor's placement reaches its skin through the root joints'
        ``root_prefix``, so one matrix product per root and frame replaces
        touching every joint. A part whose loop stands still keeps its placed
        transform and costs one comparison; a walking one costs a matrix
        product per root joint, not per joint. *animated* maps the part
        indices that play a clip (``PackageAnimation.parts``): a part without
        one caches its bind pose, which must be re-derived after a move.
        """
        if self.skin is not None:
            self.skin.fades = {}
            whole = getattr(self, "_object_size", None)
            self.skin.object_size = whole.sized(eye, None) if whole is not None else None
        people = getattr(self, "people", None)
        out = people.out(day) if people is not None else {}
        for walker in getattr(self, "_feedback_walkers", None) or ():
            self.step_walker(walker, elapsed, eye, out)
        actors = getattr(self, "_feedback_parts", None)
        if not actors or not getattr(self.skin, "rigs", None):
            return
        for actor in actors:
            self.step_actor(actor, elapsed, animated, eye, out)

    def step_walker(self, walker, elapsed, eye, out):
        """Move one of _feedback_walkers; *out*: night_people.People.out."""
        slot, timeline, frame, night, size = walker
        opacity, delta = _whereabouts(timeline, elapsed, out.get(night, 1.0))
        self._fade_actor(opacity, self.skin.rigid_base + slot, 1)
        moved = _in_frame(delta, frame)
        self.skin.actor_moves[slot] = size.sized(eye, moved) if size is not None else moved

    def step_actor(self, actor, elapsed, animated, eye, out):
        """Move one of _feedback_parts, as step_feedback_actors says."""
        part, timeline, roots, base, state = actor
        rigs = self.skin.rigs
        opacity, delta = _whereabouts(timeline, elapsed, out.get(state.get("night"), 1.0))
        self._fade_actor(opacity, self.skin.offsets[part], len(rigs[part]))
        if _prop_unused((animated or {}).get(part), elapsed):
            delta = [0.0] * 16          # collapsed: the tool is put away
        size = state.get("size")
        if delta == state.get("delta") and (size is None or eye == state.get("eye")):
            return
        state["delta"], state["eye"] = delta, eye
        rig = rigs[part]
        moved = _in_frame(delta, state.get("frame"))
        if state["carried"]:
            moved = moved if moved is not None and not any(moved) else None
        elif size is not None:
            moved = size.sized(eye, moved)
        for slot in roots:
            if moved is None:
                rig.root_prefix[slot] = base[slot]
            elif not any(moved):
                rig.root_prefix[slot] = list(moved)  # collapsed: hidden
            else:
                rig.root_prefix[slot] = _mat_mul(moved, base[slot])
        if part not in (animated or {}):
            # rdm_skin.SkinRig caches the bind pose of a part without a
            # clip; that cache holds the prefix from before the move.
            rig._bind_pose = None

    def _fade_actor(self, opacity, first, count):
        """Note the *opacity* of an actor's *count* bones while it fades."""
        fades = self.skin.fades
        if 0.0 < opacity < 1.0:
            fades.update(dict.fromkeys(range(first, first + count), opacity))
        elif first in fades:
            for slot in range(first, first + count):
                fades.pop(slot, None)

    def _add_primitive(self, prim, matrix, accessor, accessors,
                       joint_offset=0, static_slot=None, mirrored=False, skinned=False):
        if prim.get("mode", 4) != 4:
            self.skipped["mode"] += 1
            return
        attrs = prim.get("attributes", {})
        if "POSITION" not in attrs:
            self.skipped["no_position"] += 1
            return
        material = int(prim.get("material", 0))
        if self.material_names.get(material) == "anno_cutout":
            index_count = (accessors[prim["indices"]]["count"] if "indices" in prim
                           else accessors[attrs["POSITION"]]["count"])
            self.skipped["cutout"] += index_count // 3
            info = self.material_info.get(material, {})
            if info.get("cutout_terrain"):
                self._add_terrain_cutout(prim, matrix, accessor, attrs)
            return
        pieces = (self.material_surfaces.get(material) or {}).get("pieces")
        if pieces and vertex_animation_117.PIVOT in attrs:
            matrix = vertex_animation_117.drawn_matrix(pieces, matrix)
        else:
            pieces = None
        reverse_winding = (_det3(matrix) < 0.0) != bool(mirrored)
        primitive = None
        if self.skin_parts is not None and static_slot is None and not self._varies(material):
            primitive = (tuple(sorted(attrs.items())), prim.get("indices"), material,
                         reverse_winding, tuple(matrix))
            if self._repeat_primitive(primitive, joint_offset):
                return
        elif self._node_places:
            self.skipped["places"] += 1
        material_info = self.material_info.get(material, {})
        shape = self._shape(prim, matrix, accessor, material_info, reverse_winding,
                            keeps=not skinned)
        self.skipped["bad_index"] += shape.left_out
        corners, added = shape.corners, len(shape)
        self.materials.add(material)
        cloth_sim = material_info.get("cloth_sim")
        cloth_corners = list(corners) if cloth_sim and "_ANNO_C4B_0" in attrs else None
        plant_wind = material_info.get("plant_wind")
        wind_corners = corners if plant_wind or pieces else None
        # Non-plant 117 C4b users (material blend, wind-ripple vertex weights,
        # vertex AO / cam-dependent alpha) and both games' WIND_RIPPLES_ENABLED
        # meshes still need the wind buffer: mode 6 carries C4b R/A, mirror and
        # object-space y without swaying the mesh.
        c4b_carrier = any((
            material_info.get("cam_dep_alpha"),
            material_info.get("plant_vertex_ao"),
            material_info.get("material_blend"),
            material_info.get("wind_ripples_vertex_color"),
            material_info.get("wind_ripple"),
        ))
        c4b_corners = corners if c4b_carrier and wind_corners is None else None
        triangle_start = len(self.surface)
        skin = None
        if self.skin is not None and static_slot is None:
            skin = corner_bones.of_vertices(attrs, accessor, shape.used, joint_offset)
            self.vertex_skin.extend(map(skin.__getitem__, corners))
        elif self.skin is not None:
            skin = (static_slot, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)
            self.vertex_skin.extend([skin] * (added * 3))
        self.surface.add(shape, material, skin)
        if self.ground is not None:
            shares = (self._node_ground[0] if skinned
                      else self._vertex_shares(material_info, attrs, accessor))
            self.corner_grounds.extend(
                map(shares.__getitem__, corners) if isinstance(shares, list)
                else array("f", [shares]) * (added * 3))
        if primitive is not None and added:
            run = shared_geometry.Run(triangle_start, added, triangle_start, 0, self._node_places)
            self.shared_runs.append(run)
            self.mesh_sources[material] = joint_offset, reverse_winding
            if self._node_places:
                self.place_sources[material] = joint_offset, reverse_winding
            self._first_runs[primitive] = run, joint_offset, shape.left_out
        if cloth_corners:
            import viewer_cloth
            # Not the columns' single numbers: the game splits the longest edge first
            # and has a rule for equally long ones, which must stay so (cloth_refine).
            points = [_mat_vec(matrix, point) for point in accessor(attrs["POSITION"])]
            viewer_cloth.note_part(
                self, material=material, sim=cloth_sim, triangle_start=triangle_start,
                corners=cloth_corners, positions=points,
                normals=shape.vertices.normals, indices=self._indices(prim, accessor),
                colours=accessor(attrs["_ANNO_C4B_0"]), matrix=matrix,
                own_positions=accessor(attrs["POSITION"]),
                entry=self.part_entries.get(self._placement))
        if added and material_info.get("cloth_ripple"):
            import cloth_ripples
            cloth_ripples.note(self, triangle_start=triangle_start, count=added, matrix=matrix)
        self.part_runs.append(      # with what the cloth added
            (triangle_start, len(self.surface) - triangle_start, self._placement))
        if wind_corners and pieces:
            vertex_animation_117.note_triangles(
                self, piece=pieces, triangle_start=triangle_start, corners=wind_corners,
                pivots=accessor(attrs[vertex_animation_117.PIVOT]),
                columns=accessor(attrs[vertex_animation_117.SECOND_UV]), matrix=matrix)
        elif wind_corners:
            import plant_wind_1800
            plant_wind_1800.note_triangles(
                self, settings=plant_wind, triangle_start=triangle_start, corners=wind_corners,
                positions=accessor(attrs["POSITION"]), matrix=matrix,
                attributes=accessor(attrs["_ANNO_C4B_0"]) if "_ANNO_C4B_0" in attrs else None)
        elif c4b_corners:
            import plant_wind_1800
            plant_wind_1800.note_c4b_triangles(
                self, triangle_start=triangle_start, corners=c4b_corners,
                positions=accessor(attrs["POSITION"]), matrix=matrix,
                sheets=self._sheets(material_info, attrs, accessor, matrix, corners, shape),
                attributes=accessor(attrs["_ANNO_C4B_0"]) if "_ANNO_C4B_0" in attrs else None)

    def _sheets(self, material_info, attrs, accessor, matrix, corners, shape):
        """``vertex -> (banner_flaps.Sheet, its height)`` of what hangs in a primitive that the
        game lets ripple, in the game's space, None if it does not."""
        ripple = material_info.get("wind_ripple")
        if not ripple or not ripple.get("meshIntensity"):
            return None
        side = -1.0 if getattr(self, "mirror_x", False) else 1.0
        points, normals = {}, {}
        own, looks = accessor(attrs["POSITION"]), shape.vertices.normals
        for vertex in dict.fromkeys(corners):
            x, y, z = _mat_vec(matrix, own[vertex])
            points[vertex] = side * x, y, z
            x, y, z = looks[vertex]
            normals[vertex] = side * x, y, z
        return {vertex: (sheet, points[vertex][1]) for vertex, sheet
                in banner_flaps.sheets(corners, points, normals).items()}

    def _shape(self, prim, matrix, accessor, material_info, reverse_winding, keeps):
        """The model_triangles.Primitive of *prim*, placed by *matrix*; *keeps*: from
        what the first step of loading this package unpacked, where it is there."""
        attrs = prim["attributes"]
        uv_matrix = material_info.get("uv_matrix")
        uv_matrix = uv_matrix and tuple(uv_matrix)
        # prop_decal_detail.fx lights its grass with the ground's normal.
        grass = bool((material_info.get("plant_wind") or {}).get("vertexTint"))
        store = key = None
        if keeps and self._kept and not material_info.get("cloth_sim"):
            store, marks = self._kept
            key = (*(marks.of(attrs[name]) if name in attrs else None
                     for name in ("POSITION", "TEXCOORD_0", "NORMAL")),
                   marks.of(prim["indices"]) if "indices" in prim else None,
                   reverse_winding, tuple(matrix), uv_matrix, grass)
            found = store.get(key)
            if found is not None:
                return found
        shape = model_triangles.Primitive.of(
            self._vertices(attrs, accessor, matrix, uv_matrix, grass),
            self._indices(prim, accessor), reverse_winding)
        if key is not None:
            store.put(key, shape)
        return shape

    @staticmethod
    def _indices(prim, accessor):
        if "indices" in prim:
            return accessor.single(prim["indices"])
        return array("I", range(accessor.count(prim["attributes"]["POSITION"])))

    def _vertices(self, attrs, accessor, matrix, uv_matrix, grass):
        """The placed model_triangles.Vertices of a primitive with *attrs*. rdm4 gives
        every primitive of a mesh the same vertex buffer (one per LOD), so it is made
        once per placement: the hippodrome (60 materials, 906k tris) spent 40 s
        re-transforming."""
        def once(key, make):
            if key not in self._world_cache:
                self._world_cache[key] = make()
            return self._world_cache[key]

        def normals():
            if "NORMAL" not in attrs:
                return ()
            try:
                return mesh_corners.turned(matrix, accessor.columns(attrs["NORMAL"]))
            except Exception:  # noqa: BLE001 - shading falls back to faces
                return ()

        def uvs():
            if "TEXCOORD_0" not in attrs:
                return ()
            axes = accessor.columns(attrs["TEXCOORD_0"])
            if not uv_matrix:
                return axes
            a, b, c, d, u, v = uv_matrix        # uv_transform.apply
            return columns.linear(axes, ((a, b, u), (c, d, v)))

        def vertices():
            axes = once(("P", attrs["POSITION"], place),
                        lambda: mesh_corners.placed(matrix, accessor.columns(attrs["POSITION"])))
            return model_triangles.Vertices(
                axes, once(("U", attrs.get("TEXCOORD_0"), uv_matrix), uvs),
                [columns.constant(number, len(axes[0])) for number in (0.0, 1.0, 0.0)] if grass
                else once(("N", attrs.get("NORMAL"), place), normals))

        place = tuple(matrix)
        return once(("V", attrs["POSITION"], attrs.get("TEXCOORD_0"), attrs.get("NORMAL"),
                     place, uv_matrix, grass), vertices)

    def _vertex_shares(self, material_info, attrs, accessor):
        """live_ground.vertex_shares of a rigid primitive of the current node."""
        mode, colours = material_info.get("terrain_adapt") or "", None
        number = attrs.get(terrain_adapt.COLOUR)
        # The primitives of a mesh share their vertices, and so this.
        key = "S", tuple(self._node_ground), mode, number if mode else None
        if key in self._world_cache:
            return self._world_cache[key]
        if mode and number is not None:
            colours = accessor.stored(number)       # bytes (rdm_glb)
        shares = live_ground.vertex_shares(self._node_ground, mode, colours)
        self._world_cache[key] = shares
        return shares

    def _varies(self, material):
        """True when a material's corners differ from placement to placement:
        simulated cloth, and plants and vertex colours in the wind buffer."""
        info = self.material_info.get(material, {})
        return any(info.get(key) for key in (
            "cloth_sim", "plant_wind", "cam_dep_alpha", "plant_vertex_ao",
            "material_blend", "wind_ripples_vertex_color", "wind_ripple", "cloth_ripple",
            "pieces"))

    def _repeat_primitive(self, primitive, joint_offset):
        """Add a primitive that is in the model already, moved by other joints;
        False for its first placement."""
        first = self._first_runs.get(primitive)
        if first is None:
            return False
        run, offset, bad_indices = first
        start, shift = run.start, joint_offset - offset
        self.shared_runs.append(
            shared_geometry.Run(len(self.surface), run.count, start, shift,
                                self._node_places))
        self.part_runs.append((len(self.surface), run.count, self._placement))
        self.surface.repeat(start, shift)
        self.vertex_skin.repeat(start * 3, run.count * 3, shift)
        if self.ground is not None:
            self.corner_grounds.extend(array("f", [self._node_ground[0]]) * (run.count * 3))
        self.skipped["bad_index"] += bad_indices
        return True


# material_maps role of the 1800 plant tint map (plant_wind_1800.prop_tint).
PROP_TINT_ROLE = "prop_tint"


def uv_bounds(triangles):
    """Material -> [u min, u max, v min, v max] over its textured corners of
    *triangles* (any iterable; repeated ones change nothing).
    Gathers each material's coordinates first and takes min/max once (the
    per-triangle version cost 0.4 s of the Tk thread on 105k triangles)."""
    found = {}
    for material, group in groupby(triangles, key=itemgetter(2)):
        corners = list(chain.from_iterable(filter(None, map(itemgetter(1), group))))
        if corners:
            us, vs = zip(*corners)
            found.setdefault(material, []).append((min(us), max(us), min(vs), max(vs)))
    return {material: [min(low_u), max(high_u), min(low_v), max(high_v)]
            for material, (low_u, high_u, low_v, high_v) in (
                (material, tuple(zip(*bounds))) for material, bounds in found.items())}


def texture_bounds(model):
    """``uv_bounds`` of *model*, from the vertices of its primitives where it has them."""
    surface = getattr(model, "surface", None)
    if surface is None:
        return uv_bounds(shared_geometry.own_triangles(model))
    found = {}
    for start, stop in shared_geometry.own_ranges(model):
        for block, _first, _last in surface.between(start, stop):
            bounds = block.uv_bounds()
            if bounds:
                found.setdefault(block.material, []).append(bounds)
    return {material: [end(side) for end, side in zip((min, max, min, max), zip(*bounds))]
            for material, bounds in found.items()}


NIGHT_WORLD = "Game Night"


def night_note(effects, lights=()):
    """Offers the effects and lamps that the game shows at night alone (most
    fires of Anno 117), so that a dark torch by day does not look like a
    fault; "" when there are none."""
    def shown(entry, night):
        slices = [entry.get("daySlice"), (entry.get("day_night") or {}).get("slice"),
                  *(gate.get("slice") for key in ("fileGates", "gates")
                    for gate in entry.get(key) or ())]
        return all(cfg_text.day_slice_shown(time_slice, night) for time_slice in slices)
    count = sum(shown(entry, True) and not shown(entry, False)
                for entry in (*effects, *lights))
    return f"Night: {count} more fires and lamps" if count else ""


def _skinned(point, record, bones):
    """*point* moved by the joints of *record* ((joints, weights) or None)."""
    joints, weights = record or ((), ())
    used = [(bones[slot], weight) for slot, weight in zip(joints, weights)
            if weight > 0.0 and 0 <= slot < len(bones)]
    total = sum(weight for _matrix, weight in used)
    if total <= 0.0:
        return point
    x, y, z = point
    return tuple(sum((matrix[axis] * x + matrix[axis + 4] * y + matrix[axis + 8] * z
                      + matrix[axis + 12]) * weight for matrix, weight in used) / total
                 for axis in range(3))


FIRST_YAW, FIRST_PITCH = 0.65 + math.pi, 0.38       # how a model is seen when it opens


def _small_copy(image, size):
    """The copy of at most *size* pixels a side that the game's file holds of *image*, where
    a rough colour is enough; None: the whole picture has to be looked at."""
    shipped = isinstance(image, shipped_picture.ShippedPicture) and size <= ROUGH
    return image.small_copy(size) if shipped else None


class MeshViewer(ttk.Frame):
    explosion = None            # exploded_motion.Explosion once it was opened
    animation = animation_timing = None
    _gl = None
    _covered = False            # all of the picture is hidden: it stands still
    v_synced = True             # of the next model's view (its switch v_sync)

    def __init__(self, parent, model, textures=None, on_select=None, colors=None,
                 animation=None, animation_timing=None, shading=None, grid=None):
        """*shading*: the studio_lighting.ShadingState to show and edit, which
        the browser keeps from one asset to the next; a fresh one by default.
        *grid*: the same for the ground, a ground_grid.Choice."""
        super().__init__(parent)
        self.model = model
        self.animation = animation
        self.animation_timing = animation_timing or {}
        self._textures = textures or getattr(model, "embedded_textures", None) or {}
        self._material_maps = getattr(model, "material_maps", None) or {}
        self._material_surfaces = getattr(model, "material_surfaces", None) or {}
        self._tex_samplers = {}
        self._sampler_errors = set()
        self._uv_bounds = getattr(model, "uv_bounds", None)     # first_picture
        if self._uv_bounds is None:
            self._uv_bounds = texture_bounds(model)
        self.on_select = on_select
        self.colors = colors or {"bg": BG, "panel": PANEL, "fg": FG, "soft": SOFT, "accent": ACCENT}
        self.pitch = FIRST_PITCH
        # Anno data is left-handed; the preview shows it X-mirrored (as the
        # Blender addon does). anno-editor's home camera (src/model/view.rs,
        # HOME yaw 0.6 with its Z mirror) looks from game (+x, -z): yaw
        # 0.65 + pi is that side here. Plain 0.65 framed every building, prop
        # and animal from behind; only skinned models had been turned round.
        self._default_yaw = FIRST_YAW
        self.yaw = self._default_yaw
        # center/radius frame the view; scene_* keep the whole model's extent
        # for clip planes and shadows while a selection is framed.
        self.scene_center = None
        self.scene_radius = None
        self.zoom = 1.15
        self.pan = [0.0, 0.0]
        self.drag = None
        self.wireframe = tk.BooleanVar(value=False)
        self.show_overlays = tk.BooleanVar(value=False)
        self.perspective = tk.BooleanVar(value=True)
        self.edge_smoothing = tk.BooleanVar(value=True)  # gl_antialias
        self.v_sync = tk.BooleanVar(value=self.v_synced)
        self.post_fx = tk.BooleanVar(value=False)  # DOF/AO blurred the asset; opt-in
        # The game camera never sees inside hulls or behind one-sided walls;
        # a viewer does, so back faces are drawn unless the user wants game culling.
        self.back_faces = tk.BooleanVar(value=True)
        self.play = tk.BooleanVar(value=True)
        self._anim_after = None
        self._last_input = time.perf_counter()
        self._anim_time = crowd_start.of(model)
        self._anim_start = time.perf_counter() - self._anim_time
        # Blender's shading modes: "rendered" starts with the asset's own scene
        # (its lamps, the game's light), "material" with a studio world.
        self.shading = shading or ShadingState()
        self.shading_mode = tk.StringVar(value=self.shading.mode)
        self.studio_world = tk.StringVar(value=self.shading.world)
        self.lighting_panel = None
        self.ground_grid = grid or ground_grid.Choice()
        self.plot = ground_grid.plot_of(getattr(model, "anno_ifo", None))
        self.screen_scale = self.winfo_fpixels("1i") / 96
        self.game_lighting = None  # set by the browser from the game's ambient file
        self.game_light_at = None  # the same for a time of day, by its name
        self._light_by_time = {}
        self.screen_tris = []
        self.selected_material = None
        self.hidden_materials = set()
        self.outliner = None
        self.on_facts = None     # set by the browser: tells done(asset_facts.Facts)
        self.on_icon = None      # set by the browser: gives done(picture) of an icon file
        self.on_texture = None   # set by the browser: the same of a texture file, small
        self.on_large_texture = None    # set by the browser: reads one for large_texture
        self.has_file = None     # set by the browser: whether the game has a file
        self.lods_of = None      # set by the browser: the LOD numbers a model file has
        self.on_deselect = None  # set by the browser: no part is selected any more
        self.on_lod = None  # set by the browser for packages with LODs
        self.on_sequence = None  # set by the browser when sequences can be picked
        self.on_ship = None  # set by the browser when several ships share the hull
        self.on_feedback_state = None  # set by the browser when game states can be picked
        self.on_ground = None          # set by the browser: (height) once the ground is moved
        self.ground_height = (getattr(self.model, "ground", None) or {}).get("height", 0.0)
        self.on_help = None            # set by the browser: the list of mouse and keys
        self.on_full_view = None       # set by the browser: full screen on or off
        self.on_arrange_scene = None   # set by the browser: opens the Arrange Scene panel
        self.on_saved = None   # set by the browser: (path) once a picture was saved
        self.on_scene_move = None      # set by the browser: (asset cfg, dx, dz, copy) after a drag
        self._scene_drag = None        # {"asset", "start", "offset", "segments"} while dragging
        self.sequence_choice = None
        self._sequence_ids = {}
        self.selected_ifo = None  # index into model.anno_ifo["boxes"]
        self.lod_choice = None
        # Bones overlay: bind-pose joint positions and joint -> parent, built
        # on first use from the rig (bone_segments).
        self._bind_joint_positions = None
        self._bone_parents = {}
        self._bone_matrices = None  # the current pose's palette (_apply_pose)
        self.unit_eye = None        # the camera objects are sized for (unit_scale)
        self._photo = None
        self._hit_map = None
        self._render_token = 0
        self._drag_after = None
        self._settle_after = None
        self._poll_after = None
        self._flash_after = None
        self._zbuf_queue = queue.Queue()
        self._destroyed = False
        self._gl = None
        self._last_image = None
        self._gl_failed = False
        self._initial_fit_done = False
        self._has_interacted = False
        self._last_fit_size = None
        self._projection_bounds = None
        self.exploded = ExplodedTool(self)
        self.large_texture = large_texture.LargeTexture(self)
        self.slicing = slice_tool.SliceTool(self)
        self._gpu_stats = {"backend": "not initialized", "frames": 0}
        self._build()
        self._fit()
        self._poll_after = self.after(25, self._poll_zbuf)

    @property
    def textures(self):
        return self._textures

    @textures.setter
    def textures(self, value):
        self._textures = value or {}
        self._tex_samplers.clear()
        self._sampler_errors.clear()
        if self._gl is not None:
            self._gl.set_textures(self._textures)
            self.render()
        else:
            self._schedule_settle(10)

    def _build(self):
        self.columnconfigure(0, weight=1)
        self.rowconfigure(0, weight=1)

        self.canvas = tk.Canvas(self, bg=self.colors["bg"], highlightthickness=0, borderwidth=0)
        self.canvas.grid(row=0, column=0, sticky="nsew")
        self.canvas.configure(takefocus=True)
        self.canvas.bind("<Configure>", self._on_configure)
        self.canvas.bind("<Expose>", self._on_expose)
        self.canvas.bind("<KeyPress>", self._key)
        self.canvas.bind("<Enter>", self._note_input, add="+")
        self.canvas.bind("<Motion>", self._note_input, add="+")
        self.canvas.bind("<Motion>", self.exploded.hover.moved, add="+")
        self.canvas.bind("<Leave>", self.exploded.hover.left, add="+")
        self.canvas.bind("<ButtonPress-1>", self._press)
        self.canvas.bind("<B1-Motion>", self._drag)
        self.canvas.bind("<ButtonRelease-1>", self._release)
        # A second click soon after the first is still a click (select or
        # deselect). Tk sends it only to <Double-Button-1> when that is
        # bound, and it used to reset the camera: clicking a part twice threw
        # the view back to the default framing. Reset is the Reset button.
        self.canvas.bind("<Double-Button-1>", self._press_again)
        self.canvas.bind("<Triple-Button-1>", self._press_more)
        self.canvas.bind("<ButtonPress-2>", self._press)
        self.canvas.bind("<B2-Motion>", self._drag)
        self.canvas.bind("<ButtonRelease-2>", self._release)
        self.canvas.bind("<ButtonPress-3>", self._press)
        self.canvas.bind("<B3-Motion>", self._drag)
        self.canvas.bind("<ButtonRelease-3>", self._release)
        for seq in ("<MouseWheel>", "<Button-4>", "<Button-5>"):
            self.canvas.bind(seq, self._wheel)
        self.canvas.bind("<Destroy>", self._on_canvas_destroy)
        self.bind("<Destroy>", self._on_destroy)

        self._bar_divider = tk.Frame(
            self, height=1, bg=self.colors.get("border", "#373e48"),
            bd=0, highlightthickness=0)
        self._bar_divider.grid(row=1, column=0, sticky="ew")

        bar_style = "MenuBar.TFrame"
        btn_style = "Flat.TButton"
        chk_style = "MenuBar.TCheckbutton"
        lbl_style = "MenuBarSoft.TLabel"
        try:
            bar = ttk.Frame(self, style=bar_style, padding=(8, 4))
        except tk.TclError:
            bar_style, btn_style, chk_style, lbl_style = (
                "TFrame", "TButton", "TCheckbutton", "Soft.TLabel")
            bar = ttk.Frame(self, padding=(8, 4))
        bar.grid(row=2, column=0, sticky="ew")
        self._label_style = lbl_style
        self._auto_hide = AutoHideBar(bar, self._bar_divider, self.canvas)
        self._tooltips = []
        self._build_player_bar(bar, bar_style, btn_style)
        # A message over the picture (_flash_hint), and the drawing backend.
        self._hint_label = OneLineLabel(self, text="", style=lbl_style, padding=(8, 4))
        self._hint_label.tooltip = self._tip(self._hint_label, "")
        self.info_label = ttk.Label(self, text="", style=lbl_style)
        self._return_keys(self)

    def set_full_view(self, full):
        """In full screen the player bar only shows while the mouse moves."""
        if full:
            self._auto_hide.start()
        else:
            self._auto_hide.stop()

    def _tip(self, widget, text):
        tip = ToolTip(widget, text, self.colors)
        self._tooltips.append(tip)
        return tip

    def _build_player_bar(self, bar, bar_style, btn_style):
        """Like a media player: play, position, what plays, and at the right
        the menus (bar_rows places them)."""
        self._bar_rows = BarRows(bar)
        has_timeline = (self.animation is not None
                        and getattr(self.model, "skin", None) is not None)
        for name in ("face_orientation", "show_ifo", "show_outliner", "show_ground",
                     "show_exploded", "show_slice"):
            setattr(self, name, tk.BooleanVar(value=False))
        self.grid_look = tk.StringVar(value=self.ground_grid.look)
        self.show_plot = tk.BooleanVar(value=self.ground_grid.plot)
        self.show_part_names = tk.BooleanVar(value=True)
        self.show_part_facts = tk.BooleanVar(value=True)
        self.show_dust = tk.BooleanVar(value=True)
        self.film_camera = tk.BooleanVar(value=self.exploded.shows.filmed)
        self.trace_frames = tk.BooleanVar(value=False)
        self.show_speed = tk.BooleanVar(value=False)
        self.speed_line = speed_line.SpeedLine(self)
        self.frame_trace = frame_trace.FrameTrace()
        self.show_parts_tree = tk.BooleanVar(value=False)
        if has_timeline:
            self.show_bones = tk.BooleanVar(value=False)
            self.anim_speed = tk.StringVar(value="1x")
        tools = ttk.Frame(bar, style=bar_style)
        self._build_tools(tools, bar_style, btn_style, has_timeline)
        self._bar_rows.put("tools", tools)
        self._play_button_place = (bar, "Symbol." + btn_style)
        if (has_timeline or self._has_water() or self._has_ambient_motion()
                or self._has_effects() or self._has_cloth()):
            self._add_play_button()
        pickers = ttk.Frame(bar, style=bar_style)
        self._build_sequence_picker(pickers)
        if has_timeline:
            self._build_feedback_state_picker(pickers)
        self._build_ship_picker(pickers)
        if pickers.winfo_children():
            self._bar_rows.put("pickers", pickers)
        if has_timeline:
            self._build_timeline(bar)

    def _add_play_button(self):
        """The play button, once there is something to play: clouds come with
        the game's light, which a new view does not have yet."""
        place = getattr(self, "_play_button_place", None)
        if place is None or getattr(self, "_play_button", None) is not None:
            return
        bar, style = place
        self._play_button = ttk.Button(bar, width=3, style=style, command=self._toggle_play)
        self._bar_rows.put("play", self._play_button)
        self._tip(self._play_button, "Play or pause (Space)")
        self._sync_play_button()

    def _build_tools(self, tools, bar_style, btn_style, has_timeline):
        """Scene and comparison buttons where they apply, then the menus."""
        if getattr(self.model, "scene_assets", None):
            ttk.Button(tools, text="Arrange…", style=btn_style,
                       command=self._on_arrange_scene).pack(side="left")
        compare = getattr(self.model, "compare", None)
        if compare:
            showing = compare.get("showing", "edited")
            ttk.Button(tools, text=("Edited ⇄ Original" if showing == "edited"
                                    else "ORIGINAL ⇄ Edited"), style=btn_style,
                       command=lambda: getattr(self, "on_compare", lambda: None)()
                       ).pack(side="left")
            ttk.Button(tools, text="Changes", style=btn_style,
                       command=self.show_changes).pack(side="left")
        moves_ground = bool(ground_control.reach_of(self.model))
        if moves_ground:
            holder = ttk.Frame(tools, style=bar_style)
            holder.pack(side="left")
            self._ground_frame = ttk.Frame(holder, style=bar_style)
            # Keeps the holder at no width while the slider is put away.
            ttk.Frame(holder, width=1, height=1, style=bar_style).pack(side="left")
            self.ground = ground_control.GroundControl(
                self._ground_frame, self.model, self._preview_ground, self._choose_ground,
                self._label_style, btn_style)
        comes_apart = bool(self.model.triangles)
        if comes_apart:
            self.exploded.build(tools, bar_style, self._label_style, btn_style,
                                lambda menu: _paint_menu(menu, self.colors))
            self.slicing.build(tools, bar_style, self._label_style, btn_style)
        try:
            import viewer_sound
            self.sound = viewer_sound.ViewerSound(self, tools, btn_style)
        except Exception as exc:  # noqa: BLE001 - the viewer works without sound
            self.sound = None
            _diag_exception("sound", exc, stage="sound menu")
        self._light_menu = self._menu_button(
            tools, "Light ▾", btn_style, "How the asset is lit")
        viewer_menu.fill_light(
            self._light_menu, self,
            worlds=(GAME_WORLDS, WORLD_NAMES[len(GAME_WORLDS):]),
            paint=lambda menu: _paint_menu(menu, self.colors),
            night_note=night_note(getattr(self.model, "anno_particles", None) or (),
                                  getattr(self.model, "anno_lights", None) or ()))
        self._display_menu = self._menu_button(
            tools, "View ▾", btn_style, "Camera, detail, parts and inspection, with their keys")
        viewer_menu.fill_view(
            self._display_menu, self, levels=self._lod_names(), plays=has_timeline,
            markers=bool(getattr(self.model, "anno_ifo", None)), plot=bool(self.plot),
            ground=moves_ground, apart=comes_apart,
            paint=lambda menu: _paint_menu(menu, self.colors))
        full = ttk.Button(tools, text="⛶", width=3, style=btn_style,
                          command=lambda: self.on_full_view and self.on_full_view())
        full.pack(side="left", padx=(4, 0))
        self._tip(full, "Full screen (F11, Esc to leave)")
        keys = ttk.Button(tools, text="?", width=3, style=btn_style,
                          command=lambda: self.on_help and self.on_help())
        keys.pack(side="left", padx=(4, 0))
        self._tip(keys, "Mouse and keyboard: turn, move, zoom and the rest (?)")

    def _menu_button(self, parent, text, style, tip):
        """The menu of a new menu button packed into *parent*."""
        button = ttk.Menubutton(parent, text=text, style=style)
        menu = tk.Menu(button, tearoff=False)
        _paint_menu(menu, self.colors)
        button["menu"] = menu
        popup_menu.attach(button)
        button.pack(side="left", padx=(4, 0))
        self._tip(button, tip)
        return menu

    def _on_ground_shown(self):
        if self.show_ground.get():
            self._ground_frame.pack(side="left")
        else:
            self._ground_frame.pack_forget()

    def _lod_names(self):
        """Names of the detail levels, () when the parts ship only one."""
        lod_info = getattr(self.model, "lod_info", None) or {}
        levels = tuple(lod_info.get("levels", ()))
        if len(levels) < 2:
            return ()
        current = lod_info.get("current")
        self.lod_choice = tk.StringVar(
            value=LOD_BEST if current is None else f"LOD {current}")
        return (LOD_BEST,) + tuple(f"LOD {level}" for level in levels)

    def _on_lod(self):
        choice = self.lod_choice.get()
        level = None if choice == LOD_BEST else int(choice.split()[-1])
        _diag("viewer", "LOD chosen", level=level)
        callback = self.on_lod
        if callback is not None:
            callback(level)

    def ifo_overlay(self) -> list | None:
        """[(rgb, segments)] for the IFO overlay, or None when it is off."""
        markers = getattr(self.model, "anno_ifo", None)
        show = getattr(self, "show_ifo", None)
        dragged = self.scene_drag_overlay() if getattr(self, "_scene_drag", None) else []
        if not markers or show is None or not show.get():
            return dragged or None
        groups = ifo_markers.overlay_groups(markers, highlight=self.selected_ifo) + dragged
        lights = ifo_markers.light_segments(self.posed_lights())
        if lights:
            groups.append((ifo_markers.COLORS["Light"], lights))
        return groups

    def _on_ifo(self):
        markers = getattr(self.model, "anno_ifo", None) or {}
        _diag("viewer", "ifo overlay toggled", shown=bool(self.show_ifo.get()),
              path=markers.get("path", ""), **ifo_markers.summary(markers))
        if self.outliner is not None:
            self.outliner.hidden_changed()
        self.render()

    def set_ifo_shown(self, shown: bool) -> None:
        self.show_ifo.set(bool(shown))
        self._on_ifo()

    def select_ifo(self, index: int | None) -> None:
        """Highlight one IFO box (from the outliner) and show the overlay."""
        self.selected_ifo = index
        if index is not None and not self.show_ifo.get():
            self.show_ifo.set(True)
        self.render()

    def show_changes(self):
        """Window listing what the Blender round trip changed (project_diff)."""
        compare = getattr(self.model, "compare", None)
        if not compare:
            return
        import project_diff
        import report_dialog
        report_dialog.show_report(      # outlives this view
            self.winfo_toplevel(), "Changes to the original",
            "\n".join(project_diff.summary_lines(compare["diff"], limit=200)),
            colors=self.colors, verdict=False)
        _diag("viewer", "project changes shown", rows=len(compare["diff"]["rows"]))

    # -- timeline ------------------------------------------------------
    TIMELINE_FPS = 30.0

    def _build_timeline(self, bar):
        """The position of the clip: a scrub bar and the time."""
        self._timeline = bar
        self._time_label = ttk.Label(bar, text="", style=self._label_style,
                                     width=13, anchor="e")
        self._bar_rows.put("time", self._time_label)
        self._time_tip = self._tip(self._time_label, "")
        self._scrub_var = tk.DoubleVar(value=0.0)
        self._scrub = ScrubBar(bar, to=max(self._loop_seconds(), 0.01), colors=self.colors,
                               variable=self._scrub_var, command=self._on_scrub,
                               held=self._scrub_held)
        self._bar_rows.put("line", self._scrub)
        self._scrub_updating = False
        self._update_timeline()

    def _build_sequence_picker(self, timeline: ttk.Frame) -> None:
        """Sequence combobox: which CFG sequence (idle, work, walk...) plays."""
        info = getattr(self.model, "sequence_info", None) or {}
        choices = info.get("choices") or ()
        if not choices:
            return
        self._sequence_ids = {SEQUENCE_DEFAULT: None}
        for choice in choices:
            seconds = f"{choice['length']:.1f} s" + ("" if choice["looped"] else ", once")
            self._sequence_ids[f"{choice['label']} · {seconds}"] = choice["id"]
        current = info.get("current")
        shown = next((label for label, ident in self._sequence_ids.items()
                      if ident == current and current is not None), SEQUENCE_DEFAULT)
        self.sequence_choice = tk.StringVar(value=shown)
        box = ttk.Combobox(timeline, textvariable=self.sequence_choice, state="readonly",
                           values=list(self._sequence_ids),
                           width=min(34, max(len(label) for label in self._sequence_ids)))
        ttk.Label(timeline, text="Animation", style=self._label_style).pack(
            side="left", padx=(0, 4))
        box.pack(side="left")
        self._bar_rows.narrows(box)
        box.bind("<<ComboboxSelected>>", lambda _e: self._on_sequence())

    def _build_feedback_state_picker(self, timeline: ttk.Frame) -> None:
        """State combobox: which game state's feedback loops the workers and
        animals play (Default, Work, LowProductivity, Cheer, Riot, ...)."""
        info = getattr(self.model, "feedback_states", None) or {}
        choices = list(info.get("choices") or ())
        if len(choices) < 2:
            return
        current = info.get("current")
        self.feedback_state_choice = tk.StringVar(
            value=current if current in choices else choices[0])
        ttk.Label(timeline, text="State", style=self._label_style).pack(
            side="left", padx=(10, 4))
        box = ttk.Combobox(timeline, textvariable=self.feedback_state_choice,
                           state="readonly", values=choices,
                           width=max(len(choice) for choice in choices) + 1)
        box.pack(side="left")
        box.bind("<<ComboboxSelected>>", lambda _e: self._on_feedback_state())

    def _build_ship_picker(self, timeline: ttk.Frame) -> None:
        """Ship combobox: the ships and skins of Anno 117 built on this hull."""
        info = getattr(self.model, "ship_choices", None)
        if not info:
            return
        ships = dict(info["choices"])
        shown = next(label for label, guid in ships.items() if guid == info["current"])
        self.ship_choice = tk.StringVar(value=shown)
        ttk.Label(timeline, text="Ship", style=self._label_style).pack(
            side="left", padx=(10, 4))
        box = ttk.Combobox(timeline, textvariable=self.ship_choice, state="readonly",
                           values=list(ships), width=min(34, max(map(len, ships))))
        box.pack(side="left")
        box.bind("<<ComboboxSelected>>", lambda _e: self._on_ship(ships))

    def _on_ship(self, ships) -> None:
        guid = ships[self.ship_choice.get()]
        _diag("viewer", "ship chosen", guid=guid, label=self.ship_choice.get())
        if self.on_ship is not None:
            self.on_ship(guid)

    @property
    def ground_offset(self) -> float:
        """How far the ground was moved since the package was made."""
        return self.ground_height - (getattr(self.model, "ground", None) or {}).get("height", 0.0)

    def ground_held(self) -> bool:
        """Is the user moving the ground slider right now?"""
        ground = getattr(self, "ground", None)
        return ground is not None and ground.held

    def _return_keys(self, widget) -> None:
        """The viewer's keys work on after a pick in one of its drop-downs."""
        for child in widget.winfo_children():
            if isinstance(child, ttk.Combobox):
                child.bind("<<ComboboxSelected>>",
                           lambda _event: self.canvas.focus_set(), add="+")
            self._return_keys(child)

    def _preview_ground(self, height) -> None:
        self.ground_height = height
        self._schedule_drag_render()

    def _choose_ground(self, height) -> None:
        _diag("viewer", "ground height chosen", height=height)
        if self.on_ground is not None:
            self.on_ground(height)

    def _on_arrange_scene(self) -> None:
        _diag("viewer", "arrange scene clicked")
        if self.on_arrange_scene is not None:
            self.on_arrange_scene()

    def _on_feedback_state(self) -> None:
        name = self.feedback_state_choice.get()
        _diag("viewer", "feedback state chosen", state=name)
        if self.on_feedback_state is not None:
            self.on_feedback_state(name)

    def _on_sequence(self) -> None:
        sequence_id = self._sequence_ids.get(self.sequence_choice.get())
        _diag("viewer", "sequence chosen", sequence=sequence_id,
              label=self.sequence_choice.get())
        if self.on_sequence is not None:
            self.on_sequence(sequence_id)

    def _speed(self):
        try:
            return max(0.01, float(self.anim_speed.get().rstrip("x")))
        except (AttributeError, ValueError, tk.TclError):
            return 1.0

    def _on_speed(self):
        self._anim_start = time.perf_counter() - self._anim_time / self._speed()
        self._update_timeline()
        _diag("viewer", "animation speed", speed=self._speed())

    def seek(self, seconds):
        """Pause and show the pose *seconds* into the loop."""
        length = self._loop_seconds()
        if length > 0.0:
            seconds = max(0.0, min(float(seconds), length))
        self._pause_at(seconds)

    def _pause_at(self, seconds):
        self.play.set(False)
        self._cancel_anim()
        self._anim_time = seconds
        if self._gl is not None and self.animation is not None:
            self._apply_pose()
        self._update_timeline()

    def step_frames(self, count):
        t = self._anim_time + count / self.TIMELINE_FPS
        # On past the slider's end: every part repeats after its own length,
        # so the slider's start is another moment. Back past zero wraps.
        self._pause_at(t if t >= 0.0 else self._record_time(t))

    def _record_time(self, seconds):
        """*seconds* of playback on the slider: past the end it is back at
        the start, or where the loop of a package with a lead begins."""
        from feedback_timeline import loop_clock
        length = self._loop_seconds()
        lead = getattr(self.animation, "lead", 0.0)
        if length <= 0.0:
            return seconds
        return loop_clock(seconds, length, lead) if seconds >= 0.0 else seconds % length

    def _on_scrub(self, value):
        if getattr(self, "_scrub_updating", False):
            return
        self.seek(float(value))

    def _scrub_held(self, taken):
        """A clip that was playing plays on from where the knob is let go."""
        if taken:
            self._plays_on = bool(self.play.get())
        elif getattr(self, "_plays_on", False):
            self._plays_on = False
            self.play.set(True)
            self._on_play()

    def _on_bones(self):
        _diag("viewer", "bones overlay toggled", shown=bool(self.show_bones.get()),
              joints=len(getattr(self.model.skin, "names", ()) or ()))
        self.render()

    def _update_timeline(self):
        if getattr(self, "_timeline", None) is None:
            return
        length = self._loop_seconds()
        t = self._record_time(self._anim_time)
        self._scrub_updating = True
        try:
            self._scrub_var.set(t)
            self._scrub.show(t)
        finally:
            self._scrub_updating = False
        frames = int(round(length * self.TIMELINE_FPS))
        self._sync_play_button()
        speed = self.anim_speed.get()
        usual = self._speed() == 1.0
        self._time_label.configure(
            text=position(t, length) + ("" if usual else f" · {speed}"),
            width=13 if usual else 20)
        self._time_tip.text = (f"Frame {int(t * self.TIMELINE_FPS)} of {frames}\n"
                               f"Clip {self._animation_label()}")

    def bone_segments(self, matrices=None):
        """[(joint, parent)] world points of the posed skeleton."""
        skin = getattr(self.model, "skin", None)
        if skin is None:
            return []
        # A package's CompositeRig is several SkinRigs on one bone palette:
        # part p's joints sit at offsets[p] onward (its parents shift too).
        rigs = getattr(skin, "rigs", None)
        if rigs is None:
            rigs, offsets = [skin], [0]
        else:
            offsets = list(skin.offsets)
        rest = self._bind_joint_positions
        if rest is None:
            from rdm_skin import mat_inverse
            rest, parents = {}, {}
            for rig, offset in zip(rigs, offsets):
                for local, ibm in enumerate(getattr(rig, "inverse_bind", ()) or ()):
                    m = mat_inverse(ibm)
                    rest[offset + local] = (m[12], m[13], m[14])
                    parent = rig.parents[local] if local < len(rig.parents) else None
                    if parent is not None and parent >= 0:
                        parents[offset + local] = offset + parent
            self._bind_joint_positions = rest
            self._bone_parents = parents
        matrices = matrices if matrices is not None else getattr(self, "_bone_matrices", None)

        def posed(slot):
            x, y, z = rest[slot]
            if not matrices or slot >= len(matrices):
                return (x, y, z)
            m = matrices[slot]
            return (m[0] * x + m[4] * y + m[8] * z + m[12],
                    m[1] * x + m[5] * y + m[9] * z + m[13],
                    m[2] * x + m[6] * y + m[10] * z + m[14])

        return [(posed(slot), posed(parent))
                for slot, parent in self._bone_parents.items()
                if slot in rest and parent in rest]

    # -- animation -----------------------------------------------------
    def _animation_label(self):
        if self.animation is None:
            return ""
        from rdm_skin import clip_duration
        duration = clip_duration(self.animation)
        record = getattr(self.animation, "record_name", "")
        label = f"{duration:.1f}s · {len(self.animation.tracks)} tracks"
        timing = self.animation_timing or {}
        if timing.get("sequence"):
            label += f" · sequence {timing['sequence']}"
            if timing.get("speed", 1.0) != 1.0:
                label += f" at {timing['speed']:.2f}x"
            if timing.get("scale", 1.0) != 1.0:
                label += f" · scale {timing['scale']:.2f}"
            label += " · looped" if timing.get("looped") else " · once"
        return f"{record} ({label})" if record else label

    def _toggle_play(self):
        self.play.set(not self.play.get())
        self._on_play()

    def _sync_play_button(self):
        btn = getattr(self, "_play_button", None)
        if btn is not None:
            btn.configure(text="⏸" if self.play.get() else "▶")

    def _on_play(self):
        self._sync_play_button()
        if self.play.get():
            speed = self._speed() if hasattr(self, "anim_speed") else 1.0
            self._anim_start = time.perf_counter() - self._anim_time / speed
            self._schedule_anim()
        else:
            self._cancel_anim()
            self.render()       # a still picture is lit at once (_brightened)

    def _cancel_anim(self):
        job, self._anim_after = self._anim_after, None
        if job is not None:
            try:
                self.after_cancel(job)
            except tk.TclError:
                pass

    def _has_water(self):
        """Water ripples on the viewer clock even without a clip."""
        infos = getattr(self.model, "material_info", {}) or {}
        return any(str(info.get("shader_name", "")).lower() == "liquid"
                   for info in infos.values())

    def _has_texture_scroll(self):
        """Conveyor belts move on the viewer clock even without a clip."""
        return any(surface.get("uv_scroll") for surface in
                   (getattr(self.model, "material_surfaces", {}) or {}).values())

    def _has_ambient_motion(self):
        """Plant wind or a scrolling texture, which need the viewer clock."""
        return self._has_plant_wind() or self._has_texture_scroll()

    def _has_moving_lamps(self):
        """A lamp turns or rides on a part that moves: a lighthouse at night."""
        return self.is_night() and any(
            "moves" in lamp for lamp in getattr(self.model, "anno_lights", None) or ())

    def _has_cloud_drift(self):
        """Anno 1800's cloud shadows drift over everything in the game's own
        light (cloud_shadow_1800)."""
        world = getattr(self, "studio_world", None)
        if world is None or world.get() not in studio_lighting.GAME_WORLDS:
            return False
        clouds = (self.lighting_now() or {}).get("clouds")
        return bool(clouds and any(clouds.drift))

    def _has_effects(self):
        """Particle effects run on the viewer clock even without a clip."""
        return bool(getattr(self.model, "particle_effects", None)
                    or getattr(self.model, "lava", None))

    def _has_plant_wind(self):
        """Plants sway and cloth ripples on the viewer clock (plant_wind_1800)."""
        return bool(getattr(self.model, "plant_wind", None))

    def _has_cloth(self):
        """Cloth (sails, banners) simulates on the viewer clock."""
        return (bool(getattr(self.model, "cloth_parts", None))
                and not getattr(self, "_cloth_failed", False))

    def _placed_cloth(self):
        """The model's cloth player, its corners found in the renderer's buffer."""
        player = getattr(self, "_cloth_player", None)
        if player is None:
            import viewer_cloth
            player = self._cloth_player = viewer_cloth.ClothPlayer(self.model)
        if getattr(self, "_cloth_gl", None) is not self._gl:
            # A new renderer re-uploaded the rest pose into new blocks.
            player.place(self.model, self._gl.blocks)
            self._cloth_gl = self._gl
        return player

    def _turn_ropes(self):
        """The ropes of cloth are strips that face the camera of this picture."""
        if not self._has_cloth() or self._gl is None:
            return
        try:
            player = self._placed_cloth()
            if player.has_ropes:
                import cloth_ropes
                width, height = self._gl.gl.client_size()
                eye = unit_scale.viewer_eye(self, width, height)
                look = cloth_ropes.Look(eye.position, math.tan(eye.fov * 0.5), max(height, 1))
                self._gl.update_cloth(player.face(look), casters=False)
        except Exception as exc:  # noqa: BLE001 - cloth stops, the picture is drawn
            self._cloth_stopped(exc, "cloth ropes")

    def _step_cloth(self):
        """Advance the cloth simulation to the playback clock and upload it.

        A failure logs and leaves the cloth where it is; the rest of the
        frame (clip, effects) keeps playing.
        """
        if not self._has_cloth() or self._gl is None:
            return
        try:
            player = MeshViewer._placed_cloth(self)
            if player and player.advance(float(getattr(self, "_anim_time", 0.0) or 0.0),
                                         getattr(self, "explosion", None), session_winds.air()):
                self._gl.update_cloth(player.vertex_ranges())
        except Exception as exc:  # noqa: BLE001 - cloth stops, playback goes on
            MeshViewer._cloth_stopped(self, exc, "cloth simulation step")

    def _cloth_stopped(self, exc, stage):
        self._cloth_failed = True
        _diag_exception("viewer", exc,
                        trace_id=getattr(self.model, "preview_trace_id", ""),
                        path=getattr(self.model, "source_path", ""), stage=stage)

    def effect_seconds(self):
        """Viewer seconds the package's particle effects are at: the playback
        clock (paused and scrubbed with the timeline)."""
        return float(getattr(self, "_anim_time", 0.0) or 0.0)

    def playback_clock(self):
        """``(origin, speed)`` while playing on screen, else None: the picture
        shows ``(time.perf_counter() - origin) * speed`` playback seconds."""
        if self._destroyed or not self.play.get() or not self._viewer_visible():
            return None
        return self._anim_start, self._speed() if hasattr(self, "anim_speed") else 1.0

    def effect_bones(self):
        """The bone palette joint-hung effects follow (None: bind pose)."""
        return getattr(self, "_bone_matrices", None)

    def posed_lights(self):
        """CFG lights with joint-hung ones placed on the current bone pose.

        BONELINK lights (1800 forge/harbor/elevator lamps) ride their host
        joint: ``follow`` holds (palette slot, bind matrix), like particle
        emitters. Lights without a follow are returned unchanged.
        """
        lights = live_ground.moved(self._lights_on_joints(), self.ground_offset)
        if actor_lamps.any_move(lights):
            lights = self._lights_on_actors(lights)
        if self.explosion is not None:
            lights = self.explosion.carried(lights)
        for cut in (getattr(self._gl, "slice", None), getattr(self._gl, "scan", None)):
            if cut is not None:
                lights = slice_plane.without_cut(cut, lights)
        return lights

    def toward_camera(self):
        """The unit direction from the model to the camera."""
        view = self._gl._camera(self)[1]
        return view[2], view[6], view[10]

    def _lights_on_actors(self, lights):
        if self.__dict__.get("_actor_lamps_of") is not self.model:
            self._actor_lamps_of, self._actor_lamps = self.model, actor_lamps.ActorLamps()
        eye = (unit_scale.viewer_eye(self, *self._gl.gl.client_size())
               if actor_effects.needs_eye(lights) and getattr(self, "_gl", None) else None)
        return self._actor_lamps.posed(lights, self.effect_seconds(), eye, self.motion_context())

    def bones_now(self):
        """The joints' matrices of the pose on screen, or of the bind pose while
        nothing was posed yet; None without a skeleton."""
        bones = getattr(self, "_bone_matrices", None)
        if bones is not None:
            return bones
        skin = getattr(self.model, "skin", None)
        cached = getattr(self, "_bind_light_cache", None)
        if cached is None or cached[0] is not skin:
            try:
                bones = skin.sample(None, 0.0) if skin is not None else None
            except Exception:  # noqa: BLE001 - fall back to the places in the file
                bones = None
            cached = self._bind_light_cache = (skin, bones)
        return cached[1]

    def _lights_on_joints(self):
        lights = getattr(self.model, "anno_lights", None) or ()
        if not any(light.get("follow") for light in lights):
            return lights
        bones = self.bones_now()
        if not bones:
            return lights
        posed = []
        for light in lights:
            follow = light.get("follow")
            if not follow:
                posed.append(light)
                continue
            if not 0 <= follow.slot < len(bones):
                posed.append(light)
                continue
            matrix = follow.now(bones)
            if not any(matrix[:12]):
                continue        # what it hangs on is hidden now, and the lamp with it
            item = dict(light)
            item[actor_lamps.ON_JOINT] = matrix
            item["pos"] = [matrix[12], matrix[13], matrix[14]]
            if light.get("aim") is not None or int(light.get("type", 0)) == 2:
                # A spot shines down the posed light's own -Y axis.
                ax, ay, az = -matrix[4], -matrix[5], -matrix[6]
                alen = math.sqrt(ax * ax + ay * ay + az * az)
                if alen > 1e-9:
                    item["aim"] = [ax / alen, ay / alen, az / alen]
            item.setdefault("_gate_key", id(light))
            posed.append(item)
        return posed

    def _has_floating_pieces(self):
        """Pieces of the exploded view hang in the air (adrift)."""
        return hasattr(self, "exploded") and self.exploded.hangs

    def is_moving(self):
        """Whether the picture plays: it is redrawn all the time."""
        return bool((getattr(self, "animation", None) is not None or self._has_water()
                     or self._has_effects() or self._has_cloth()
                     or self._has_ambient_motion() or self._has_cloud_drift()
                     or self._has_moving_lamps() or self._has_floating_pieces())
                    and self.play.get())

    def _schedule_anim(self):
        if (self._destroyed or getattr(self, "_gl", None) is None
                or not self.is_moving() or self._anim_after is not None):
            return
        self._add_play_button()
        _raise_timer_resolution()
        self._anim_after = self.after(self._next_picture_ms(), self._animation_tick)

    def _show_gl_problem(self, exc):
        """Say on the canvas why the simple drawing is used."""
        reason = (str(exc).strip().splitlines() or [type(exc).__name__])[0]
        self.canvas.create_text(
            10, 10, anchor="nw", tags="gl_problem", fill=self.colors["fg"],
            width=max(200, self.canvas.winfo_width() - 20),
            text=f"Simple drawing only: the graphics card's view stopped ({reason}). "
                 "☰ > Logs > Warnings and errors has the details.")

    def _pace(self):
        """The beat of this view's pictures (screen_pace.Pace); None in the simple drawing."""
        return getattr(getattr(self._gl, "gl", None), "pace", None)

    def _next_picture_ms(self):
        """Milliseconds until the work on the next picture of a movement begins."""
        pace = self._pace()
        waits = pace.wait_ms(MIN_TICK_GAP_MS) if pace is not None else None
        return self._next_tick_delay(screen_pace.frame_ms()) if waits is None else waits

    def _moving_picture(self, draw):
        """*draw*() a picture of a movement: it stays as long as the one before."""
        pace = self._pace()
        if pace is None:
            return draw()
        pace.begin()
        try:
            return draw()
        finally:
            pace.end()

    def _on_v_sync(self):
        MeshViewer.v_synced = bool(self.v_sync.get())       # for the next model too
        if self._gl is not None:
            self._gl.gl.v_sync(MeshViewer.v_synced)

    def _next_tick_delay(self, frame_ms):
        """Milliseconds until the next tick on a fixed *frame_ms* grid.

        Windows rounds Tk timers up to ~15.6 ms steps, so waiting "what is
        left of this frame" still ran at 25 fps; aiming every tick at the
        grid makes up a late timer on the next frame (30.7 fps measured with
        5-20 ms of work). A loop a whole frame behind starts a new grid
        instead of rushing to catch up. At least MIN_TICK_GAP_MS.
        """
        now_ms = time.perf_counter() * 1000.0
        started = getattr(self, "_tick_started", None)
        due = getattr(self, "_tick_due", None)
        if due is None:
            due = (started * 1000.0 if started is not None else now_ms) + frame_ms
        else:
            due += frame_ms
        if due < now_ms - frame_ms:
            due = now_ms + MIN_TICK_GAP_MS
        self._tick_due = due
        return max(MIN_TICK_GAP_MS, int(round(due - now_ms)))

    def _note_input(self, _event=None):
        """Mouse or key activity over the viewer: restart paused water ripples."""
        self._last_input = time.perf_counter()
        if self._anim_after is None and self.animation is None:
            # Sway and waves go on where they stopped instead of popping ahead
            # by the idle time.
            speed = self._speed() if hasattr(self, "anim_speed") else 1.0
            self._anim_start = self._last_input - self._anim_time / speed
            self._schedule_anim()

    def cover(self, covered):
        """Something is put over all of the picture, or is gone."""
        self._covered = covered
        if not covered:
            self._cancel_anim()     # it looks only now and then whether it may go on
            self.render()
            self._schedule_anim()

    def _viewer_visible(self):
        """False while the viewer is covered or on a hidden tab, or its window is minimised."""
        try:
            return (not self._covered and bool(self.canvas.winfo_viewable())
                    and self.winfo_toplevel().state() != "iconic")
        except tk.TclError:
            return False

    def _tick_after(self, delay_ms):
        """The next tick, once: the picture just drawn may have asked for it already, and
        two loops would each start two more, until no mouse gets a turn."""
        if self._anim_after is None:
            self._anim_after = self.after(delay_ms, self._animation_tick)

    def _animation_tick(self):
        trace = self.__dict__.get("frame_trace")
        if trace is not None and trace.on:      # with the poses and the cloth
            self._moving_picture(lambda: trace.frame(self._tick))
        else:
            self._moving_picture(self._tick)

    def _tick(self):
        self._anim_after = None
        self._tick_started = time.perf_counter()
        if self._destroyed or self._gl is None:
            return
        if not self._viewer_visible():
            # Nothing on screen to update: keep the loop alive cheaply so
            # playback resumes when the viewer is shown again.
            if self.play.get():
                self._tick_after(HIDDEN_POLL_MS)
            return
        if getattr(self.model, "first_stage", False) is True:
            return      # wind waits for the people: its pictures would delay them
        if self.animation is None:
            if self.play.get() and (self._has_effects() or self._has_cloth()
                                    or self._has_floating_pieces()):
                # No clip: effects, cloth or an exploded view alone drive the clock.
                speed = self._speed() if hasattr(self, "anim_speed") else 1.0
                self._anim_time = (time.perf_counter() - self._anim_start) * speed
                self._step_cloth()
                self._render_fast()
                self._tick_after(self._next_picture_ms())
                return
            idle = time.perf_counter() - getattr(self, "_last_input", 0.0)
            # Ambient motion (water ripples, plant wind, clouds) stops after a while
            # without input, like the fans-loud fix for water, and restarts
            # on the next mouse move (_note_input).
            clocked = self._has_ambient_motion()
            if (self.play.get() and (self._has_water() or clocked or self._has_cloud_drift())
                    and idle < WATER_IDLE_SECONDS):
                speed = self._speed() if hasattr(self, "anim_speed") else 1.0
                self._anim_time = (time.perf_counter() - self._anim_start) * speed
                self._render_fast()
                self._tick_after(self._next_picture_ms() if clocked
                                 else self._next_tick_delay(WATER_FRAME_MS))
            return
        if not self.play.get():
            return
        from rdm_skin import clip_duration
        duration = clip_duration(self.animation)
        if duration <= 0.0:
            return
        # Wall seconds since play; pause/resume keeps them (_anim_start).
        speed = self._speed() if hasattr(self, "anim_speed") else 1.0
        self._anim_time = (time.perf_counter() - self._anim_start) * speed
        self._apply_pose()

    def _loop_seconds(self):
        """Wall seconds of one pass of what plays (for camera framing)."""
        if self.animation is None:
            return 0.0
        if getattr(self.animation, "is_package", False):
            return self.animation.duration
        from rdm_skin import sequence_length
        timing = self.animation_timing or {}
        speed = float(timing.get("speed") or 1.0)
        return sequence_length(timing, self.animation) / (speed if speed > 0.0 else 1.0)

    def is_night(self):
        """Whether the chosen world is the night (studio_lighting.night_in): it
        picks between day and night parts, lights and effects."""
        world = getattr(self, "studio_world", None)
        return world is not None and studio_lighting.night_in(world.get(), self.lighting_now())

    def day_share(self):
        """How far the day has come for the people (daytime.day_share)."""
        share = (self.lighting_now() or {}).get("day_share")
        return float(not self.is_night()) if share is None else share

    def lighting_now(self):
        """The game's light at the time of day of the chosen world."""
        world = getattr(self, "studio_world", None)
        time = studio_lighting.game_time(world.get()) if world is not None else ""
        lookup = getattr(self, "game_light_at", None)
        if not time or lookup is None:
            return getattr(self, "game_lighting", None)
        if time not in self._light_by_time:
            self._light_by_time[time] = lookup(time)
        return self._light_by_time[time]

    def toggle_night(self):
        """The toolbar's night button: the game's night, and back to its day."""
        night = self.studio_world.get() == NIGHT_WORLD
        self.studio_world.set(studio_lighting.GAME_WORLD if night else NIGHT_WORLD)
        self._on_world()

    def motion_context(self):
        """World inputs for ANIMATION_TRANSFORM alignment/spring (sub_141c8ce80)."""
        context = {"night": self.is_night(), "day": self.day_share(), "eye": self.unit_eye}
        light = self.lighting_now() or {}
        sun = light.get("sun_dir")
        if sun is not None and len(sun) >= 3:
            # Engine light singleton +0x18/+0x20 holds cLgtDirection (the
            # light's travel direction), opposite the toward-sun vector the
            # viewer's lighting stores as sun_dir.
            context["light_dir"] = (-float(sun[0]), -float(sun[1]), -float(sun[2]))
        blowing = session_winds.WINDS.get(str(light.get("game")))
        if blowing is not None:
            context["wind_dir"] = blowing.wind(
                self.effect_seconds(), light.get("wind_strength"))[0]
        try:
            yaw = float(self.yaw)
            pitch = float(self.pitch)
            cy, sy = math.cos(yaw), math.sin(yaw)
            cp, sp = math.cos(pitch), math.sin(pitch)
            # gl_viewer._camera: view rotation = Rx(pitch) * Ry(yaw); the
            # camera world orientation is its transpose.
            rx = [1.0, 0.0, 0.0, 0.0, 0.0, cp, sp, 0.0, 0.0, -sp, cp, 0.0,
                  0.0, 0.0, 0.0, 1.0]
            ry = [cy, 0.0, sy, 0.0, 0.0, 1.0, 0.0, 0.0, -sy, 0.0, cy, 0.0,
                  0.0, 0.0, 0.0, 1.0]
            view = [sum(rx[k * 4 + r] * ry[c * 4 + k] for k in range(4))
                    for c in range(4) for r in range(4)]
            world = [view[0], view[4], view[8], 0.0,
                     view[1], view[5], view[9], 0.0,
                     view[2], view[6], view[10], 0.0,
                     0.0, 0.0, 0.0, 1.0]
            from rdm_skin import _matrix_quat
            context["camera_quat"] = tuple(_matrix_quat(world))
        except Exception:  # noqa: BLE001 - alignment skips with NF
            pass
        return context

    def _pose_at(self, elapsed):
        """Bone matrices *elapsed* wall seconds into the CFG's sequence.

        A package's parts each run their own clock (CompositeRig); a single
        model plays the live clip of its sequence (rdm_skin.sequence_pose).
        Feedback actors get their .fc loop applied first, so the sampled
        joints already stand where their walk is.
        """
        if getattr(self.animation, "is_package", False):
            self._step_package(elapsed)
            tables = self._pose_tables()
            if tables is not None:      # each bone once it is asked for
                return tables.palette(elapsed, self.motion_context())
            return self.model.skin.sample(
                self.animation, elapsed, context=self.motion_context())
        from rdm_skin import sequence_pose
        clip, local = sequence_pose(self.animation, self.animation_timing, elapsed)
        return self.model.skin.sample(
            clip, local, live=(self.animation_timing or {}).get("live_pose"))



    def _step_package(self, elapsed):
        """Put the package's actors where they are *elapsed* seconds in."""
        self.model.step_feedback_actors(elapsed, getattr(self.animation, "parts", None),
                                        self._eye_of_sizes(), self.day_share())

    def _eye_of_sizes(self):
        """The camera that people are sized for, None where nothing is."""
        if getattr(self.model, "unit_sized", False) and self._gl is not None:
            self.unit_eye = unit_scale.viewer_eye(self, *self._gl.gl.client_size())
        return self.unit_eye

    def _show_pose(self, elapsed):
        """Pose the model for the next picture: a package on the graphics
        card, anything else and whatever the card refuses here."""
        tables = self._pose_tables()
        if tables is not None:
            steps = self._pose_steps(tables)
            if steps is not None:
                eye = self._eye_of_sizes()      # motion_context tells it too
                frame = steps.frame(elapsed, self.motion_context(), eye, self.day_share())
            else:
                self._step_package(elapsed)
                frame = tables.frame(elapsed, self.motion_context())
            try:
                self._gl.pose_bones(tables, frame)
                self._bone_matrices = frame.palette
                return
            except Exception as exc:  # noqa: BLE001 - pose here from now on
                self._pose_tables_made = (self.model.skin, self.animation, None)
                _diag_exception("viewer", exc,
                                trace_id=getattr(self.model, "preview_trace_id", ""),
                                path=getattr(self.model, "source_path", ""),
                                stage="pose on the graphics card")
        matrices = self._pose_at(elapsed)
        self._bone_matrices = matrices
        opacities = getattr(self.model.skin, "opacities", None)
        self._gl.set_bones(matrices, opacities() if opacities else None)

    def _pose_steps(self, tables):
        """The pose_steps of the shown package while it plays, None while every pose is
        to be exact."""
        steps = self.__dict__.get("_pose_steps_made")
        if steps is None or steps.tables is not tables:
            steps = self._pose_steps_made = pose_steps.PoseSteps(tables, self.model)
        if self.play.get() and self.model.skin.object_size is None:
            return steps
        steps.forget()
        return None

    def _pose_tables(self):
        """The pose_tables of the shown package; None: poses come from
        CompositeRig.sample. The loading thread leaves them on the model."""
        skin, animation = self.model.skin, self.animation
        made = (self.__dict__.get("_pose_tables_made")
                or getattr(self.model, "pose_tables_made", None))
        if made is None or made[0] is not skin or made[1] is not animation:
            tables = None
            if getattr(animation, "is_package", False):
                try:
                    tables = pose_tables.PoseTables(skin, animation)
                except Exception as exc:  # noqa: BLE001 - reported, posed here instead
                    _diag_exception("viewer", exc,
                                    trace_id=getattr(self.model, "preview_trace_id", ""),
                                    path=getattr(self.model, "source_path", ""),
                                    stage="tables for the graphics card's poses")
            made = self._pose_tables_made = (skin, animation, tables)
        return made[2]

    def _pose_key(self, elapsed):
        """What a pose depends on (_pose_at + motion_context): the clock,
        night, camera angles and the lighting record. Equal keys give the
        same bone matrices."""
        return (elapsed, self.is_night(), getattr(self, "yaw", None),
                getattr(self, "pitch", None), id(self.lighting_now()),
                *((self.zoom, *self.pan, *self.center)
                  if getattr(self.model, "unit_sized", False) else ()))

    def _posed_for(self, key):
        """Whether the pose on the card will do for *key*. While it plays the exploded
        view moves the camera after the pose was made: that alone changes the size of
        people by next to nothing, and the next picture makes up for it."""
        posed = getattr(self, "_posed_key", None)
        return posed == key or (posed is not None and self.play.get()
                                and posed[:POSED_ANYWAY] == key[:POSED_ANYWAY])

    def _apply_pose(self):
        try:
            self._show_pose(self._anim_time)
            self._posed_key = self._pose_key(self._anim_time)
            self._step_cloth()
            self._render_fast()
            self._update_timeline()
        except Exception as exc:  # noqa: BLE001 - stop the loop rather than spam
            _diag_exception("viewer", exc,
                            trace_id=getattr(self.model, "preview_trace_id", ""),
                            path=getattr(self.model, "source_path", ""),
                            stage="animate skinned model")
            self.play.set(False)
            return
        self._schedule_anim()

    def _destroy_gl(self):
        if self._gl is None:
            return
        renderer, self._gl = self._gl, None
        if "speed_line" in self.__dict__:
            self.speed_line.switch(False)
        try:
            renderer.destroy()
        except Exception as exc:  # noqa: BLE001
            _diag_exception("viewer", exc,
                            trace_id=getattr(self.model, "preview_trace_id", ""),
                            path=getattr(self.model, "source_path", ""),
                            stage="destroy OpenGL renderer")

    def _on_canvas_destroy(self, event):
        if gl_surface.shows(self.canvas, event.widget):     # the surface goes first
            self._destroy_gl()

    _TK_VARIABLE_ATTRS = ("_scrub_var", "anim_speed", "lod_choice", "show_ifo", "sequence_choice", "feedback_state_choice", "ship_choice", "show_bones", "face_orientation", "show_outliner", "show_ground", "show_exploded", "show_slice", "show_part_names", "show_part_facts", "show_parts_tree", "show_dust", "film_camera", "trace_frames", "show_speed", "grid_look", "show_plot", "wireframe", "show_overlays", "perspective", "post_fx", "edge_smoothing", "v_sync", "back_faces",
                          "play", "shading_mode", "studio_world", "sound_enabled", "sound_gain")

    def set_sound_source(self, loader, reason=""):
        """The browser's loader for this package's game sounds (viewer_sound)."""
        sound = getattr(self, "sound", None)
        if sound is not None:
            sound.set_source(loader, reason)

    def _retire_tk_variables(self):
        """Release this viewer's Tk variables on the Tk thread.

        A destroyed viewer can still be referenced by a worker (a preview
        thread's frame, a reference cycle) and be collected there; a Tk
        Variable's __del__ then unsets a Tcl variable off the main thread,
        which Tcl does not allow. Swap each one for a frozen stand-in and drop
        the real variables from the main loop instead.
        """
        retired = []
        for name in self._TK_VARIABLE_ATTRS:
            var = self.__dict__.get(name)
            if isinstance(var, tk.Variable):
                try:
                    value = var.get()
                except tk.TclError:
                    value = None
                retired.append(var)
                setattr(self, name, _FrozenVar(value))
        if not retired:
            return
        _RETIRED_TK_VARIABLES.append(retired)
        try:
            self.winfo_toplevel().after(500, _release_retired_tk_variables)
        except (tk.TclError, RuntimeError):
            pass

    def _on_destroy(self, event):
        if event.widget is not self:
            return
        self._destroyed = True
        self._render_token += 1
        self._cancel_anim()
        self.exploded.close()
        self._destroy_gl()
        sound = getattr(self, "sound", None)
        if sound is not None:
            sound.close()
        self._retire_tk_variables()
        for attr in ("_drag_after", "_settle_after", "_poll_after", "_flash_after"):
            job = getattr(self, attr, None)
            if job is not None:
                try:
                    self.after_cancel(job)
                except tk.TclError:
                    pass
                setattr(self, attr, None)

    def apply_theme(self, colors):
        self.colors = colors
        if hasattr(self, "_bar_divider") and not self._destroyed:
            try:
                self._bar_divider.configure(bg=colors.get("border", "#373e48"))
            except tk.TclError:
                pass
        for menu in (getattr(self, "_display_menu", None), getattr(self, "_light_menu", None)):
            if menu is not None:
                _paint_menu(menu, colors)
                for child in menu.winfo_children():
                    _paint_menu(child, colors)
        for tip in getattr(self, "_tooltips", ()):
            tip.colors = colors
        if getattr(self, "_scrub", None) is not None:
            self._scrub.apply_theme(colors)
        panel = getattr(self, "lighting_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.apply_theme(colors)
        sound = getattr(self, "sound", None)
        if sound is not None and hasattr(sound, "apply_theme"):
            try:
                sound.apply_theme(colors)
            except tk.TclError:
                pass
        outliner = getattr(self, "outliner", None)
        if outliner is not None and hasattr(outliner, "apply_theme"):
            try:
                outliner.apply_theme(colors)
            except tk.TclError:
                pass
        if hasattr(self, "exploded") and self.exploded.tree is not None:
            self.exploded.tree.apply_theme(colors)
        if hasattr(self, "large_texture") and self.large_texture.view is not None:
            self.large_texture.view.apply_theme(colors)
        if hasattr(self, "canvas") and not self._destroyed:
            self.canvas.configure(bg=colors["bg"])
            if self._gl is not None:
                from gl_viewer import _hex_rgb
                self._gl.background = _hex_rgb(colors["bg"])
            self.render()

    def _loop_poses(self, times=(0.0, 0.25, 0.5, 0.75)):
        """The joints' matrices at several moments of the clip, or None without one.

        A clip can move a model far from its bind pose (the dolphin's idle
        travels), so the camera has to fit the space the model actually moves
        through instead of the bind footprint.
        """
        if (not getattr(self.model, "vertex_skin", None) or self.animation is None
                or getattr(self.model, "skin", None) is None):
            return None
        duration = self._loop_seconds()
        if duration <= 0.0:
            return None
        return [self._pose_at(duration * fraction) for fraction in times]

    def _posed_extent(self):
        """The posed_extent.of the clip, None without one. It poses only the people it
        needs, so that is where a broken clip raises."""
        poses = self._loop_poses()
        return poses and posed_extent.of(self.model, poses, self.yaw, self.pitch)

    def whole_extent(self):
        """``extent`` of the whole, possibly posed, model. The model keeps it for
        the same clips seen the same way: posing a crowd takes seconds, and the
        loading thread has done it by now (first_picture)."""
        clips = self.animation
        if getattr(clips, "is_package", False):
            clips = clips.duration, clips.parts
        seen_as = clips, self.animation_timing, self.yaw, self.pitch, self.is_night()
        known = getattr(self.model, "known_extent", None)
        if known is not None and known[0] == seen_as and not self._sized_by_camera():
            self._outline = known[2]
            return known[1]
        try:
            posed = self._posed_extent()
        except Exception as exc:  # noqa: BLE001 - framed as it is in its file
            posed, self.problem = None, exc
        if posed:
            found, self._outline = posed
        else:
            points = (posed_extent.at_rest(self.model, self.yaw, self.pitch)
                      or effect_only.corners(self.model.effect_box))
            if self.animation is None:
                points += vertex_animation_117.flight_points(self.model)
            self._outline = framing.Outline(points, self.yaw, self.pitch)
            found = extent(self._outline.rim, self.yaw, self.pitch)
        # What has its size from the camera is not the same another time.
        if self._gl is None or not getattr(self.model, "unit_sized", False):
            self.model.known_extent = seen_as, found, self._outline
        return found

    def _sized_by_camera(self):
        """Whether the object is now drawn as large as its game does at the camera's
        distance (unit_scale); before there is a picture it has its modelled size."""
        return self._gl is not None and getattr(self.model, "_object_size", None) is not None

    def _fit_sized(self):
        """Frame an object that has its size from the camera, without drawing it. Twice,
        as the camera then stands elsewhere and the size follows it."""
        if self._sized_by_camera() and not self._has_interacted:
            for _time in range(2):
                self._fit(draw=False)

    def _fit(self, points=None, draw=True):
        """Frame ``points`` (default: the whole, possibly posed, model)."""
        whole = points is None
        lo, hi, max_px, max_py = (self.whole_extent() if whole
                                  else extent(points, self.yaw, self.pitch))
        self.radius = max(0.001, max(hi[i] - lo[i] for i in range(3)) * 0.5)
        radius = self._framed_radius = self.radius
        if whole:
            self.scene_center = [(lo[i] + hi[i]) * 0.5 for i in range(3)]
            self.scene_radius = self.radius
            self._projection_bounds = None
        else:
            self._outline = framing.Outline(points, self.yaw, self.pitch)
        self.center = list(self._outline.middle)
        self._aside = (0.0, 0.0)
        self.exploded.framed(whole)
        # Of the open model the same share of the picture, by its larger radius.
        grown = self.radius / radius
        self._projection_bounds = (max_px * grown, max_py * grown)
        self._fit_to_canvas(draw)

    def _fit_to_canvas(self, draw=True):
        max_px, max_py = self._projection_bounds
        width = self.canvas.winfo_width() if hasattr(self, "canvas") else 0
        height = self.canvas.winfo_height() if hasattr(self, "canvas") else 0
        if width > 100 and height > 100:
            up = FILLED * PICTURE_EDGE
            right, above, distance = self._outline.view(up * width / height, up)
            was_right, was_above = self._aside
            self.center = self._outline.moved(
                self.center, right - was_right, above - was_above)
            self._aside = right, above
            self._base_zoom = min(6.0, max(0.05, zoom_at(self._framed_radius, distance)))
            self._initial_fit_done = True
            self._last_fit_size = (width, height)
        else:
            self._base_zoom = min(
                2.4,
                max(0.95, 0.96 * self.radius
                    / max(max_px, max_py, self.radius * 0.45)))
            self._initial_fit_done = False
            self._last_fit_size = None
        self.zoom = self._base_zoom
        if draw:
            self.render()

    def framing_distance(self, radius):
        """How far the camera is from a model of *radius* that it frames."""
        return camera_distance(radius, self._base_zoom)

    def reset(self):
        self.yaw, self.pitch = getattr(self, "_default_yaw", 0.65), FIRST_PITCH
        self.pan = [0.0, 0.0]
        self._has_interacted = False
        self._fit()

    def _points_now(self, materials) -> list:
        """The corners of *materials* where they are drawn now: skinned parts
        stand where their bones put them, not at the package's middle."""
        skin = getattr(self.model, "vertex_skin", None)
        bones = getattr(self, "_bone_matrices", None)
        shares = getattr(self.model, "corner_grounds", None)
        offset = self.ground_offset if shares else 0.0
        apart = self.explosion
        points = []
        triangles = self.model.triangles
        for index, (corners, _tex, _material) in chain.from_iterable(
                enumerate(triangles[first:last], first) for material, first, last
                in model_triangles.between(self.model, 0, len(triangles)) if material in materials):
            first = index * 3
            away = (0.0, 0.0, 0.0)
            if apart:
                split = apart.split
                away = apart.offsets[split.story_at(split.piece_of[index], corners[0][1])]
            records = (shared_geometry.corner_skins(skin, first, first + 3)
                       if skin and bones else ())
            for corner, point in enumerate(corners):
                x, y, z = _skinned(point, records[corner] if corner < len(records) else None,
                                   bones)
                if offset:
                    y += offset * shares[first + corner]
                points.append((x + away[0], y + away[1], z + away[2]))
        return points

    def frame_selected(self) -> None:
        """Blender numpad '.': centre and fit the selected material."""
        material = self.selected_material
        points = self._points_now({material})
        if material is None or not points:
            self.reset()
            return
        self.pan = [0.0, 0.0]
        self._has_interacted = True
        self._fit(points)
        _diag("viewer", "framed selection", material=material,
              radius=round(self.radius, 3))

    def view_axis(self, yaw: float, pitch: float) -> None:
        """Snap the orbit to a fixed axis view, keeping zoom and framing."""
        self.yaw, self.pitch = yaw, pitch
        self._has_interacted = True
        self._render_token += 1
        self._hit_map = None
        self.render()

    def orbit_step(self, yaw_delta: float = 0.0, pitch_delta: float = 0.0) -> None:
        self.yaw += yaw_delta
        self.pitch = max(-PITCH_LIMIT, min(PITCH_LIMIT, self.pitch + pitch_delta))
        self._has_interacted = True
        self.render()

    def save_render(self, folder: str | Path | None = None) -> Path | None:
        """F12: save the current view as a PNG and return its path."""
        try:
            image = (speed_line.without(self, self._gl.capture) if self._gl is not None
                     else self._last_image)
        except Exception as exc:  # noqa: BLE001 - GL readback is best effort
            _diag_exception("viewer", exc, action="save render")
            image = None
        if image is None:
            self._flash_hint("Nothing rendered yet to save")
            return None
        folder = Path(folder) if folder else RENDER_FOLDER
        stem = Path(getattr(self.model, "source_path", "") or "render").stem
        path = folder / f"{stem}_{time.strftime('%Y%m%d_%H%M%S')}.png"
        try:
            folder.mkdir(parents=True, exist_ok=True)
            image.convert("RGB").save(path)
        except OSError as exc:
            _diag_exception("viewer", exc, action="save render", path=str(path))
            self._flash_hint(f"Could not save {path}: {exc}")
            return None
        _diag("viewer", "render saved", path=str(path),
              size=f"{image.width}x{image.height}")
        if self.on_saved is not None:
            self.on_saved(path)
        else:
            self._flash_hint(f"Saved {path}")
        return path

    def keep_hint(self, text):
        """*text* over the picture for as long as this view is open."""
        self.lasting_hint = text
        self.show_hint(text, 0)

    def show_hint(self, text, ms):
        """*text* over the picture, once the view has its size."""
        self.after(400, lambda: self._flash_hint(text, ms))

    def _flash_hint(self, text: str, ms: int = 5000) -> None:
        label = getattr(self, "_hint_label", None)
        if label is None or self._destroyed:
            return
        lasting = self.__dict__.get("lasting_hint", "")
        if lasting and text != lasting:
            text = f"{lasting}   ·   {text}"
        try:
            label.configure(text=text, wraplength=max(200, self.canvas.winfo_width() - 40))
            label.place(x=12, y=12)
        except tk.TclError:
            return
        job = getattr(self, "_flash_after", None)
        if job is not None:
            try:
                self.after_cancel(job)
            except tk.TclError:
                pass
            self._flash_after = None

        def restore():
            self._flash_after = None
            if self._destroyed:
                return
            try:
                if lasting:
                    label.configure(text=lasting)
                else:
                    label.place_forget()
            except tk.TclError:
                pass

        try:
            self._flash_after = self.after(ms, restore)
        except tk.TclError:
            self._flash_after = None

    def _numpad_key(self, key: str, ctrl: bool) -> bool:
        """Blender numpad camera keys; returns False for any other key."""
        digit = NUMPAD_KEYS.get(key)
        if digit is None:
            return False
        front = math.pi  # data is shown X-mirrored; yaw pi faces its front
        if digit == "1":
            self.view_axis(0.0 if ctrl else front, 0.0)
        elif digit == "3":
            self.view_axis(front + (-1 if ctrl else 1) * math.pi / 2, 0.0)
        elif digit == "7":
            self.view_axis(front, -math.pi / 2 if ctrl else math.pi / 2)
        elif digit == "5":
            self.perspective.set(not self.perspective.get())
            self._on_projection()
        elif digit in {"4", "6"}:
            self.orbit_step(yaw_delta=ORBIT_STEP if digit == "4" else -ORBIT_STEP)
        elif digit in {"8", "2"}:
            self.orbit_step(pitch_delta=ORBIT_STEP if digit == "2" else -ORBIT_STEP)
        elif digit == ".":
            self.frame_selected()
        return True

    def _change_zoom(self, factor, at=None):
        """Zoom by *factor*; *at* (canvas x, y) stays put on screen."""
        if self._destroyed:
            return "break"
        self._has_interacted = True
        old = self.zoom
        self.zoom = max(MIN_ZOOM, min(MAX_ZOOM, self.zoom * factor))
        if at is not None and self.zoom != old:
            self.pan = self._pan_toward(at, old)
        self._schedule_drag_render()
        if not self.wireframe.get():
            self._schedule_settle(120)
        return "break"

    def zoom_in(self):
        return self._change_zoom(1.12)

    def zoom_out(self):
        return self._change_zoom(0.89)

    def show_all_parts(self):
        exploded_focus.show_hidden(self.exploded)
        self.set_hidden(set())

    def hide_selected(self):
        if exploded_focus.hide_clicked(self.exploded):
            return
        if self.selected_material is not None:
            self.set_hidden(self.hidden_materials | {self.selected_material})
            self.select_material(None)

    def isolate_selected(self):
        """Show the selected part alone; a second time, all parts again."""
        if exploded_focus.show_alone(self.exploded):
            return
        if self.selected_material is not None:
            others = set(self.model.materials) - {self.selected_material}
            self.set_hidden(set() if others == self.hidden_materials else others)

    def _key(self, event):
        self._last_input = time.perf_counter()
        key = (getattr(event, "keysym", "") or "").lower()
        state = getattr(event, "state", 0)
        alt = bool(state & 0x20000)
        if self._numpad_key(key, ctrl=bool(state & 0x4)):
            return "break"
        if key == "escape":         # else it is the window's
            return "break" if self.exploded.go_back() else None
        if key == "f12":
            self.save_render()
        elif key == "n":
            self.show_outliner.set(not self.show_outliner.get())
            self._on_outliner()
        elif key == "space" and getattr(self, "_play_button", None) is not None:
            self._toggle_play()
        elif key in {"left", "right"} and getattr(self, "_timeline", None) is not None:
            self.step_frames(-1 if key == "left" else 1)
        elif key == "h" and alt:
            self.show_all_parts()
        elif key == "h":
            self.hide_selected()
        elif key in {"slash", "kp_divide"}:
            self.isolate_selected()
        elif key in {"prior", "next"} and state & 0x4:
            self.exploded.peel(1 if key == "next" else -1)
        elif key in {"prior", "next"}:
            exploded_focus.step(self.exploded, 1 if key == "prior" else -1)
        elif key in {"home", "f"}:
            self.reset()
        elif key in {"plus", "equal", "kp_add"}:
            self.zoom_in()
        elif key in {"minus", "kp_subtract"}:
            self.zoom_out()
        elif key == "e" and self.exploded.control is not None:
            self.show_exploded.set(not self.show_exploded.get())
            self.exploded.shown()
        elif key == "t" and self.show_exploded.get():
            self.exploded.turntable.switch()
        elif key == "c" and not state & 0x4 and self.slicing.frame is not None:
            self.show_slice.set(not self.show_slice.get())
            self.slicing.shown()
        elif key == "g":
            self.grid_look.set(self.ground_grid.switched())
            self._on_grid()
        elif key == "w":
            self.wireframe.set(not self.wireframe.get())
            self._on_wireframe()
        elif key == "r":
            cur = self.shading_mode.get() if hasattr(self, "shading_mode") else "material"
            self.set_shading_mode("rendered" if cur != "rendered" else "material")
        elif key == "o":
            if hasattr(self, "show_overlays"):
                self.show_overlays.set(not self.show_overlays.get())
                self.render()
        elif key == "l":
            if hasattr(self, "studio_world"):
                cur = self.studio_world.get()
                idx = (WORLD_NAMES.index(cur) + 1) % len(WORLD_NAMES) if cur in WORLD_NAMES else 0
                self.studio_world.set(WORLD_NAMES[idx])
                self._on_world()
        else:
            return None
        return "break"

    def set_shading_mode(self, mode):
        mode = "rendered" if mode == "rendered" else "material"
        if hasattr(self, "shading_mode"):
            self.shading_mode.set(mode)
            self.shading.mode = mode
            self.studio_world.set(self.shading.world)
            self._refresh_lighting()
        if not self._destroyed:
            self.render()

    def _on_world(self):
        """The world list (or its key) chose the shown world."""
        self.shading.choose_world(self.studio_world.get())
        self._refresh_lighting()
        self.render()
        self.tell_who_is_home()

    def tell_who_is_home(self):
        """At night: say why there are fewer people than by day (night_people)."""
        people = getattr(self.model, "people", None)
        note = people.note(self.day_share()) if people is not None else ""
        if note:
            self.show_hint(note, 5000)

    def _on_scene_world(self):
        """The Lighting panel switched between the game's light and a studio."""
        self.studio_world.set(self.shading.world)
        self.render()

    def _refresh_lighting(self):
        panel = getattr(self, "lighting_panel", None)
        if panel is not None and panel.winfo_exists():
            panel.refresh()

    def show_lighting(self):
        """Open Blender's shading controls, or bring them to the front."""
        panel = self.lighting_panel
        if panel is not None and panel.winfo_exists():
            panel.lift()
            panel.focus_set()
            return
        from studio_controls import LightingPanel
        self.lighting_panel = LightingPanel(self, self.shading, self.render,
                                            self._on_scene_world, self.colors)
        self.lighting_panel.geometry(
            f"+{self.canvas.winfo_rootx() + 12}+{self.canvas.winfo_rooty() + 12}")

    def _on_grid(self):
        """The View menu or its key chose what to see of the ground grid."""
        self.ground_grid.choose(self.grid_look.get(), self.show_plot.get())
        self.render()

    def _on_wireframe(self):
        if self.wireframe.get():
            self._render_token += 1
            self._hit_map = None
            self._render_fast()
        else:
            self.render()

    def _on_projection(self):
        self._render_token += 1
        self._hit_map = None
        self.render()

    def _on_configure(self, _event=None):
        size = (self.canvas.winfo_width(), self.canvas.winfo_height())
        if size != getattr(self, "_logged_size", None):
            self._logged_size = size
            _diag("viewer", "viewer resized", width=size[0], height=size[1],
                  gl_ready=getattr(self, "_gl", None) is not None,
                  has_model=getattr(self, "model", None) is not None,
                  level="WARN" if min(size) < 50 else "INFO")
        if (size[0] > 100 and size[1] > 100 and not self._has_interacted
                and (not self._initial_fit_done or size != self._last_fit_size)):
            if getattr(self, "_projection_bounds", None) is None:
                self._fit()
            else:
                self._fit_to_canvas()
            return
        self._render_fast()
        self._schedule_settle(120)

    def _on_expose(self, _event=None):
        """Draw the canvas again, or for the first time: its size may come
        before it is on the screen (<Configure>), and nothing is drawn then."""
        if not self._gl_failed:
            self._schedule_drag_render()

    def _press_again(self, event):
        """The second press of a double click."""
        self._press(event)
        self._pressed_twice = True

    def _press_more(self, event):
        """The third press of a quick series, and all after it: in an open
        exploded view each would close and open again what the second opened."""
        self._press(event)
        self._dragging = self.explosion is not None and bool(self.show_exploded.get())

    def _press(self, event):
        self._last_input = time.perf_counter()
        self._pressed_twice = False
        self.canvas.focus_set()
        if event.num == 1 and event.state & 0x1 and self.exploded.hand.grab(event.x, event.y):
            self.drag = None
            return
        if event.num == 1 and event.state & 0x1 and self._start_scene_drag(event.x, event.y):
            self.drag = None
            return
        self.drag = (event.x, event.y, event.num)
        self._press_at = (event.x, event.y)
        self._dragging = False

    CLICK_SLOP = 4  # pixels a click may move before it becomes an orbit/pan

    def _past_click_slop(self, x, y):
        origin = getattr(self, "_press_at", None)
        return (origin is None or abs(x - origin[0]) >= self.CLICK_SLOP
                or abs(y - origin[1]) >= self.CLICK_SLOP)

    # -- scene: Shift+drag moves an asset on the ground -----------------
    def ground_at(self, x, y):
        """``(x, z)`` on the ground (y = 0) under canvas point (*x*, *y*), or
        None (no GPU view, or the ray misses the ground)."""
        if self._gl is None:
            return None
        from gl_viewer import ground_point
        proj, view, _scale = self._gl._camera(self)
        width = max(1, self.canvas.winfo_width())
        height = max(1, self.canvas.winfo_height())
        return ground_point(proj, view, 2.0 * x / width - 1.0, 1.0 - 2.0 * y / height)

    def _scene_asset_at(self, x, y):
        """The scene asset whose part is under (*x*, *y*) and that part's
        materials, or (None, ())."""
        if self._gl is None or not getattr(self.model, "scene_assets", None):
            return None, ()
        material = self._gl.pick(self, x, y)
        if material is None:
            return None, ()
        from outliner_panel import scene_groups
        for asset, parts in scene_groups(self.model):
            materials = [m for _path, group in parts for m in group]
            if asset and material in materials:
                return asset, materials
        return None, ()

    def _start_scene_drag(self, x, y) -> bool:
        asset, materials = self._scene_asset_at(x, y)
        start = self.ground_at(x, y) if asset else None
        if start is None:
            return False
        points = self._points_now(set(materials))
        entries, copy = getattr(self.model, "scene_entries", None) or (), None
        if self._gl.picked_point is not None:
            x, _height, z = self._gl.picked_point
            copy = nearest_copy(entries, asset, x, z)
        if copy is not None and sum(entry.cfg == asset for entry in entries) > 1:
            points = [point for point in points
                      if nearest_copy(entries, asset, point[0], point[2]) == copy]
        if not points:
            return False
        xs, zs = [point[0] for point in points], [point[2] for point in points]
        self._scene_drag = {"asset": asset, "copy": copy, "start": start, "offset": (0.0, 0.0),
                            "box": (min(xs), max(xs), min(zs), max(zs))}
        _diag("viewer", "scene drag start", asset=asset, ground=start)
        self.render()
        return True

    def scene_drag_overlay(self) -> list:
        """[(rgb, segments)]: the dragged asset's ground rectangle where it would land."""
        drag = self._scene_drag
        if not drag:
            return []
        x0, x1, z0, z1 = drag["box"]
        dx, dz = drag["offset"]
        corners = [(x0 + dx, 0.05, z0 + dz), (x1 + dx, 0.05, z0 + dz),
                   (x1 + dx, 0.05, z1 + dz), (x0 + dx, 0.05, z1 + dz)]
        return [((1.0, 1.0, 1.0), [(corners[i], corners[(i + 1) % 4]) for i in range(4)])]

    def _drag_scene(self, x, y):
        point = self.ground_at(x, y)
        if point is not None:
            start = self._scene_drag["start"]
            self._scene_drag["offset"] = (point[0] - start[0], point[1] - start[1])
            self._schedule_drag_render()

    def _end_scene_drag(self):
        drag, self._scene_drag = self._scene_drag, None
        dx, dz = drag["offset"]
        _diag("viewer", "scene drag end", asset=drag["asset"], dx=round(dx, 3), dz=round(dz, 3))
        if (abs(dx) >= 0.25 or abs(dz) >= 0.25) and self.on_scene_move is not None:
            self.on_scene_move(drag["asset"], dx, dz, drag["copy"])
        else:
            self.render()

    def _drag(self, event):
        if self.exploded.hand.move(event.x, event.y):
            self._schedule_drag_render()
            return
        if self._scene_drag:
            self._drag_scene(event.x, event.y)
            return
        if not self.drag:
            return
        if not getattr(self, "_dragging", True):
            # A click whose hand moved a pixel or two turned the camera on
            # every motion event and then still selected on release.
            if not self._past_click_slop(event.x, event.y):
                return
            self._dragging = True
        x0, y0, button = self.drag
        dx, dy = event.x - x0, event.y - y0
        self._has_interacted = True
        if button == 1:
            self.yaw -= dx * 0.012
            self.pitch = max(-PITCH_LIMIT, min(PITCH_LIMIT, self.pitch + dy * 0.012))
        else:
            self.pan[0] += dx
            self.pan[1] += dy
        self.drag = (event.x, event.y, button)
        self._schedule_drag_render()
        if not self.wireframe.get():
            self._schedule_settle(120)

    def _release(self, event):
        if self.exploded.hand.let_go():
            self.exploded.moved_by_hand()
            return
        if self._scene_drag:
            self._end_scene_drag()
            return
        if self.drag and not getattr(self, "_dragging", False):
            if event.num == 1 and self.exploded.pressed_name(event):
                pass        # only now: a drag may begin on a name too
            elif event.num == 3:
                self._click(event.x, event.y)
                self._show_part_menu(event.x_root, event.y_root)
            elif self.slicing.clicked(event, getattr(self, "_pressed_twice", False)):
                pass
            elif not (getattr(self, "_pressed_twice", False)
                    and self.exploded.open_alone(event.x, event.y)):
                self._click(event.x, event.y)
        else:
            self._schedule_settle(40)
            if self.drag and self.drag[2] != 1 and self._out_of_view():
                self._flash_hint("Press F to bring the object back")
        self.drag = None

    def _out_of_view(self):
        """Whether the object was moved past the edge of the picture."""
        width, height = self.canvas.winfo_width(), self.canvas.winfo_height()
        reach = (0.5 * height / math.tan(math.radians(22.5)) * self.radius
                 / camera_distance(self.radius, self.zoom))
        return any(abs(moved) > size / 2 + reach
                   for moved, size in zip(self.pan, (width, height)))

    def _show_part_menu(self, x, y):
        """A right click that did not move: what can be done with the part."""
        from outliner_panel import row_name
        name = (row_name(self.model, self.selected_material)
                if self.selected_material is not None else "")
        if getattr(self, "_part_menu", None) is not None:
            self._part_menu.destroy()
        self._part_menu = viewer_menu.part_menu(
            self, name, lambda menu: _paint_menu(menu, self.colors))
        popup_menu.show(self._part_menu, x, y)

    def _wheel(self, event):
        self._last_input = time.perf_counter()
        if getattr(event, "num", None) == 4:
            factor = 1.12
        elif getattr(event, "num", None) == 5:
            factor = 0.89
        else:
            factor = 1.12 if event.delta > 0 else 0.89
        return self._change_zoom(factor, at=(event.x, event.y))

    def _pan_toward(self, at, old_zoom):
        """Pan that keeps the point under *at* in place across a zoom.

        Pan shifts the picture in screen pixels at the orbit centre's depth,
        where a metre spans 1 / distance (perspective) or zoom (orthographic)
        pixels up to a constant. With u the cursor's offset from the view
        centre, the point under it stays when pan' = u - (u - pan) * k' / k.
        """
        if bool(self.perspective.get()) if hasattr(self, "perspective") else True:
            ratio = camera_distance(self.radius, old_zoom) / camera_distance(self.radius, self.zoom)
        else:
            ratio = self.zoom / old_zoom
        offsets = (at[0] - self.canvas.winfo_width() * 0.5,
                   at[1] - self.canvas.winfo_height() * 0.5)
        return [u - (u - pan) * ratio for u, pan in zip(offsets, self.pan)]

    def _schedule_drag_render(self):
        if self._destroyed:
            return
        now, pace = time.perf_counter(), self._pace()
        if self._drag_after is not None:
            if self._anim_after is None:
                # A single picture came between and asks for the next one. Without an
                # animation no other will come: the turntable stood still after that.
                self._drag_asked = now
            return
        # At the pace of the animations: 16 ms here held turning at 60 frames a second.
        _raise_timer_resolution()
        self._drag_asked = now
        waits = pace.wait_ms(MIN_TICK_GAP_MS) if pace is not None else None
        if waits is None:
            waits = screen_pace.frame_ms() - (now - self.__dict__.get("_drawn_at", 0.0)) * 1000.0
        elif self._anim_after is not None:
            waits += 1          # the animation's picture comes first, and will do
        self._drag_after = self.after(max(MIN_TICK_GAP_MS, int(round(waits))),
                                      self._run_drag_render)

    def _run_drag_render(self):
        self._drag_after = None
        # A frame of an animation meanwhile has shown it already.
        if not self._destroyed and self.__dict__.get("_drawn_at", 0.0) <= self._drag_asked:
            self._moving_picture(self._render_fast)

    def _schedule_settle(self, delay_ms=100):
        if (self._destroyed or self.wireframe.get() or self._gl is not None
                or not self.canvas.winfo_ismapped()):
            return
        if self._settle_after is not None:
            try:
                self.after_cancel(self._settle_after)
            except tk.TclError:
                pass
        self._settle_after = self.after(delay_ms, self._start_zbuf_render)

    def _sampler(self, material, size=1024):
        cached = self._tex_samplers.get((material, size))
        if cached is not None:
            return cached
        image = self._textures.get(material)
        if image is None:
            return None
        try:
            rgba = _small_copy(image, size) or image.convert("RGBA")
            w, h = rgba.size
            u0, v0, u1, v1 = 0.0, 0.0, 1.0, 1.0
            bounds = self._uv_bounds.get(material)
            if bounds and 0.0 <= bounds[0] < bounds[1] <= 1.0 \
                    and 0.0 <= bounds[2] < bounds[3] <= 1.0 \
                    and bounds[1] - bounds[0] < 0.95 and bounds[3] - bounds[2] < 0.95:
                pad = 0.01
                u0 = max(0.0, bounds[0] - pad)
                u1 = min(1.0, bounds[1] + pad)
                v0 = max(0.0, bounds[2] - pad)
                v1 = min(1.0, bounds[3] + pad)
                left = max(0, int(u0 * w))
                right = min(w, max(left + 1, int(math.ceil(u1 * w))))
                top = max(0, int(v0 * h))
                bottom = min(h, max(top + 1, int(math.ceil(v1 * h))))
                rgba = rgba.crop((left, top, right, bottom))
                u0, u1 = left / float(w), right / float(w)
                v0, v1 = top / float(h), bottom / float(h)
            if max(rgba.size) > size:
                scale = size / float(max(rgba.size))
                rgba = rgba.resize((max(1, int(round(rgba.width * scale))),
                                    max(1, int(round(rgba.height * scale)))),
                                   Image.Resampling.LANCZOS)
            sampler = (rgba.width, rgba.height, rgba.tobytes(), u0, v0, u1, v1)
            self._tex_samplers[(material, size)] = sampler
            return sampler
        except Exception as exc:  # noqa: BLE001
            if material not in self._sampler_errors:
                self._sampler_errors.add(material)
                _diag_exception(
                    "viewer", exc,
                    trace_id=getattr(self.model, "preview_trace_id", ""),
                    material=material, stage="prepare texture sampler")
            return None

    def _is_water(self, material):
        names = getattr(self.model, "material_names", None) or {}
        return "water" in (names.get(material) or "").lower()

    def _factor_rgb(self, material):
        factor = (getattr(self.model, "material_factors", None) or {}).get(material)
        if not factor:
            return _PALETTE[material % len(_PALETTE)]
        a = factor[3]
        rgb = material_colour.as_written(shader_sources.current_game(), factor[:3])
        bg = (11, 15, 20)
        return tuple(int(255 * c * a + bc * (1.0 - a)) for c, bc in zip(rgb, bg))

    def _color(self, material, uvs, size=512):
        """The mean colour of a triangle, from a texture of at most *size* pixels a side."""
        if self._is_water(material):
            return self._factor_rgb(material)
        sampler = self._sampler(material, size)
        if sampler is not None and uvs:
            w, h, buf, u0, v0, u1, v1 = sampler
            a, b, c = uvs
            points = (a, b, c,
                      ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0),
                      ((b[0] + c[0]) / 2.0, (b[1] + c[1]) / 2.0),
                      ((c[0] + a[0]) / 2.0, (c[1] + a[1]) / 2.0),
                      ((a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0))
            inside = 0
            opaque = 0
            total = [0, 0, 0]
            for uv in points:
                fu = (uv[0] - u0) / max(1e-6, u1 - u0)
                fv = (uv[1] - v0) / max(1e-6, v1 - v0)
                if not (0.0 <= fu <= 1.0 and 0.0 <= fv <= 1.0):
                    continue
                inside += 1
                u = min(w - 1, int(fu * w))
                v = min(h - 1, int(fv * h))
                idx = (v * w + u) * 4
                if buf[idx + 3] < 64:
                    continue
                total[0] += buf[idx]
                total[1] += buf[idx + 1]
                total[2] += buf[idx + 2]
                opaque += 1
            if inside:
                if not opaque:
                    return None
                return self._tint(material, (total[0] // opaque, total[1] // opaque, total[2] // opaque))
        if sampler is not None:
            w, h, buf, _u0, _v0, _u1, _v1 = sampler
            idx = ((h // 2) * w + (w // 2)) * 4
            return self._tint(material, (buf[idx], buf[idx + 1], buf[idx + 2]))
        return self._factor_rgb(material)

    def _tint(self, material, rgb):
        factor = (getattr(self.model, "material_factors", None) or {}).get(material)
        if not factor:
            return rgb
        # This renderer multiplies picture colours, not light.
        shown = material_colour.as_written(shader_sources.current_game(), factor[:3])
        return tuple(int(c * f) for c, f in zip(rgb, shown))

    def render(self):
        if self._destroyed:
            return
        self._render_fast()
        if self._gl is None and not self.wireframe.get():
            self._schedule_settle(20)

    def _render_gpu_frame(self):
        started = self._drawn_at = time.perf_counter()
        shading = self.shading_mode.get() if hasattr(self, "shading_mode") else "material"
        world = self.studio_world.get().lower() if hasattr(self, "studio_world") else DEFAULT_WORLD
        overlays = bool(self.show_overlays.get()) if hasattr(self, "show_overlays") else False
        post = bool(self.post_fx.get()) if hasattr(self, "post_fx") else None
        if self._gl is not None:
            self._gl.game_lighting = self.lighting_now()
            self._gl.show_back_faces = bool(self.back_faces.get()) if hasattr(self, "back_faces") else True
            self._gl.edge_smoothing = (bool(self.edge_smoothing.get())
                                       if hasattr(self, "edge_smoothing") else True)
            self._gl.bone_lines = (self.bone_segments()
                                   if getattr(self, "show_bones", None) is not None
                                   and self.show_bones.get() else None)
            self._gl.face_orientation = bool(self.face_orientation.get()) if hasattr(self, "face_orientation") else False
            self._gl.marker_lines = self.ifo_overlay()
        self.exploded.before_frame()
        self.slicing.before_frame()
        if self._gl is not None:
            (self._gl.guide_lines, self._gl.name_lines,
             self._gl.cut_lines, self._gl.frame_lines) = self.exploded.lines()
            self._gl.name_tags = self.exploded.name_tags()
            if self.speed_line.on:
                self._gl.name_tags += self.speed_line.tags(self._gl.gl.client_size()[0])
            self._gl.slice, self._gl.slice_lines = self.slicing.shape(), self.slicing.outline()
            self._gl.scan = self.exploded.shows.scan
            self._gl.hover_lines = self.exploded.hover.lines()
            self._gl.chosen_pieces = self.exploded.chosen_pieces()
            self._gl.chosen_materials = self.exploded.chosen_materials()
            self._gl.ground = ground_grid.of(self)
        night = self.is_night()
        night_changed = night != getattr(self, "_posed_night", False) or day_fade.busy()
        self._posed_night = night
        pose_key = self._pose_key(getattr(self, "_anim_time", 0.0))
        if (self._gl is not None and self.animation is not None
                and (getattr(self.model, "dynamic_motion", False)
                     or getattr(self.model, "unit_sized", False) or night_changed)
                and getattr(self.model, "skin", None) is not None
                and (night_changed or not self._posed_for(pose_key))):
            # _apply_pose already posed this exact frame (same clock, night,
            # camera and light): sampling the package rig again and
            # re-uploading the bone texture doubled every animation frame.
            try:
                self._show_pose(getattr(self, "_anim_time", 0.0))
                self._posed_key = pose_key
            except Exception as exc:  # noqa: BLE001 - keep last good bones
                _diag_exception("viewer", exc,
                                trace_id=getattr(self.model, "preview_trace_id", ""),
                                path=getattr(self.model, "source_path", ""),
                                stage="motion context pose")
        self._turn_ropes()
        self._gl.render(
            self, wireframe=self.wireframe.get(),
            rendered=(shading == "rendered"),
            world=world, overlays=overlays, post=post,
            scene_lights=self.shading.scene_lights[shading], settings=self.shading.settings)
        if ((getattr(self._gl, "lamp_shadows_behind", False) or day_fade.busy()
             or getattr(self._gl, "sun_shadow_glides", False)) and not self.play.get()):
            self._schedule_drag_render()    # the moved pose's last shadows, or a fade
        self.exploded.after_frame()
        self.slicing.after_frame()
        pace = self._pace()             # what it waited for its moment is no work
        elapsed_ms = (time.perf_counter() - started - (pace.held if pace else 0.0)) * 1000
        stats = self._gpu_stats
        stats["frames"] = stats.get("frames", 0) + 1
        stats["frame_ms_total"] = stats.get("frame_ms_total", 0.0) + elapsed_ms
        stats["last_frame_ms"] = elapsed_ms
        self.speed_line.picture()
        if stats["frames"] % 120 == 0:
            total = max(0.001, stats["frame_ms_total"])
            _diag("viewer", "GPU render sample",
                  trace_id=getattr(self.model, "preview_trace_id", ""),
                  path=getattr(self.model, "source_path", ""),
                  frames=stats["frames"],
                  avg_frame_ms=round(total / stats["frames"], 3),
                  avg_fps=round(stats["frames"] * 1000 / total, 1))

    def _on_speed_line(self):
        self.speed_line.switch(bool(self.show_speed.get()))
        self.render()

    def on_trace_frames(self):
        """Watch the frames for slow code (frame_trace), or stop and write the report."""
        if self.trace_frames.get():
            self.frame_trace.start(self._gl)
            self._flash_hint("Watching every frame. Switch it off again for the report")
        elif self.frame_trace.on:
            path = self.frame_trace.save(debug_tools._log_dir() if debug_tools else ".")
            self._flash_hint(f"{self.frame_trace.summary()}. Report: {path}")

    def find_bottleneck(self):
        """Try for half a minute what holds the pictures up, and show the report."""
        import bottleneck
        if self._gl is None or self.frame_trace.on or (
                self.__dict__.get("_finder") is not None and self._finder.on):
            return
        import report_dialog

        def done(report, path):
            report_dialog.show_report(self.winfo_toplevel(), "What slows it down", report,
                                      [path], colors=self.colors, verdict=False)
        self._finder = bottleneck.Finder(
            self, debug_tools._log_dir() if debug_tools else ".", done)
        self._finder.start()

    def _render_fast(self):
        if self._destroyed:
            return
        if self._gl is not None:
            trace = self.__dict__.get("frame_trace")
            if trace is not None and trace.on:
                trace.frame(self._render_gpu_frame)
            else:
                self._render_gpu_frame()
            return
        if getattr(self, "_gl_starting", False):
            # update_idletasks() below runs queued redraws, which land here
            # again: each built (and leaked) another renderer and re-uploaded
            # the model (hippodrome: 3 setups, 6.8 s + 14.4 s).
            return
        if not self._gl_failed and self.canvas.winfo_ismapped():
            renderer = surface = None
            gpu_started = time.perf_counter()
            self._gl_starting = True
            try:
                surface = gl_surface.over(self.canvas)
                try:
                    self.info_label.configure(
                        text="preparing OpenGL…")
                    self.update_idletasks()
                except tk.TclError:
                    pass
                import gl_viewer
                from gl_viewer import GLMeshRenderer, _hex_rgb
                renderer = GLMeshRenderer(surface)
                engine_aniso = getattr(gl_viewer, "engine_max_anisotropy", None)
                if callable(engine_aniso):
                    renderer.max_anisotropy = engine_aniso(self)
                renderer.upload(self.model)
                if getattr(self.model, "skin", None) is not None:
                    # Skinned vertices are in mesh space; the rest pose of the
                    # skeleton places them (identity for rdm4's own output).
                    try:
                        renderer.set_bones(self.model.skin.sample(None, 0.0))
                    except Exception as exc:  # noqa: BLE001 - keep identity bones
                        _diag_exception("viewer", exc,
                                        trace_id=getattr(self.model, "preview_trace_id", ""),
                                        path=getattr(self.model, "source_path", ""),
                                        stage="rest pose bones")
                renderer.set_textures(self._textures)
                renderer.set_material_maps(
                    self._material_maps, self._material_surfaces)
                renderer.background = _hex_rgb(self.colors["bg"])
                renderer.gl.v_sync(self.v_synced)
                frame_started = time.perf_counter()
                self._gl = renderer
                self._fit_sized()
                # As every other frame: else it flashes in the default look.
                self._render_gpu_frame()
                first_frame_ms = (time.perf_counter() - frame_started) * 1000
                joints = len(getattr(self.model, "skin", None) or ())
                limit = getattr(renderer, "_max_bones", 0)
                if joints and limit and joints > limit and self.animation is not None:
                    # Joints past the palette would read identity: a torn mesh.
                    _diag("viewer", "animation off: rig exceeds the GPU bone palette",
                          path=getattr(self.model, "source_path", ""),
                          joints=joints, gpu_limit=limit)
                    self.animation = None
                self._anim_start = time.perf_counter() - self._anim_time / self._speed()
                self._schedule_anim()
                setup_ms = (time.perf_counter() - gpu_started) * 1000
                self._gpu_stats = {
                    "backend": "OpenGL",
                    "driver": dict(renderer.driver_info),
                    "setup_ms": setup_ms,
                    "frames": 1,
                    "frame_ms_total": first_frame_ms,
                    "last_frame_ms": first_frame_ms,
                }
                try:
                    self.info_label.configure(text="OpenGL")
                except tk.TclError:
                    pass
                self._render_token += 1
                self._hit_map = None
                if self._settle_after is not None:
                    try:
                        self.after_cancel(self._settle_after)
                    except tk.TclError:
                        pass
                    self._settle_after = None
                while True:
                    try:
                        self._zbuf_queue.get_nowait()
                    except queue.Empty:
                        break
                _diag("viewer", "GPU renderer enabled",
                      trace_id=getattr(self.model, "preview_trace_id", ""),
                      path=getattr(self.model, "source_path", ""),
                      triangles=len(self.model.triangles),
                      materials=len(self.model.materials),
                      textured_material_bindings=len(self._textures),
                      driver=renderer.driver_info,
                      setup_ms=round(setup_ms, 1),
                      first_frame_ms=round(first_frame_ms, 1))
                return
            except Exception as exc:  # noqa: BLE001
                self._gl = None
                if renderer is not None:
                    try:
                        renderer.destroy()
                    except Exception:  # noqa: BLE001
                        pass
                gl_surface.remove(surface)      # the canvas draws the model itself
                self._gl_failed = True
                self._show_gl_problem(exc)
                self._gpu_stats = {
                    "backend": "Tk fallback",
                    "error": f"{type(exc).__name__}: {exc}",
                }
                try:
                    self.info_label.configure(
                        text=(f"{len(self.model.triangles):,} tris · "
                              f"{len(self.model.materials)} materials · Tk fallback"))
                except tk.TclError:
                    pass
                _diag_exception("viewer", exc, trace_id=getattr(self.model, "preview_trace_id", ""),
                                path=getattr(self.model, "source_path", ""),
                                stage="GPU renderer initialization")
            finally:
                self._gl_starting = False
        if not self.canvas.winfo_ismapped():
            return
        self._render_token += 1
        self._hit_map = None
        self.canvas.delete("mesh")
        width = max(2, self.canvas.winfo_width())
        height = max(2, self.canvas.winfo_height())
        self.screen_tris = []
        drawn = []
        perspective = bool(self.perspective.get()) if hasattr(self, "perspective") else True
        distance = camera_distance(self.radius, self.zoom)
        focal = 0.5 * height / math.tan(math.radians(22.5))
        scale = min(width, height) / (self.radius * 2.6) * self.zoom
        cx0 = width * 0.5 + self.pan[0]
        cy0 = height * 0.5 + self.pan[1]
        cy, sy = math.cos(self.yaw), math.sin(self.yaw)
        cp, sp = math.cos(self.pitch), math.sin(self.pitch)
        ox, oy, oz = self.center
        lx, ly, lz = 0.45, 0.65, 0.61
        wire = self.wireframe.get()
        wire_color = self.colors["soft"]
        sel_mat = self.selected_material
        sel_outline = self.colors["accent"]

        tris = self.model.triangles
        # Decimate only during vector canvas pass when meshes are huge so dragging stays 60fps.
        step = max(1, len(tris) // 8000) if len(tris) > 10000 else 1
        for points, uv, material in tris[::step]:
            cam = []
            for p in points:
                x, y, z = p[0] - ox, p[1] - oy, p[2] - oz
                x, z = x * cy - z * sy, x * sy + z * cy
                y, z = y * cp - z * sp, y * sp + z * cp
                cam.append((x, y, z))
            p0, p1, p2 = cam
            if perspective:
                denominators = [distance - p[2] for p in cam]
                if min(denominators) <= 0.02:
                    continue
                sx0 = cx0 + p0[0] * focal / denominators[0]
                sy0_p = cy0 - p0[1] * focal / denominators[0]
                sx1 = cx0 + p1[0] * focal / denominators[1]
                sy1_p = cy0 - p1[1] * focal / denominators[1]
                sx2 = cx0 + p2[0] * focal / denominators[2]
                sy2_p = cy0 - p2[1] * focal / denominators[2]
            else:
                sx0, sy0_p = cx0 + p0[0] * scale, cy0 - p0[1] * scale
                sx1, sy1_p = cx0 + p1[0] * scale, cy0 - p1[1] * scale
                sx2, sy2_p = cx0 + p2[0] * scale, cy0 - p2[1] * scale
            area = (sx1 - sx0) * (sy2_p - sy0_p) - (sx2 - sx0) * (sy1_p - sy0_p)
            if not wire and area >= -0.4:
                continue
            if wire and abs(area) <= 0.4:
                continue

            ax, ay, az = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
            bx, by, bz = p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]
            nx, ny, nz = ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx
            nlen = math.sqrt(nx * nx + ny * ny + nz * nz)
            ndotl = abs((nx * lx + ny * ly + nz * lz) / nlen) if nlen > 1e-8 else 0.5
            depth = (p0[2] + p1[2] + p2[2]) / 3.0
            depth_cue = max(0.0, min(1.0, 0.5 + depth / (self.radius * 3.0 + 0.001)))
            shade = 0.40 + 0.45 * ndotl + 0.15 * depth_cue

            rgb = self._color(material, uv)
            if rgb is None:
                continue
            color = "#%02x%02x%02x" % tuple(max(0, min(255, int(c * shade))) for c in rgb)
            coords = (sx0, sy0_p, sx1, sy1_p, sx2, sy2_p)
            drawn.append((depth, coords, color, material))

        drawn.sort(key=lambda item: item[0])
        for depth, coords, color, material in drawn:
            if wire:
                outline = sel_outline if sel_mat == material else wire_color
                self.canvas.create_polygon(*coords, fill="", outline=outline, tags="mesh")
            else:
                outline = sel_outline if sel_mat == material else ""
                self.canvas.create_polygon(*coords, fill=color, outline=outline, tags="mesh")
            self.screen_tris.append((coords, material, depth))

    def _start_zbuf_render(self):
        self._settle_after = None
        if self._destroyed or self.wireframe.get() or self._gl is not None:
            return
        cw = self.canvas.winfo_width()
        ch = self.canvas.winfo_height()
        if cw < 20 or ch < 20:
            return
        self._render_token += 1
        token = self._render_token
        # Supersample the settled image (1.5x, capped at 2400px) then downscale.
        # Live dragging still uses the fast polygon preview.
        max_dim = 2400
        target_w = max(cw, min(max_dim, int(round(cw * 1.5))))
        target_h = max(ch, min(max_dim, int(round(ch * (target_w / max(1, cw))))))
        shrink = min(1.0, max_dim / float(max(target_w, target_h)))
        rw = max(200, int(round(target_w * shrink)))
        rh = max(200, int(round(target_h * shrink)))

        params = (
            token, rw, rh, cw, ch,
            self.yaw, self.pitch, self.zoom,
            self.pan[0] * (rw / cw), self.pan[1] * (rh / ch),
            self.center, self.radius,
            _hex_to_rgb(self.colors.get("bg", BG)),
            self.selected_material,
            _hex_to_rgb(self.colors.get("accent", ACCENT)),
        )
        samplers = {mat: self._sampler(mat, size=2048) for mat in self.model.materials}

        if debug_tools is not None:
            debug_tools.log("orbit", "render scheduled",
                            trace_id=getattr(self.model, "preview_trace_id", ""),
                            tris=len(self.model.triangles),
                            raster=f"{rw}x{rh}", canvas=f"{cw}x{ch}",
                            materials=len(samplers))

        def work():
            started = time.perf_counter()
            try:
                result = self._rasterize_zbuf(params, samplers)
            except Exception as exc:  # noqa: BLE001
                if debug_tools is not None:
                    import traceback
                    debug_tools.log("orbit", "render exception",
                                    trace_id=getattr(self.model, "preview_trace_id", ""),
                                    error=f"{type(exc).__name__}: {exc}",
                                    trace=traceback.format_exc()[-1200:])
                return
            if debug_tools is not None:
                debug_tools.log("orbit", "render complete",
                                trace_id=getattr(self.model, "preview_trace_id", ""),
                                raster=f"{rw}x{rh}", tris=len(self.model.triangles),
                                ms=round((time.perf_counter() - started) * 1000, 1))
            if result is None or self._destroyed:
                return
            img, hit_map = result
            if not self._destroyed and token == self._render_token:
                self._zbuf_queue.put((token, img, hit_map, rw, rh, cw, ch))

        threading.Thread(target=work, daemon=True).start()

    def _poll_zbuf(self):
        if self._destroyed:
            return
        if self._gl is not None:
            while True:
                try:
                    self._zbuf_queue.get_nowait()
                except queue.Empty:
                    break
            self._poll_after = None
            return
        latest = None
        try:
            while True:
                latest = self._zbuf_queue.get_nowait()
        except queue.Empty:
            pass
        if latest is not None:
            self._apply_zbuf(*latest)
        try:
            self._poll_after = self.after(25, self._poll_zbuf)
        except tk.TclError:
            self._poll_after = None

    def _rasterize_zbuf(self, params, samplers):
        (token, W, H, _cw, _ch, yaw, pitch, zoom, panx, pany,
         cen, rad, bg_rgb, sel_mat, sel_rgb) = params
        cy, sy = math.cos(yaw), math.sin(yaw)
        cp, sp = math.cos(pitch), math.sin(pitch)
        sc = min(W, H) / (rad * 2.6) * zoom
        cx0 = W * 0.5 + panx
        cy0 = H * 0.5 + pany
        ox, oy, oz = cen
        lx, ly, lz = 0.45, 0.65, 0.61
        total = W * H
        zbuf = [-1e9] * total
        hit = [-1] * total
        fbuf = bytearray(bg_rgb * total)
        material_alpha = getattr(self.model, "material_alpha", {}) or {}
        material_cutoffs = getattr(self.model, "material_alpha_cutoffs", {}) or {}

        for idx_tri, (points, uv, mat) in enumerate(self.model.triangles):
            if idx_tri & 255 == 0 and token != self._render_token:
                return None
            p0x, p0y, p0z = points[0][0] - ox, points[0][1] - oy, points[0][2] - oz
            p1x, p1y, p1z = points[1][0] - ox, points[1][1] - oy, points[1][2] - oz
            p2x, p2y, p2z = points[2][0] - ox, points[2][1] - oy, points[2][2] - oz
            p0x, p0z = p0x * cy - p0z * sy, p0x * sy + p0z * cy
            p0y, p0z = p0y * cp - p0z * sp, p0y * sp + p0z * cp
            p1x, p1z = p1x * cy - p1z * sy, p1x * sy + p1z * cy
            p1y, p1z = p1y * cp - p1z * sp, p1y * sp + p1z * cp
            p2x, p2z = p2x * cy - p2z * sy, p2x * sy + p2z * cy
            p2y, p2z = p2y * cp - p2z * sp, p2y * sp + p2z * cp

            sx0, sy0 = cx0 + p0x * sc, cy0 - p0y * sc
            sx1, sy1 = cx0 + p1x * sc, cy0 - p1y * sc
            sx2, sy2 = cx0 + p2x * sc, cy0 - p2y * sc
            area = (sx1 - sx0) * (sy2 - sy0) - (sx2 - sx0) * (sy1 - sy0)
            if abs(area) <= 0.25:
                continue
            inv = 1.0 / area

            x0 = max(0, int(min(sx0, sx1, sx2)))
            x1 = min(W - 1, int(max(sx0, sx1, sx2)))
            y0 = max(0, int(min(sy0, sy1, sy2)))
            y1 = min(H - 1, int(max(sy0, sy1, sy2)))
            if x1 < x0 or y1 < y0:
                continue

            ax, ay, az = p1x - p0x, p1y - p0y, p1z - p0z
            bx, by, bz = p2x - p0x, p2y - p0y, p2z - p0z
            nx, ny, nz = ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx
            nl = math.sqrt(nx * nx + ny * ny + nz * nz)
            nd = abs((nx * lx + ny * ly + nz * lz) / nl) if nl > 1e-8 else 0.5
            sh = min(1.08, 0.64 + 0.44 * nd)

            ts = samplers.get(mat)
            has_tex = bool(uv and ts) and not self._is_water(mat)
            if has_tex:
                u0, v0 = uv[0][0], uv[0][1]
                u1, v1 = uv[1][0], uv[1][1]
                u2, v2 = uv[2][0], uv[2][1]
                tw, th, tbuf, tu0, tv0, tu1, tv1 = ts
            else:
                base_r, base_g, base_b = self._factor_rgb(mat)
                fr = min(255, int(base_r * sh))
                fg = min(255, int(base_g * sh))
                fb = min(255, int(base_b * sh))

            dw0_dx = (sy1 - sy2) * inv
            dw0_dy = (sx2 - sx1) * inv
            dw1_dx = (sy2 - sy0) * inv
            dw1_dy = (sx0 - sx2) * inv
            px0 = x0 + 0.5
            py0 = y0 + 0.5
            w0_row = ((sx1 - px0) * (sy2 - py0) - (sx2 - px0) * (sy1 - py0)) * inv
            w1_row = ((sx2 - px0) * (sy0 - py0) - (sx0 - px0) * (sy2 - py0)) * inv
            selected = sel_mat is not None and mat == sel_mat

            for y in range(y0, y1 + 1):
                w0 = w0_row
                w1 = w1_row
                row = y * W
                for x in range(x0, x1 + 1):
                    if w0 >= 0.0 and w1 >= 0.0:
                        w2 = 1.0 - w0 - w1
                        if w2 >= 0.0:
                            z = w0 * p0z + w1 * p1z + w2 * p2z
                            idx = row + x
                            if z > zbuf[idx]:
                                if has_tex:
                                    fu = (((w0 * u0 + w1 * u1 + w2 * u2) - tu0)
                                          / max(1e-6, tu1 - tu0)) * tw - 0.5
                                    fv = (((w0 * v0 + w1 * v1 + w2 * v2) - tv0)
                                          / max(1e-6, tv1 - tv0)) * th - 0.5
                                    xa = math.floor(fu)
                                    ya = math.floor(fv)
                                    fx = fu - xa
                                    fy = fv - ya
                                    xb = (xa + 1) % tw
                                    yb = (ya + 1) % th
                                    xa %= tw
                                    ya %= th
                                    ia = (ya * tw + xa) * 4
                                    ib = (ya * tw + xb) * 4
                                    ic = (yb * tw + xa) * 4
                                    id_ = (yb * tw + xb) * 4
                                    wa = (1 - fx) * (1 - fy)
                                    wb = fx * (1 - fy)
                                    wc = (1 - fx) * fy
                                    wd = fx * fy
                                    alpha = (tbuf[ia + 3] * wa + tbuf[ib + 3] * wb +
                                             tbuf[ic + 3] * wc + tbuf[id_ + 3] * wd)
                                    alpha_mode = material_alpha.get(mat, "OPAQUE")
                                    alpha_visible = (
                                        alpha >= material_cutoffs.get(mat, 0.5) * 255
                                        if alpha_mode == "MASK"
                                        else alpha >= 64 if alpha_mode == "BLEND" else True)
                                    if alpha_visible:
                                        zbuf[idx] = z
                                        hit[idx] = mat
                                        fi = idx * 3
                                        r = min(255, int((tbuf[ia] * wa + tbuf[ib] * wb +
                                                          tbuf[ic] * wc + tbuf[id_] * wd) * sh))
                                        g = min(255, int((tbuf[ia + 1] * wa + tbuf[ib + 1] * wb +
                                                          tbuf[ic + 1] * wc + tbuf[id_ + 1] * wd) * sh))
                                        b = min(255, int((tbuf[ia + 2] * wa + tbuf[ib + 2] * wb +
                                                          tbuf[ic + 2] * wc + tbuf[id_ + 2] * wd) * sh))
                                        if selected:
                                            r = (r + sel_rgb[0]) >> 1
                                            g = (g + sel_rgb[1]) >> 1
                                            b = (b + sel_rgb[2]) >> 1
                                        fbuf[fi] = r
                                        fbuf[fi + 1] = g
                                        fbuf[fi + 2] = b
                                else:
                                    zbuf[idx] = z
                                    hit[idx] = mat
                                    fi = idx * 3
                                    if selected:
                                        fbuf[fi] = (fr + sel_rgb[0]) >> 1
                                        fbuf[fi + 1] = (fg + sel_rgb[1]) >> 1
                                        fbuf[fi + 2] = (fb + sel_rgb[2]) >> 1
                                    else:
                                        fbuf[fi] = fr
                                        fbuf[fi + 1] = fg
                                        fbuf[fi + 2] = fb
                    w0 += dw0_dx
                    w1 += dw1_dx
                w0_row += dw0_dy
                w1_row += dw1_dy

        if token != self._render_token:
            return None
        return Image.frombytes("RGB", (W, H), bytes(fbuf)), hit

    def _apply_zbuf(self, token, img, hit_map, rw, rh, cw, ch):
        if self._destroyed or token != self._render_token or self.wireframe.get():
            return
        cur_w = max(2, self.canvas.winfo_width())
        cur_h = max(2, self.canvas.winfo_height())
        if (rw, rh) != (cur_w, cur_h):
            img = img.resize((cur_w, cur_h), Image.Resampling.LANCZOS)
        self._photo = ImageTk.PhotoImage(img)
        self._last_image = img
        self._hit_map = (rw, rh, cur_w, cur_h, hit_map)
        self.canvas.delete("mesh")
        self.canvas.create_image(0, 0, anchor="nw", image=self._photo, tags="mesh")
        self.canvas.tag_raise("gl_problem")     # the reason for the simple drawing

    # -- outliner ------------------------------------------------------
    def _on_outliner(self):
        if self.show_outliner.get():
            if self.outliner is None:
                from outliner_panel import OutlinerPanel
                self.outliner = OutlinerPanel(self, self, colors=self.colors)
            self.columnconfigure(1, weight=0, minsize=0)
            self.outliner.grid(row=0, column=1, rowspan=4, sticky="nsew")
            self.outliner.sync_selection()
        elif self.outliner is not None:
            self.outliner.grid_remove()
            self.columnconfigure(1, minsize=0)
        _diag("viewer", "outliner toggled", shown=bool(self.show_outliner.get()))

    def _on_face_orientation(self):
        _diag("viewer", "face orientation toggled", shown=bool(self.face_orientation.get()))
        self.render()

    def set_hidden(self, hidden):
        self.hidden_materials = set(hidden)
        if self.selected_material in self.hidden_materials:
            self.selected_material = None
        _diag("viewer", "outliner visibility", hidden=len(self.hidden_materials),
                    total=len(getattr(self.model, "materials", ()) or ()))
        if self.outliner is not None:
            self.outliner.hidden_changed()
            self.outliner.sync_selection()
        self.render()

    def select_material(self, material):
        self.selected_material = material
        self.selected_ifo = None  # one selection at a time, as in Blender
        if self.outliner is not None:
            self.outliner.sync_selection()
        self.render()
        if material is not None and self.on_select:
            self.on_select(material)
        elif material is None and getattr(self, "on_deselect", None) is not None:
            self.on_deselect()

    def _click(self, x, y):
        if self._gl is not None:
            material = self._gl.pick(self, x, y)
            if material is not None:
                self.select_material(self.exploded.clicked(material))
            else:                               # a click beside the asset
                self.exploded.clicked(None)
                if self.selected_material is not None:
                    self.select_material(None)
            return
        if self._hit_map is not None:
            rw, rh, cw, ch, hit = self._hit_map
            rx = max(0, min(rw - 1, int(x * rw / max(1, cw))))
            ry = max(0, min(rh - 1, int(y * rh / max(1, ch))))
            mat = hit[ry * rw + rx]
            if mat >= 0:
                self.selected_material = None if self.selected_material == mat else mat
                self._schedule_settle(10)
                if self.on_select:
                    self.on_select(mat)
            elif self.selected_material is not None:
                self.select_material(None)      # a click beside the asset
            return

        best = None
        for coords, material, depth in self.screen_tris:
            x1, y1, x2, y2, x3, y3 = coords
            d = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3)
            if abs(d) < 1e-6:
                continue
            a = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / d
            b = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / d
            c = 1 - a - b
            if a >= 0 and b >= 0 and c >= 0:
                if best is None or depth > best[1]:
                    best = (material, depth)
        if best:
            self.selected_material = None if self.selected_material == best[0] else best[0]
            self.render()
            if self.on_select:
                self.on_select(best[0])
