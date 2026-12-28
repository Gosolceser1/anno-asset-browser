"""Gameplay markers from an asset's ``.ifo`` (Anno 1800 and 117).

The IFO next to a building's CFG holds what the game, not the renderer, uses:

* boxes - ``Dummy`` (spawn, damage, fire, riot points, the info layer anchor),
  ``IntersectBox`` (click hit boxes), 117 ``HitBox``, ``BoundingBox`` /
  ``MeshBoundingBox``; each has Position, Rotation (quaternion) and half-size
  Extents;
* ground outlines - ``BuildBlocker`` (footprint), ``UnevenBlocker`` and
  ``FeedbackBlocker`` (where walkers may not go), plus the other point-list
  kinds both games ship (quay, water, path, priority-feedback, extra and air
  blockers), lists of X/Z points. A ``<Position />`` with no ``xf``/``zf``
  is the origin: the game omits zero components.

Counted over every shipped IFO (docs/shared/engine/game-data-scan.md section 6). Grids and
heightmaps (FeedbackArea, MeshHeightmap) and 1800 ``Spline`` are not drawn.
Both games share these tags; 117 also writes fixed-point ``x``/``w`` twins
next to the float ``xf``/``wf`` values, which are the ones read here.
"""
from __future__ import annotations

import math
import re
import xml.etree.ElementTree as ET

BOX_KINDS = ("Dummy", "IntersectBox", "HitBox", "BoundingBox", "MeshBoundingBox")
OUTLINE_KINDS = ("BuildBlocker", "UnevenBlocker", "FeedbackBlocker",
                 "PriorityFeedbackBlocker", "QuayArea", "InvisibleQuayArea",
                 "WaterBlocker", "PathBlocker", "ExtraBlocker", "AirBlocker")

# Overlay colours per kind (linear RGB).
COLORS = {
    "Dummy": (1.0, 0.85, 0.2),
    "IntersectBox": (0.3, 0.8, 1.0),
    "HitBox": (0.75, 0.45, 1.0),
    "BoundingBox": (0.55, 0.58, 0.65),
    "MeshBoundingBox": (0.55, 0.58, 0.65),
    "BuildBlocker": (1.0, 0.3, 0.3),
    "UnevenBlocker": (1.0, 0.55, 0.15),
    "FeedbackBlocker": (0.35, 0.95, 0.45),
    "PriorityFeedbackBlocker": (0.15, 0.7, 0.3),
    "QuayArea": (0.2, 0.55, 1.0),
    "InvisibleQuayArea": (0.45, 0.65, 0.9),
    "WaterBlocker": (0.1, 0.9, 0.95),
    "PathBlocker": (0.95, 0.35, 0.75),
    "ExtraBlocker": (0.8, 0.15, 0.15),
    "AirBlocker": (0.9, 0.9, 0.95),
    "Light": (1.0, 1.0, 0.75),
}
OUTLINE_LIFT = 0.03  # draw ground outlines just above y=0 so they are not z-fought


class IfoParseError(ValueError):
    """The IFO text is not XML this parser can read."""


def _float(node, tag, default=0.0):
    if node is None:
        return default
    value = node.findtext(tag)
    try:
        return float(value) if value is not None and value.strip() else default
    except ValueError:
        return default


def _vector(node, default=0.0):
    return tuple(_float(node, tag, default) for tag in ("xf", "yf", "zf"))


_META_TAGS = re.compile(r"(<MetaTags>)(.*?)(</MetaTags>)", re.S)
_META_TAG = re.compile(r"<Tag>.*?</Tag>", re.S)


def drop_repeated_tags(text: str) -> str:
    """*text* with every MetaTag of a dummy once: 117's
    volcano_main_performance_01.ifo names two effects 1.3 million times on one
    dummy, 102 MB that took 7 s to parse."""
    return _META_TAGS.sub(lambda match: match[1] + "".join(
        dict.fromkeys(_META_TAG.findall(match[2]))) + match[3], text)


def _tags(node):
    """The GUIDs a dummy's MetaTags name (phase_effects_117)."""
    values = (value.text or "" for value in node.findall("MetaTags/Tag/Value"))
    return tuple(dict.fromkeys(int(value) for value in values if value.strip().isdigit()))


def parse_ifo(text: str) -> dict:
    """``{"boxes": [...], "outlines": [...]}`` from IFO XML text."""
    try:
        root = ET.fromstring(text.lstrip("﻿").strip())
    except ET.ParseError as exc:
        raise IfoParseError(str(exc)) from exc
    boxes = []
    for kind in BOX_KINDS:
        for node in root.findall(kind):
            rotation = node.find("Rotation")
            boxes.append({
                "kind": kind,
                "name": (node.findtext("Name") or kind).strip(),
                "pos": _vector(node.find("Position")),
                "rot": _vector(rotation) + (_float(rotation, "wf", 1.0),),
                "extents": _vector(node.find("Extents")),
                **({"tags": tags} if (tags := _tags(node)) else {}),
            })
    outlines = []
    for kind in OUTLINE_KINDS:
        for node in root.findall(kind):
            points = [(_float(p, "xf"), _float(p, "zf")) for p in node.findall("Position")]
            if len(points) >= 2:
                outlines.append({"kind": kind, "points": points})
    return {"boxes": boxes, "outlines": outlines}


