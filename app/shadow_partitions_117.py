"""How Anno 117 divides its sun shadow map over the view.

PROVEN (Anno117.exe; addresses of the analysed copy, the installed build has
them elsewhere): the Shadow levels 0x14a07ab40 (the best one is read), copied to
CShadowManager by 0x1425e1c50; number of parts, their pieces and the light's
view 0x1425e4530; the constants 0x1425e41e0. Unlike Anno 1800 the last part
holds everything from the eye to the reach of the shadows (for the fog), and
does not mix with the part before it. A number that is NOT FOUND is reported and
the viewer keeps its single box (shadow_rules).
"""
from __future__ import annotations

import functools
import io
import posixpath
import struct
from dataclasses import dataclass
from typing import NamedTuple

from PIL import Image

import debug_tools
import engine_runtime
import exe_instructions
import shader_sources
import shadow_glide
import shadow_partitions

GAME = "117"
_ANALYSIS = "data/shaders/fx/shadow.fx"
_SAMPLING = "data/shaders/include/functions_shadow.fxh"
_FLOAT = r"([0-9]*\.?[0-9]+)f?"

_I = exe_instructions.Instruction
_NUMBERS = {    # addresses: the installed build of 2026-12
    "SunMapPartStep": _I("c78178010000????????8b5160", 0x14A1EBAFF, "<6xf"),
    # most parts; the last part holds all (+0x188), and everything casts into it
    # (+0x18a, see 0x142625d39); map size; reach.
    "SunMapBestLevel": _I(
        "c7817c010000????????ba????????c78188010000????????899164010000"
        "440fb6ca440fb6d2741541b8????????c78180010000????????",
        0x14A1EBB3B, "<6xI5x6xBBBB6x4x4x2x2xI6xf"),
}
_LOADS = {      # layout: (end of the load in the run, bytes it reads)
    # vaddss 1, vdivss 1.3, vmovss 2 (the power), clamped to 0..1.
    "SunMapLook": _I(
        "c5fa104334c5fa5fc9c4c17258d0c5ea5e05????????c5fa100d????????c5c25fc0c4c17a5dc0",
        0x1425E57D6, ((22, 4), (30, 4))),
    # The 1 above, and the half of the pieces.
    "SunMapOne": _I("c57a1005????????48895810", 0x1425E569D, ((8, 4),)),
    "SunMapHalf": _I("4585f60f84????????c5fa1035????????4889b42410010000", 0x1425E5863,
                     ((17, 4),)),
    "SunMapNoise": _I(
        "c5fa7f4d3f41b831000000488d15????????488d4d2fe8????????90c5f9efc0c5f81145f7",
        0x1425639CA, ((18, 100),)),
}
# The manager's update 0x1425e26e0, where it sets cLastFrameBlend.
_GLIDE = {
    "SunMapGlideJump": _I(      # vsubss, vmulss, vmovss 1, movzx, vxorps
        "c5fa5c05????????c5fa590d????????c5fa102d????????0fb683????????c5c857f6",
        0x1425E3ACB, ((8, 4), (16, 4))),
    "SunMapGlideTurn": _I(      # vsubss, vdivss, vmovss (the most), vmaxss
        "c5f25c15????????c5ea5e05????????c5fa1015????????c5ca5fc0",
        0x1425E3B24, ((8, 4), (16, 4), (24, 4))),
}
# Shipped shader text: name -> (file, pattern).
_TEXT = {
    "parts": (_SAMPLING, r"#define\s+SHADOW_MAP_CASCADE_COUNT\s+([0-9]+)"),
    "overlap": (_SAMPLING, rf"#define\s+SHADOW_CASCADE_OVERLAP_FACTOR\s+{_FLOAT}"),
    "unused_split": (_ANALYSIS, rf"partition\s*>=\s*cUsedShadowPartitions\s*\)\s*\{{\s*return\s+{_FLOAT}"),
    "nearest": (_ANALYSIS, rf"minZ\s*=\s*max\(\s*minZ\s*,\s*{_FLOAT}\s*\)"),
    "empty_depth": (_ANALYSIS, rf"noTerrain\s*=\s*depthPS\s*<\s*{_FLOAT}"),
    "plane_limit": (_ANALYSIS, rf"rDotn\s*<\s*{_FLOAT}"),
    "margin": (_ANALYSIS, rf"float\s+zOffset\s*=\s*{_FLOAT}"),
    "volume_share": (_ANALYSIS, rf"min\(\s*maxZ\s*,\s*{_FLOAT}\s*\*\s*cShadowMaxDistance"),
    "volume_start": (_ANALYSIS, rf"float\s+prev\s*=\s*{_FLOAT}"),
    "sky_fall": (_ANALYSIS, rf"dir\.y\s*>\s*-\s*{_FLOAT}"),
}
_SHIPPED_AS = "_0.dds"      # every texture's best size


