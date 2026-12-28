"""Engine effect lookup: a config class's ShaderID -> shipped effect path.

A CFG material stores only a ``<ShaderID>``; the executable maps the id to the
shipped effect path (``data/shaders/fx/...``) through the owning config class's
vtable function.  That function has two shapes, both read from the installed
executable at run time with the instruction bytes checked:

* constant: ``lea rax,[rip+path]; ret`` - the class ignores the ShaderID
  (cloth in both games);
* table: ``cmp edx, limit; jae miss; lea r9,[first]; ...; lea r8,[end];
  cmp [rax],edx; ...; add rax,stride; ...; mov rax,[r9+rax*8+pathOffset]; ret``
  - a 24-byte record ``{u32 id, pad, name*, path*}`` searched by id.
  A miss returns the class's empty string.

Evidence (read from the installed executables, 2026-12-19):

* Anno 1800 (``Anno1800.exe``, SHA-256 C323FD6B... same as the Old project):
  MATERIAL setup call ``0x141ca86ff`` is ``ff 90 a8 00 00 00`` (slot +0xa8);
  MODEL ``0x141cb0260`` table ``0x145f24700..0x145f24850`` (17 entries);
  DECAL ``0x141c9f4a0`` table ``0x145f246d0..0x145f24700`` (2 entries);
  CLOTH ``0x141c37150`` constant ``cloth.fx``; BILLBOARD ``0x141c37130``
  constant ``billboard.fx``.
* Anno 117 (installed ``Anno117.exe``, SHA-256 4FCB96B3...; newer than the
  385,723,896-byte Old project / BN database copy):
  MODEL path ``0x14ab4e9b0`` (vtable thunk ``0x1424be460`` at data
  ``0x1455911d8``) table ``0x146bf6700..0x146bf6958`` (25 entries);
  DECAL path ``0x14a4da2a0`` (vtable thunk ``0x14232ae90`` at data
  ``0x14556be10``) table ``0x146bf63f0..0x146bf6420`` (2 entries);
  CLOTH ``0x1422abd10`` constant ``cloth.fx``.

The records are read from the executable; an unreadable/mismatching function
logs ``NF-EFFECT-LOOKUP`` and yields no mapping (the caller reports NOT FOUND;
no typed ShaderID table is substituted).
"""
from __future__ import annotations

import os
import posixpath
import struct
import threading

import engine_runtime

try:
    import debug_tools
except Exception:  # pragma: no cover - optional diagnostics
    debug_tools = None


def _log(tag, message, **fields):
    if debug_tools is None:
        return
    try:
        debug_tools.log(tag, message, **fields)
    except Exception:  # noqa: BLE001 - logging must never break a read
        pass


def _nf(game, effect_class, address, reason):
    _log("engine.effect",
         f"effect lookup {game} {effect_class} at 0x{address:x}: {reason}; no "
         "effect substituted",
         level="WARN", code="NF-EFFECT-LOOKUP", game=str(game),
         effect_class=effect_class, address=f"0x{address:x}", reason=reason)


# Decoded function addresses per game and config class (see module docstring).
FUNCTION_ADDRESSES = {
    "1800": {
        "model": {"table": 0x141CB0260},
        "decal": {"table": 0x141C9F4A0},
        "cloth": {"constant": 0x141C37150},
        # BILLBOARD class (1800 only; 0x141c37130 -> billboard.fx).
        "billboard": {"constant": 0x141C37130},
    },
    "117": {
        "model": {"table": 0x14AB4E9B0},
        "decal": {"table": 0x14A4DA2A0},
        "cloth": {"constant": 0x1422ABD10},
    },
}

# The MATERIAL setup call in Anno 1800 and the slot offset it reads.
MATERIAL_EFFECT_CALL = {"1800": 0x141CA86FF}

# PRP <Type> -> effect path tables (Anno 1800; EnginePropSchema.cs):
# type-name char* table 0x1451f17f0 and wide effect path pointer table
# 0x1451fd340.  117 ships no .prp files.
PROP_TYPE_ADDRESSES = {"1800": (0x1451F17F0, 0x1451FD340)}


