"""Package diagnostics: inventory what the viewer could not resolve or bind.

The report is deliberately built from the same collector and material resolver
as the preview, so it shows the real omission instead of a second parser's
opinion.  It is safe to call without converting models or launching Blender.
"""
from __future__ import annotations

import os
import re
import time

import anno_rda_extract as core

import glb_materials
import model_twins
try:
    import debug_tools
except Exception:  # noqa: BLE001 - diagnostics must also run standalone
    debug_tools = None
TEXTURE_ROLES = ("normal", "metallic", "roughness", "height")


def _trace_id(prefix="package-debug"):
    if debug_tools is not None:
        return debug_tools.new_trace(prefix)
    return f"{prefix}-{time.time_ns():x}"


def _issue(code, severity, message, **evidence):
    """One machine-readable finding with a stable code and proof fields."""
    return {"code": code, "severity": severity, "message": message,
            "evidence": evidence}

# The config type each section holds. Counting the section's own entries keeps
# "Models=88" from meaning "88 nested transformer and material configs".
SECTION_CONFIG_TYPES = {
    "Models": "MODEL",
    "Clothes": "CLOTH",
    "Files": "FILE",
    "PropContainers": "PROPCONTAINER",
    "Decals": "DECAL",
    "Particles": "PARTICLE",
    "Lights": "LIGHT",
    "Sequences": "SEQUENCE",
    "Animations": "ANIMATION",
    "InstancingModels": "INSTANCINGMODEL",
}


def _section_count(text, name):
    match = re.search(rf"<{name}>(.*?)</{name}>", text, re.S | re.I)
    if not match:
        return 0
    body = match.group(1)
    config_type = SECTION_CONFIG_TYPES.get(name)
    if config_type:
        count = len(re.findall(
            rf"<ConfigType>\s*{config_type}\s*</ConfigType>", body, re.I))
        if count:
            return count
    return len(re.findall(r"<Config>\s*<ConfigType>", body, re.I))


NOTHING_TO_DRAW = "Nothing to draw"
DRAWABLE_SECTIONS = ("Models", "Clothes", "Files", "PropContainers", "Decals",
                     "InstancingModels")


def _drawable_count(cfg_text):
    return sum(_section_count(cfg_text, name) for name in DRAWABLE_SECTIONS)


def empty_package_reason(cfg_text):
    """Plain reason a CFG has no geometry, or "" when it should have some.

    Feedback anchors (e.g. colony01_3rdparty04_01_fb_09.cfg) hold only
    <Sequences>: the game hangs feedback units on them. Saying "preview
    failed" for those read as a bug.
    """
    if _drawable_count(cfg_text):
        return ""
    held = [f"{count} {name.lower()}" for name, count in (
        (name, _section_count(cfg_text, name))
        for name in ("Sequences", "Lights", "Particles", "Animations")) if count]
    contents = ", ".join(held) if held else "no sections at all"
    return (f"{NOTHING_TO_DRAW}: this CFG has no models, files, props or "
            f"decals; it only holds {contents}. The game uses such CFGs as "
            f"anchors for feedback units or effects.")


def non_mesh_children_reason(components):
    """Plain reason when every component of a CFG is a light-only or effect-only
    child (e.g. Anno 1800 ship_fireworks.cfg: 4 light CFGs, 0 meshes), or ""."""
    if not components:
        return ""
    statuses = [str(comp.get("resolution_status") or "") for comp in components]
    if not all(status.startswith("SKIPPED as mesh:") for status in statuses):
        return ""
    lights = sum(1 for status in statuses if "light-only" in status)
    effects = len(statuses) - lights
    parts = []
    if lights:
        parts.append(f"{lights} light-only CFG(s)")
    if effects:
        parts.append(f"{effects} particle/effect reference(s)")
    summary = " and ".join(parts) if parts else f"{len(statuses)} non-mesh reference(s)"
    return (f"{NOTHING_TO_DRAW}: this CFG holds no 3D meshes — only {summary}. "
            f"The game uses such CFGs as pure light or particle assemblies.")


