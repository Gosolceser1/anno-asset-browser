"""Diagnostics for Anno Asset Browser.

Everything writes to logs/debug.log (rotated) and can also be dumped into a
self-contained report. No dialogs are created by this module.
"""
from __future__ import annotations

import datetime as _dt
import os
import platform
import re
import shutil
import sys
import threading
import time
import traceback

import glb_io
import triangle_census

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def _run_by_a_script(command):
    """True when *command* (``sys.argv[0]``) is a Python script other than the
    app's own, or one read from standard input ("-")."""
    if command == "-":
        return True
    if not command.lower().endswith((".py", ".pyw")):
        return False        # the app's helpers ("-c"), Blender, a frozen build
    folder = os.path.dirname(os.path.realpath(command))
    app = os.path.dirname(os.path.realpath(__file__))
    return os.path.normcase(folder) != os.path.normcase(app)


def _log_dir():
    override = os.environ.get("ANNO_RDA_LOG_DIR")
    if override:
        return override
    # Test runs use fake example assets; keep them out of the real log.
    if "unittest" in os.path.basename(sys.argv[0] if sys.argv else ""):
        import tempfile
        return os.path.join(tempfile.gettempdir(), "anno-rda-extract-test-logs")
    # A script that borrows the app's code would push the user's own sessions
    # out of the rotating log: it shares the folder of tools/ (project_paths).
    if _run_by_a_script(sys.argv[0] if sys.argv else ""):
        return os.path.join(ROOT, "logs", "tools")
    return os.path.join(ROOT, "logs")


LOG_DIR = _log_dir()
LOG_PATH = os.path.join(LOG_DIR, "debug.log")
LOCK = threading.Lock()
# The daemon log flusher must always be a real OS thread. Tests (and some
# callers) temporarily replace threading.Thread with an inline shim for
# browser workers; running the flusher's endless loop inline would hang.
_REAL_THREAD = threading.Thread
_VERBOSE = False
_STARTED = time.time()
_SESSION_ID = f"{os.getpid()}-{time.time_ns():x}"


def start(verbose=False):
    global _VERBOSE, _SESSION_ID
    _VERBOSE = bool(verbose)
    _SESSION_ID = f"{os.getpid()}-{time.time_ns():x}"
    os.makedirs(LOG_DIR, exist_ok=True)
    _rotate_if_large(4 * 1024 * 1024)
    try:
        stamp = _dt.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
        with open(PROBLEMS_PATH, "a", encoding="utf-8") as fh:
            fh.write(f"=== {stamp} session={_SESSION_ID} ===\n")
    except OSError as exc:
        _note_stderr("problems-start", f"problems log header write failed: {type(exc).__name__}: {exc}")
    log("debug", "session start", session_id=_SESSION_ID, python=sys.version.split()[0],
        platform=platform.platform(), cwd=os.getcwd(),
        frozen=bool(getattr(sys, "frozen", False)))
    return LOG_PATH


ROTATE_BYTES = 16 * 1024 * 1024
_WRITES = 0


def _rotate_if_large(limit):
    """debug.log -> .1 -> .2; keeps the two previous logs."""
    try:
        if os.path.isfile(LOG_PATH) and os.path.getsize(LOG_PATH) > limit:
            if os.path.isfile(LOG_PATH + ".1"):
                os.replace(LOG_PATH + ".1", LOG_PATH + ".2")
            os.replace(LOG_PATH, LOG_PATH + ".1")
    except OSError as exc:
        # The log being rotated cannot record its own rotation failure.
        _note_stderr("rotate", f"debug log rotation failed: {type(exc).__name__}: {exc}")


_NOTED = set()


def _note_stderr(key, message):
    """One-line, never-fatal stderr note (once per *key* per process) for
    failures that cannot be written to the log they concern."""
    if key in _NOTED:
        return
    _NOTED.add(key)
    try:
        print(f"[debug_tools] {message}", file=sys.stderr, flush=True)
    except (OSError, ValueError, AttributeError):
        pass  # no usable stderr (e.g. pythonw); nothing else is left to report to


# Pruning of stamped log artefacts: newest-first by name (names start with a
# YYYYMMDD-HHMMSS stamp, so name order is time order).
BLENDER_CHECK_KEEP_RUNS = 10  # newest logs/blender-check run folders kept whole
BLENDER_CHECK_RUN_NAME = re.compile(r"^\d{8}-\d{6}-\w+$")
DIAGNOSTICS_KEEP = 40  # newest logs/diagnostics-*.txt reports kept
DIAGNOSTICS_NAME = re.compile(r"^diagnostics-\d{8}-\d{6}\.txt$")


def stale_names(names, pattern, keep):
    """Names matching *pattern* that fall outside the newest *keep* (pure)."""
    matching = sorted(name for name in names if pattern.match(name))
    return matching[:-keep] if keep > 0 else matching


def prune_stamped(folder, pattern, keep, kind):
    """Delete the stale stamped entries of *folder*; returns the removed paths.

    *kind* is "dir" or "file"; entries of the other kind are never touched, and
    names not matching *pattern* are never considered. Each removal and each
    failure is logged.
    """
    want_dir = kind == "dir"
    try:
        names = [name for name in os.listdir(folder)
                 if os.path.isdir(os.path.join(folder, name)) == want_dir]
    except OSError as exc:
        log("debug", "log prune skipped: folder unreadable", path=folder,
            error=f"{type(exc).__name__}: {exc}", level="WARN")
        return []
    removed = []
    for name in stale_names(names, pattern, keep):
        path = os.path.join(folder, name)
        try:
            if want_dir:
                shutil.rmtree(path)
            else:
                os.remove(path)
        except OSError as exc:
            log("debug", "could not remove old log entry", path=path,
                error=f"{type(exc).__name__}: {exc}", level="WARN")
            continue
        removed.append(path)
    if removed:
        log("debug", "old log entries removed", folder=folder, kept=keep,
            removed=[os.path.basename(path) for path in removed])
    return removed


def is_verbose():
    return _VERBOSE


def new_trace(prefix="trace"):
    """Create an operation ID that can join events across worker threads."""
    return f"{prefix}-{_SESSION_ID}-{time.monotonic_ns():x}"


_ERROR_WORDS = ("failed", "exception", "traceback", "crash", "gl error", "error:")
_WARN_WORDS = ("unmapped", "not found", "unresolved", "exceed", "missing", "unavailable",
               "not used", "animation off", "fall back", "falls back", "mismatch",
               "partial", "skipped", "cannot", "untextured", "more bones", "rejected",
               "warning", "omitted", "unverified", "stay still", "static")
_NOISE_FIELDS = ("session_id", "pid", "thread")


def level_of(tag, message):
    """ERROR / WARN / INFO for a line, from its wording (callers need not pass one)."""
    text = f"{tag} {message}".lower()
    if any(word in text for word in _ERROR_WORDS):
        return "ERROR"
    if any(word in text for word in _WARN_WORDS):
        return "WARN"
    return "INFO"


