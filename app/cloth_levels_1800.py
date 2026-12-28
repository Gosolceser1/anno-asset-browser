"""How finely Anno 1800 splits a cloth close to the camera, from its exe.

sub_141d88420 simulates level ``int((1 - clamp((distance - 20) * k / 60, 0, 1))
* 7)``: the finest one within 20 m. sub_141c7fe80 builds level ``n + 1`` by
splitting every edge longer than ``0.5 / 1.3 ** n`` metres.

sub_141d863b0 then adds up all cloths: the passes of a level, at least two, times
the edges (+0x180: as many pairs of numbers does the pass sub_141cf0d80 go over).
Above the limit at 0x141d865a5 every cloth goes down one level.
"""
from __future__ import annotations

import engine_runtime
import exe_instructions

_LIMIT = exe_instructions.Instruction(
    "4c8ba4248000000081fe????????76364c8b8798000000", 0x141D8659D, "<10xI9x")
_CACHE = {}
_LIMITS = {}


def edge_limits(install_root=None) -> tuple[float, ...]:
    """Longest edge of level 1, 2, ... finest; empty (NF) without the exe."""
    root = install_root or engine_runtime.installed_root("1800")
    if root not in _CACHE:
        reader = engine_runtime.open_reader("1800", root)
        finest = reader.rip_float(0x141d8849e, "f3440f100d", "ClothFinestLevel")
        longest = reader.rip_float(0x141c7fef9, "f30f1035", "ClothEdgeLimit")
        growth = reader.rip_float(0x141c7feec, "f30f1005", "ClothEdgeLimitGrowth")
        found = None not in (finest, longest, growth)
        _CACHE[root] = (tuple(longest / growth ** step for step in range(int(finest)))
                        if found else ())
    return _CACHE[root]


def step_limit(install_root=None):
    """The most that all cloths together may cost (edges times passes), or None (reported)."""
    root = install_root or engine_runtime.installed_root("1800")
    if root not in _LIMITS:
        found = exe_instructions.read_all("1800", {"limit": _LIMIT}, _not_found, root)
        _LIMITS[root] = found and found["limit"][0]
    return _LIMITS[root]


def _not_found(name, **fields):
    engine_runtime._log("cloth", f"Anno 1800 cloth step {name} NOT FOUND; the viewer's own "
                        "is used", level="WARN", code="NF-CLOTH-LIMIT-1800", name=name, **fields)
