"""Compare an edited Blender project with the asset it came from.

Two views of the same question, "what did the round trip change?":

* by material: triangles per material name in each model (Blender's
  ``.001`` duplicate suffixes folded away), so a part that lost or gained
  faces, vanished or appeared is listed with its delta;
* by geometry: every triangle's centroid quantised to 1 cm, so faces that
  moved, were deleted or were added are counted no matter what the
  materials are called — and the lost ones are attributed to the original
  material they belonged to.  That is how silent losses (helper meshes,
  hidden objects skipped by the exporter) show up.
"""
import re
from collections import Counter, defaultdict
from typing import Any

_SUFFIX = re.compile(r"\.\d{3}$")
QUANT = 100.0  # 1 cm


def material_label(model: Any, index: int) -> str:
    info = (getattr(model, "material_info", {}) or {}).get(index) or {}
    name = (info.get("material_name")
            or (getattr(model, "material_names", {}) or {}).get(index)
            or f"material {index}")
    return name


def _key(name: str) -> str:
    return _SUFFIX.sub("", str(name)).strip().lower()


def _centroid(points) -> tuple[int, int, int]:
    return tuple(int(round(sum(p[axis] for p in points) / 3.0 * QUANT)) for axis in range(3))


def _pair_renames(by_name: dict[str, dict]) -> None:
    """io_annocfg names Blender materials after the texture set, dropping the
    shader prefix and hash ("pbr_egypt_marketplace_props_ba961aa3_0" →
    "egypt_marketplace_props").  Fold such a vanished/appeared pair into one
    row so a rename is not reported as a loss."""
    gone = [k for k, r in by_name.items() if r["edited"] == 0]
    new = [k for k, r in by_name.items() if r["original"] == 0]
    for old_key in gone:
        old = by_name.get(old_key)
        if old is None:
            continue
        match = None
        for new_key in new:
            row = by_name.get(new_key)
            if row is not None and new_key in old_key and row["edited"] == old["original"]:
                if match is None or len(new_key) > len(match):
                    match = new_key
        if match:
            old["edited"] = by_name.pop(match)["edited"]
            old["renamed_to"] = match
            new.remove(match)


def _pair_renames_by_geometry(by_name: dict[str, dict], original: Any, edited: Any) -> None:
    """A material that vanished by name but whose faces all still sit in the
    same place under another material was renamed, not lost (the decal the
    viewer calls "Anno decal" comes back from io_annocfg as "Unnamed
    Material", sharing that name with anything else unnamed)."""
    gone = [k for k, r in by_name.items() if r["edited"] == 0 and r["original"] > 0]
    if not gone:
        return
    orig_cents = defaultdict(list)
    for points, _tex, material in getattr(original, "triangles", ()) or ():
        key = _key(material_label(original, material))
        if key in gone:
            orig_cents[key].append(_centroid(points))
    edit_owner = defaultdict(Counter)
    for points, _tex, material in getattr(edited, "triangles", ()) or ():
        edit_owner[_centroid(points)][_key(material_label(edited, material))] += 1
    for key in gone:
        cents = orig_cents.get(key) or []
        owners = Counter()
        for c in cents:
            if edit_owner.get(c):
                owners[edit_owner[c].most_common(1)[0][0]] += 1
        if not cents or not owners:
            continue
        owner, hits = owners.most_common(1)[0]
        if hits < 0.9 * len(cents) or owner not in by_name:
            continue
        row = by_name[key]
        row["edited"] = row["original"]
        row["renamed_to"] = by_name[owner]["name"]
        by_name[owner]["edited"] -= row["original"]
        if by_name[owner]["edited"] <= 0 and by_name[owner]["original"] == 0:
            del by_name[owner]


