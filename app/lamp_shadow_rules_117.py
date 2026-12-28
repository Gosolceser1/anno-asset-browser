"""The numbers of Anno 117's lamp shadows.

PROVEN (Anno117.exe; the installed build has this code 0x1150 further on): the
game draws them at lighting quality 2 and 3 (0x14a079c20 sets the switch that
0x142582440 hands to the shaders as ENABLE_LOCAL_SHADOWS). All maps share one
depth picture (0x14a8f63d0). A lamp's importance (0x14247e2a0) gives the level
of its tile (0x14247c710), and how full the picture is sets the scale of every
importance (0x14247d345). What the shaders do with a map is their own text.
"""
from __future__ import annotations

import functools
import math
import re
from typing import NamedTuple

import debug_tools
import engine_runtime
import exe_instructions
import hlsl_glsl
import shader_sources

GAME = "117"
LIGHTING = "data/shaders/include/functions_lighting_base.fxh"
LIGHTS = "data/shaders/include/functions_light.fxh"
RANDOM = "data/shaders/include/functions_random.fxh"
CASTER = "data/shaders/include/model_footer.fxh"

_I = exe_instructions.Instruction
_MANAGER = _I(                      # the shadow manager's constructor, 0x142588930
    "c783c0000000????????" "c783c4000000????????" "c683c800000001" "4489b3cc000000"
    "c783d000000000000001" "66c783d40000000100" "c783d8000000????????"
    "c783dc000000????????" "c783e0000000????????" "c783e4000000????????"
    "c783e8000000????????" "c783ec000000????????" "c783f0000000????????"
    "c783f4000000????????" "c783f8000000????????" "c783fc000000????????",
    0x142589B06, "<6xf6xf7x7x10x9x6xf6xf6xf6xI6xI6x4x6x4x6x4x6x4x6xI")
_LAST_LEVEL = _I("4183f8??7224", 0x14247E366, "<3xB")           # cmp r8d, 3; jb
_TILE = _I("b8????????412b4424d8", 0x142480F76, "<xI")          # mov eax, 2: level of a unit
_SHIFT = _I("c1e3??c1e7??", 0x142480FB7, "<2xB")                # shl ebx, 7; shl edi, 7
_ATLAS = _I("c74587????????", 0x14AA50B95, "<3xHH")             # width, height

# name -> (address, instruction before the displacement)
_FLOATS = {
    "nearest": (0x14247DA2E, "c5fa1005"),       # 5.0: importance of the second level
    "first": (0x14247DA87, "c5ca580d"),
    "wide": (0x14247DA61, "c5f25c15"),          # a cone's opening that needs no less
    "narrowing": (0x14247DA69, "c5ea5e1d"),
    "cell_share": (0x14247E4FE, "c5fa591d"),    # one smallest tile's part of the picture
    "crowded": (0x14247E530, "c5e25e0d"),
    "half": (0x14247E51E, "c5fa1025"),
    "losses": (0x14247E55B, "c5fa5e0d"),
    "roomy": (0x14247E57D, "c5e25905"),
    "per_second": (0x14247E5B7, "c5ea5905"),
}
_SAMPLE_ROWS = 16
_SAMPLES_AT = 0x1425E5357
_SAMPLES_SIZE = 0x1C3
_SAMPLES_FIELD = 0x98       # of the constants' block: the first row


class ShadowRules(NamedTuple):
    scale: float            # of the importances, before the picture's fullness is known
    least: float            # importance a lamp without a map needs to get one
    fall: float             # how importance falls with the way beyond the lamp's reach
    keep: float             # levels a tile may be off before it is changed
    faces_a_frame: int      # of moving things
    levels: int             # 0: the largest tiles
    tile: int               # width of the smallest tile
    atlas: int
    near: float
    point: tuple            # (samples, radius in texels) of a lamp's lookup
    spot: tuple
    samples: tuple
    numbers: dict           # _FLOATS

    def importance(self, away, reach):
        """0x14247e2a0, of a lamp *away* from the eye."""
        return reach / (max(0.0, away - reach) * self.fall + 1.0)

    def level(self, importance, scale, cos_outer=None):
        """The exact level of a lamp's tile (0x14247c710); *cos_outer*: a cone's Phi."""
        n = self.numbers
        if importance <= 0.0:
            return math.inf
        level = max(0.0, math.log2(n["nearest"] / (importance * scale)) + n["first"])
        if cos_outer is not None:
            opening = 2.0 * math.acos(max(-1.0, min(1.0, cos_outer)))
            level += min(max((opening - n["wide"]) / n["narrowing"], 0.0), 1.0)
        return level

    def tile_size(self, level):
        return self.tile << (self.levels - 1 - level)

    def wanted_scale(self, scale, free, losses):
        """What the picture's fullness asks for (0x14247d345). *free*: its free
        part, *losses*: levels lost because a tile was not to be had."""
        n = self.numbers
        half, crowded = n["half"], n["crowded"]
        if free < crowded:
            scale = (1.0 - free / crowded) * half + free / crowded * scale
        lost = min(losses / n["losses"], 1.0)     # more would turn the scale around
        scale = (1.0 - lost) * scale + lost * half
        if free > half:
            room = (free - half) / half
            scale = (1.0 - room) * scale + room * n["roomy"]
        return scale


class ShadowShaders(NamedTuple):
    """GLSL of the shipped shaders' own text."""
    lookup: str             # needs PI, the atlas and cShadowSampleOffsets
    bias: str               # moves positionWS; needs normalWS, light place and factor
    cube_axes: tuple        # per face: (x, y, away), what suv and maxDir are along


