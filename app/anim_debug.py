"""Animation debugger: what each feedback actor plays and where every number
comes from, so a wrong-looking animation can be traced instead of guessed.

``build(browser, cfg_path)`` plans the .fc beside *cfg_path* in every
feedback state it defines (Work, LowProductivity, ...) the way the viewer
does, and tags each step's duration with its source:

* DATA      read from game files (a wait's min/max, a known clip length,
            the actor asset's ForwardSpeed).
* ENGINE    a constant decoded from the exe (the 1.2 s show/hide fade).
* STAND-IN  the viewer's guess, because the real value was not found
            (a play without a clip uses 2 s, a walk without an asset speed
            uses the 5 unit/s stand-in, a turn without an asset
            TurnSpeedInPlace uses 180 degrees a second).

Problems are listed first: actors without a model CFG, sequences the actor's
CFG has no clip for, steps that run on a stand-in, and walks so short they
look like a jump. ``format_text(report)`` renders it for the Debug window.
"""

import posixpath
import time

import feedback_actors
from feedback_timeline import EngineTimeline

try:
    import debug_tools
except Exception:  # noqa: BLE001 - diagnostics must also run standalone
    debug_tools = None

# A walk shorter than this looks like the actor jumps rather than walks.
JUMP_SECONDS = 0.35


def _trace_id(prefix="anim-debug"):
    if debug_tools is not None:
        return debug_tools.new_trace(prefix)
    return f"{prefix}-{time.time_ns():x}"


def _issue_code(flag):
    low = flag.lower()
    if "has no sequence" in low:
        return "ANIM_STEP_NO_SEQUENCE"
    if "no asset walk speed" in low:
        return "ANIM_WALK_STANDIN"
    if "looks like a jump" in low:
        return "ANIM_WALK_JUMP"
    return "ANIM_STEP_FLAG"


def _issue(code, message, **evidence):
    return {"code": code, "severity": "WARN", "message": message,
            "evidence": evidence}


def _state_names(document):
    names = set()
    for config in document.configs:
        names.update(key for key in config.loops
                     if 0 <= key < len(feedback_actors.SEQUENCE_TYPES))
    return [feedback_actors.SEQUENCE_TYPES[key] for key in sorted(names)]


def _run_seconds(steps):
    """Per step, the seconds of the walk run it belongs to (consecutive
    joined walk legs, which the engine plans as one path), else its own."""
    totals = [step.duration for step in steps]
    start = 0
    for index in range(1, len(steps) + 1):
        joined = (index < len(steps) and feedback_actors._plain_walk(steps[index])
                  and feedback_actors._plain_walk(steps[index - 1])
                  and steps[index].position == steps[index - 1].end_position)
        if not joined:
            run = sum(step.duration for step in steps[start:index])
            for inside in range(start, index):
                totals[inside] = run if feedback_actors._plain_walk(steps[inside]) \
                    else steps[inside].duration
            start = index
    return totals


def _step_row(step, clip_seconds, walk_speed, run_seconds=None, turn_speed=None):
    """One step as a dict with its duration's source and any flag. A walk
    is flagged as a jump when its whole run (*run_seconds*) is that short:
    a short leg inside a longer path is crossed without stopping."""
    row = {"at": round(step.at, 2), "seconds": round(step.duration, 2),
           "kind": step.kind, "sequence": step.sequence,
           "from": step.start_dummy, "to": step.target_dummy,
           "visible": bool(step.visible), "source": "DATA", "flag": ""}
    if step.kind in ("play", "idle") and step.sequence not in (None, feedback_actors.NO_SEQUENCE):
        if clip_seconds(step.sequence) is None:
            # Count-based steps on a missing sequence last 0 and are dropped
            # (BRDI/BRDO vfunc2); a time-based one still waits its time.
            row["flag"] = (f"actor's CFG has no sequence {step.sequence}: the engine "
                           f"waits {step.duration:.1f} s without starting a new clip")
    elif step.kind == "walk":
        if walk_speed is None:
            row["source"] = "STAND-IN"
            row["flag"] = (f"no asset walk speed: "
                           f"{feedback_actors.WALK_SPEED_METRES_PER_SECOND:g} unit/s assumed")
        elif (step.duration if run_seconds is None else run_seconds) < JUMP_SECONDS:
            row["flag"] = f"walk of {step.duration:.2f} s looks like a jump"
    elif step.kind == "turn":
        row["source"] = "DATA" if turn_speed else "STAND-IN"
    elif step.kind == "show":
        row["source"] = "ENGINE"
    return row


