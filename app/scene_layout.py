"""A viewer scene: several assets of one game shown side by side.

The scene is written as a virtual CFG whose ``<Files>`` lists each asset as an
ordinary child FILE entry with its position, so the package builder places
and animates every asset the way it places a building's own child CFGs. The
virtual CFG never exists in the archives and nothing is written to disk.
"""

from __future__ import annotations

import json
import math
from dataclasses import dataclass, replace
from xml.sax.saxutils import escape

SCENE_CFG = "scene/__scene__.cfg"   # virtual path: never an archive entry
GAP = 2.0                           # metres between neighbouring footprints
DEFAULT_WIDTH = 8.0                 # an asset without a footprint
SNAP = 1.0                          # metres: one build tile
TURNS = (0, 90, 180, 270)           # buildings turn in quarter steps in game


@dataclass
class SceneEntry:
    """One asset in the scene: its CFG and where it stands (x, z, yaw)."""
    cfg: str
    x: float = 0.0
    z: float = 0.0
    yaw_degrees: float = 0.0


def _turned(x, z, yaw_degrees):
    """(x, z) turned by *yaw_degrees* about +y, as ``_rotation_y`` turns it."""
    angle = math.radians(yaw_degrees)
    cos, sin = math.cos(angle), math.sin(angle)
    return x * cos + z * sin, -x * sin + z * cos


def footprint_extent(markers, yaw_degrees=0.0) -> tuple:
    """``(min_x, max_x)`` of all an asset's IFO outlines (building, quay and
    water blockers: a fishery's pier is inside its WaterBlocker), turned by
    *yaw_degrees*, in the package's space; ``(-DEFAULT_WIDTH/2,
    DEFAULT_WIDTH/2)`` without any. A footprint is not centred on the
    asset's origin (1800 coastal_01: -9..2)."""
    xs = [_turned(point[0], point[1], yaw_degrees)[0]
          for outline in (markers or {}).get("outlines", ())
          for point in outline.get("points", ())]
    if len(xs) < 2 or max(xs) - min(xs) < 1.0:
        return -DEFAULT_WIDTH / 2.0, DEFAULT_WIDTH / 2.0
    return min(xs), max(xs)


def row_layout(cfgs, extents) -> list[SceneEntry]:
    """*cfgs* in a row along x, edge to edge with GAP between footprints
    (*extents*: each one's ``(min_x, max_x)``), the row centred on the origin."""
    widths = [high - low for low, high in extents]
    total = sum(widths) + GAP * max(len(widths) - 1, 0)
    cursor = -total / 2.0
    entries = []
    for cfg, (low, high) in zip(cfgs, extents):
        entries.append(SceneEntry(cfg, cursor - low, 0.0))
        cursor += (high - low) + GAP
    return entries


def lined_up(entries, extents) -> list[SceneEntry]:
    """*entries* back in one row (``row_layout``), each keeping its turn;
    *extents* are their turned ``(min_x, max_x)``."""
    row = row_layout([entry.cfg for entry in entries], extents)
    return [replace(entry, x=placed.x, z=0.0) for entry, placed in zip(entries, row)]


def append_entry(entries, extents, cfg, extent) -> list[SceneEntry]:
    """*entries* plus *cfg* standing GAP to the right of the rightmost one
    (*extents*: each entry's turned ``(min_x, max_x)``; *extent*: the new
    asset's); earlier assets keep their places. The first asset is centred."""
    low, high = extent
    if not entries:
        return [SceneEntry(cfg, -(low + high) / 2.0, 0.0)]
    right = max(entry.x + entry_high for entry, (_low, entry_high) in zip(entries, extents))
    return list(entries) + [SceneEntry(cfg, right + GAP - low, 0.0)]


def snapped(entry: SceneEntry, step=SNAP) -> SceneEntry:
    """*entry* moved to the nearest whole *step* and the nearest quarter turn."""
    turn = min(TURNS, key=lambda t: abs(((entry.yaw_degrees - t) + 180) % 360 - 180))
    return replace(entry, x=round(entry.x / step) * step,
                   z=round(entry.z / step) * step, yaw_degrees=float(turn))


def moved(entry: SceneEntry, dx, dz, step=SNAP) -> SceneEntry:
    """*entry* moved by (dx, dz) and snapped (a drag in the view)."""
    return snapped(replace(entry, x=entry.x + dx, z=entry.z + dz), step)


def nearest_copy(entries, cfg, x, z):
    """The index of the *cfg* entry that stands nearest to (x, z), or None:
    tells two copies of one asset apart."""
    copies = [(math.hypot(entry.x - x, entry.z - z), index)
              for index, entry in enumerate(entries) if entry.cfg == cfg.lower()]
    return min(copies)[1] if copies else None


def asset_of_placements(marks, count) -> list:
    """The scene asset of each of *count* placements (instance indices from
    0), from the walk's ``(first index, asset cfg)`` marks; None before the
    first mark."""
    owners = [None] * count
    for (start, asset), following in zip(marks, list(marks[1:]) + [(count, None)]):
        for index in range(max(start, 0), min(following[0], count)):
            owners[index] = asset
    return owners


