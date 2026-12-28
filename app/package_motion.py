"""Package motion reader: every source of movement in a package, what the
game data asks for and what the viewer plays, so animation bugs are listed
from data instead of guessed.

``build(browser, cfg_path, package_report)`` walks every CFG the package
places (the top CFG, its Files children and props) and reads, per CFG:

* sequences   every SEQUENCE (id, name, looped, speed, length) and the one
              the viewer plays by default (cfg_text.cfg_default_plays);
* clips       per model: the clip its default play runs and whether the
              clip file is in the archives;
* effects     particle, sound and condition track elements of the played
              sequence;
* cloth       CLOTH blocks (simulated);

It adds the feedback actors (anim_debug) and the asset's DefaultSequence.
Problems come first: a drawn model with animations that its played sequence
leaves still, and a clip file missing from the archives. ``format_text``
renders it.
"""

import posixpath
import time

import cfg_text
import cfg_twins

try:
    import debug_tools
except Exception:  # noqa: BLE001 - diagnostics must also run standalone
    debug_tools = None


def _trace_id(prefix="package-motion"):
    if debug_tools is not None:
        return debug_tools.new_trace(prefix)
    return f"{prefix}-{time.time_ns():x}"


def _issue_code(problem):
    low = str(problem).lower()
    if "cfg unreadable" in low:
        return "MOTION_CFG_UNREADABLE"
    if "not in the archives" in low:
        return "MOTION_MISSING_CLIP"
    if "plays none of them" in low or "stands still" in low:
        return "MOTION_STILL_MODEL"
    return "MOTION_PROBLEM"


def _issue(code, message, **evidence):
    return {"code": code, "severity": "WARN", "message": message,
            "evidence": evidence}


def _cfg_motion(browser, cfg, picked, placed=frozenset()):
    """Motion rows of one CFG: its sequences, per-model clips and problems."""
    text = browser._read_entry(cfg) or ""
    row = {"cfg": cfg, "sequences": [], "models": [], "cloth": 0,
           "played": None, "problems": []}
    if not text:
        row["problems"].append("CFG unreadable")
        return row
    names = browser._sequence_name_tables()[0]
    sequences = cfg_text.cfg_sequences(text)
    played, entries = cfg_text.cfg_default_plays(text, picked, log=False)
    row["played"] = played["id"] if played else None
    for sequence in sequences:
        row["sequences"].append({
            "id": sequence["id"], "name": names.get(sequence["id"], ""),
            "looped": sequence["looped"], "speed": sequence["speed"],
            "length": round(sequence["length"], 2), "clips": len(sequence["clips"]),
            "particles": len(sequence["particles"]), "sounds": len(sequence["sounds"]),
            "conditions": sequence["conditions"],
            "played": bool(played) and sequence["id"] == played["id"]})
    for index, model in enumerate(cfg_text.cfg_model_meshes(cfg, text)):
        if not model:
            continue
        own = cfg_text.cfg_model_animation_entries(text, index)
        raw, timing = cfg_text.cfg_default_animation(text, index, picked)
        clip_key = posixpath.normpath(raw.replace("\\", "/")).lower() if raw else ""
        found = bool(clip_key) and clip_key in browser.entries
        entry = {"index": index, "model": model, "animations": len(own),
                 "clip": raw, "clip_found": found,
                 "clips_in_play": len((timing or {}).get("clips") or ())}
        row["models"].append(entry)
        name = posixpath.basename(model)
        if raw and not found:
            row["problems"].append(f"model {index} {name}: clip {raw} is not in the archives")
        drawn = posixpath.normpath(model.replace("\\", "/")).lower() in placed
        entry["drawn"] = drawn
        if own and not raw and played is not None and drawn:
            # A model the package draws while its sequence leaves it still
            # (an actor's spare tools are hidden instead, so not listed).
            row["problems"].append(
                f"model {index} {name}: has {len(own)} animation(s) but sequence "
                f"{played['id']} plays none of them (stands still)")
    row["cloth"] = sum(1 for block in _blocks(text, "Clothes")
                       if cfg_text.cloth_record(block) is not None)
    return row


def _blocks(text, section):
    """The top-level <Config> blocks of one CFG section."""
    start = text.find(f"<{section}>")
    end = text.find(f"</{section}>", start)
    if start < 0 or end < 0:
        return []
    body = text[start + len(section) + 2:end]
    parts = body.split("<Config>")
    return ["<Config>" + part for part in parts[1:]]