def empty_copy_reason(source_text, copy_text):
    """Plain reason when a CFG has parts but the baked copy the 117 engine
    opens in its place (GameArchive.engine_cfg_path) holds none, or "".

    4 of its 6,687 copies are empty (bath_pool_modular_05, ruin_15).
    """
    if not _drawable_count(source_text) or _drawable_count(copy_text):
        return ""
    return (f"{NOTHING_TO_DRAW}: the game opens a baked copy of this file, and that "
            f"copy ships empty. It shows nothing in the game either.")


def missing_parts_reason(components):
    """Plain reason when every part a CFG places is absent from the game's
    archives (117 wreck_small_01: 131 pieces of two folders it leaves out), or ""."""
    if not components or any(component.get("resolution_status") != "MISSING"
                             for component in components):
        return ""
    return (f"{NOTHING_TO_DRAW}: none of the {len(components)} part(s) this CFG places "
            f"ship in the game archives (first: {components[0].get('requested_path')}). "
            f"The game data names parts it does not include.")


def unshipped_models_reason(cfg_text, has_entry):
    """Plain reason when every model file a CFG names is missing from the
    game's archives, or "" when at least one ships.

    117 coliseum_crowd.cfg names six fp_retextured_units resident .rdm files
    that no archive ships; "no convertible models" read as a viewer bug.
    """
    names = re.findall(r"<ConfigType>MODEL</ConfigType>.*?<FileName>([^<]+)</FileName>",
                       cfg_text, re.S)
    paths = [name.strip().replace("\\", "/").lower() for name in names]
    if not paths or any(has_entry(path) for path in paths):
        return ""
    return (f"{NOTHING_TO_DRAW}: none of this CFG's {len(paths)} model file(s) ship "
            f"in the game archives (first: {paths[0]}). The game data names "
            f"models it does not include.")