# One readable file per opened asset (logs/traces): every line logged from
# the moment the preview starts until it has settled, problems first.
_CAPTURE = None
TRACE_DIR = os.path.join(LOG_DIR, "traces")
PROBLEMS_PATH = os.path.join(LOG_DIR, "problems.log")
_TRACE_KEEP = 40


def begin_capture(title, **meta):
    """Start collecting lines for *title*; writes the previous one first."""
    global _CAPTURE
    write_capture()
    meta = dict(meta)
    trace_id = str(meta.get("trace") or meta.get("trace_id") or new_trace("capture"))
    if "trace" not in meta and "trace_id" not in meta:
        meta["trace"] = trace_id
    with LOCK:
        _CAPTURE = {"title": str(title), "meta": meta, "lines": [], "written": False,
                    "started": _dt.datetime.now(), "started_perf": time.perf_counter(),
                    "trace_id": trace_id}


def update_capture(**fields):
    """Attach late metadata (result paths, counts) to the open capture."""
    with LOCK:
        if _CAPTURE is not None and not _CAPTURE.get("written"):
            for key, value in fields.items():
                if key not in ("trace", "trace_id"):
                    _CAPTURE["meta"][key] = value


def capture_trace_id():
    """Trace id of the active capture, or "" when no capture is open."""
    capture = _CAPTURE
    return str(capture.get("trace_id") or "") if capture is not None else ""


