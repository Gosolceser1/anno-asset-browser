"""Anno 117's bloom: the numbers of light.fx's bloom techniques.

PROVEN, light manager pass 0x1425879f0 (analysed): the ambient's BloomThreshold
goes to the shader as written, or the 2.0 its structure starts with when the
file has no such tag (most have only BloomBias, which this exe does not read:
0x14042e810 leaves the field alone). The others are fields of the manager, set once by
its constructor (installed, below). The highlights are half the frame's size and
are halved while both sides keep at least ``least_size`` pixels; the blurred
levels are then mixed back up. The lens flare (csLensFlareFeatures) mirrors one
level through the middle of the picture as fading ghosts and a ring, and is
blurred across and down with the bell curve of 0x14257fd40. Both are added to
the picture times the lens dirt. The ambient's BloomBrightness is not used by
this pass. The flare is off only while the engine makes impostor pictures
(0x142427650 sets bit 31 of its flags).

INFERRED from the pass list (0x1422ab8e0: Post Effects, Eye Adaptation, Bloom):
the picture it takes and adds to has been through the colour table; composite.fx
tone maps after it.
"""
from __future__ import annotations

import math
import re
import struct
from typing import NamedTuple

import debug_tools
import engine_runtime
import shader_sources

GAME = "117"
EFFECT = "data/shaders/fx/light.fx"
LENS_DIRT = "data/base/graphics/engine/lens/lensdirt2_0.dds"    # exe: lensdirt2.png
# Installed exe: (instruction, its bytes before the number).
_STRENGTH = (0x14AE3BB33, "c7834c060000")
_POWER = (0x14AE3BB3D, "c78350060000")
_RADIUS = (0x14AE3BB47, "c78354060000")
_LEAST_SIZE = (0x14AE3BB73, "c78360060000")
_USUAL_THRESHOLD = (0x14A3BE180, "c78324040000")
_FLAGS = (0x14AE3BB29, "c78348060000")
_FLARE = {"strength": (0x14AE3BB7D, "c78364060000"),
          "ghost_strength": (0x14AE3BBA5, "c78374060000"),
          "halo_strength": (0x14AE3BBAF, "c78378060000"),
          "dispersal": (0x14AE3BBC3, "c78380060000"),
          "halo_size": (0x14AE3BBCD, "c78384060000"),
          "distortion": (0x14AE3BBD7, "c78388060000")}
_FLARE_LEVEL = (0x14AE3BB87, "c78368060000")
_GHOSTS = (0x14AE3BBB9, "c7837c060000")
_BLUR_SAMPLES = (0x14AE3BB91, "c7836c060000")       # on one side
_BLUR_WIDTH = (0x14AE3BB9B, "c78370060000")
_BLUR_EXPONENT = (0x142580EDD, "c5fa103d")
# The manager's flags: bits the pass must have, and bits it must not have, for
# the way it is drawn here (dirt, both kinds of flare, their blur; not: a
# threshold per sample, the other norm, bloom off).
_FLAGS_ON, _FLAGS_OFF = 0x8 | 0x20 | 0x40 | 0x80, 0x1 | 0x2 | 0x10
# Two numbers are stored in halves: eax = [address]; eax ^= n, and
# eax = n; eax -= [address]; each is then written to its field.
_WEIGHT = ((0x14AE3BB51, "8b05"), (0x14AE3BB57, "35"), (0x14AE3BB5C, "898358060000"))
_DIRT = ((0x14AE3BB62, "b8"), (0x14AE3BB67, "2b05"), (0x14AE3BB6D, "89835c060000"))
_OFFSET = re.compile(r"float2\(\s*(-?[0-9.]+)\s*,\s*(-?[0-9.]+)\s*\)")
_WEIGHTS = re.compile(r"\(i\s*<\s*(\d+)\)\s*\?\s*([0-9.]+)\s*:\s*\(i\s*<\s*(\d+)\)\s*\?\s*"
                      r"([0-9.]+)\s*:\s*([0-9.]+)")


class Flare(NamedTuple):
    """The lens flare of the pass."""
    strength: float
    ghost_strength: float
    halo_strength: float
    dispersal: float
    halo_size: float
    distortion: float       # how far red and blue drift apart, in pixels
    level: int              # the way down's level it mirrors
    ghosts: int
    blur: tuple             # (offset in pixels, weight), the middle one first


class Bloom(NamedTuple):
    """What one ambient's bloom needs."""
    threshold: float
    strength: float
    power: float
    radius: float           # of the way back up, in pixels
    weight: float           # share of the sharper level on the way back up
    dirt: float             # how far the lens dirt shows
    least_size: int
    samples: tuple          # (x, y, weight) of the way down
    flare: Flare