def build_report(browser, cfg_path, trace_id=""):
    started = time.perf_counter()
    trace_id = trace_id or _trace_id()
    generated_at = time.strftime("%Y-%m-%dT%H:%M:%S")
    if debug_tools is not None:
        debug_tools.log("package-debug", "begin", trace_id=trace_id, cfg=cfg_path)
    before_trace = getattr(browser, "_last_dep_trace", None)
    collect_started = time.perf_counter()
    instances = browser._collect_cfg_package_nodes(
        cfg_path, include_props=True, trace_id=trace_id)
    collect_ms = round((time.perf_counter() - collect_started) * 1000.0, 1)
    components = list(getattr(browser, "_last_package_components", ()))
    trace = list(getattr(browser, "_last_dep_trace", ()) or ())
    counts = dict(getattr(browser, "_last_dep_counts", {}) or {})
    cfg_text = browser._read_entry(cfg_path) or ""
    game = str(getattr(getattr(browser, "app", None), "game", "") or "")
    scene_error = ""
    try:
        scene_markers = browser._collect_cfg_scene_markers(cfg_path)
    except Exception as exc:  # noqa: BLE001 - a diagnostic must report, not abort
        # "lights=0" alone would read as "this package has no lights".
        scene_error = f"{type(exc).__name__}: {exc}"
        scene_markers = {"lights": [], "particles": []}
    sections = {
        name: _section_count(cfg_text, name)
        for name in ("Models", "Clothes", "Files", "PropContainers", "Decals",
                     "Particles", "Lights", "Sequences", "Animations",
                     "InstancingModels")
    }
    unique_rdms = sorted({
        path for path, _owner, _world, _diffs, _overrides in instances
        if not str(path).startswith("__decal__:")
    })
    material_specs = []
    seen_specs = set()
    for rdm, owner, _world, _diffs, overrides in instances:
        if str(rdm).startswith("__decal__:"):
            continue
        # overrides can hold dicts (firework_platform_02, residence_tier01_
        # estate04), which a set cannot take: key on their text instead.
        if isinstance(overrides, model_twins.OwnMaterials):
            overrides = browser._twin_materials(rdm, owner, overrides)[1]
        spec_key = (rdm, repr(overrides))
        if spec_key in seen_specs:
            continue
        seen_specs.add(spec_key)
        material_specs.append((rdm, overrides))
    placements = []
    anomalies = []
    for index, (rdm, owner, world, _diffs, _overrides) in enumerate(instances, 1):
        try:
            position = [round(float(value), 4) for value in world[12:15]]
            scale = round(
                (float(world[0]) ** 2 + float(world[1]) ** 2
                 + float(world[2]) ** 2) ** 0.5, 4)
        except (TypeError, ValueError):
            position, scale = [0.0, 0.0, 0.0], 0.0
        row = {
            "index": index,
            "rdm": rdm,
            "owner": owner,
            "position": position,
            "scale": scale,
        }
        placements.append(row)
        if not (0 < scale < float("inf")) or not all(
                abs(value) < float("inf") for value in position):
            anomalies.append({"index": index, "rdm": rdm,
                              "reason": "invalid world transform",
                              "position": position, "scale": scale})
    shader_ids = {}
    unmapped_shader_ids = set()
    prp_fields = []
    prp_seen = set()
    unbound_texture_refs = []
    c4b_materials = []
    for rdm, overrides in material_specs:
        try:
            records = ([dict(items) for items in overrides]
                       if overrides else
                       browser._material_records_for(cfg_path, rdm))
        except Exception:  # noqa: BLE001
            records = []
        for index, record in enumerate(records):
            try:
                shader = int(record.get("shader", -1))
            except (TypeError, ValueError):
                shader = -1
            shader_ids[shader] = shader_ids.get(shader, 0) + 1
            effect_entry = (glb_materials.shader_effect(
                game, shader, record.get("effect_class"))
                if game and shader >= 0 else None)
            if shader >= 0 and effect_entry is None:
                unmapped_shader_ids.add(shader)
            fields = list(record.get("uninterpreted_prp_fields", ()))
            prp_key = (rdm, index, tuple(fields))
            if fields and prp_key not in prp_seen:
                prp_seen.add(prp_key)
                prp_fields.append({"rdm": rdm, "material": index,
                                   "count": len(fields),
                                   "fields": fields[:40]})
            for name, raw, resolved in record.get("texture_references", ()):
                low = str(name).lower()
                role = next((role for role in TEXTURE_ROLES if role in low), "")
                if not role:
                    continue
                resolved_path = str(resolved or "").strip()
                if not resolved_path:
                    target = core._resolve_blender_ref(cfg_path, str(raw))
                    ext = target.rsplit(".", 1)[-1] if "." in target else "dds"
                    picked = (browser._pick_ref(target, ext)
                              or browser._pick_ref(target, "dds"))
                    resolved_path = picked or ""
                if not resolved_path or resolved_path.lower() not in browser.entries:
                    unbound_texture_refs.append({
                        "rdm": rdm, "material": index, "field": name,
                        "requested": raw, "role": role})
            if "C4b" in str(record.get("vertex_format", "")):
                c4b_materials.append({
                    "rdm": rdm, "material": index,
                    "vertexFormat": record.get("vertex_format", ""),
                    "shader": shader,
                    "shaderName": (glb_materials.anno_shader_name(
                        game, shader, record.get("effect_class"))
                        if game and shader >= 0 else ""),
                    "mapping": "unknown"})
    missing = []
    skipped = []
    hidden = []
    for kind, target, _depth, status in trace:
        problem = str(status).upper()
        row = {"kind": kind, "target": target, "status": status}
        if problem.startswith("HIDDEN") or kind == "visibility":
            hidden.append(row)
            continue
        if "SKIPPED" in problem:
            skipped.append(row)
            continue
        if any(flag in problem for flag in (
                "MISSING", "UNSUPPORTED", "UNVERIFIED", "FAILED",
                "NO MESH")):
            missing.append(row)
    missing = missing[:200]
    skipped = skipped[:200]
    hidden = hidden[:200]
    unbound = unbound_texture_refs[:200]
    issues = []
    if scene_error:
        issues.append(_issue("PACKAGE_SCENE_SCAN_FAILED", "ERROR",
                             f"light/particle scan failed: {scene_error}",
                             cfg=cfg_path, error=scene_error))
    for row in missing:
        issues.append(_issue("PACKAGE_MISSING_ENTRY", "WARN",
                             f"{row['kind']} {row['target']}: {row['status']}",
                             kind=row["kind"], target=row["target"],
                             status=row["status"]))
    for item in anomalies:
        issues.append(_issue("PACKAGE_BAD_TRANSFORM", "WARN",
                             f"#{item['index']} {os.path.basename(item['rdm'])}: "
                             f"{item['reason']}",
                             index=item["index"], rdm=item["rdm"],
                             position=item["position"], scale=item["scale"]))
    for shader in sorted(unmapped_shader_ids):
        issues.append(_issue("PACKAGE_UNMAPPED_SHADER", "WARN",
                             f"shader id {shader} has no viewer shader mapping",
                             shader_id=shader))
    for item in unbound:
        issues.append(_issue("PACKAGE_UNBOUND_TEXTURE", "WARN",
                             f"{os.path.basename(item['rdm'])} material "
                             f"{item['material']}: {item['field']} -> "
                             f"{item['requested']}",
                             rdm=item["rdm"], material=item["material"],
                             field=item["field"], requested=item["requested"],
                             role=item["role"]))
    elapsed_ms = round((time.perf_counter() - started) * 1000, 1)
    sources = [
        {"kind": "viewer", "api": "_collect_cfg_package_nodes",
         "elapsed_ms": collect_ms, "instances": len(instances),
         "trace_id": trace_id},
        {"kind": "cfg", "path": cfg_path, "chars": len(cfg_text),
         "sections": sections},
        {"kind": "viewer", "api": "_material_records_for",
         "material_specs": len(material_specs)},
        {"kind": "viewer", "api": "_collect_cfg_scene_markers",
         "lights": len(scene_markers.get("lights") or ()),
         "particles": len(scene_markers.get("particles") or ()),
         "error": scene_error},
    ]
    report = {
        "schema": 1,
        "debugger": "package",
        "trace_id": trace_id,
        "generated_at": generated_at,
        "cfg": cfg_path,
        "elapsed_ms": elapsed_ms,
        "duration_ms": elapsed_ms,
        "placements": len(instances),
        "placement_rows": placements,
        "placement_anomalies": anomalies,
        "unique_models": len(unique_rdms),
        "sections": sections,
        "scene": {
            "lights": len(scene_markers.get("lights") or ()),
            "particles": len(scene_markers.get("particles") or ()),
            "error": scene_error,
        },
        "counts": counts,
        "missing": missing,
        "skipped": skipped,
        "hidden": hidden,
        "shader_ids": {str(key): value for key, value in sorted(shader_ids.items())},
        "unmapped_shader_ids": sorted(unmapped_shader_ids),
        "prp_fields": prp_fields,
        "unbound_texture_refs": unbound,
        "c4b_materials": c4b_materials[:200],
        "issues": issues,
        "issue_count": len(issues),
        "sources": sources,
        "trace": trace[:500],
        "before_trace_same": before_trace is trace,
    }
    if debug_tools is not None:
        debug_tools.log("package-debug", "done", trace_id=trace_id, cfg=cfg_path,
                        ms=elapsed_ms, placements=len(instances),
                        issues=len(issues), trace_rows=len(trace))
    return report


