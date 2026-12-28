"""Shipped shader sources: effect defines and constants read from the archive.

The viewer binds the games' shipped effects, so shader switches such as
``#define USE_ALPHA_REF`` and constants such as ``ALPHA_REF`` are game data,
not typed Python tables.  The browser installs its archive text reader here
(``install``); without one every read reports ``NF-SHADER-SOURCE`` and returns
None (callers must not substitute a value).
"""
from __future__ import annotations

import functools
import posixpath
import re
import threading

try:
    import debug_tools
except Exception:  # pragma: no cover - optional diagnostics
    debug_tools = None

_SOURCE = {"read": None, "key": None, "read_bytes": None, "entries": None,
           "game": None}
_CACHE = {}
_COMPILED_CACHE = {}
_COMPILED_LOCK = threading.Lock()
_CONSTANT_CACHE = {}
_SWITCH_CACHE = {}
_NAME_INDEX = {}  # (id, size) of the installed entries -> {file name: first path}


def _log(tag, message, **fields):
    if debug_tools is None:
        return
    try:
        debug_tools.log(tag, message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a read
        pass


def install(read, key=None, read_bytes=None, entries=None, game=None):
    """Use ``read(path) -> text`` for shipped shader sources; *key* identifies
    the loaded game/archive so cached parses are dropped when it changes.
    ``read_bytes(path) -> bytes`` + *entries* let compiled ``.fxo`` local
    defines be read when a constant is not in the text headers (117's
    ``MATERIAL_ALPHA_REF``).  *game* (or the first item of a tuple *key*) names
    the loaded game."""
    _SOURCE["read"] = read
    _SOURCE["key"] = key
    _SOURCE["read_bytes"] = read_bytes
    _SOURCE["entries"] = entries
    _SOURCE["game"] = str(game) if game is not None else None
    _CACHE.clear()
    _COMPILED_CACHE.clear()
    _CONSTANT_CACHE.clear()
    _SWITCH_CACHE.clear()
    _NAME_INDEX.clear()


def uninstall():
    _SOURCE["read"] = None
    _SOURCE["key"] = None
    _SOURCE["read_bytes"] = None
    _SOURCE["entries"] = None
    _SOURCE["game"] = None
    _CACHE.clear()
    _COMPILED_CACHE.clear()
    _CONSTANT_CACHE.clear()
    _SWITCH_CACHE.clear()
    _NAME_INDEX.clear()


def current_game():
    """The game whose shipped sources are installed, or ""."""
    game = _SOURCE.get("game")
    if game:
        return str(game)
    try:
        key = _SOURCE["key"]() if _SOURCE["key"] else None
    except Exception:  # noqa: BLE001
        key = None
    if isinstance(key, (tuple, list)) and key:
        return str(key[0])
    return ""


def _source_version():
    key = _SOURCE["key"]
    try:
        return key() if key else None
    except Exception:  # noqa: BLE001
        return None


def _entries_paths():
    entries = _SOURCE.get("entries")
    if not entries:
        return ()
    try:
        return tuple(str(path) for path in entries)
    except TypeError:
        return ()


def effect_path_for_basename(basename):
    """Shipped path of an effect given its file name (from the archive index)."""
    name = str(basename or "").replace("\\", "/").lower()
    if not name:
        return ""
    if "/" in name:
        return name
    return _name_index().get(name, "")


def _name_index():
    """``{file name: its first path}`` of the installed archive index, built
    once per index (the per-call scan of ~441k entries cost ~0.1 s each and
    ran over a thousand times per package open)."""
    entries = _SOURCE.get("entries")
    try:
        stamp = (id(entries), len(entries)) if entries else None
    except TypeError:
        stamp = None
    if stamp is None:
        return {}
    index = _NAME_INDEX.get(stamp)
    if index is None:
        index = {}
        for path in _entries_paths():
            low = path.replace("\\", "/").lower()
            if "/" in low:
                index.setdefault(low.rsplit("/", 1)[1], low)
        _NAME_INDEX.clear()
        _NAME_INDEX[stamp] = index
    return index


def _source_key(game, path):
    key = _SOURCE["key"]
    try:
        version = key() if key else None
    except Exception:  # noqa: BLE001 - a broken key must not hide data
        version = None
    return (str(game), str(version), str(path))


def source_text(game, path, read=None):
    """Text of a shipped shader file, or None (NF-SHADER-SOURCE logged)."""
    if not path:
        return None
    normalised = str(path).replace("\\", "/").lower()
    reader = read if read is not None else _SOURCE["read"]
    cache_key = _source_key(game, normalised) if reader is _SOURCE["read"] else (
        str(game), "explicit", normalised)
    if cache_key in _CACHE:
        return _CACHE[cache_key]
    text = None
    if reader is not None:
        try:
            data = reader(normalised)
        except Exception as exc:  # noqa: BLE001 - reported as missing source
            _log("shader.sources", f"cannot read {normalised}: {exc}",
                 level="WARN", code="NF-SHADER-SOURCE", game=str(game),
                 path=normalised)
            data = None
        if isinstance(data, (bytes, bytearray, memoryview)):
            text = bytes(data).decode("utf-8", "replace")
        elif data:
            text = str(data)
    if not text:
        _log("shader.sources",
             f"shader source {normalised} not readable (game {game}); "
             "no value substituted",
             level="WARN", code="NF-SHADER-SOURCE", game=str(game),
             path=normalised)
        text = None
    _CACHE[cache_key] = text
    return text


def strip_comments(text):
    """Remove // and /* */ comments while keeping line structure."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"),
                  text or "", flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def parse_effect_define(text, name):
    """Value text of an object-like ``#define <name> <value>``, or None."""
    cleaned = strip_comments(text)
    match = re.search(
        rf"(?m)^\s*#\s*define\s+{re.escape(name)}(?:[ \t]+(.*?))?\s*$",
        cleaned)
    if not match:
        return None
    return (match.group(1) or "").strip()


def source_define(game, path, name, read=None):
    text = source_text(game, path, read=read)
    if text is None:
        return None
    return parse_effect_define(text, name)


def _parse_number(raw):
    if raw is None:
        return None
    token = raw.strip().strip("()").strip()
    if "/" in token:
        parts = [part.strip() for part in token.split("/", 1)]
        try:
            denominator = float(parts[1])
            return float(parts[0]) / denominator if denominator else None
        except ValueError:
            return None
    try:
        return float(token.rstrip("fF"))
    except ValueError:
        return None


def effect_uses_alpha_ref(game, effect_path, read=None):
    """True when the shipped effect defines USE_ALPHA_REF, False when not,
    None when the source could not be read (NOT FOUND)."""
    if not effect_path:
        return None
    text = source_text(game, effect_path, read=read)
    if text is None:
        return None
    cleaned = strip_comments(text)
    return re.search(r"(?m)^\s*#\s*define\s+USE_ALPHA_REF\b", cleaned) is not None


def compiled_define(game, name):
    """Value text of a local define in a shipped compiled ``.fxo`` effect.

    The 117 ``.fxo`` LocalDefines record the engine's compiler defines such as
    MATERIAL_ALPHA_REF ("0.3"); the value follows the length-prefixed name and
    its type record.  Returns None (NF-SHADER-DEFINE) when no compiled effect
    is available or the name is absent.
    """
    game = str(game)
    reader = _SOURCE["read_bytes"]
    entries = _SOURCE["entries"] or {}
    key_fn = _SOURCE["key"]
    try:
        version = key_fn() if key_fn else None
    except Exception:  # noqa: BLE001
        version = None
    cache_key = (game, version, str(name))
    if cache_key in _COMPILED_CACHE:
        return _COMPILED_CACHE[cache_key]
    # The parts of a package all ask at once: one looks, the others wait for it.
    with _COMPILED_LOCK:
        if cache_key not in _COMPILED_CACHE:
            _COMPILED_CACHE[cache_key] = _find_compiled(game, name, reader, entries)
        return _COMPILED_CACHE[cache_key]


def _find_compiled(game, name, reader, entries):
    """compiled_define, by looking through the shipped effects."""
    result = None
    try:
        fxo_paths = [str(path) for path in entries
                     if str(path).lower().endswith(".fxo")] if entries else []
    except TypeError:
        fxo_paths = []
    if reader is not None and fxo_paths:
        token = str(name).encode("ascii")
        for path in sorted(fxo_paths):
            try:
                data = reader(path)
            except Exception:  # noqa: BLE001 - try the next compiled effect
                data = None
            if not isinstance(data, (bytes, bytearray, memoryview)):
                continue
            blob = bytes(data)
            search = 0
            while True:
                index = blob.find(token, search)
                if index < 0:
                    break
                search = index + 1
                after = index + len(token)
                if after >= len(blob) or blob[after] not in (0,):
                    continue
                tail = blob[after:after + 80]
                match = re.search(
                    rb"[-+]?[0-9]+(?:\.[0-9]+)?(?:[eE][-+]?[0-9]+)?",
                    tail)
                if match:
                    result = match.group(0).decode("ascii")
                    break
            if result is not None:
                break
    if result is None:
        _log("shader.sources",
             f"compiled effect define {name} not found in {game} .fxo "
             "LocalDefines; no value substituted",
             level="WARN", code="NF-SHADER-DEFINE", game=game, define=name)
    return result


_ALPHA_REF_MISSING = set()


def alpha_ref_value(game, read=None):
    """The game's alpha-test threshold: header ALPHA_REF or compiled
    MATERIAL_ALPHA_REF, else None (NF-SHADER-DEFINE)."""
    game = str(game)
    if game == "1800":
        candidates = ("data/shaders/include/model_materials.fxh",)
        header_name = "ALPHA_REF"
        compiled_name = "ALPHA_REF"
    else:
        candidates = ("data/shaders/include/defines.fxh",)
        header_name = "ALPHA_REF"
        compiled_name = "MATERIAL_ALPHA_REF"
    for path in candidates:
        text = source_text(game, path, read=read)
        if text is None:
            continue
        raw = parse_effect_define(text, header_name)
        value = _parse_number(raw)
        if value is not None:
            return value
    metric_read = read is not None
    if not metric_read:
        raw = compiled_define(game, compiled_name)
        value = _parse_number(raw)
        if value is not None:
            return value
    key = (game, read is None)
    if key not in _ALPHA_REF_MISSING:
        _ALPHA_REF_MISSING.add(key)
        _log("shader.sources",
             f"alpha-test threshold define not found in {game} shipped "
             "sources; no value substituted",
             level="WARN", code="NF-SHADER-DEFINE", game=game)
    return None

def source_constant(game, path, pattern, name, read=None, group=1,
                    flags=0, parse=float, raw=False):
    """Read one literal from a shipped shader file by regex *pattern*.

    Values in the game's shipped effects are game data; this returns the
    captured group parsed as *parse* (float by default), or None after logging
    NF-SHADER-CONSTANT when the source or the pattern is absent.  No fallback
    number is substituted.
    """
    game = str(game) if game else current_game()
    normalised = str(path or "").replace("\\", "/").lower()
    cache_key = (game, _source_version() if read is None else "explicit",
                 normalised, pattern, group, flags, bool(raw),
                 getattr(parse, "__name__", str(parse)))
    if cache_key in _CONSTANT_CACHE:
        return _CONSTANT_CACHE[cache_key]
    text = source_text(game, normalised, read=read) if normalised else None
    value = None
    if text is not None:
        match = re.search(pattern, text if raw else strip_comments(text), flags)
        if match is not None:
            raw = match.group(group)
            try:
                value = parse(raw)
            except (TypeError, ValueError):
                value = None
    if value is None:
        _log("shader.sources",
             f"shader constant {name} not found in {game} {normalised or pattern}; "
             "no value substituted",
             level="WARN", code="NF-SHADER-CONSTANT", game=game,
             path=normalised, name=name)
    _CONSTANT_CACHE[cache_key] = value
    return value


def source_number(game, path, pattern, name, read=None, group=1, flags=0,
                  raw=False):
    """One float literal from a shipped shader source, or None (NF)."""
    return source_constant(game, path, pattern, name, read=read, group=group,
                           flags=flags, raw=raw,
                           parse=lambda raw: float(raw.rstrip("fF")))


def source_numbers(game, path, pattern, name, read=None, count=3):
    """Group of *count* float literals from a shipped shader source, or None.

    The pattern must open its numeric list with ``(``; the full match's last
    parenthesised list supplies the components.
    """
    def parse(raw):
        inside = raw[raw.rfind("(") + 1:raw.rfind(")")]
        parts = [part.strip().rstrip("fF") for part in inside.split(",")]
        if len(parts) != count:
            raise ValueError("wrong component count")
        return tuple(float(part) for part in parts)
    return source_constant(game, path, pattern, name, read=read, group=0,
                           flags=0, parse=parse)


def dither_pattern(game, read=None):
    """``(x, y)`` weights of DitheredClip's screen pattern
    ``frac(determinant({x, a, y, b}))`` = ``frac(b*x - a*y)``, or None (NF)."""
    return source_constant(
        game, "data/shaders/include/functions.fxh",
        r"void DitheredClip.*?screenPos\.x,\s*([0-9.]+),\s*screenPos\.y,\s*([0-9.]+)",
        "DitheredClip pattern", read=read, group=0, flags=re.S,
        parse=_dither_weights)


def _dither_weights(raw):
    first, second = re.findall(r"screenPos\.[xy],\s*([0-9.]+)", raw)
    return float(second), -float(first)


def effect_uses_parameter(game, effect, parameter, read=None):
    """True/False when a shipped effect reads *parameter*, None if unreadable.

    *effect* may be a shipped path or a bare file name resolved through the
    installed archive index.  ``DISABLE_GLOSS_FACTOR`` style defines are not
    guessed: only the shipped source text decides.
    """
    path = effect_path_for_basename(effect) if "/" not in str(effect or "") else str(effect)
    if not path:
        return None
    text = source_text(game, path, read=read)
    if text is None:
        return None
    cleaned = strip_comments(text)
    return re.search(rf"\b{re.escape(parameter)}\b", cleaned) is not None


def fades_by_dither(game, effect, read=None):
    """True when *effect* clips a half shown object in DitheredClip's pattern:
    its source defines ENABLE_USE_ALPHA_DITHERING, for which 117's
    model_common.fxh clips by the instance alpha. Anno 117 only: in 1800 just
    prop shaders define it, and those clip by the prop's distance fade."""
    if game != "117" or not effect:
        return False
    path = str(effect) if "/" in str(effect) else effect_path_for_basename(effect)
    text = source_text(game, path, read=read) if path else None
    return text is not None and re.search(
        r"^\s*#\s*define\s+ENABLE_USE_ALPHA_DITHERING\b", strip_comments(text), re.M) is not None


TEXTURE_DECLARATION = re.compile(r"\bTexture2D\s+(\w+)\s*\{([^{}]*)\}", re.S)
TEXTURE_SWITCH = re.compile(r"\bdefine\s*=\s*(\w+)")
SHADER_FILES = (".fx", ".fxh", ".fxm")  # 117 declares materials in .fxm


def texture_switches(game, read=None):
    """``{texture name (lower case): switches}`` from every shipped shader's
    material declarations (``Texture2D cPropNormalTex { define = NORMAL_MAP_ENABLED }``):
    with its switch off the effect never samples the texture. Empty (NF
    logged) when no shader sources are installed."""
    key = (str(game), _source_version(), read)
    if key in _SWITCH_CACHE:
        return _SWITCH_CACHE[key]
    switches = {}
    paths = [path for path in _entries_paths()
             if path.replace("\\", "/").lower().startswith("data/shaders/")
             and path.lower().endswith(SHADER_FILES)]
    for path in paths:
        text = source_text(game, path, read=read)
        for name, body in TEXTURE_DECLARATION.findall(strip_comments(text or "")):
            for switch in TEXTURE_SWITCH.findall(body):
                switches.setdefault(name.lower(), set()).add(switch)
    if not switches:
        _log("shader.sources", "no texture switches found in shipped shader sources; "
             "every material texture is bound", level="WARN", code="NF-SHADER-SOURCE",
             game=str(game), files=len(paths))
    _SWITCH_CACHE[key] = switches
    return switches


def effect_defines(game, effect, read=None):
    """Names an effect defines outside any #if block (its unconditional
    switches), from its shipped source; None when the source is unreadable."""
    path = effect_path_for_basename(effect) if "/" not in str(effect or "") else str(effect)
    text = source_text(game, path, read=read) if path else None
    if text is None:
        return None
    return set(_unconditional_defines(text))


@functools.lru_cache(maxsize=256)
def _unconditional_defines(text):
    names, depth = set(), 0
    for line in strip_comments(text).splitlines():
        word = re.match(r"\s*#\s*(\w+)\s*(\w*)", line)
        if not word:
            continue
        if word.group(1) in ("if", "ifdef", "ifndef"):
            depth += 1
        elif word.group(1) == "endif":
            depth = max(0, depth - 1)
        elif word.group(1) == "define" and depth == 0:
            names.add(word.group(2))
    return frozenset(names)


LIGHTING_INCLUDE = "functions_pbr_lighting.fxh"
INCLUDE = re.compile(r'(?m)^\s*#\s*include\s+"([^"]+)"')


def included(path, text):
    """The paths of the files that the shader file *path* with *text* includes."""
    folder = posixpath.dirname(str(path).replace("\\", "/"))
    return [posixpath.normpath(posixpath.join(folder, name.replace("\\", "/")))
            for name in INCLUDE.findall(text)]


FRONT_FACE_TEST = re.compile(r"if\s*\(\s*!\s*(?:\w+\.)?isFrontFace\b([^)]*)\)", re.I)


def back_face_turn(game, effect, read=None):
    """How an effect treats the normal of a face seen from behind, from its
    shipped source and the files it includes: ``"always"`` (an
    ``if (!isFrontFace)`` turns it), ``"flag"`` (only with a further condition,
    117 model_pbr.fxh ``&& flipBackFaceNormal``), ``"never"`` (the authored
    normal is used: 1800 prop_plant.fx takes isFrontFace and never reads it), or
    None when the source is not readable."""
    path = effect_path_for_basename(effect) if "/" not in str(effect or "") else str(effect)
    memo = ("back_face", str(game), path.lower(), _source_version()) if read is None else None
    if memo in _SWITCH_CACHE:
        return _SWITCH_CACHE[memo]
    answer = _back_face_turn(game, path, read)
    if memo is not None:
        _SWITCH_CACHE[memo] = answer
    return answer


def _back_face_turn(game, path, read):
    seen, pending, found = set(), [path] if path else [], set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        text = source_text(game, current, read=read)
        if text is None:
            if current == path:
                return None
            continue
        cleaned = strip_comments(text)
        for match in FRONT_FACE_TEST.finditer(cleaned):
            found.add("flag" if match.group(1).strip() else "always")
        for name in INCLUDE.findall(cleaned):
            included = effect_path_for_basename(name.replace("\\", "/").rsplit("/", 1)[-1])
            if included:
                pending.append(included)
    return "always" if "always" in found else ("flag" if found else "never")


def zero_gloss_fade(game, read=None):
    """Width of BRDF_DISABLE_SPEC_ON_ZERO_GLOSS's fade, ``LinearStep(0.0, w,
    1.0 - roughness)`` in the game's lighting include; None when the include
    does not handle the switch that way (NF logged)."""
    return source_number(
        game, effect_path_for_basename(LIGHTING_INCLUDE),
        r"LinearStep\(\s*0\.0\s*,\s*([0-9.]+)f?\s*,\s*1\.0\s*-\s*roughness\s*\)",
        "zero gloss fade", read=read)


def envmap_switch_honoured(game, read=None):
    """Whether the game's lighting include skips the environment reflection
    under BRDF_DISABLE_ENVMAP_REFLECTION; None when the include is unreadable."""
    text = source_text(game, effect_path_for_basename(LIGHTING_INCLUDE), read=read)
    if text is None:
        return None
    return re.search(r"(?m)^\s*#\s*ifndef\s+BRDF_DISABLE_ENVMAP_REFLECTION\b",
                     strip_comments(text)) is not None


def effect_uses_gloss_factor(game, effect, read=None):
    """Whether an effect scales gloss by cGlossinessFactor (shipped source)."""
    path = effect_path_for_basename(effect) if "/" not in str(effect or "") else str(effect)
    if not path:
        return None
    text = source_text(game, path, read=read)
    if text is None:
        return None
    cleaned = strip_comments(text)
    if re.search(r"(?m)^\s*#\s*define\s+DISABLE_GLOSS_FACTOR\b", cleaned):
        return False
    return re.search(r"\bcGlossinessFactor\b", cleaned) is not None