def build_area(markers) -> tuple | None:
    """``(wide, deep)`` of the ground a building takes: around all its
    BuildBlockers, one unit a tile; None without one."""
    points = [point for outline in (markers or {}).get("outlines", ())
              if outline["kind"] == "BuildBlocker" for point in outline["points"]]
    if not points:
        return None
    return tuple(max(values) - min(values) for values in zip(*points))


def mirror_x(markers: dict) -> dict:
    """The same markers under the viewer's Anno X mirror (x -> -x).

    A rotation conjugated by diag(-1, 1, 1) keeps x and w and negates y, z.
    """
    boxes = []
    for box in markers.get("boxes", ()):
        x, y, z = box["pos"]
        qx, qy, qz, qw = box["rot"]
        boxes.append({**box, "pos": (-x, y, z), "rot": (qx, -qy, -qz, qw)})
    outlines = [{**outline, "points": [(-x, z) for x, z in outline["points"]]}
                for outline in markers.get("outlines", ())]
    return {"boxes": boxes, "outlines": outlines}


def _rotate(q, v):
    qx, qy, qz, qw = q
    norm = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw) or 1.0
    qx, qy, qz, qw = qx / norm, qy / norm, qz / norm, qw / norm
    vx, vy, vz = v
    # v + 2 * q.xyz x (q.xyz x v + w v)
    tx = qy * vz - qz * vy + qw * vx
    ty = qz * vx - qx * vz + qw * vy
    tz = qx * vy - qy * vx + qw * vz
    return (vx + 2.0 * (qy * tz - qz * ty),
            vy + 2.0 * (qz * tx - qx * tz),
            vz + 2.0 * (qx * ty - qy * tx))


def box_segments(box: dict) -> list:
    """12 edges of an oriented box; a dummy also gets a small axis cross."""
    ex, ey, ez = box["extents"]
    px, py, pz = box["pos"]

    def corner(sx, sy, sz):
        rx, ry, rz = _rotate(box["rot"], (sx * ex, sy * ey, sz * ez))
        return (px + rx, py + ry, pz + rz)

    signs = [(sx, sy, sz) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
    segments = []
    for a in signs:
        for b in signs:
            if a < b and sum(1 for i in range(3) if a[i] != b[i]) == 1:
                segments.append((corner(*a), corner(*b)))
    if box["kind"] == "Dummy":
        arm = max(0.15, max(ex, ey, ez) * 1.5)
        for axis in range(3):
            offset = [0.0, 0.0, 0.0]
            offset[axis] = arm
            tip = _rotate(box["rot"], offset)
            segments.append(((px - tip[0], py - tip[1], pz - tip[2]),
                             (px + tip[0], py + tip[1], pz + tip[2])))
    return segments


def outline_segments(outline: dict) -> list:
    points = [(x, OUTLINE_LIFT, z) for x, z in outline["points"]]
    return [(points[i], points[(i + 1) % len(points)]) for i in range(len(points))]


def overlay_groups(markers: dict, hidden_kinds=(), highlight=None) -> list:
    """``[(rgb, segments)]`` per marker kind, for the GL line overlay.

    ``highlight`` (a box index into ``markers["boxes"]``) is drawn white.
    """
    groups: dict[tuple, list] = {}
    for index, box in enumerate(markers.get("boxes", ())):
        if box["kind"] in hidden_kinds:
            continue
        color = (1.0, 1.0, 1.0) if index == highlight else COLORS[box["kind"]]
        groups.setdefault(color, []).extend(box_segments(box))
    for outline in markers.get("outlines", ()):
        if outline["kind"] in hidden_kinds:
            continue
        groups.setdefault(COLORS[outline["kind"]], []).extend(outline_segments(outline))
    return list(groups.items())


def light_segments(lights, size=0.25) -> list:
    """A small 3-axis star at each CFG light position (``{"pos": [x, y, z]}``)."""
    segments = []
    for light in lights or ():
        x, y, z = (float(v) for v in light.get("pos", (0.0, 0.0, 0.0)))
        for dx, dy, dz in ((size, 0, 0), (0, size, 0), (0, 0, size)):
            segments.append(((x - dx, y - dy, z - dz), (x + dx, y + dy, z + dz)))
    return segments


def summary(markers: dict) -> dict[str, int]:
    """Count per kind, for logs."""
    counts: dict[str, int] = {}
    for item in list(markers.get("boxes", ())) + list(markers.get("outlines", ())):
        counts[item["kind"]] = counts.get(item["kind"], 0) + 1
    return counts