def shader_samples(text):
    """``(x, y, weight)`` of csBloomDownscale's samples, or None."""
    text = shader_sources.strip_comments(text)
    table = re.search(r"CONST_ARRAY_BEGIN\(bloomOffsets,\s*float2,\s*(\d+)\)(.*?)CONST_ARRAY_END",
                      text, re.S)
    way_down = text.split("void csBloomDownscale", 1)[-1]
    weights = _WEIGHTS.search(way_down)
    offsets = _OFFSET.findall(table[2]) if table else ()
    if not weights or len(offsets) != int(table[1] if table else 1):
        return None
    first, corner, second, side, middle = weights.groups()
    return tuple((float(x), float(y), float(
        corner if index < int(first) else side if index < int(second) else middle))
        for index, (x, y) in enumerate(offsets))


def _split_number(reader, parts, name, join):
    """A number kept in halves: *join* of the constant and the stored word."""
    (first, first_form), (then, then_form), store = parts
    stores = reader.immediate(store[0], store[1], 1, name + " store")
    values = (reader.immediate(first, first_form, 4, name),
              reader.immediate(then, then_form, 4, name))
    if None in values or stores is None:
        return None
    return join(reader, values)


def _word(reader, address):
    return reader.dword(address, "Bloom word")


def _as_float(bits):
    return struct.unpack("<f", struct.pack("<I", bits & 0xFFFFFFFF))[0]


def engine_numbers(reader):
    """The constructor's numbers by :class:`Bloom` field; None when NOT FOUND."""
    def mixed(source, values):
        word = _word(source, _WEIGHT[0][0] + 6 + values[0])
        return None if word is None else _as_float(word ^ (values[1] & 0xFFFFFFFF))

    def taken(source, values):
        word = _word(source, _DIRT[1][0] + 6 + values[1])
        return None if word is None else _as_float(values[0] - word)
    return {"strength": reader.immediate_float(*_STRENGTH, "BloomStrength"),
            "power": reader.immediate_float(*_POWER, "BloomThresholdPower"),
            "radius": reader.immediate_float(*_RADIUS, "BloomUpscaleRadius"),
            "weight": _split_number(reader, _WEIGHT, "BloomUpscaleWeight", mixed),
            "dirt": _split_number(reader, _DIRT, "BloomLensDirtStrength", taken),
            "least_size": reader.immediate(*_LEAST_SIZE, 4, "Bloom least size")}


def blur_table(count, width, exponent):
    """0x14257fd40: a bell curve of *count* samples on each side, neighbours
    joined to one linear sample; ``(offset, weight)`` with the middle first."""
    curve = [math.exp(exponent * (index / width) ** 2) for index in range(count + 1)]
    total = curve[0] + 2.0 * sum(curve[1:])
    table = [(0.0, curve[0] / total)]
    for index in range(1, count, 2):
        near, far = curve[index] / total, curve[index + 1] / total
        table.append(((index * near + (index + 1) * far) / (near + far), near + far))
    return tuple(table)


def engine_flare(reader):
    """The constructor's :class:`Flare`, or None when a number is NOT FOUND."""
    values = {name: reader.immediate_float(*at, "LensFlare " + name)
              for name, at in _FLARE.items()}
    values["level"] = reader.immediate(*_FLARE_LEVEL, 4, "LensFlare level")
    values["ghosts"] = reader.immediate(*_GHOSTS, 4, "LensFlare ghosts")
    blur = (reader.immediate(*_BLUR_SAMPLES, 4, "LensFlare blur samples"),
            reader.immediate_float(*_BLUR_WIDTH, "LensFlare blur width"),
            reader.rip_float(*_BLUR_EXPONENT, "LensFlare blur exponent"))
    flags = reader.immediate(*_FLAGS, 4, "Bloom flags")
    if (None in values.values() or None in blur or flags is None
            or flags & _FLAGS_ON != _FLAGS_ON or flags & _FLAGS_OFF):
        return None
    return Flare(blur=blur_table(*blur), **values)


def of_ambient(ambient_text, read_text=None):
    """The :class:`Bloom` of an ambient document, or None (reported)."""
    found = re.search(r"<BloomThreshold>\s*([0-9.eE+-]+)\s*<", ambient_text or "")
    source = shader_sources.source_text(GAME, EFFECT, read=read_text)
    samples = shader_samples(source) if source else None
    reader = engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    numbers = {**engine_numbers(reader), "flare": engine_flare(reader)}
    threshold = (float(found[1]) if found
                 else reader.immediate_float(*_USUAL_THRESHOLD, "BloomThreshold default"))
    if threshold is None or samples is None or None in numbers.values():
        debug_tools.log("lighting", "Anno 117 bloom NOT FOUND; it is not drawn", level="WARN",
                        code="NF-BLOOM-117", threshold=str(threshold), shader=samples is not None,
                        **{name: str(value) for name, value in numbers.items()})
        return None
    return Bloom(threshold=threshold, samples=samples, **numbers)
