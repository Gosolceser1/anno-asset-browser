"""Engine texture-sampler constants read from the installed executable.

Anno 1800 declares ``MAX_ANISOTROPY`` in its shipped ``defines.fxh``.  Anno
117 does not put it in shader text: the value lives in the 117 executable's
static-sampler description table decoded in the Old project
(``ANNO117-EFFECT-BINDING.md`` §6.4: 13 entries, filter/addresses/comparison
/max-anisotropy at +0..+7, anisotropic entries s7..s10 ×8).  The installed
117 build is newer than the Old copy, so the table was re-located on the
installed file: entry-0 bytes ``00 01 01 01 00 00 08 00`` match at
``0x145571868`` (and a copy at ``0x14558fb18``); all 13 entries validate.

A read outside the validated table, or with a malformed field, logs
``NF-SAMPLER-STATE`` and returns None; no anisotropy number is substituted.
"""
from __future__ import annotations

import struct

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


def _nf(game, address, reason):
    _log("engine.sampler",
         f"static sampler state {game} at 0x{address:x}: {reason}; no value "
         "substituted",
         level="WARN", code="NF-SAMPLER-STATE", game=str(game),
         address=f"0x{address:x}", reason=reason)


# Installed Anno117.exe static-sampler table (decoded 2025/2026 build).
STATIC_SAMPLER_TABLES = {
    "117": (0x145571868, 0x14558FB18),
}
SAMPLER_ENTRY_SIZE = 0x20
SAMPLER_ENTRY_COUNT = 13


def _validate_entry(entry):
    filter_mode = entry[0]
    address_u, address_v, address_w = entry[1], entry[2], entry[3]
    border = entry[4]
    comparison = entry[5]
    max_anisotropy = struct.unpack_from("<H", entry, 6)[0]
    return (filter_mode in (0, 1, 2)
            and address_u <= 3 and address_v <= 3 and address_w <= 3
            and border <= 3 and comparison <= 7
            and 1 <= max_anisotropy <= 16)


def _read_table(executable, address):
    data, where = executable.read(address, SAMPLER_ENTRY_COUNT * SAMPLER_ENTRY_SIZE)
    if data is None:
        return None, f"table unreadable ({where})"
    anisotropic = []
    for index in range(SAMPLER_ENTRY_COUNT):
        entry = data[index * SAMPLER_ENTRY_SIZE:(index + 1) * SAMPLER_ENTRY_SIZE]
        if not _validate_entry(entry):
            return None, f"entry {index} fails static-sampler validation"
        if entry[0] == 2:  # anisotropic filter
            anisotropic.append(struct.unpack_from("<H", entry, 6)[0])
    if not anisotropic:
        return None, "table has no anisotropic sampler entry"
    return float(max(anisotropic)), ""


def max_anisotropy(game, executable=None, install_root=None):
    """Max anisotropy of the game's engine samplers, or None (NF logged)."""
    game = str(game)
    if executable is None:
        root = engine_runtime.installed_root(game, install_root)
        path = (engine_runtime.executable_path(game, root)
                if root else None)
        if not path:
            _log("engine.sampler",
                 f"{game} executable not found; static sampler state NOT FOUND",
                 level="WARN", code="NF-SAMPLER-STATE", game=game)
            return None
        executable = engine_runtime.GameExecutable.open(path)
        if executable is None:
            _log("engine.sampler", f"cannot open {path}; static sampler state "
                 "NOT FOUND", level="WARN", code="NF-SAMPLER-STATE",
                 game=game, path=path)
            return None
    addresses = STATIC_SAMPLER_TABLES.get(game, ())
    if not addresses:
        return None
    reasons = []
    for address in addresses:
        value, reason = _read_table(executable, address)
        if value is not None:
            _log("engine.sampler",
                 f"{game} static samplers max anisotropy = {value:g} "
                 f"(table 0x{address:x})", level="INFO",
                 code="ENGINE-SAMPLER-STATE", game=game,
                 address=f"0x{address:x}", value=value)
            return value
        reasons.append(reason)
    _nf(game, addresses[0], "; ".join(reasons))
    return None