def _grouped(rows):
    """Collapse identical (kind, target, status) rows into one with a count."""
    counts = {}
    for row in rows:
        key = (row["kind"], row["target"], row["status"])
        counts[key] = counts.get(key, 0) + 1
    return [(kind, target, status, count)
            for (kind, target, status), count in counts.items()]


def _grouped_lines(rows, limit):
    groups = _grouped(rows)
    lines = []
    for kind, target, status, count in groups[:limit]:
        times = f" \u00d7{count}" if count > 1 else ""
        lines.append(f"  {kind}: {target}{times}")
        lines.append(f"      {status}")
    if len(groups) > limit:
        lines.append(f"  \u2026 {len(groups) - limit} more (see the .txt/.json report)")
    return lines


def report_verdict(report):
    """One line: does the package look complete, and what needs a look."""
    problems = []
    if report.get("scene", {}).get("error"):
        problems.append("light/particle scan failed")
    if report.get("missing"):
        problems.append(f"{len(report['missing'])} unresolved/missing")
    if report.get("placement_anomalies"):
        problems.append(f"{len(report['placement_anomalies'])} bad transform(s)")
    if report.get("unmapped_shader_ids"):
        problems.append(f"{len(report['unmapped_shader_ids'])} unmapped shader(s)")
    if report.get("unbound_texture_refs"):
        problems.append(f"{len(report['unbound_texture_refs'])} unresolved texture ref(s)")
    if problems:
        return "NEEDS A LOOK: " + ", ".join(problems)
    return "OK: every placement resolved; notes below are informational"


