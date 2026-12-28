"""How Anno 1800 divides its sun shadow map over the view.

CShadowManager (Anno1800.exe 0x141e9e3a0, 0x141ea5510) cuts the view into one
to four parts (shadow_partitions). Every number is read from the installed game;
one that is NOT FOUND is reported and the viewer keeps its single box
(shadow_rules).
"""
from __future__ import annotations

import struct
from dataclasses import dataclass

import banding_1800
import engine_runtime
import shadow_glide
import shader_sources
import shadow_partitions

GAME = "1800"
_ANALYSIS = "data/shaders/fx/shadow.fx"
_SAMPLING = "data/shaders/include/functions_shadow.fxh"
_FLOAT = r"([0-9]*\.?[0-9]+)f?"

# Quality function 0x14f8dcd00, the branch of the menu's best Shadow level (4).
_MAP_SIZE = (0x14F8DCDAF, "c7830c010000", 4, "SunMapSize")
_MOST = (0x14F8DCDB9, "c78320010000", 4, "SunMapMostParts")
_STEP = (0x14F8DCD49, "c7811c010000", "SunMapPartStep")
# The mode is stored scrambled: mov r8d, [rip+d]; xor r8d, key.
_MODE = (0x14F8DCD7D, "448b05", "4181f0", "SunMapMode")
# 0x141e9e4fb: cmp eax, the configured mode in which shader passes fit the parts.
_SHADER_MODE = (0x141E9E4FB, "83f8", 1, "SunMapShaderMode")
# 0x141ea5510.
_LITERALS = {
    "one": (0x141EA5639, "f3440f1015"),
    "look_range": (0x141EA5666, "f30f5e0d"),
    "look_power": (0x141EA5672, "f30f100d"),
    "half": (0x141EA56F2, "f30f1035"),
}
# The measuring pass 0x141dc1350, where it sets cLastFrameBlend.
_GLIDE = {
    "jump": (0x141DC1ABF, "f30f5c05"),
    "jump_slope": (0x141DC1AE1, "f30f5905"),
    "turn": (0x141DC1B1C, "f30f5c05"),
    "turn_range": (0x141DC1B24, "f30f5e05"),
    "most": (0x141DC1B3A, "f30f5905"),
}
# Shipped shader text: name -> (file, pattern, group).
_TEXT = {
    "parts": (_SAMPLING, r"#define\s+SHADOW_MAP_CASCADE_COUNT\s+([0-9]+)", 1),
    "farthest": (_SAMPLING, rf"#define\s+MAX_SHADOW_DISTANCE_WS\s+{_FLOAT}", 1),
    "overlap": (_SAMPLING, rf"#define\s+SHADOW_CASCADE_OVERLAP_FACTOR\s+{_FLOAT}", 1),
    "unused_split": (_ANALYSIS, rf"partition\s*>=\s*cUsedShadowPartitions\s*\)\s*\{{\s*return\s+{_FLOAT}", 1),
    "nearest": (_ANALYSIS, rf"minZ\s*=\s*max\(\s*minZ\s*,\s*{_FLOAT}\s*\)", 1),
    "short_count": (_ANALYSIS, r"cUsedShadowPartitions\s*==\s*([0-9]+)\s*&&\s*partition\s*==\s*([0-9]+)", 1),
    "short_part": (_ANALYSIS, r"cUsedShadowPartitions\s*==\s*([0-9]+)\s*&&\s*partition\s*==\s*([0-9]+)", 2),
    "short_factor": (_ANALYSIS, rf"splitDistanceVS\s*\*=\s*{_FLOAT}", 1),
    "empty_depth": (_ANALYSIS, rf"noTerrain\s*=\s*depthPS\s*>=\s*{_FLOAT}", 1),
    "plane_limit": (_ANALYSIS, rf"rDotn\s*<\s*{_FLOAT}", 1),
    "margin": (_ANALYSIS, rf"float\s+zOffset\s*=\s*{_FLOAT}", 1),
}


@dataclass(frozen=True)
class PartitionRules1800(shadow_partitions.PartitionRules):
    """0x141ea5510 (count and light view) and the shipped shadow.fx."""
    short_count: int         # with so many parts, this one is made shorter
    short_part: int
    short_factor: float

    zero_is_nothing = True

    def splits(self, count, nearest, farthest):
        nearest, farthest = self.held(nearest, farthest)
        ends = []
        for part in range(self.parts):
            if part >= count:
                ends.append(self.unused_split)
                continue
            end = nearest * (farthest / nearest) ** ((part + 1) / count)
            if count == self.short_count and part == self.short_part:
                end *= self.short_factor
            ends.append(end)
        return tuple(ends)

    def mixed(self, count):
        return self.parts + 1       # every part, and what lies beyond the last

    def nothing_at(self, near, far):
        return self.empty_depth


def noise(read_entry):
    """cBlueNoiseTex, or None (reported)."""
    return banding_1800.load(read_entry)


_CACHE = {}


def rules(install_root=None, read=None):
    """The :class:`PartitionRules1800`, or None when a number is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    if root not in _CACHE:
        _CACHE[root] = _read_rules(engine_runtime.open_reader(GAME, root), read)
    return _CACHE[root]


def glide(install_root=None):
    """The :class:`shadow_glide.Glide`, or None when a number is NOT FOUND
    (reported): the parts then follow the view at once."""
    reader = engine_runtime.open_reader(GAME, install_root or engine_runtime.installed_root(GAME))
    found = {name: reader.rip_float(at, form, "SunMapGlide" + name.title().replace("_", ""))
             for name, (at, form) in _GLIDE.items()}
    return None if None in found.values() else shadow_glide.Glide(**found)


def _read_rules(reader, read):
    found = {"map_size": reader.immediate(*_MAP_SIZE), "most": reader.immediate(*_MOST),
             "step": reader.immediate_float(*_STEP)}
    mode, wanted = _scrambled(reader, *_MODE), reader.immediate(*_SHADER_MODE)
    for name, (at, form) in _LITERALS.items():
        found[name] = reader.rip_float(at, form, "SunMap" + name.title().replace("_", ""))
    for name, (path, pattern, group) in _TEXT.items():
        found[name] = shader_sources.source_number(
            GAME, path, pattern, "SunMap" + name.title().replace("_", ""), read=read, group=group)
    if mode is None or mode != wanted or None in found.values():
        return None
    for name in ("parts", "short_count", "short_part"):
        found[name] = int(found[name])
    return PartitionRules1800(**found) if found["most"] <= found["parts"] else None


def _scrambled(reader, instruction, load, key, name):
    """The number a ``mov r32, [rip+d]`` and the ``xor r32, key`` after it make."""
    distance = reader.immediate(instruction, load, 4, name + "Place")
    after = instruction + len(load) // 2 + 4
    mask = reader.immediate(after, key, 4, name + "Key")
    if None in (distance, mask):
        return None
    raw, _where = reader.executable.read(after + distance, 4)
    return None if raw is None else struct.unpack("<I", raw)[0] ^ (mask & 0xFFFFFFFF)