def write_capture():
    """Write the current capture to logs/traces; returns its path or ""."""
    global _CAPTURE
    with LOCK:
        capture = _CAPTURE
        if capture is None or capture["written"] or not capture["lines"]:
            return ""
        capture["written"] = True
        lines = list(capture["lines"])
        meta = dict(capture["meta"])
    problems = [line for line in lines if line[13:18] in ("ERROR", "WARN ")]
    errors = sum(1 for line in problems if line[13:18] == "ERROR")
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", os.path.basename(capture["title"]))[:60] or "asset"
    finish = _dt.datetime.now()
    elapsed_ms = (time.perf_counter() - capture.get("started_perf", time.perf_counter())) * 1000.0
    name = capture["started"].strftime("%Y%m%d-%H%M%S") + f"-{safe}.txt"
    path = os.path.join(TRACE_DIR, name)
    trace_id = capture.get("trace_id") or meta.get("trace") or meta.get("trace_id") or ""
    head = [f"Asset   : {capture['title']}",
            f"Trace   : {trace_id}",
            f"Session : {_SESSION_ID}"]
    head += [f"{key:<8}: {value}" for key, value in meta.items()
             if key not in ("trace", "trace_id")]
    head += [f"Started : {capture['started']:%Y-%m-%d %H:%M:%S}",
             f"Finished: {finish:%Y-%m-%d %H:%M:%S}",
             f"Duration: {elapsed_ms:.1f} ms",
             f"Result  : {errors} error(s), {len(problems) - errors} warning(s), "
             f"{len(lines)} line(s)", ""]
    body = (["== PROBLEMS " + "=" * 60] + (problems or ["(none)"]) + [""]
            + ["== TIMELINE " + "=" * 60] + lines)
    try:
        os.makedirs(TRACE_DIR, exist_ok=True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("\n".join(head + body) + "\n")
        old = sorted(f for f in os.listdir(TRACE_DIR) if f.endswith(".txt"))
        for stale in old[:-_TRACE_KEEP]:
            try:
                os.remove(os.path.join(TRACE_DIR, stale))
            except OSError:
                pass
    except OSError:
        return ""
    log("trace", "asset trace written", path=path, errors=errors,
        warnings=len(problems) - errors, trace_id=trace_id,
        lines=len(lines), ms=round(elapsed_ms, 1))
    return path


def log(tag, message, **fields):
    stamp = _dt.datetime.now().strftime("%H:%M:%S.%f")[:-3]
    level = fields.pop("level", None) or level_of(tag, message)
    capture_now = _CAPTURE
    if capture_now is not None and not fields.get("trace_id"):
        trace_now = capture_now.get("trace_id") or capture_now.get("meta", {}).get("trace")
        if trace_now:
            fields["trace_id"] = trace_now
    short = ""
    readable = {key: value for key, value in fields.items() if key not in _NOISE_FIELDS}
    if readable:
        short = " " + " ".join(f"{key}={value!r}" for key, value in readable.items())
    fields.setdefault("session_id", _SESSION_ID)
    fields.setdefault("pid", os.getpid())
    fields.setdefault("thread", threading.current_thread().name)
    detail = ""
    if fields:
        detail = " " + " ".join(f"{key}={value!r}" for key, value in fields.items())
    line = f"{stamp} {level:<5} [{tag}] {message}{detail}"
    readable_line = f"{stamp} {level:<5} [{tag}] {message}{short}"
    global _WRITES
    with LOCK:
        capture = _CAPTURE
        if capture is not None and not capture["written"] and len(capture["lines"]) < 20000:
            capture["lines"].append(readable_line[:4000])
        if level != "INFO":
            try:
                where = f" (asset {capture['title']})" if capture is not None else ""
                with open(PROBLEMS_PATH, "a", encoding="utf-8") as fh:
                    fh.write(readable_line[:4000] + where + "\n")
                if os.path.getsize(PROBLEMS_PATH) > 4 * 1024 * 1024:
                    os.replace(PROBLEMS_PATH, PROBLEMS_PATH + ".1")
            except OSError as exc:
                _note_stderr("problems", "problems log write/rollover failed: "
                             f"{type(exc).__name__}: {exc}")
        _WRITES += 1
        _PENDING.append(line)
        now = time.monotonic()
        if level != "INFO" or len(_PENDING) >= FLUSH_LINES or now - _LAST_FLUSH[0] >= FLUSH_SECONDS:
            _flush_locked(now)
        else:
            _ensure_flusher()
    if _VERBOSE:
        print(line, file=sys.stderr, flush=True)


# Lines are appended in batches: opening debug.log for every line under LOCK
# made every worker thread queue behind the file (a cold 1800 package build:
# ~570 sampled thread-ticks inside log()). Warnings and errors still go out
# at once; the rest within FLUSH_SECONDS, and everything at exit. The file is
# not held open, so another process can still rotate it.
FLUSH_LINES = 64
FLUSH_SECONDS = 0.25
_PENDING = []
_LAST_FLUSH = [0.0]
_FLUSHER = []


def _flush_locked(now=None):
    """Append the queued lines to debug.log; the caller holds LOCK."""
    global _WRITES
    _LAST_FLUSH[0] = time.monotonic() if now is None else now
    if not _PENDING:
        return
    text = "\n".join(_PENDING) + "\n"
    count = len(_PENDING)
    _PENDING.clear()
    if _WRITES // 1000 != (_WRITES - count) // 1000:
        # A long session must not grow the log without bound.
        _rotate_if_large(ROTATE_BYTES)
    try:
        with open(LOG_PATH, "a", encoding="utf-8") as fh:
            fh.write(text)
    except FileNotFoundError:
        # Scripts that never call start() have no log folder yet.
        try:
            os.makedirs(LOG_DIR, exist_ok=True)
            with open(LOG_PATH, "a", encoding="utf-8") as fh:
                fh.write(text)
        except OSError:
            pass
    except OSError:
        pass


def flush():
    """Write every queued log line now."""
    with LOCK:
        _flush_locked()


def _ensure_flusher():
    """Start the background thread that writes quiet periods' lines."""
    if _FLUSHER:
        return
    def run():
        while True:
            time.sleep(FLUSH_SECONDS)
            with LOCK:
                if _PENDING:
                    _flush_locked()
    thread = _REAL_THREAD(target=run, daemon=True)
    _FLUSHER.append(thread)
    thread.start()


import atexit  # noqa: E402 - registered beside the queue it drains
atexit.register(flush)


class Span:
    def __init__(self, tag, message, **fields):
        self.tag = tag
        self.message = message
        self.fields = fields
        self.started = time.perf_counter()

    def __enter__(self):
        log(self.tag, self.message + " …", **self.fields)
        return self

    def __exit__(self, exc_type, exc, tb):
        elapsed = (time.perf_counter() - self.started) * 1000.0
        if exc is None:
            log(self.tag, self.message + " done", ms=round(elapsed, 1), **self.fields)
        else:
            log(self.tag, self.message + " failed", ms=round(elapsed, 1),
                error=f"{exc_type.__name__}: {exc}", **self.fields)
        return False


def span(tag, message, **fields):
    return Span(tag, message, **fields)


def exception(tag, exc_info=None, **fields):
    text = "".join(traceback.format_exception(*(exc_info or sys.exc_info())))
    log(tag, "exception", error=text.strip().replace("\n", " | "), **fields)


def install_tk_handler(root):
    previous = root.report_callback_exception

    def report(exc_type, exc, tb):
        exception("tk", (exc_type, exc, tb))
        try:
            previous(exc_type, exc, tb)
        except Exception:  # noqa: BLE001
            pass

    root.report_callback_exception = report
    try:
        threading.excepthook = lambda args: exception(
            "thread", (args.exc_type, args.exc_value, args.exc_traceback))
    except Exception:  # noqa: BLE001
        pass


def verify_glb(path):
    """Inspect GLB structure and report geometry/material/package coverage.

    ``path`` is a GLB file, its bytes or a glb_io.Glb."""
    try:
        if isinstance(path, glb_io.Glb):
            glb, data = path, path.binary
        else:
            data = glb_io.glb_bytes(path)
            try:
                glb = glb_io.parse_glb(data, strict=True)
            except glb_io.GlbFormatError as exc:
                return {"ok": False, "error": str(exc), **exc.details}
        doc = glb.doc
        warnings = []
        if glb.count(glb_io.JSON_CHUNK) > 1:
            warnings.append("multiple JSON chunks")
        binary_bytes = sum(len(payload) for kind, payload in glb.chunks
                           if kind == glb_io.BIN_CHUNK)
        if doc is None:
            return {"ok": False, "error": "no JSON chunk", "bytes": len(data)}

        nodes = doc.get("nodes", [])
        meshes = doc.get("meshes", [])
        materials = doc.get("materials", [])
        textures = doc.get("textures", [])
        images = doc.get("images", [])
        accessors = doc.get("accessors", [])
        buffer_views = doc.get("bufferViews", [])
        scenes = doc.get("scenes", [])
        active_scene = doc.get("scene", 0)
        if scenes and isinstance(active_scene, int) and 0 <= active_scene < len(scenes):
            roots = scenes[active_scene].get("nodes", [])
        elif scenes:
            roots = []
            warnings.append(f"active scene index out of range: {active_scene!r}")
        else:
            child_nodes = {
                child
                for node in nodes for child in node.get("children", [])
                if isinstance(child, int)
            }
            roots = [index for index in range(len(nodes)) if index not in child_nodes]

        reachable = set()
        stack = list(roots)
        while stack:
            index = stack.pop()
            if not isinstance(index, int) or not 0 <= index < len(nodes):
                warnings.append(f"scene node index out of range: {index!r}")
                continue
            if index in reachable:
                continue
            reachable.add(index)
            stack.extend(nodes[index].get("children", []))

        mesh_nodes = [
            index for index, node in enumerate(nodes) if "mesh" in node
        ]
        reachable_mesh_nodes = [
            index for index in mesh_nodes if index in reachable
        ]
        package_nodes = [
            (index, node)
            for index, node in enumerate(nodes)
            if (node.get("extras") or {}).get("annoRdaPackageInstance")
        ]
        reachable_package_nodes = [
            (index, node) for index, node in package_nodes
            if index in reachable
        ]

        primitive_count = 0
        triangles = 0
        non_triangle_primitives = 0
        material_use = {}
        for mesh_index, mesh in enumerate(meshes):
            for primitive_index, primitive in enumerate(mesh.get("primitives", [])):
                primitive_count += 1
                context = f"mesh {mesh_index} primitive {primitive_index}"
                mode = primitive.get("mode", 4)
                if mode != 4:
                    non_triangle_primitives += 1
                    warnings.append(f"{context} uses non-triangle mode {mode}")
                material_index = primitive.get("material")
                if material_index is not None:
                    if not isinstance(material_index, int) or not 0 <= material_index < len(materials):
                        warnings.append(
                            f"{context} material index out of range: {material_index!r}")
                    else:
                        material_use[material_index] = material_use.get(material_index, 0) + 1
                if mode != 4:
                    continue
                index_accessor = primitive.get("indices")
                if index_accessor is not None:
                    if (not isinstance(index_accessor, int)
                            or not 0 <= index_accessor < len(accessors)):
                        warnings.append(
                            f"{context} index accessor out of range: {index_accessor!r}")
                        continue
                    triangles += accessors[index_accessor].get("count", 0) // 3
                else:
                    position_accessor = (primitive.get("attributes") or {}).get("POSITION")
                    if (not isinstance(position_accessor, int)
                            or not 0 <= position_accessor < len(accessors)):
                        warnings.append(
                            f"{context} has no valid POSITION accessor")
                        continue
                    triangles += accessors[position_accessor].get("count", 0) // 3

        for node_index, node in enumerate(nodes):
            mesh_index = node.get("mesh")
            if mesh_index is not None and (
                    not isinstance(mesh_index, int) or not 0 <= mesh_index < len(meshes)):
                warnings.append(f"node {node_index} mesh index out of range: {mesh_index!r}")
            for child in node.get("children", []):
                if not isinstance(child, int) or not 0 <= child < len(nodes):
                    warnings.append(f"node {node_index} child index out of range: {child!r}")
        base_color_bindings = 0
        normal_bindings = 0
        for material in materials:
            pbr = material.get("pbrMetallicRoughness") or {}
            base_color_bindings += int("baseColorTexture" in pbr)
            normal_bindings += int("normalTexture" in material)
        for tex_index, texture in enumerate(textures):
            src = texture.get("source")
            if src is not None and (
                    not isinstance(src, int) or not 0 <= src < len(images)):
                warnings.append(f"texture {tex_index} image source out of range: {src!r}")
        bin_payload = next(
            (payload for kind, payload in glb.chunks if kind == glb_io.BIN_CHUNK), b"")
        broken_images = 0
        for img_index, image_def in enumerate(images):
            bv_idx = image_def.get("bufferView")
            uri = image_def.get("uri")
            if bv_idx is None:
                if not uri:
                    broken_images += 1
                    warnings.append(f"image {img_index} has neither bufferView nor uri")
                continue
            if not isinstance(bv_idx, int) or not 0 <= bv_idx < len(buffer_views):
                broken_images += 1
                warnings.append(f"image {img_index} bufferView out of range: {bv_idx!r}")
                continue
            if binary_bytes > 0:
                bv = buffer_views[bv_idx]
                offset = int(bv.get("byteOffset", 0) or 0)
                length = int(bv.get("byteLength", 0) or 0)
                if offset < 0 or length <= 0 or offset + length > len(bin_payload):
                    broken_images += 1
                    warnings.append(
                        f"image {img_index} bufferView {bv_idx} out of BIN bounds "
                        f"({offset}+{length} > {len(bin_payload)})")
                    continue
                head = bytes(bin_payload[offset:offset + 12])
                mime = str(image_def.get("mimeType") or "").lower()
                if mime == "image/png" and not head.startswith(b"\x89PNG\r\n\x1a\n"):
                    broken_images += 1
                    warnings.append(f"image {img_index} is declared PNG but payload header invalid")
                elif mime in ("image/jpeg", "image/jpg") and not head.startswith(b"\xff\xd8"):
                    broken_images += 1
                    warnings.append(f"image {img_index} is declared JPEG but payload header invalid")
                elif not (head.startswith(b"\x89PNG\r\n\x1a\n")
                          or head.startswith(b"\xff\xd8")
                          or head.startswith(b"DDS ")
                          or head.startswith(b"BM")
                          or head.startswith(b"RIFF")):
                    broken_images += 1
                    warnings.append(f"image {img_index} has unrecognized embedded image bytes")
        package_info = (
            (doc.get("asset", {}).get("extras") or {}).get("annoRdaPackage") or {})
        omitted_examples = package_info.get("omittedPlacementExamples") or []
        info = {
            "ok": True,
            "bytes": len(data),
            "declared_bytes": len(data),
            "binary_bytes": binary_bytes,
            "nodes": len(nodes),
            "scene_roots": len(roots),
            "reachable_nodes": len(reachable),
            "meshes": len(meshes),
            "mesh_nodes": len(mesh_nodes),
            "reachable_mesh_nodes": len(reachable_mesh_nodes),
            "package_instance_nodes": len(package_nodes),
            "reachable_package_instance_nodes": len(reachable_package_nodes),
            "primitives": primitive_count,
            "triangles": triangles,
            "non_triangle_primitives": non_triangle_primitives,
            "materials": len(materials),
            "used_materials": len(material_use),
            "unused_materials": max(0, len(materials) - len(material_use)),
            "primitive_material_use": material_use,
            "textures": len(textures),
            "images": len(images),
            "broken_images": broken_images,
            "base_color_texture_bindings": base_color_bindings,
            "normal_texture_bindings": normal_bindings,
            "accessors": len(accessors),
            "buffer_views": len(buffer_views),
            "package_placements_requested": package_info.get("requestedPlacements"),
            "package_placements_merged": package_info.get("mergedPlacements"),
            "package_placements_omitted": package_info.get("omittedPlacementCount"),
            "package_omission_examples": omitted_examples[:20],
            "warnings": warnings[:50],
            "warning_count": len(warnings),
        }
        return info
    except Exception as exc:  # noqa: BLE001
        return {"ok": False, "error": f"{type(exc).__name__}: {exc}"}


# model_health findings that describe the shipped mesh or material; the viewer
# draws them as the game does, so they are logged as INFO, not as a problem.
_SHIPPED_FINDINGS = ("SOURCE_PIECES", "LOW_RES_TEXTURE", "PLAYER_DYE", "DEGENERATE",
                      "SKIN_STRETCH")


def health_level(warning):
    """Log level of one ``model_health`` warning."""
    return "INFO" if warning.split(":", 1)[0] in _SHIPPED_FINDINGS else "WARN"


# Engine shaders that draw without a diffuse map by design (model_water.fx:
# normal map only; model_glass.fx: clear without one): not UNTEXTURED.
_NO_DIFFUSE_SHADERS = ("liquid", "glass")


def model_health(model, textures=None, clip=None, note="", pause=lambda: None):
    """Check a loaded preview model for the things that make it look wrong; *pause* is
    called again and again meanwhile (triangle_census.Rests).

    Returns ``{"facts": {...}, "warnings": [...], "materials": [...]}``.
    Each warning names a concrete cause a user would see:

    * SOURCE_PIECES   - the RDM held several meshes (rdm4 exports one; the
                        app splits and merges them, so this is informational)
    * NO_NORMALS      - triangles without vertex normals render faceted
    * NO_UVS          - triangles without UVs cannot show a texture
    * UNTEXTURED      - a material with no diffuse texture renders a flat colour
    * DARK_TEXTURE    - a diffuse texture that is almost black (black spots)
    * LOW_RES_TEXTURE - a diffuse texture of 128 px or less looks blurry
    * PLAYER_DYE      - a material tinted by the player colour (blue)
    * CLIP_MISMATCH   - animation tracks that match no skeleton joint
    * ANIM_STRETCH    - the pose tears the mesh, or stretches much of it
    * SKIN_STRETCH    - a few edges between bones that the clip moves apart
    * DEGENERATE      - zero-area triangles
    """
    textures = textures if textures is not None else {}
    embedded = getattr(model, "embedded_textures", {}) or {}
    census = triangle_census.of_model(model, pause)
    info = getattr(model, "material_info", {}) or {}
    warnings = []
    facts = {"triangles": census.triangles}

    pieces = getattr(model, "source_meta_pieces", 1) or 1
    facts["source_meshes"] = pieces
    if pieces > 1:
        warnings.append(f"SOURCE_PIECES: source RDM has {pieces} meshes "
                        f"(merged from separate rdm4 conversions)")

    triangles, with_normals = census.triangles, census.with_normals
    facts["normals_pct"] = round(100.0 * with_normals / triangles, 1) if triangles else 0.0
    if with_normals < triangles:
        warnings.append(f"NO_NORMALS: {triangles - with_normals} of "
                        f"{triangles} triangles have no vertex normals "
                        f"(flat/blocky shading)")
    if census.without_uvs:
        warnings.append(f"NO_UVS: {census.without_uvs} triangles have no UVs")
    if census.flat:
        # Name the worst materials: a count alone cannot be traced to a mesh.
        worst = sorted(census.flat.items(), key=lambda item: -item[1])[:3]
        where = ", ".join(
            f"{(info.get(material) or {}).get('material_name') or f'material {material + 1}'}"
            f" {count}" for material, count in worst)
        warnings.append(f"DEGENERATE: {census.flat.total()} "
                        f"zero-area triangles (most in: {where})")

    rows = []
    for material, count in sorted(census.materials.items()):
        pause()
        meta = info.get(material, {})
        name = meta.get("material_name") or f"material {material + 1}"
        image = textures.get(material) or embedded.get(material)
        row = {"material": material, "name": name, "triangles": count,
               "texture": None, "normal_map": bool(meta.get("has_normal_map")),
               "dye": bool(meta.get("dye_mask_bound")),
               "diffuse_path": meta.get("diffuse_path", ""),
               "alpha": meta.get("alpha_mode", ""),
               "metal_map": "metal" in (meta.get("boundMaterialTextures") or ())}
        if image is None and str(meta.get("diffuse_enabled")) == "0":
            row["texture"] = "off (DIFFUSE_ENABLED 0)"
        elif image is None and str(meta.get("shader_name", "")).lower() not in _NO_DIFFUSE_SHADERS:
            warnings.append(f"UNTEXTURED: {name} ({count} tris) has no diffuse "
                            f"texture{' ' + row['diffuse_path'] if row['diffuse_path'] else ''}")
        else:
            try:
                width, height = image.size
                row["texture"] = f"{width}x{height}"
                shipped_level = getattr(image, "small_copy", None)
                level = shipped_level(64) if callable(shipped_level) else None
                small = (level or image).convert("RGB").resize((8, 8))
                raw_rgb = small.tobytes()
                pixel_count = max(1, len(raw_rgb) // 3)
                luma = sum(
                    0.299 * raw_rgb[i] + 0.587 * raw_rgb[i + 1] + 0.114 * raw_rgb[i + 2]
                    for i in range(0, pixel_count * 3, 3)
                ) / pixel_count
                row["mean_luma"] = round(luma, 1)
                if luma < 12:
                    warnings.append(f"DARK_TEXTURE: {name} diffuse averages "
                                    f"{luma:.0f}/255 (renders black)")
                if max(width, height) <= 128:
                    warnings.append(f"LOW_RES_TEXTURE: {name} diffuse is {width}x{height}")
            except Exception:  # noqa: BLE001 - not a PIL image
                row["texture"] = "present"
        if row["dye"] and not meta.get("multi_dye"):
            warnings.append(f"PLAYER_DYE: {name} is tinted by the player colour")
        rows.append(row)

    skin = getattr(model, "skin", None)
    facts["joints"] = len(skin) if skin is not None else 0
    if clip is not None:
        tracks = [getattr(t, "name", "") for t in getattr(clip, "tracks", ()) or ()]
        facts["clip_tracks"] = len(tracks)
        if skin is not None:
            joint_names = {str(n).lower() for n in getattr(skin, "names", ()) if n}
            unmatched = [t for t in tracks if t and t.lower() not in joint_names]
            facts["clip_unmatched"] = len(unmatched)
            if unmatched:
                warnings.append(f"CLIP_MISMATCH: {len(unmatched)} of {len(tracks)} "
                                f"tracks match no joint (e.g. {unmatched[0]})")
        else:
            warnings.append("CLIP_MISMATCH: a clip is attached but the mesh has no skeleton")
    if clip is not None and skin is not None and triangles:
        try:
            stretch = animation_stretch(model, clip, pause=pause)
        except Exception:  # noqa: BLE001 - diagnostics only
            stretch = None
        if stretch:
            facts["anim_max_stretch"] = stretch["max_stretch"]
            facts["anim_max_shrink"] = stretch.get("max_shrink", 1.0)
            facts["anim_bad_edges_pct"] = stretch["bad_pct"]
            facts["anim_torn_edges"] = stretch["torn"]
            worst_ratio = stretch.get(
                "worst_ratio", max(stretch["max_stretch"], stretch.get("max_shrink", 1.0)))
            if (stretch["torn"] or stretch["bad_pct"] >= 1.0 or stretch["max_stretch"] >= 3.0
                    or stretch.get("max_shrink", 1.0) >= 3.0):
                joints = ", ".join(f"{name} ({count})" for name, count in stretch["joints"])
                # A few edges between bones that the clip itself moves apart are
                # the game's own skinning (117 animation.fx: whole key translation,
                # no length correction). Torn or widespread ones may be the viewer's.
                kind = ("ANIM_STRETCH" if stretch["torn"] or stretch["bad_pct"] >= 1.0
                        else "SKIN_STRETCH")
                warnings.append(
                    f"{kind}: {stretch['bad_pct']}% of edges change length by "
                    f">50% (worst x{worst_ratio} at {stretch['worst_time']}s); "
                    f"joints: {joints}")
    if note:
        facts["note"] = note
    return {"facts": facts, "warnings": warnings, "materials": rows}


def animation_stretch(model, clip, frames=4, max_triangles=2500, pause=lambda: None):
    """How much a clip stretches the skinned mesh, CPU-skinned like the shader.

    Poses the mesh at ``frames`` times and compares every edge with its bind
    length. Returns max stretch, the share of edges outside 0.5..1.5, the
    joints that dominate those edges and how many are ``torn``: longer though
    both ends follow the same bones alike, which rigid bones never do. None
    without a skin."""
    import math
    rig = getattr(model, "skin", None)
    skin = getattr(model, "vertex_skin", None) or ()
    triangles = getattr(model, "triangles", ()) or ()
    if rig is None or not skin or not triangles or not getattr(clip, "tracks", None):
        return None
    step = max(1, len(triangles) // max_triangles)
    surface = getattr(model, "surface", None)
    points_of = surface.corners_of if surface is not None else lambda k: triangles[k][0]
    from rdm_skin import clip_duration
    duration = clip_duration(clip)

    def pose(matrices, corner, point):
        joints, weights = skin[corner]
        x = y = z = total = 0.0
        for joint, weight in zip(joints, weights):
            if weight <= 0.0 or joint >= len(matrices):
                continue
            m = matrices[joint]
            px, py, pz = point
            x += (m[0] * px + m[4] * py + m[8] * pz + m[12]) * weight
            y += (m[1] * px + m[5] * py + m[9] * pz + m[13]) * weight
            z += (m[2] * px + m[6] * py + m[10] * pz + m[14]) * weight
            total += weight
        return (x / total, y / total, z / total) if total > 0.0 else point

    sample_pose = getattr(rig, "sample_bind_frame", None)
    if sample_pose is None:
        sample_pose = rig.sample
    # The bind frame carries each part's package placement (CFG
    # ORIENTATION_TRANSFORM Scale, mirror, world matrix), while
    # model.triangles stores local mesh coordinates. Comparing posed edges
    # against raw local lengths turned the three_headed_gorilla's placement
    # Scale 3.0 into a false "x3 stretch on 70% of edges" health warning.
    # Measure both posed and rest edges in the same bind-frame space.
    bind_matrices = sample_pose(None, 0.0)
    bind_poses = {}
    for index in range(0, len(triangles), step):
        pause()
        points = points_of(index)
        base = index * 3
        if base + 2 >= len(skin):
            break
        bind_poses[index] = [
            pose(bind_matrices, base + c, points[c]) for c in range(3)]
    xs = [p[0] for tri in bind_poses.values() for p in tri if math.isfinite(p[0])]
    ys = [p[1] for tri in bind_poses.values() for p in tri if math.isfinite(p[1])]
    zs = [p[2] for tri in bind_poses.values() for p in tri if math.isfinite(p[2])]
    if xs and ys and zs:
        diagonal = math.dist((min(xs), min(ys), min(zs)),
                             (max(xs), max(ys), max(zs))) or 1.0
    else:
        diagonal = 1.0
    # Tiny seam edges between two joints always change ratio a lot under
    # linear-blend skinning (the engine's too); only a change a viewer can
    # see - 1% of the model's size - counts as stretching.
    visible = 0.01 * diagonal
    worst, shrink, worst_time, worst_change = 1.0, 1.0, 0.0, 1.0
    bad, edges, torn, joints = 0, 0, 0, {}
    for frame in range(frames):
        seconds = duration * frame / frames
        matrices = sample_pose(clip, seconds)
        for index in range(0, len(triangles), step):
            pause()
            points = points_of(index)
            base = index * 3
            if base + 2 >= len(skin):
                break
            posed = [pose(matrices, base + c, points[c]) for c in range(3)]
            if not all(math.isfinite(value) for point in posed for value in point):
                continue
            # A hidden part (closed sequence gate or hidden feedback actor)
            # collapses to a zero matrix: every corner lands on one point.
            # That is visibility, not a stretched edge.
            if (math.dist(posed[0], posed[1]) < 1e-9
                    and math.dist(posed[0], posed[2]) < 1e-9):
                continue
            bind = bind_poses.get(index) or [points[0], points[1], points[2]]
            for a, b in ((0, 1), (1, 2), (2, 0)):
                rest = math.dist(bind[a], bind[b])
                if rest < 1e-5:
                    rest = math.dist(points[a], points[b])
                if rest < 1e-5:
                    continue
                length = math.dist(posed[a], posed[b])
                ratio = length / rest
                edges += 1
                if abs(length - rest) < visible or ratio <= 0.0:
                    continue
                if ratio > worst:
                    worst = ratio
                if 1.0 / ratio > shrink:
                    shrink = 1.0 / ratio
                change = max(ratio, 1.0 / ratio)
                if change > worst_change:
                    worst_change, worst_time = change, seconds
                if ratio > 1.5 and skin[base + a] == skin[base + b]:
                    torn += 1
                if ratio > 1.5 or ratio < 0.5:
                    bad += 1
                    joint = skin[base + a][0][0]
                    if 0 <= joint < len(rig.names):
                        name = rig.names[joint]
                        joints[name] = joints.get(name, 0) + 1
    return {
        "max_stretch": round(worst, 2),
        "max_shrink": round(shrink, 2),
        "worst_ratio": round(worst_change, 2),
        "worst_time": round(worst_time, 2),
        "bad_pct": round(100.0 * bad / edges, 2) if edges else 0.0,
        "torn": torn,
        "joints": sorted(joints.items(), key=lambda item: -item[1])[:4],
    }


def system_health_check(app=None, browser=None):
    """Run an active health verification across Python deps, tools, archives,
    and active viewer/GLB/sound/particle pipelines."""
    checks = []
    warnings = []
    errors = []

    def add(component, status, detail="", **fields):
        row = {"component": component, "status": status, "detail": detail}
        if fields:
            row["fields"] = fields
        checks.append(row)
        if status == "WARN":
            warnings.append(f"{component}: {detail}")
        elif status == "FAIL":
            errors.append(f"{component}: {detail}")

    # 1. Python runtime packages
    for mod_name, label, required in (
        ("PIL.Image", "Pillow (image decoding)", True),
        ("tkinter", "Tkinter UI", True),
    ):
        try:
            __import__(mod_name)
            add(label, "OK", "imported")
        except Exception as exc:  # noqa: BLE001
            add(label, "FAIL" if required else "WARN", f"{type(exc).__name__}: {exc}")

    # 2. External CLI tools & bundled scripts
    try:
        import external_tools
        for name, finder, req in (
            ("rdm4-bin", external_tools.find_rdm4, True),
            ("FileDBReader", external_tools.find_filedb, False),
            ("texconv", external_tools.find_texconv, False),
        ):
            found = finder()
            if found and os.path.isfile(found):
                add(name, "OK", found)
            else:
                add(name, "FAIL" if req else "WARN", "not found")
    except Exception as exc:  # noqa: BLE001
        add("external_tools", "FAIL", f"{type(exc).__name__}: {exc}")

    try:
        import anno_asset_browser as _aab
        blender = _aab.find_blender()
        if blender and os.path.isfile(blender):
            add("Blender", "OK", blender)
        else:
            add("Blender", "WARN", "not found (Open/Render in Blender unavailable)")
    except Exception as exc:  # noqa: BLE001
        add("Blender", "WARN", f"lookup failed: {type(exc).__name__}: {exc}")

    app_dir = os.path.dirname(os.path.abspath(__file__))
    root_dir = os.path.dirname(app_dir)
    for rel, label in (
        (os.path.join("app", "render_model.py"), "Blender render script"),
        (os.path.join("app", "open_model.py"), "Blender open script"),
        (os.path.join("app", "gl_viewer.py"), "OpenGL viewer module"),
        (os.path.join("tools", "blender-addons", "io_annocfg", "__init__.py"),
         "Bundled io_annocfg add-on"),
    ):
        full = os.path.join(root_dir, rel)
        add(label, "OK" if os.path.isfile(full) else "FAIL",
            full if os.path.isfile(full) else f"missing: {full}")

    # 3. Game install & RDA archive consistency
    if app is not None:
        game = str(getattr(app, "game", "") or "")
        install_path = str(getattr(app, "install_path", "") or "")
        if not install_path:
            add("Game install", "WARN", "no install folder selected")
        elif not os.path.isdir(os.path.join(install_path, "maindata")):
            add("Game install", "FAIL", f"missing maindata under {install_path}")
        else:
            try:
                import anno_rda_extract as _core
                detected = _core.Install.detect(game, install_path)
                add("Game install", "OK", f"Anno {detected.game} at {detected.root}")
            except Exception as exc:  # noqa: BLE001
                add("Game install", "FAIL", f"{type(exc).__name__}: {exc}")

    # 4. Browser archive index, GLB verification, 3D viewer, particles, sound
    if browser is not None:
        loaded = bool(getattr(browser, "loaded", False))
        scanning = bool(getattr(browser, "scanning", False))
        winner = getattr(browser, "entries", None) or getattr(browser, "winner", {}) or {}
        paths_n = len(getattr(browser, "paths", ()) or ())
        readers_n = len(getattr(browser, "readers", {}) or {})
        if scanning:
            add("Archive index", "OK", f"scanning in progress ({paths_n} paths)")
        elif loaded:
            add("Archive index", "OK" if paths_n > 0 else "WARN",
                f"{paths_n} indexed paths, {len(winner)} winners, {readers_n} open readers")
        else:
            add("Archive index", "WARN", "not scanned yet (open Assets tab to load)")

        guid_status = str(getattr(browser, "_asset_guid_index_status", "") or "")
        if guid_status:
            bad_guid = any(k in guid_status.lower() for k in ("fail", "error", "unavailable"))
            add("GUID registry", "WARN" if bad_guid else "OK", guid_status)

        glb_info = getattr(browser, "_last_package_glb_info", None)
        if glb_info:
            detail = (f"ok={glb_info.get('ok')} tris={glb_info.get('triangles')} "
                      f"imgs={glb_info.get('images')} broken_imgs={glb_info.get('broken_images', 0)} "
                      f"warnings={glb_info.get('warning_count', 0)}")
            if not glb_info.get("ok") or glb_info.get("broken_images", 0) > 0:
                add("Last package GLB", "FAIL", detail)
            elif glb_info.get("warning_count", 0) > 0:
                add("Last package GLB", "WARN", detail)
            else:
                add("Last package GLB", "OK", detail)

        health = getattr(browser, "_last_model_health", None)
        if health:
            hw = health.get("warnings") or []
            add("Last model health", "WARN" if hw else "OK",
                f"{len(hw)} warning(s)" + (f" ({hw[0]})" if hw else ""))

        viewer = getattr(browser, "mesh_viewer", None)
        if viewer is not None:
            renderer = getattr(viewer, "_gl", None)
            if renderer is not None:
                gl_errs = getattr(renderer, "_gl_errors_seen", set()) or set()
                p_pass = getattr(renderer, "_particles", None)
                p_failed = getattr(p_pass, "failed", set()) or set()
                if gl_errs or p_failed:
                    add("OpenGL 3D viewer", "WARN",
                        f"active, gl_errors={len(gl_errs)}, failed_particle_shaders={sorted(p_failed)}")
                else:
                    driver = (getattr(renderer, "driver_info", {}) or {}).get("renderer", "")
                    add("OpenGL 3D viewer", "OK", f"active ({driver or 'GPU'})")
            elif getattr(viewer, "_gl_failed", False):
                add("OpenGL 3D viewer", "WARN", "fell back to Tk canvas renderer")
            else:
                add("OpenGL 3D viewer", "OK", "not initialized yet (lazy until 3D preview)")

            sound_ctrl = getattr(viewer, "sound_control", None)
            if sound_ctrl is not None:
                player = getattr(sound_ctrl, "player", None)
                p_err = getattr(player, "error", "") if player is not None else ""
                reason = str(getattr(sound_ctrl, "reason", "") or "")
                if p_err:
                    add("Viewer sound", "WARN", f"output failed: {p_err}")
                else:
                    add("Viewer sound", "OK", reason or "ready")

    ok = len(errors) == 0
    summary = (f"{sum(1 for c in checks if c['status'] == 'OK')}/{len(checks)} OK, "
               f"{len(warnings)} warning(s), {len(errors)} error(s)")
    return {
        "ok": ok,
        "summary": summary,
        "checks": checks,
        "warnings": warnings,
        "errors": errors,
    }


def environment():
    return {
        "python": sys.version.replace("\n", " "),
        "executable": sys.executable,
        "platform": platform.platform(),
        "cwd": os.getcwd(),
        "argv": list(sys.argv),
        "pid": os.getpid(),
        "session_id": _SESSION_ID,
    }


def report(app=None, browser=None):
    """Write a complete diagnostics snapshot and return its path."""
    os.makedirs(LOG_DIR, exist_ok=True)
    target = os.path.join(LOG_DIR, "diagnostics-" +
                          _dt.datetime.now().strftime("%Y%m%d-%H%M%S") + ".txt")
    lines = ["Anno Asset Browser diagnostics", ""]
    for key, value in environment().items():
        lines.append(f"{key}: {value}")
    if capture_trace_id():
        lines.append(f"active trace: {capture_trace_id()}")
    try:
        health_check = system_health_check(app=app, browser=browser)
        lines += ["", f"system health check: {health_check['summary']}"]
        for row in health_check["checks"]:
            lines.append(f"  [{row['status']}] {row['component']}: {row['detail']}")
    except Exception as exc:  # noqa: BLE001
        lines.append(f"system health check failed: {exc}")
    if app is not None:
        try:
            lines += [
                "",
                f"window: {app.winfo_width()}x{app.winfo_height()} "
                f"at {app.winfo_rootx()},{app.winfo_rooty()}",
                f"game: {getattr(app, 'game', '')}",
                f"install: {getattr(app, 'install_path', '')}",
                f"output: {app.out_var.get() if hasattr(app, 'out_var') else ''}",
                f"running process: {getattr(app, 'proc', None)}",
            ]
        except Exception as exc:  # noqa: BLE001
            lines.append(f"app snapshot failed: {exc}")
    if browser is not None:
        try:
            lines += [
                "",
                f"browser loaded: {browser.loaded}",
                f"browser scanning: {browser.scanning}",
                f"rows shown: {browser.listbox.size()}",
                f"paths: {len(getattr(browser, 'paths', []))}",
                f"winner entries: {len(getattr(browser, 'entries', {}))}",
                f"readers: {len(getattr(browser, 'readers', {}))}",
                f"gallery height: {browser.gallery.winfo_height()}",
                f"canvas height: {browser.canvas.winfo_height()}",
                f"viewer: {type(getattr(browser, 'mesh_viewer', None)).__name__}",
                f"viewer process: {getattr(browser, 'viewer_proc', None)}",
                f"material cache: {'loaded' if browser.material_map else 'not loaded'}",
                f"current cfg: {getattr(browser, 'current_cfg_path', '')}",
                f"current model: {getattr(browser, 'model_view_mode', '')} "
                f"{getattr(browser, 'current_model_path', '')}",
                f"preview trace: {getattr(browser, '_active_preview_trace', '')}",
                f"preview token: {getattr(browser, 'preview_token', '')}",
                f"bundle items: {len(browser.current_bundle_items or [])}",
                f"mesh canvas items (Tk fallback): "
                f"{len(browser.mesh_viewer.canvas.find_all()) if getattr(browser, 'mesh_viewer', None) else 0}",
            ]
            cfg_key = (getattr(browser, "current_cfg_path", "")
                       or getattr(browser, "current_model_path", "")).lower()
            health = getattr(browser, "_last_model_health", None)
            if health:
                lines.append("model health:")
                lines += [f"  {key}: {value}" for key, value in health["facts"].items()]
                lines += [f"  ! {warning}" for warning in health["warnings"]] or ["  (no warnings)"]
                for row in health["materials"]:
                    lines.append(
                        f"  material {row['material']} {row['name']}: {row['triangles']} tris, "
                        f"texture={row['texture']}, normal_map={row['normal_map']}, "
                        f"dye={row['dye']}, luma={row.get('mean_luma')}, "
                        f"alpha={row.get('alpha')}, metal_map={row.get('metal_map')}")
            counts = getattr(browser, "_dep_reports", {}).get(cfg_key)
            lines.append(f"dependency counts: {counts or '(not calculated for current selection)'}")
            components = (
                getattr(browser, "_last_package_components", [])
                if getattr(browser, "_last_package_components_cfg", "") == cfg_key
                else [])
            if components:
                from collections import Counter
                kinds = Counter(row.get("kind", "unknown") for row in components)
                conversions = Counter(
                    row.get("conversion_status", "unknown") for row in components)
                lines += [
                    f"package component rows: {len(components)}",
                    f"package component kinds: {dict(kinds)}",
                    f"package conversion statuses: {dict(conversions)}",
                ]
                issues = [
                    row for row in components
                    if str(row.get("resolution_status", "")).startswith(
                        ("MISSING", "UNSUPPORTED", "UNVERIFIED", "SKIPPED", "FAILED"))
                    or str(row.get("conversion_status", "")).startswith(
                        ("FAILED", "OMITTED"))
                ]
                if issues:
                    lines.append(f"package component issue rows ({len(issues)}):")
                    for row in issues[:100]:
                        lines.append(
                            "  " + repr({
                                "kind": row.get("kind"),
                                "source_cfg": row.get("source_cfg"),
                                "requested": row.get("requested_path"),
                                "resolved": row.get("resolved_path"),
                                "resolution": row.get("resolution_status"),
                                "conversion": row.get("conversion_status"),
                                "source_prop": row.get("source_prop"),
                            }))
            package_trace = (
                getattr(browser, "_last_dep_trace", [])
                if getattr(browser, "_last_package_components_cfg", "") == cfg_key
                else [])
            if package_trace:
                lines.append(
                    f"last package trace rows: {len(package_trace)} "
                    "(last 100 shown)")
                lines.extend(f"  {row!r}" for row in package_trace[-100:])
            glb_info = getattr(browser, "_last_package_glb_info", None)
            if glb_info:
                lines.append(f"last package GLB verification: {glb_info}")
            model = getattr(getattr(browser, "mesh_viewer", None), "model", None)
            if model is not None:
                lines += [
                    f"mesh triangles/materials/textured-material-bindings: "
                    f"{len(model.triangles)} / {len(model.materials)} / "
                    f"{len(getattr(model, 'embedded_textures', {}))}",
                    f"mesh skipped: {getattr(model, 'skipped', {})}",
                    f"mesh source: {getattr(model, 'source_path', '')}",
                    f"mesh trace: {getattr(model, 'preview_trace_id', '')}",
                ]
            viewer = getattr(browser, "mesh_viewer", None)
            if viewer is not None:
                renderer = getattr(viewer, "_gl", None)
                selected_material = getattr(viewer, "selected_material", None)
                lines.append(
                    f"renderer: {'OpenGL' if renderer else 'Tk fallback' if getattr(viewer, '_gl_failed', False) else 'not initialized'}")
                lines.append(f"selected material index: {selected_material}")
                if model is not None and selected_material is not None:
                    lines.append(
                        f"selected material info: "
                        f"{getattr(model, 'material_info', {}).get(selected_material, {})}")
                if renderer is not None:
                    lines.append(f"GPU setup/draw stats: {getattr(viewer, '_gpu_stats', {})}")
                    lines.append(f"GPU driver: {getattr(renderer, 'driver_info', {})}")
            lines += [
                f"archive fingerprint: {getattr(browser, '_asset_cache_fingerprint', '')}",
                f"converted GLB memory cache: "
                f"{len(getattr(browser, '_package_mesh_cache', {}))} entries / "
                f"{getattr(browser, '_package_mesh_cache_bytes', 0)} estimated bytes",
            ]
            unresolved = [
                row for row in getattr(browser, "_last_dep_trace", [])
                if str(row[3]).startswith(
                    ("MISSING", "UNSUPPORTED", "UNVERIFIED", "CONVERT FAILED"))
            ]
            if unresolved:
                lines.append(f"last dependency unresolved entries ({len(unresolved)}):")
                lines.extend(f"  {row!r}" for row in unresolved[:40])
        except Exception as exc:  # noqa: BLE001
            lines.append(f"browser snapshot failed: {exc}")
    lines += ["", "widget tree:"]
    if app is not None:
        try:
            _walk(app, lines, 0)
        except Exception as exc:  # noqa: BLE001
            lines.append(f"widget walk failed: {exc}")
    flush()
    try:
        with open(LOG_PATH, encoding="utf-8", errors="replace") as fh:
            log_tail = fh.readlines()[-300:]
        failures = []
        for line in log_tail:
            low = line.lower()
            issue = any(marker in low for marker in (
                " exception", " failed", "gpu renderer unavailable", "convert skipped"))
            for field in ("missing", "unsupported", "convert_failed"):
                match = re.search(rf"{field}[= ]+(\d+)", low)
                if match and int(match.group(1)) > 0:
                    issue = True
            if issue:
                failures.append(line.rstrip())
        lines += ["", "debug log tail:"]
        lines += [line.rstrip() for line in log_tail]
        lines += ["", f"recent diagnostic failures/omissions ({len(failures)}):"]
        lines += failures[-40:]
    except OSError as exc:
        lines += ["", f"debug log tail unavailable: {type(exc).__name__}: {exc}"]
    with open(target, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    log("debug", "diagnostics report written", path=target)
    prune_stamped(LOG_DIR, DIAGNOSTICS_NAME, DIAGNOSTICS_KEEP, "file")
    return target


def _walk(widget, lines, depth):
    if depth > 8:
        return
    try:
        lines.append("  " * depth + f"{widget.winfo_class()} {widget.winfo_name()} "
                     f"{widget.winfo_width()}x{widget.winfo_height()}")
        for child in widget.winfo_children():
            _walk(child, lines, depth + 1)
    except Exception:  # noqa: BLE001
        pass
