"""Shipped shader-source constants read from the game archives at run time.

Both games ship ``data/shaders/include/defines.fxh`` (117: ``shaders.rda``;
1800: ``data1.rda``).  Values such as ``BRDF_SHADOW_RADIUS`` and
``BRDF_SHADOW_SAMPLES`` are engine data in that file; the viewer reads them
through the archive reader instead of typing numbers into Python.  A missing
file or define is reported as ``NF-SHADER-DEFINE`` and returns ``None``.
"""
from __future__ import annotations

import re

try:
    import debug_tools
except Exception:  # pragma: no cover
    debug_tools = None

DEFINES_PATH = "data/shaders/include/defines.fxh"


def _log(tag, message, **fields):
    if debug_tools is None:
        return
    try:
        debug_tools.log(tag, message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a read
        pass


_BLOCK_COMMENT = re.compile(r"/\*.*?\*/", re.S)
_LINE_COMMENT = re.compile(r"//[^\n]*")
_DEFINE = re.compile(
    r"^\s*#\s*define\s+([A-Za-z_][A-Za-z0-9_]*)[ \t]+(.*?)\s*$", re.M)


def parse_defines(text):
    """Map macro name -> value text for object-like ``#define`` lines."""
    cleaned = _LINE_COMMENT.sub("", _BLOCK_COMMENT.sub("", text or ""))
    values = {}
    for match in _DEFINE.finditer(cleaned):
        name, value = match.group(1), match.group(2).strip()
        if value and name not in values:
            values[name] = value
    return values


class ShaderDefines:
    """Parsed defines of one shipped shader header."""

    def __init__(self, values=None, path=DEFINES_PATH):
        self.values = dict(values or {})
        self.path = path

    @classmethod
    def from_text(cls, text, path=DEFINES_PATH):
        return cls(parse_defines(text), path)

    def raw(self, name, *, report_missing=False):
        value = self.values.get(name)
        if value is None and report_missing:
            _log("shader.defines",
                 f"shader define {name} not found in {self.path}; no value substituted",
                 level="WARN", code="NF-SHADER-DEFINE", define=name, path=self.path)
        return value

    def number(self, name, *, report_missing=False):
        raw = self.raw(name, report_missing=report_missing)
        if raw is None:
            return None
        token = raw.strip()
        if token.startswith("(") and token.endswith(")"):
            token = token[1:-1].strip()
        try:
            if token.lower().startswith(("0x", "-0x", "+0x")):
                return float(int(token, 16))
            return float(token.rstrip("fF"))
        except ValueError:
            if report_missing:
                _log("shader.defines",
                     f"shader define {name} = {raw!r} in {self.path} is not numeric; "
                     "no value substituted",
                     level="WARN", code="NF-SHADER-DEFINE", define=name,
                     path=self.path, raw=raw)
            return None

    def integer(self, name, *, report_missing=False):
        value = self.number(name, report_missing=report_missing)
        if value is None:
            return None
        if not value.is_integer():
            if report_missing:
                _log("shader.defines",
                     f"shader define {name} = {value!r} in {self.path} is not an integer",
                     level="WARN", code="NF-SHADER-DEFINE", define=name,
                     path=self.path, value=value)
            return None
        return int(value)


def load_defines(game, read_entry, path=DEFINES_PATH):
    """Read ``defines.fxh`` through an archive ``read_entry`` callback.

    ``read_entry`` returns bytes or text for an archive path (the callback in
    ``mesh_viewer.engine_files`` / ``gl_viewer`` is the read-only entry reader).
    Missing entries produce an empty ``ShaderDefines`` and an ``NF-SHADER-DEFINE``
    log line; callers must not substitute numbers.
    """
    if read_entry is None:
        _log("shader.defines", f"no archive reader for {path} (game {game}); "
             "no shader defines loaded",
             level="WARN", code="NF-SHADER-DEFINE", path=path, game=str(game))
        return ShaderDefines({}, path)
    try:
        data = read_entry(path)
    except Exception as exc:  # noqa: BLE001 - a missing archive entry is reported
        _log("shader.defines", f"cannot read {path}: {exc}",
             level="WARN", code="NF-SHADER-DEFINE", path=path, game=str(game))
        return ShaderDefines({}, path)
    if isinstance(data, (bytes, bytearray, memoryview)):
        text = bytes(data).decode("utf-8", "replace")
    else:
        text = str(data or "")
    if not text.strip():
        _log("shader.defines", f"{path} is empty or absent in the {game} archives",
             level="WARN", code="NF-SHADER-DEFINE", path=path, game=str(game))
        return ShaderDefines({}, path)
    return ShaderDefines.from_text(text, path)