def _record_rows(timeline, clip_seconds):
    """The rows of an 1800 record (feedback_timeline.EngineTimeline): what it
    plays and, between, when it walks or turns; all planned from game data."""
    rows = []
    for entry in timeline.cycle_extras():
        flag = ""
        if (entry["visible"] and entry["sequence"] > 0
                and not clip_seconds(entry["sequence"])):
            flag = (f"actor's CFG has no sequence {entry['sequence']}: the engine "
                    "starts no new clip")
        rows.append(_record_row(entry["at"], entry["duration"], "play", entry["sequence"],
                                entry["visible"], flag))
    for begin, end, kind in timeline.movements():
        rows.append(_record_row(begin, end - begin, kind, None,
                                timeline.opacity_at(begin) > 0.0, ""))
    return sorted(rows, key=lambda row: row["at"])


def _record_row(at, seconds, kind, sequence, visible, flag):
    return {"at": round(at, 2), "seconds": round(seconds, 2), "kind": kind,
            "sequence": sequence, "from": "", "to": "", "visible": bool(visible),
            "source": "DATA", "flag": flag}


def _plan(browser, document, state, cfg_path, by_guid, trace_id):
    """The plan the viewer would show for *state*."""
    return browser._feedback_plan(document, feedback_actors.SEQUENCE_TYPES.index(state),
                                  cfg_path, by_guid, trace_id)


def build(browser, cfg_path, trace_id=""):
    """The animation report for *cfg_path*'s feedback actors (a dict)."""
    started = time.perf_counter()
    trace_id = trace_id or _trace_id()
    generated_at = time.strftime("%Y-%m-%dT%H:%M:%S")
    if debug_tools is not None:
        debug_tools.log("anim-debug", "begin", trace_id=trace_id, cfg=cfg_path)
    report = {"schema": 1, "debugger": "animation", "trace_id": trace_id,
              "generated_at": generated_at, "cfg": cfg_path,
              "fc": feedback_actors.fc_path(cfg_path),
              "states": [], "problems": [], "issues": [], "sources": []}
    document = browser._feedback_document(cfg_path, trace_id)
    if document is None:
        message = ("no readable .fc beside the CFG: nothing animates "
                   "through feedback")
        report["problems"].append(message)
        report["issues"].append(_issue(
            "ANIM_NO_FC", message, fc=report["fc"], cfg=cfg_path))
        report["duration_ms"] = round((time.perf_counter() - started) * 1000.0, 1)
        report["issue_count"] = len(report["issues"])
        report["sources"].append({
            "kind": "game-data", "path": report["fc"], "readable": False})
        if debug_tools is not None:
            debug_tools.log("anim-debug", "done", trace_id=trace_id, cfg=cfg_path,
                            ms=report["duration_ms"], issues=len(report["issues"]),
                            fc_readable=False)
        return report
    index, index_status, index_path, index_archive = browser._asset_guid_index_for_game(trace_id)
    report["sources"].append({
        "kind": "game-data", "path": report["fc"], "readable": True})
    report["sources"].append({
        "kind": "game-data", "api": "_asset_guid_index_for_game",
        "status": index_status, "path": index_path, "archive": index_archive,
        "entries": len(index or ())})
    by_guid = browser._feedback_variations(index)
    speeds = browser._actor_forward_speeds()
    turn_speeds = browser._movement_numbers("turn_in_place")
    report["sources"].append({
        "kind": "game-data", "api": "_actor_forward_speeds",
        "entries": len(speeds or ())})
    report["sources"].append({
        "kind": "game-data", "api": "_movement_numbers",
        "field": "turn_in_place", "entries": len(turn_speeds or ())})
    chosen = feedback_actors.SEQUENCE_TYPES[browser._feedback_state_type(cfg_path, document)]
    for state in _state_names(document):
        plan = _plan(browser, document, state, cfg_path, by_guid, trace_id)
        actors = []
        for actor in plan.actors:
            variations = by_guid.get(str(actor.guid)) or ()
            cfg = (variations[feedback_actors.variation_index(actor.variation, len(variations))][1]
                   if variations else "")
            walk_speed = speeds.get(actor.guid) if speeds else None
            turn_speed = turn_speeds.get(actor.guid)

            def clip_seconds(sequence, _actor=actor):
                return browser._feedback_sequence_seconds(
                    by_guid, _actor.guid, _actor.variation, sequence, trace_id)

            timeline = actor.timeline
            if isinstance(timeline, EngineTimeline):
                steps = _record_rows(timeline, clip_seconds)
            else:
                timeline_steps = list(timeline.steps) if timeline else []
                steps = [_step_row(step, clip_seconds, walk_speed, run, turn_speed)
                         for step, run in zip(timeline_steps, _run_seconds(timeline_steps))]
            entry = {"guid": actor.guid, "cfg": cfg, "config": actor.config,
                     "index": actor.index, "dummy": actor.dummy,
                     "start_sequence": actor.sequence_id, "walk_speed": walk_speed,
                     "loop_seconds": round(timeline.total_length, 2) if timeline else 0.0,
                     "steps": steps}
            actors.append(entry)
            label = f"{state}: actor {actor.guid} (config {actor.config} #{actor.index})"
            if not cfg:
                message = f"{label}: GUID has no model CFG, not drawn"
                report["problems"].append(message)
                report["issues"].append(_issue(
                    "ANIM_ACTOR_NO_MODEL", message, state=state, guid=actor.guid,
                    config=actor.config, index=actor.index, dummy=actor.dummy))
            else:
                for row in steps:
                    if row["flag"]:
                        message = f"{label} at {row['at']} s: {row['flag']}"
                        report["problems"].append(message)
                        report["issues"].append(_issue(
                            _issue_code(row["flag"]), message, state=state,
                            guid=actor.guid, config=actor.config, at=row["at"],
                            seconds=row["seconds"], kind=row["kind"],
                            sequence=row["sequence"], source=row["source"]))
        report["states"].append({"state": state, "shown_in_viewer": state == chosen,
                                 "actors": actors,
                                 "skipped": [f"config {number}: {reason}"
                                             for number, reason in plan.skipped]})
    report["duration_ms"] = round((time.perf_counter() - started) * 1000.0, 1)
    report["issue_count"] = len(report["issues"])
    if debug_tools is not None:
        debug_tools.log("anim-debug", "done", trace_id=trace_id, cfg=cfg_path,
                        ms=report["duration_ms"], states=len(report["states"]),
                        actors=sum(len(s["actors"]) for s in report["states"]),
                        issues=len(report["issues"]))
    return report