def build(browser, cfg_path, package_report=None, trace_id=""):
    """The motion report of *cfg_path*'s whole package (a dict)."""
    started = time.perf_counter()
    trace_id = trace_id or _trace_id()
    generated_at = time.strftime("%Y-%m-%dT%H:%M:%S")
    if debug_tools is not None:
        debug_tools.log("package-motion", "begin", trace_id=trace_id, cfg=cfg_path)
    report = {"schema": 1, "debugger": "motion", "trace_id": trace_id,
              "generated_at": generated_at, "cfg": cfg_path, "cfgs": [],
              "problems": [], "issues": [], "sources": [], "notes": []}
    package_report = package_report or {}
    picked = browser._picked_sequence()
    game = getattr(getattr(browser, "app", None), "game", "")
    owners, known = [], set()

    def add_owner(owner):
        # A CFG path (a decal or marker placement has a tuple); a file and its
        # copy are one (cfg_twins).
        if isinstance(owner, str) and owner.lower().endswith(".cfg"):
            name = cfg_twins.source_name(owner, game)
            if name not in known:
                known.add(name)
                owners.append(owner)

    add_owner(cfg_path)
    for row in package_report.get("placement_rows") or ():
        add_owner(row.get("owner") if isinstance(row, dict) else None)
    if len(owners) == 1:
        instances = browser._collect_cfg_package_nodes(
            cfg_path, include_props=True, trace_id=trace_id)
        for _path, owner, *_rest in instances:
            add_owner(owner)
    placed = {}
    for row in package_report.get("placement_rows") or ():
        owner = row.get("owner")
        if not isinstance(owner, str):
            continue
        rdm = posixpath.normpath(str(row.get("rdm") or "").replace("\\", "/")).lower()
        placed.setdefault(cfg_twins.source_name(owner, game), set()).add(rdm)
    try:
        # The .fc names the data/ files, the package the copies it opened.
        actor_cfgs = {cfg_twins.source_name(cfg, game) for cfg, *_rest in browser._feedback_actor_cfgs(cfg_path, trace_id, cfg_path)
                      if cfg}
    except Exception:  # noqa: BLE001 - a diagnostic reports, it does not abort
        actor_cfgs = set()
    report["sources"].append({
        "kind": "viewer", "api": "package_debug", "placements":
            len(package_report.get("placement_rows") or ()),
        "package_trace": package_report.get("trace_id", "")})
    report["sources"].append({
        "kind": "viewer", "api": "_feedback_actor_cfgs",
        "actor_cfgs": len(actor_cfgs)})
    for cfg in owners:
        # A feedback actor plays the .fc's sequences, not its CFG default:
        # its steps are checked in the feedback section instead.
        is_actor = cfg_twins.source_name(cfg, game) in actor_cfgs
        row = _cfg_motion(browser, cfg, picked,
                          frozenset() if is_actor else frozenset(
                              placed.get(cfg_twins.source_name(cfg, game), ())))
        row["feedback_actor"] = is_actor
        report["cfgs"].append(row)
        for problem in row["problems"]:
            message = f"{posixpath.basename(cfg)}: {problem}"
            report["problems"].append(message)
            report["issues"].append(_issue(
                _issue_code(problem), message, cfg=cfg, problem=problem))
    try:
        report["asset_default_sequence"] = browser._asset_default_sequence(cfg_path, trace_id)
    except Exception:  # noqa: BLE001 - a diagnostic reports, it does not abort
        report["asset_default_sequence"] = None
    if picked is not None:
        report["notes"].append(f"sequence {picked} picked in the viewer replaces the default")
    report["duration_ms"] = round((time.perf_counter() - started) * 1000.0, 1)
    report["issue_count"] = len(report["issues"])
    report["sources"].append({
        "kind": "cfg", "path": cfg_path, "owners": len(owners),
        "cfgs": len(report["cfgs"]),
        "sequences": sum(len(row.get("sequences", ())) for row in report["cfgs"]),
        "models": sum(len(row.get("models", ())) for row in report["cfgs"]),
        "asset_default_sequence": report.get("asset_default_sequence")})
    if debug_tools is not None:
        debug_tools.log("package-motion", "done", trace_id=trace_id, cfg=cfg_path,
                        ms=report["duration_ms"], cfgs=len(report["cfgs"]),
                        issues=len(report["issues"]))
    return report


def format_text(report):
    """Plain text: problems, then each CFG's sequences and model clips."""
    lines = [f"Package motion: {report['cfg']}",
             f"Trace: {report.get('trace_id', '')} | debugger=motion"
             f" | schema={report.get('schema', 1)}",
             f"Generated: {report.get('generated_at', '')} | duration: "
             f"{report.get('duration_ms', 0)} ms",
             f"Issues: {report.get('issue_count', len(report.get('issues', [])))}",
             ""]
    problems = list(dict.fromkeys(report["problems"]))
    lines.append(f"Problems: {len(problems)}" if problems else "Problems: none found")
    lines.extend("  " + problem for problem in problems)
    lines.extend("  note: " + note for note in report["notes"])
    if report.get("asset_default_sequence") is not None:
        lines.append(f"  asset DefaultSequence -> sequence {report['asset_default_sequence']}")
    for row in report["cfgs"]:
        played = row["played"]
        actor = " (feedback actor: plays the .fc's sequences)" if row.get("feedback_actor") else ""
        lines += ["", f"--- {row['cfg']}{actor}",
                  f"  plays sequence {played if played is not None else '(none: first clip alone)'}"
                  f", {len(row['sequences'])} sequence(s), cloth blocks {row['cloth']}"]
        for sequence in row["sequences"]:
            mark = " <- played" if sequence["played"] else ""
            name = f" {sequence['name']}" if sequence["name"] else ""
            lines.append(
                f"    seq {sequence['id']}{name}: {'loop' if sequence['looped'] else 'once'}"
                f" x{sequence['speed']:g}, {sequence['length']} s, clips {sequence['clips']},"
                f" particles {sequence['particles']}, sounds {sequence['sounds']},"
                f" condition bits {sequence['conditions']}{mark}")
        for model in row["models"]:
            if not model["animations"]:
                continue
            clip = posixpath.basename(model["clip"]) if model["clip"] else "none (still)"
            clip += "" if model.get("drawn", True) else ", not drawn"
            missing = "" if model["clip_found"] or not model["clip"] else " MISSING"
            lines.append(f"    model {model['index']} {posixpath.basename(model['model'])}:"
                         f" {model['animations']} animation(s), plays {clip}{missing}")
    return "\n".join(lines)