@dataclass(frozen=True)
class PartitionRules117(shadow_partitions.PartitionRules):
    """0x1425e4530 and the shipped shadow.fx, with cShadowVolumetricCascade on."""
    volume_share: float      # the other parts end within this share of the reach
    volume_start: float      # the last part begins this far from the eye
    sky_fall: float          # lines that fall less than this count as sky

    volume = True

    @property
    def sky_from(self):
        return -self.sky_fall

    def count(self, look_up, top_up):
        wanted = self.wanted(look_up, top_up)
        if wanted >= 2:             # one more for the part that holds all
            wanted += 1
        return min(max(wanted, 1), self.most)

    def splits(self, count, nearest, farthest):
        nearest, farthest = self.held(nearest, farthest)
        farthest = min(farthest, self.volume_share * self.farthest)
        return tuple(
            self.unused_split if part >= count else
            self.farthest if part == count - 1 else
            nearest * (farthest / nearest) ** ((part + 1) / (count - 1))
            for part in range(self.parts))

    def mixed(self, count):
        return count - 1

    def nothing_at(self, near, far):
        # The game's depth is near / distance: 1 at the camera, 0 without end.
        limit = near / self.empty_depth
        return far * (limit - near) / (limit * (far - near)) if limit < far else 1.0

    def corners(self, matrices):
        """The view's four corners where the last part begins."""
        proj, _view, _to_view, to_world = matrices
        ahead = self.volume_start
        points = []
        for x, y in ((-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)):
            seen = (ahead * (x + proj[8]) / proj[0], ahead * (y + proj[9]) / proj[5], -ahead)
            points.append(tuple(sum(to_world[4 * row + axis] * seen[row] for row in range(3))
                                + to_world[12 + axis] for axis in range(3)))
        return tuple(points)


class Noise(NamedTuple):
    size: tuple             # width, height
    texels: bytes           # one byte each, the top row first


def _not_found(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; the sun's shadow keeps one box",
                    level="WARN", code="NF-LIGHTING", name=name, game=GAME, **fields)


def rules(install_root=None, read=None):
    """The :class:`PartitionRules117`, or None when a number is NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    held = _loaded(root)
    if held is None:
        return None
    found, floats, _picture = held
    step, = found["SunMapPartStep"]
    most, volume, _some, everything, _last, size, reach = found["SunMapBestLevel"]
    if not (volume and everything):
        _not_found("SunMapBestLevel", last_part_holds_all=volume, everything_casts=everything)
        return None
    text = {name: shader_sources.source_number(
        GAME, path, pattern, "SunMap" + name.title().replace("_", ""), read=read)
        for name, (path, pattern) in _TEXT.items()}
    if None in text.values() or most > text["parts"]:
        return None
    text["parts"] = int(text["parts"])
    return PartitionRules117(map_size=size, most=most, step=step, farthest=reach,
                             **floats, **text)


@functools.lru_cache(maxsize=2)
def _loaded(root):
    """``(operands, floats, noise picture's path)`` of the executable, or None."""
    executable = engine_runtime.open_reader(GAME, root).executable
    if executable is None:
        _not_found("Anno117.exe")
        return None
    found = {name: exe_instructions.operands(executable, name, wanted, _not_found)
             for name, wanted in _NUMBERS.items()}
    held = {name: exe_instructions.loads(executable, name, wanted, _not_found)
            for name, wanted in _LOADS.items()}
    if None in found.values() or None in held.values():
        return None

    def number(name, place=0):
        return struct.unpack("<f", held[name][place])[0]

    floats = {"one": number("SunMapOne"), "half": number("SunMapHalf"),
              "look_range": number("SunMapLook"), "look_power": number("SunMapLook", 1)}
    picture = held["SunMapNoise"][0].decode("utf-16-le", "replace").split("\0")[0]
    return found, floats, picture


@functools.lru_cache(maxsize=2)
def glide(install_root=None):
    """The :class:`shadow_glide.Glide`, or None when a number is NOT FOUND
    (reported): the parts then follow the view at once."""
    root = install_root or engine_runtime.installed_root(GAME)
    executable = engine_runtime.open_reader(GAME, root).executable
    if executable is None:
        return None             # rules reports it
    held = [exe_instructions.loads(executable, name, wanted, _no_glide)
            for name, wanted in _GLIDE.items()]
    if None in held:
        return None
    return shadow_glide.Glide(*(struct.unpack("<f", raw)[0] for loads in held for raw in loads))


def _no_glide(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; the sun shadow's parts do not glide",
                    level="WARN", code="NF-LIGHTING", name=name, game=GAME, **fields)


def noise(read_entry):
    """cBlueNoiseTex (0x142562890), or None (reported). INFERRED: its values are
    used as stored; the shader needs them to average one half."""
    held = _loaded(engine_runtime.installed_root(GAME))
    if held is None:
        return None
    path = posixpath.splitext(held[2])[0] + _SHIPPED_AS
    try:
        data = read_entry(path)
        if data:
            with Image.open(io.BytesIO(data)) as image:
                red = image.convert("RGB").getchannel("R")
                return Noise(red.size, red.tobytes())
    except (OSError, ValueError) as exc:
        path = f"{path}: {exc}"
    _not_found("cBlueNoiseTex", path=path)
    return None