def _read_wide(exe, address):
    if not address:
        return None
    data, _where = exe.read(address, 512)
    if data is None:
        return None
    end = 0
    while end + 1 < len(data):
        if data[end] == 0 and data[end + 1] == 0:
            if end == 0:
                return None
            try:
                value = data[:end].decode("utf-16-le")
            except UnicodeDecodeError:
                return None
            return value if value.isprintable() else None
        end += 2
    return None


def _read_ascii(exe, address):
    if not address:
        return None
    data, _where = exe.read(address, 256)
    if data is None:
        return None
    end = data.find(b"\0")
    if end <= 0:
        return None
    try:
        value = data[:end].decode("ascii")
    except UnicodeDecodeError:
        return None
    return value if value.isprintable() else None


def _normalise_effect_path(path):
    if not path:
        return None
    value = path.replace("\\", "/")
    while value.startswith("./"):
        value = value[2:]
    return value if value.lower().endswith(".fx") else None


class EffectEntry:
    """One engine effect table row (id, engine label, shipped effect path)."""

    __slots__ = ("shader_id", "label", "path", "effect", "effect_class", "game")

    def __init__(self, game, effect_class, shader_id, label, path):
        self.game = str(game)
        self.effect_class = str(effect_class)
        self.shader_id = int(shader_id)
        self.label = label or ""
        self.path = _normalise_effect_path(path) or ""
        self.effect = posixpath.basename(self.path) if self.path else ""

    def __repr__(self):
        return (f"EffectEntry({self.game}, {self.effect_class}, "
                f"{self.shader_id}, {self.label!r}, {self.path!r})")


class EffectLookup:
    """Decoded effect lookup for one installed executable."""

    def __init__(self, game, executable, tables, constants, prop_effects=None):
        self.game = str(game)
        self.executable = executable
        self.tables = tables          # class -> {id: EffectEntry}
        self.constants = constants    # class -> EffectEntry (constant effect)
        self.prop_effects = prop_effects or {}  # lower type name -> path

    def resolve(self, shader_id, effect_class=None):
        """The EffectEntry for ``shader_id`` in ``effect_class`` or ``None``."""
        cls = str(effect_class).lower() if effect_class else None
        try:
            sid = int(shader_id)
        except (TypeError, ValueError):
            return None
        if cls:
            if cls in self.constants:
                return self.constants[cls]
            table = self.tables.get(cls)
            if table is None:
                return None
            return table.get(sid)
        # Legacy callers without a CFG owner class: the model table is the
        # default; ShaderID 0 is the clothes class; otherwise try decal ids.
        if sid == 0 and "cloth" in self.constants:
            return self.constants["cloth"]
        table = self.tables.get("model") or {}
        if sid in table:
            return table[sid]
        decal = self.tables.get("decal") or {}
        if sid in decal:
            return decal[sid]
        if sid == 0 and "cloth" in self.constants:
            return self.constants["cloth"]
        return None

    def effect(self, shader_id, effect_class=None):
        entry = self.resolve(shader_id, effect_class)
        return entry.path if entry else ""

    def table(self, effect_class):
        return self.tables.get(str(effect_class).lower()) or {}

    def constant(self, effect_class):
        return self.constants.get(str(effect_class).lower())

    def prop_effect(self, prop_type):
        return self.prop_effects.get(str(prop_type or "").strip().lower(), "")


def verify_material_effect_call(game, exe):
    """Check the Anno 1800 MATERIAL setup call's instruction bytes.

    Returns the vtable slot offset when the call is the decoded
    ``call qword [rax+disp32]`` form, else None (NF-EFFECT-LOOKUP).
    """
    game = str(game)
    address = MATERIAL_EFFECT_CALL.get(game)
    if address is None:
        return None
    code, where = exe.read(address, 6)
    if code is None:
        _nf(game, "material", address, f"instruction unreadable ({where})")
        return None
    if code[0] != 0xFF or code[1] != 0x90:
        _nf(game, "material", address,
            f"instruction is {code.hex()} and is not 'call qword [rax+disp32]'")
        return None
    return struct.unpack_from("<i", code, 2)[0]