def format_text(report):
    """Plain text: problems first, then every state's actors step by step."""
    lines = [f"Animation debug: {report['cfg']}",
             f"Trace: {report.get('trace_id', '')} | debugger=animation"
             f" | schema={report.get('schema', 1)}",
             f"Generated: {report.get('generated_at', '')} | duration: "
             f"{report.get('duration_ms', 0)} ms",
             f".fc: {report['fc']}"]
    for source in report.get("sources", ()):
        detail = ", ".join(
            f"{key}={value}" for key, value in source.items()
            if key not in ("kind", "api", "path") and value not in ("", None, {}))
        lines.append(f"Source: {source.get('kind', '?')} "
                     f"{source.get('api') or source.get('path') or ''}"
                     + (f" ({detail})" if detail else ""))
    lines.append("")
    problems = report["problems"]
    lines.append(f"Problems: {len(problems)}" if problems else "Problems: none found")
    seen = set()
    for problem in problems:
        if problem not in seen:
            seen.add(problem)
            lines.append("  " + problem)
    lines += ["", "Sources: DATA = game files, ENGINE = decoded from the exe, "
              "STAND-IN = viewer guess"]
    for state in report["states"]:
        mark = "  <- the viewer shows this state" if state["shown_in_viewer"] else ""
        lines += ["", f"=== {state['state']}{mark}"]
        for skipped in state["skipped"]:
            lines.append(f"  skipped {skipped}")
        for actor in state["actors"]:
            speed = (f"{actor['walk_speed']:g} unit/s" if actor["walk_speed"]
                     else "stand-in")
            lines.append(
                f"  actor {actor['guid']} {posixpath.basename(actor['cfg']) or '(no CFG)'}"
                f" at {actor['dummy'] or 'origin'}, starts {actor['start_sequence']},"
                f" walk speed {speed}, loop {actor['loop_seconds']} s")
            for row in actor["steps"]:
                where = (f" {row['from']}->{row['to']}" if row["from"] or row["to"] else "")
                sequence = (f" seq {row['sequence']}"
                            if row["sequence"] not in (None, feedback_actors.NO_SEQUENCE)
                            else "")
                hidden = "" if row["visible"] else " hidden"
                flag = f"   !! {row['flag']}" if row["flag"] else ""
                lines.append(f"    {row['at']:7.2f} {row['seconds']:6.2f}s {row['kind']:<6}"
                             f"{sequence}{where}{hidden} [{row['source']}]{flag}")
    return "\n".join(lines)
