"""Triage and summarize Anno Asset Browser logs and runtime environment.

Reads logs/problems.log (or --log), groups repeating ERROR/WARN entries by
tag, message, and root-cause exception, summarizes recent logs/traces/*.txt
files, and checks optional runtime dependencies.

Usage:
    python tools/dev/debug_summary.py
    python tools/dev/debug_summary.py --top 30
    python tools/dev/debug_summary.py --log logs/problems.log --json
"""
from __future__ import annotations

import argparse
import collections
import importlib.util
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEFAULT_LOG_DIR = os.path.join(ROOT, "logs")

_LINE_RE = re.compile(
    r"^(?P<time>\d{2}:\d{2}:\d{2}\.\d{3})\s+"
    r"(?P<level>ERROR|WARN|INFO)\s+"
    r"\[(?P<tag>[^\]]+)\]\s+"
    r"(?P<rest>.*)$"
)
_EXC_TAIL_RE = re.compile(r"([A-Za-z_][A-Za-z0-9_.]*(?:Error|Exception):[^|]+)")
_ASSET_RE = re.compile(r"\(asset ([^)]+)\)\s*$")
_SESSION_RE = re.compile(r"^===\s+(?P<stamp>\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2})\s+session=(?P<id>\S+)\s+===$")


def _extract_signature(level: str, tag: str, rest: str) -> tuple[str, str]:
    """Return a stable (grouping_key, short_sample) for a log line."""
    # Separate trailing "(asset ...)" context if present.
    rest_clean = _ASSET_RE.sub("", rest).strip()

    # For exception lines, group by the final exception type + message.
    if rest_clean.startswith("exception ") and "error='" in rest_clean:
        unescaped = rest_clean.replace("\\'", "'")
        matches = _EXC_TAIL_RE.findall(unescaped)
        if matches:
            root = re.split(r"'\s+[a-z_][a-z0-9_]*=", matches[-1], maxsplit=1)[0].strip()
            return f"{level} [{tag}] exception -> {root}", rest_clean[:220]

    # Otherwise keep up to the first key=value field.
    msg = re.split(r"\s+[a-z_][a-z0-9_]*=", rest_clean, maxsplit=1)[0].strip()
    if tag == "health":
        im = re.search(r"issue=(?:'([^:']+)|\"([^:\"]+))", rest_clean)
        if im:
            kind = (im.group(1) or im.group(2)).strip()
            return f"{level} [{tag}] {msg} -> {kind}", rest_clean[:220]
    if tag in ("effects", "deps", "markers"):
        rm = re.search(r"reason=(?:'([^']+)'|\"([^\"]+)\")", rest_clean)
        if rm:
            reason = re.sub(r"\d+", "N", (rm.group(1) or rm.group(2)).strip())
            return f"{level} [{tag}] {msg} -> {reason}", rest_clean[:220]
    return f"{level} [{tag}] {msg}", rest_clean[:220]


def summarize_problems(path: str, latest_session: bool = False) -> dict:
    """Group ERROR and WARN lines from a problems.log file.

    When *latest_session* is True and session banner lines are present, only
    entries after the final ``=== YYYY-MM-DD HH:MM:SS session=... ===`` banner
    are counted.
    """
    if not os.path.isfile(path):
        return {
            "path": path,
            "exists": False,
            "total": 0,
            "errors": 0,
            "warnings": 0,
            "sessions": 0,
            "latest_session": None,
            "groups": [],
        }

    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        lines = fh.readlines()

    sessions = []
    last_session_idx = -1
    for idx, raw in enumerate(lines):
        sm = _SESSION_RE.match(raw.strip())
        if sm:
            sessions.append({"stamp": sm.group("stamp"), "id": sm.group("id")})
            last_session_idx = idx

    if latest_session and last_session_idx >= 0:
        lines = lines[last_session_idx + 1:]

    counts: collections.Counter[str] = collections.Counter()
    samples: dict[str, str] = {}
    assets: dict[str, set[str]] = collections.defaultdict(set)
    errors = 0
    warnings = 0

    for raw in lines:
        line = raw.strip()
        if not line:
            continue
        m = _LINE_RE.match(line)
        if not m:
            continue
        level = m.group("level")
        tag = m.group("tag")
        rest = m.group("rest")
        if level == "ERROR":
            errors += 1
        elif level == "WARN":
            warnings += 1
        else:
            continue

        key, sample = _extract_signature(level, tag, rest)
        counts[key] += 1
        samples.setdefault(key, sample)
        am = _ASSET_RE.search(rest)
        if am and len(assets[key]) < 5:
            assets[key].add(am.group(1))

    groups = []
    for key, count in counts.most_common():
        groups.append({
            "signature": key,
            "count": count,
            "sample": samples[key],
            "assets": sorted(assets.get(key, ())),
        })

    return {
        "path": path,
        "exists": True,
        "total": errors + warnings,
        "errors": errors,
        "warnings": warnings,
        "unique": len(groups),
        "sessions": len(sessions),
        "latest_session": sessions[-1] if sessions else None,
        "latest_session_only": bool(latest_session and last_session_idx >= 0),
        "groups": groups,
    }