def _decode_constant(exe, game, effect_class, function):
    code, where = exe.read(function, 16)
    if code is None:
        _nf(game, effect_class, function, f"function unreadable ({where})")
        return None
    if code[:3] == b"\x48\x8d\x05" and code[7] == 0xC3:
        target = function + 7 + struct.unpack_from("<i", code, 3)[0]
        path = _normalise_effect_path(_read_wide(exe, target))
        if not path:
            _nf(game, effect_class, function,
                f"lea target 0x{target:x} is not a wide .fx path")
            return None
        return EffectEntry(game, effect_class, -1, effect_class, path)
    _nf(game, effect_class, function,
        f"constant effect shape mismatch: {code[:16].hex()}")
    return None


def _find(code, pattern, start=0):
    return code.find(pattern, start)


def _decode_table(exe, game, effect_class, function):
    code, where = exe.read(function, 160)
    if code is None:
        _nf(game, effect_class, function, f"function unreadable ({where})")
        return None
    # Linear-search table shape.  Require the search/compare instructions so a
    # shifted or unrelated function is rejected.
    if b"\x39\x10" not in code[:96]:
        _nf(game, effect_class, function,
            "table effect shape mismatch: no 'cmp dword [rax], edx' (39 10)")
        return None
    start = _find(code, b"\x4c\x8d\x0d")          # lea r9,[rip+first]
    end = _find(code, b"\x4c\x8d\x05", max(start + 3, 0))  # lea r8,[rip+end]
    stride = _find(code, b"\x48\x83\xc0")          # add rax, imm8
    # mov rax,[r9+rax*8+disp8] = 49 8b 44 c1 ib
    load = _find(code, b"\x49\x8b\x44\xc1")
    if min(start, end, stride, load) < 0:
        _nf(game, effect_class, function,
            "table effect shape mismatch: missing table/search instructions")
        return None
    first = function + start + 7 + struct.unpack_from("<i", code, start + 3)[0]
    last = function + end + 7 + struct.unpack_from("<i", code, end + 3)[0]
    step = code[stride + 3]
    path_offset = struct.unpack_from("<b", code, load + 4)[0]
    if step <= 0 or step % 8 or last <= first or (last - first) % step:
        _nf(game, effect_class, function,
            f"table range/stride invalid: {first:#x}..{last:#x} step {step}")
        return None
    if path_offset < 0 or path_offset + 8 > step:
        _nf(game, effect_class, function,
            f"path offset {path_offset} outside record size {step}")
        return None
    rows = {}
    for record in range(first, last, step):
        data, why = exe.read(record, step)
        if data is None:
            _nf(game, effect_class, record, f"record unreadable ({why})")
            break
        shader_id = struct.unpack_from("<i", data, 0)[0]
        path_pointer = struct.unpack_from("<Q", data, path_offset)[0]
        label_pointer = (struct.unpack_from("<Q", data, 8)[0]
                         if path_offset >= 16 else 0)
        path = _normalise_effect_path(_read_wide(exe, path_pointer))
        if shader_id < 0 or path is None:
            _nf(game, effect_class, record,
                f"record id {shader_id} path pointer 0x{path_pointer:x} invalid")
            continue
        label = _read_ascii(exe, label_pointer) or ""
        rows[shader_id] = EffectEntry(game, effect_class, shader_id, label, path)
    if not rows:
        _nf(game, effect_class, function, "effect table has no readable rows")
        return None
    return rows


def decode_prop_effects(game, executable):
    """Read the PRP <Type> -> effect path table of *game*, or {}."""
    game = str(game)
    addresses = PROP_TYPE_ADDRESSES.get(game)
    if addresses is None or executable is None:
        return {}
    type_table, effect_table = addresses
    names = []
    for index in range(64):
        pointer_data, _why = executable.read(type_table + index * 8, 8)
        if pointer_data is None:
            break
        pointer = struct.unpack_from("<Q", pointer_data, 0)[0]
        if not pointer:
            break
        name = _read_ascii(executable, pointer)
        if not name:
            break
        names.append(name)
    effects = {}
    paths = []
    for index, name in enumerate(names):
        pointer_data, _why = executable.read(effect_table + index * 8, 8)
        if pointer_data is None:
            break
        pointer = struct.unpack_from("<Q", pointer_data, 0)[0]
        path = _normalise_effect_path(_read_wide(executable, pointer))
        if path is None:
            _nf(game, f"prop:{name}", effect_table + index * 8,
                f"effect pointer 0x{pointer:x} is not a wide .fx path")
            continue
        effects[name.lower()] = path
        paths.append((name, path))
    if names and not effects:
        _nf(game, "prop", type_table, "prop type table has no readable effects")
    _log("engine.effect",
         f"decoded {game} prop effects: {len(effects)}/{len(names)} types",
         code="ENGINE-EFFECT-LOOKUP", game=game,
         prop_effects={name: path for name, path in paths})
    return effects