def diff_models(original: Any, edited: Any) -> dict:
    """Compare two viewer models (anything with ``triangles`` as
    ``(points, uv, material)`` rows plus ``material_info``/``material_names``).

    Returns totals, per-material rows (name, original, edited, delta, status,
    renamed_to) and geometry counts (matched, lost, added, duplicates_merged,
    lost_by_material, geometry_comparable).
    """
    by_name = {}
    for side, model in (("original", original), ("edited", edited)):
        counts = Counter()
        labels = {}
        for _points, _tex, material in getattr(model, "triangles", ()) or ():
            label = material_label(model, material)
            counts[_key(label)] += 1
            labels.setdefault(_key(label), label)
        for key, count in counts.items():
            row = by_name.setdefault(key, {"name": labels[key], "original": 0, "edited": 0})
            row[side] = count
    _pair_renames(by_name)
    _pair_renames_by_geometry(by_name, original, edited)
    rows = []
    for row in by_name.values():
        row["delta"] = row["edited"] - row["original"]
        row["status"] = ("renamed" if row.get("renamed_to") and not row["delta"] else
                         "new" if row["original"] == 0 else
                         "removed" if row["edited"] == 0 else
                         "changed" if row["delta"] else "same")
        rows.append(row)
    rows.sort(key=lambda r: (r["status"] == "same", -abs(r["delta"]), r["name"].lower()))

    orig_cent = Counter()
    orig_owner = defaultdict(Counter)
    for points, _tex, material in getattr(original, "triangles", ()) or ():
        c = _centroid(points)
        orig_cent[c] += 1
        orig_owner[c][material_label(original, material)] += 1
    edit_cent = Counter(_centroid(points) for points, _t, _m in
                        getattr(edited, "triangles", ()) or ())
    lost = orig_cent - edit_cent
    added = edit_cent - orig_cent
    matched = sum((orig_cent & edit_cent).values())
    # A "lost" face whose exact twin is still there was a stacked duplicate
    # (two identical placements / doubled faces) that Blender merged: no
    # visible change.
    duplicates_merged = sum(n for c, n in lost.items() if edit_cent.get(c, 0) > 0)
    lost_by = Counter()
    for c, n in lost.items():
        owner = orig_owner[c].most_common(1)[0][0]
        lost_by[owner] += n
    total_o = sum(orig_cent.values())
    total_e = sum(edit_cent.values())
    return {
        "original_triangles": total_o,
        "edited_triangles": total_e,
        "delta": total_e - total_o,
        "rows": rows,
        "matched": matched,
        "lost": sum(lost.values()),
        "added": sum(added.values()),
        "duplicates_merged": duplicates_merged,
        # Below half matching means the two are in different frames
        # (mirror/scale): the geometry numbers then say nothing.
        "geometry_comparable": total_o > 0 and matched >= 0.5 * min(total_o, total_e),
        "lost_by_material": lost_by.most_common(),
    }


def summary_lines(diff: dict, limit: int = 30) -> list[str]:
    d = diff
    lines = [f"Triangles: original {d['original_triangles']:,} → edited "
             f"{d['edited_triangles']:,} ({d['delta']:+,})"]
    if d["geometry_comparable"]:
        lines.append(f"Geometry: {d['matched']:,} unchanged · {d['lost']:,} removed or moved "
                     f"· {d['added']:,} added or moved")
        if d.get("duplicates_merged"):
            lines.append(f"  of the removed, {d['duplicates_merged']:,} were stacked duplicate faces "
                         "(an identical face is still there): merged, no visible change")
        if d["lost_by_material"]:
            lines.append("Removed/moved faces came from:")
            for name, n in d["lost_by_material"][:8]:
                lines.append(f"  {name}: {n:,}")
    else:
        lines.append("Geometry: models are in different frames; comparing by material only.")
    changed = [r for r in d["rows"] if r["status"] not in ("same", "renamed")]
    renamed = sum(1 for r in d["rows"] if r["status"] == "renamed")
    lines.append(f"Materials: {len(changed)} differ of {len(d['rows'])}"
                 + (f" ({renamed} only renamed by the Blender add-on)" if renamed else ""))
    for r in changed[:limit]:
        lines.append(f"  [{r['status']}] {r['name']}: {r['original']:,} → {r['edited']:,} "
                     f"({r['delta']:+,})")
    return lines
