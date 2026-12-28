"""Which pieces of cloth of an Anno 117 object show one simulation together.

PROVEN in Anno117.exe (addresses of the analysed copy):

* 0x142530630 gives a piece its simulation. A cloth entry with
  <UniqueSimulation> 0 gets a new one for its first pieces, up to the limit at
  +0xc0 of the cloth manager (set at 0x14ab8aa15); every further piece of that
  entry takes one of them in turn. With 1 a piece always has its own;
* the entry is the key: the same mesh in another .cfg, or in a second entry of
  this one, starts over;
* a simulation with more than one piece runs unturned (its matrix is set to the
  identity at 0x1425308ed and no longer updated, 0x14abac66b), so the wind blows
  along the cloth's own axes, and each piece places the result itself.
"""
from __future__ import annotations

import re

import cfg_text
import engine_runtime
import exe_instructions

GAME = "117"
ENTRY = "shared_entry"      # of a clothSim record: where its entry is in the .cfg
CFG = "cfg"
_LIMIT = exe_instructions.Instruction(
    "48893d????????c787c0000000????????4c89a7c0010000", 0x14ACBB891, "<13xI7x")
_CACHE = {}


def entry(text, block):
    """What a clothSim record needs to be shared; {} when it has its own simulation."""
    own = re.sub(r"<Materials>.*?</Materials>", "", block, flags=re.S | re.I)
    unique = (cfg_text.cfg_field(own, "UniqueSimulation") or "").strip()
    return {ENTRY: text.find(block)} if unique == "0" else {}


def limit(install_root=None):
    """The most simulations of one entry, or None (reported once)."""
    root = engine_runtime.installed_root(GAME, install_root)
    if root not in _CACHE:
        found = exe_instructions.read_all(GAME, {"limit": _LIMIT}, _not_found, root)
        _CACHE[root] = found and found["limit"][0]
    return _CACHE[root]


def _not_found(name, **fields):
    engine_runtime._log("cloth", f"Anno 117 cloth sharing {name} NOT FOUND; every piece "
                        "of cloth is simulated on its own", level="WARN",
                        code="NF-CLOTH-SHARING-117", name=name, **fields)


def leaders(parts):
    """Per piece of cloth: the number of the piece whose simulation it shows
    (its own number when it is the first one)."""
    most, rings, shown = None, {}, []
    for number, part in enumerate(parts):
        shown.append(number)
        key = part["sim"].get(CFG), part["sim"].get(ENTRY)
        if None in key:
            continue
        most = most or limit()
        if not most:
            continue
        ring = rings.setdefault(key, {"first": [], "turn": 0})
        if len(ring["first"]) < most:
            ring["first"].append(number)
            continue
        leader = ring["first"][ring["turn"]]
        ring["turn"] = (ring["turn"] + 1) % len(ring["first"])
        if _same_mesh(parts[leader], part):
            shown[number] = leader
    return shown


def _same_mesh(a, b):
    """A shared simulation moves one mesh: another one keeps its own."""
    return all(a[name] == b[name] for name in ("own_positions", "whole", "colours"))