def decode_lookup(game, executable):
    """Decode all effect tables of ``game`` from ``executable``."""
    game = str(game)
    definitions = FUNCTION_ADDRESSES.get(game)
    if not definitions:
        _log("engine.effect", f"no decoded effect lookup for game {game}",
             level="WARN", code="NF-EFFECT-LOOKUP", game=game)
        return None
    if executable is None:
        _log("engine.effect", f"{game} executable is not open",
             level="WARN", code="NF-EFFECT-LOOKUP", game=game)
        return None
    if game in MATERIAL_EFFECT_CALL:
        verify_material_effect_call(game, executable)
    tables = {}
    constants = {}
    for effect_class, spec in definitions.items():
        if "constant" in spec:
            entry = _decode_constant(executable, game, effect_class,
                                     spec["constant"])
            if entry is not None:
                constants[effect_class] = entry
        if "table" in spec:
            rows = _decode_table(executable, game, effect_class,
                                 spec["table"])
            if rows:
                tables[effect_class] = rows
    prop_effects = decode_prop_effects(game, executable)
    _log("engine.effect",
         f"decoded {game} effect lookup: "
         + ", ".join(
             f"{cls}={len(rows)} ids"
             for cls, rows in sorted(tables.items()))
         + (f", constants={','.join(sorted(constants))}" if constants else ""),
         code="ENGINE-EFFECT-LOOKUP", game=game,
         tables={cls: {sid: row.path for sid, row in rows.items()}
                 for cls, rows in tables.items()},
         constants={cls: row.path for cls, row in constants.items()})
    return EffectLookup(game, executable, tables, constants, prop_effects)


_CACHE = {}
_NOT_FOUND = set()      # (game, install root) already reported without an executable
_DECODING = threading.Lock()    # all parts of a first building ask at the same time


def load_lookup(game, install_root=None, executable=None):
    """Cached EffectLookup for an installed game, or None (NF logged)."""
    game = str(game)
    if executable is None:
        root = engine_runtime.installed_root(game, install_root)
        path = engine_runtime.executable_path(game, root) if root else None
        if not path:
            # Asked for every material; one line says it for all of them.
            if (game, root) not in _NOT_FOUND:
                _NOT_FOUND.add((game, root))
                _log("engine.effect",
                     f"{game} executable not found (install root {root!r})",
                     level="WARN", code="NF-EFFECT-LOOKUP", game=game,
                     install_root=str(root or ""))
            return None
        key = (game, os.path.abspath(path), os.path.getmtime(path),
               os.path.getsize(path))
    else:
        key = (game, "explicit", id(executable))
    if key not in _CACHE:
        with _DECODING:
            if key in _CACHE:
                return _CACHE[key]
            if executable is None:
                executable = engine_runtime.GameExecutable.open(path)
            if executable is None:
                _log("engine.effect", f"cannot open {path}",
                     level="WARN", code="NF-EFFECT-LOOKUP", game=game, path=path)
                return None
            lookup = decode_lookup(game, executable)
            if lookup is None:
                return None
            _CACHE[key] = lookup
    return _CACHE[key]


def resolve(game, shader_id, effect_class=None, install_root=None,
            executable=None):
    """EffectEntry of ``shader_id`` in ``game``, or None (NOT FOUND)."""
    lookup = load_lookup(game, install_root=install_root, executable=executable)
    if lookup is None:
        return None
    return lookup.resolve(shader_id, effect_class)


def effect_path(game, shader_id, effect_class=None, install_root=None,
                executable=None):
    entry = resolve(game, shader_id, effect_class, install_root, executable)
    return entry.path if entry else ""


def prop_effect(game, prop_type, install_root=None, executable=None):
    """Shipped effect path the 1800 prop type picks, or "" (NOT FOUND)."""
    lookup = load_lookup(game, install_root=install_root, executable=executable)
    if lookup is None:
        return ""
    return lookup.prop_effect(prop_type)