def _not_found(name, **fields):
    debug_tools.log("lighting", f"{name} NOT FOUND; lamps cast no shadow",
                    level="WARN", code="NF-LIGHTING", name=name, game=GAME, **fields)


def read():
    """``(ShadowRules, ShadowShaders)``, or None (reported) when a part is NOT FOUND."""
    texts = {path: shader_sources.source_text(GAME, path)
             for path in (LIGHTING, LIGHTS, RANDOM, CASTER)}
    return _read(engine_runtime.installed_root(GAME), tuple(texts.items()))


@functools.lru_cache(maxsize=2)
def _read(root, texts):
    texts = dict(texts)
    for path, text in texts.items():
        if not text:
            _not_found(path)
            return None
    try:
        shaders = shader_parts(texts)
        numbers = shader_numbers(texts)
    except hlsl_glsl.NotFound as missing:
        _not_found(str(missing))
        return None
    found = exe_instructions.read_all(GAME, {
        "LampShadowManager": _MANAGER, "LampShadowLevels": _LAST_LEVEL,
        "LampShadowTileLevel": _TILE, "LampShadowTile": _SHIFT,
        "LampShadowAtlas": _ATLAS}, _not_found, root)
    reader = engine_runtime.open_reader(GAME, root)
    floats = {name: reader.rip_float(*where, f"LampShadow {name}")
              for name, where in _FLOATS.items()}
    samples = _samples(reader.executable)
    if found is None or None in floats.values() or samples is None:
        return None
    scale, least, fall, keep, _important, _faces, _lights, moving = found["LampShadowManager"]
    width, height = found["LampShadowAtlas"]
    levels, = found["LampShadowLevels"]
    if width != height or found["LampShadowTileLevel"] != (levels - 1,):
        _not_found("LampShadowAtlas", width=width, height=height, levels=levels)
        return None
    return ShadowRules(scale, least, fall, keep, moving, levels,
                       1 << found["LampShadowTile"][0], width, *numbers, samples,
                       floats), shaders


def sun_samples(install_root=None):
    """cShadowSampleOffsets, or () (reported) when NOT FOUND."""
    root = install_root or engine_runtime.installed_root(GAME)
    return _samples(engine_runtime.open_reader(GAME, root).executable) or ()


def _samples(executable):
    """cShadowSampleOffsets, which 0x1425e4207 writes number by number."""
    code, _where = executable.read(_SAMPLES_AT, _SAMPLES_SIZE) if executable else (None, "")
    found = {}
    # mov dword or qword [rbx + field], number
    for field, number in re.findall(rb"\xc7\x83(..\x00\x00)(.{4})", code or b"", re.S):
        found[int.from_bytes(field, "little")] = number
    rows = [tuple(found.get(_SAMPLES_FIELD + 16 * row + part) for part in (0, 4))
            for row in range(_SAMPLE_ROWS)]
    if any(None in row for row in rows):
        _not_found("cShadowSampleOffsets", read=len(found))
        return None
    return tuple(tuple(_float(number) for number in row) for row in rows)


def _float(number):
    return memoryview(number).cast("f")[0]


def shader_numbers(texts):
    """``(near, point lookup, spot lookup)`` of the shipped shaders."""
    near = re.search(r"#define\s+LOCAL_SHADOW_NEAR_PLANE\s+([\d.]+)", texts[LIGHTS])
    text = shader_sources.strip_comments(texts[LIGHTING])
    lookups = [re.search(
        r"sampleCount\s*=\s*(\d+)u;\s*const float sampleRadius\s*=\s*([\d.]+);\s*"
        r"const float sampleAngle\s*=\s*RandomFromPos\([^;]*;\s*" + use, text)
        for use in (r"if \(!SampleLocalShadowCube", r"shadowFac \*= SampleLocalShadowAtlas")]
    if near is None or None in lookups:
        raise hlsl_glsl.NotFound("the lamp shadow lookup's numbers")
    return (float(near[1]), *((int(found[1]), float(found[2])) for found in lookups))


def shader_parts(texts):
    """The ShadowShaders of the shipped *texts*."""
    lighting = hlsl_glsl.Source(texts[LIGHTING])
    lookup = (hlsl_glsl.Source(texts[LIGHTS]).struct("ShadowAtlasSlot")
              + hlsl_glsl.Source(texts[RANDOM]).function("RandomFromPos")
              + "".join(map(lighting.function, ("GetCubemapProjection", "ViewZToDepth",
                                                "SampleLocalShadowAtlas"))))
    # GLSL's const is for numbers known beforehand only, and one number has no x.
    lookup = re.sub(r"\bconst ", "", lookup).replace("slot.Size.x", "slot.Size")
    body = re.search(r"float3 fromLight\s*=.*?positionWS\.xyz\s*\+=\s*ldir \* zBias;",
                     shader_sources.strip_comments(texts[CASTER]), re.S)
    if body is None:
        raise hlsl_glsl.NotFound("vsLocalShadow's bias")
    return ShadowShaders(lookup, hlsl_glsl.converted(body[0]), cube_axes(texts[LIGHTING]))


def cube_axes(text):
    """The axes of GetCubemapProjection's six faces, in their order."""
    faces = re.findall(r"suv\s*=\s*float2\((-?)dir\.([xyz]),\s*(-?)dir\.([xyz])\)\s*/\s*"
                       r"(-?)dir\.([xyz]);\s*return (\d);", text)
    if [face[6] for face in faces] != list("012345"):
        raise hlsl_glsl.NotFound("GetCubemapProjection")
    return tuple(tuple(tuple((-1.0 if face[at] else 1.0) * (axis == face[at + 1])
                             for axis in "xyz") for at in (0, 2, 4)) for face in faces)