def placed_markers(markers, entry) -> dict:
    """An asset's IFO markers (viewer space) moved to *entry*'s place and turn."""
    markers = markers or {}
    qy, qw = math.sin(math.radians(entry.yaw_degrees) / 2.0), math.cos(
        math.radians(entry.yaw_degrees) / 2.0)

    def point(x, z):
        tx, tz = _turned(x, z, entry.yaw_degrees)
        return tx + entry.x, tz + entry.z

    boxes = []
    for box in markers.get("boxes", ()):
        x, y, z = box["pos"]
        bx, bz = point(x, z)
        rx, ry, rz, rw = box["rot"]
        # q_yaw * q_box with q_yaw = (0, qy, 0, qw)
        rot = (qw * rx + qy * rz, qw * ry + qy * rw, qw * rz - qy * rx, qw * rw - qy * ry)
        boxes.append({**box, "pos": (bx, y, bz), "rot": rot})
    outlines = [{**outline, "points": [point(x, z) for x, z in outline["points"]]}
                for outline in markers.get("outlines", ())]
    return {"boxes": boxes, "outlines": outlines}


def merged_markers(placed) -> dict | None:
    """One marker set from ``[(markers, entry)]`` (None markers skipped);
    None when no asset has any."""
    boxes, outlines = [], []
    for markers, entry in placed:
        if markers:
            moved = placed_markers(markers, entry)
            boxes += moved["boxes"]
            outlines += moved["outlines"]
    return {"boxes": boxes, "outlines": outlines} if boxes or outlines else None


def _rotation_y(yaw_degrees):
    half = math.radians(yaw_degrees) / 2.0
    return 0.0, math.sin(half), 0.0, math.cos(half)


def scene_cfg_text(entries, mirrored=False) -> str:
    """The virtual CFG that places *entries* as child FILEs. Entries are in
    the viewer's space; *mirrored* (the game's meshes are X-mirrored for
    display) turns that back into the CFG's own space: x and the turn flip."""
    sign = -1.0 if mirrored else 1.0
    blocks = []
    for entry in entries:
        qx, qy, qz, qw = _rotation_y(sign * entry.yaw_degrees)
        blocks.append(
            "<Config><ConfigType>FILE</ConfigType>"
            f"<FileName>{escape(entry.cfg)}</FileName>"
            f"<Position.x>{sign * entry.x:.4f}</Position.x><Position.y>0</Position.y>"
            f"<Position.z>{entry.z:.4f}</Position.z>"
            f"<Rotation.x>{qx:.6f}</Rotation.x><Rotation.y>{qy:.6f}</Rotation.y>"
            f"<Rotation.z>{qz:.6f}</Rotation.z><Rotation.w>{qw:.6f}</Rotation.w>"
            "</Config>")
    return ("<Config><ConfigType>MAIN</ConfigType><Files>"
            + "".join(blocks) + "</Files></Config>")


SCENE_FILE_FORMAT = "anno-asset-browser-scene"
SCENE_FILE_VERSION = 1
SCENE_FILE_SUFFIX = ".annoscene.json"


def scene_file_text(game, entries) -> str:
    """A saved scene: the game and each asset's cfg, x, z and turn (viewer space)."""
    return json.dumps({
        "format": SCENE_FILE_FORMAT, "version": SCENE_FILE_VERSION, "game": game,
        "assets": [{"cfg": e.cfg, "x": e.x, "z": e.z, "turn": e.yaw_degrees}
                   for e in entries]}, indent=2)


def read_scene_file(text) -> tuple:
    """``(game, [SceneEntry])`` from scene_file_text; ValueError when it is not one."""
    try:
        data = json.loads(text)
    except json.JSONDecodeError as exc:
        raise ValueError(f"not a scene file: {exc}") from exc
    if not isinstance(data, dict) or data.get("format") != SCENE_FILE_FORMAT:
        raise ValueError("not an Anno Asset Browser scene file")
    if int(data.get("version", 0)) > SCENE_FILE_VERSION:
        raise ValueError(f"scene file version {data.get('version')} is newer than this app")
    entries = []
    for asset in data.get("assets") or ():
        cfg = str(asset.get("cfg") or "").strip().lower()
        if cfg:
            entries.append(SceneEntry(cfg, float(asset.get("x", 0.0)),
                                      float(asset.get("z", 0.0)),
                                      float(asset.get("turn", 0.0)) % 360))
    return str(data.get("game") or ""), entries


def budget_text(assets, triangles, placements, placement_cap, joints, joint_cap) -> str:
    """The scene's size against the viewer's own limits (placement cap,
    bone palette), with a warning past 80 % of either."""
    def share(used, cap):
        return used / cap if cap else 0.0
    text = f"{assets} asset{'' if assets == 1 else 's'} · {triangles:,} triangles"
    full = [f"{name} {used:,} of {cap:,}" for name, used, cap in (("parts", placements, placement_cap),
                                          ("joints", joints, joint_cap))
            if share(used, cap) >= 0.8]
    if full:
        text += " · near the limit: " + ", ".join(full) + " (past it, parts are left out or stand still)"
    return text