def format_report(report):
    """Plain-text report: verdict, problems first, then informational notes."""
    lines = [
        report_verdict(report),
        "",
        f"CFG: {report.get('cfg', '')}",
        f"Trace: {report.get('trace_id', '')} | debugger={report.get('debugger', 'package')}"
        f" | schema={report.get('schema', 1)}",
        f"Generated: {report.get('generated_at', '')} | duration: "
        f"{report.get('duration_ms', report.get('elapsed_ms', 0))} ms",
        f"Placements: {report.get('placements', 0)} | unique models: "
        f"{report.get('unique_models', 0)} | collected in "
        f"{report.get('elapsed_ms', 0)} ms",
        f"Issues: {report.get('issue_count', len(report.get('issues', [])))}",
        "Sections: " + ", ".join(
            f"{name}={count}" for name, count in report.get("sections", {}).items()
            if count),
        "Dependencies: " + ", ".join(
            f"{name}={value}" for name, value in report.get("counts", {}).items()
            if isinstance(value, (int, float)) and value),
        "Scene markers: lights={} particles={}".format(
            report.get("scene", {}).get("lights", 0),
            report.get("scene", {}).get("particles", 0)),
    ]
    if report.get("sources"):
        lines.append("Sources:")
        for source in report["sources"]:
            kind = source.get("kind", "?")
            api = source.get("api") or source.get("path") or ""
            detail = ", ".join(
                f"{key}={value}" for key, value in source.items()
                if key not in ("kind", "api", "path", "error") and value not in ("", None, {}))
            error = f", error={source['error']}" if source.get("error") else ""
            lines.append(f"  {kind}: {api}" + (f" ({detail}{error})" if detail or error else ""))
    if report.get("scene", {}).get("error"):
        lines.append("  scan FAILED: " + report["scene"]["error"])

    def section(title, explanation=""):
        lines.extend(["", title])
        if explanation:
            lines.append(f"  ({explanation})")

    if report.get("missing"):
        section(f"Unresolved/missing entries: {len(report['missing'])}",
                "pieces the game draws that the preview could not find or read")
        lines.extend(_grouped_lines(report["missing"], 20))
    if report.get("placement_anomalies"):
        section(f"Placement anomalies: {len(report['placement_anomalies'])}")
        for item in report["placement_anomalies"][:8]:
            lines.append(
                f"  #{item['index']} {os.path.basename(item['rdm'])}: "
                f"{item['reason']} at {item['position']}")
    if report.get("unmapped_shader_ids"):
        section("Unmapped shader IDs: " + ", ".join(
            str(value) for value in report["unmapped_shader_ids"]),
            "materials drawn with the default shader")
    if report.get("unbound_texture_refs"):
        section(
            f"Unresolved normal/metallic/rough/height refs: "
            f"{len(report['unbound_texture_refs'])}",
            "the material names a texture that is not in the archives")
        for item in report["unbound_texture_refs"][:8]:
            lines.append(
                f"  {os.path.basename(item['rdm'])} material {item['material']}: "
                f"{item['field']} -> {item['requested']}")
    if report.get("hidden"):
        section(f"Hidden by the playing sequence: {len(report['hidden'])}",
                "the game hides these while the default animation plays")
        lines.extend(_grouped_lines(report["hidden"], 12))
    if report.get("skipped"):
        section(f"Skipped/limited entries: {len(report['skipped'])}",
                "deliberately not drawn as meshes; not an error")
        lines.extend(_grouped_lines(report["skipped"], 12))
    if report.get("prp_fields"):
        section(f"PRP materials with raw fields: {len(report['prp_fields'])}",
                "material settings kept in the GLB but not used by the preview")
        for item in report["prp_fields"][:8]:
            lines.append(
                f"  {os.path.basename(item['rdm'])} material {item['material']}: "
                f"{item['count']} raw field(s): "
                + ", ".join(item["fields"][:8]))
    if report.get("c4b_materials"):
        section(
            f"Materials preserving C4b without shader mapping: "
            f"{len(report['c4b_materials'])}",
            "per-vertex data (often plant wind weights) kept in the GLB, not "
            "drawn as colour")
        for item in report["c4b_materials"][:8]:
            lines.append(
                f"  {os.path.basename(item['rdm'])} material {item['material']} "
                f"({item.get('shaderName') or 'shader unknown'})")
    return "\n".join(lines)