def summarize_traces(trace_dir: str, limit: int = 10) -> list[dict]:
    """Read header stats from the newest trace files in logs/traces."""
    if not os.path.isdir(trace_dir):
        return []
    files = sorted(f for f in os.listdir(trace_dir) if f.endswith(".txt"))[-limit:]
    out = []
    for name in reversed(files):
        full = os.path.join(trace_dir, name)
        asset = name
        result = ""
        trace_id = ""
        started = ""
        duration = ""
        try:
            with open(full, "r", encoding="utf-8", errors="replace") as fh:
                for _ in range(20):
                    line = fh.readline()
                    if not line:
                        break
                    if line.startswith("Asset   :"):
                        asset = line.split(":", 1)[1].strip()
                    elif line.startswith("Trace   :"):
                        trace_id = line.split(":", 1)[1].strip()
                    elif line.startswith("Started :"):
                        started = line.split(":", 1)[1].strip()
                    elif line.startswith("Duration:"):
                        duration = line.split(":", 1)[1].strip()
                    elif line.startswith("Result  :"):
                        result = line.split(":", 1)[1].strip()
                        break
        except OSError:
            result = "(unreadable)"
        out.append({"file": name, "asset": asset, "result": result,
                    "trace_id": trace_id, "started": started,
                    "duration": duration})
    return out


def check_environment(log_dir: str) -> dict:
    """Report Python version, optional packages, and log file sizes."""
    modules = ["PIL", "numpy", "OpenGL", "tkinter"]
    deps = {name: importlib.util.find_spec(name) is not None for name in modules}
    log_sizes = {}
    for fname in ("debug.log", "problems.log"):
        fpath = os.path.join(log_dir, fname)
        if os.path.isfile(fpath):
            log_sizes[fname] = os.path.getsize(fpath)
    return {
        "python": sys.version.split()[0],
        "executable": sys.executable,
        "dependencies": deps,
        "log_sizes_bytes": log_sizes,
    }


def _print_report(report: dict, top: int) -> None:
    env = report["environment"]
    print("== ENVIRONMENT ==")
    print(f"Python     : {env['python']} ({env['executable']})")
    dep_str = ", ".join(
        f"{name}={'OK' if ok else 'MISSING'}" for name, ok in env["dependencies"].items()
    )
    print(f"Packages   : {dep_str}")
    if env["log_sizes_bytes"]:
        sizes = ", ".join(f"{k}={v:,} B" for k, v in env["log_sizes_bytes"].items())
        print(f"Log sizes  : {sizes}")
    print()

    prob = report["problems"]
    print(f"== PROBLEMS ({prob['path']}) ==")
    if not prob["exists"]:
        print("(file not found)")
    else:
        scope = ""
        if prob.get("latest_session"):
            ls = prob["latest_session"]
            mode = "latest session only" if prob.get("latest_session_only") else f"{prob['sessions']} session(s)"
            scope = f" [{mode}, latest={ls['stamp']} {ls['id']}]"
        print(
            f"Total: {prob['total']} ({prob['errors']} errors, {prob['warnings']} warnings) "
            f"across {prob['unique']} unique pattern(s){scope}"
        )
        print()
        for item in prob["groups"][:top]:
            print(f"  {item['count']:5d}x  {item['signature']}")
            if item["assets"]:
                print(f"          assets: {', '.join(item['assets'][:3])}")
    print()

    traces = report["traces"]
    print("== RECENT TRACES ==")
    if not traces:
        print("(none)")
    else:
        for tr in traces:
            extra = f" [trace {tr['trace_id']}]" if tr.get("trace_id") else ""
            duration = f" {tr['duration']}" if tr.get("duration") else ""
            print(f"  {tr['file']}: {tr['result']}{duration} ({tr['asset']}){extra}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Summarize Anno Asset Browser debug logs.")
    parser.add_argument("--log", default=os.path.join(DEFAULT_LOG_DIR, "problems.log"),
                        help="Path to problems.log (default: logs/problems.log)")
    parser.add_argument("--traces", default=os.path.join(DEFAULT_LOG_DIR, "traces"),
                        help="Path to traces directory (default: logs/traces)")
    parser.add_argument("--top", type=int, default=20,
                        help="Maximum number of grouped patterns to display")
    parser.add_argument("--trace-limit", type=int, default=10,
                        help="Maximum number of recent traces to display")
    parser.add_argument("--json", action="store_true",
                        help="Output machine-readable JSON")
    parser.add_argument("--latest-session", action="store_true",
                        help="Only summarize entries after the last session banner in problems.log")
    args = parser.parse_args(argv)

    log_dir = os.path.dirname(os.path.abspath(args.log))
    report = {
        "environment": check_environment(log_dir),
        "problems": summarize_problems(args.log, latest_session=args.latest_session),
        "traces": summarize_traces(args.traces, limit=args.trace_limit),
    }

    if args.json:
        print(json.dumps(report, indent=2))
    else:
        _print_report(report, top=args.top)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
