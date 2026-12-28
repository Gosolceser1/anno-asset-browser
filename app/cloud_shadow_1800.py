"""Anno 1800's drifting clouds in the sun's light (functions_shadow.fxh).

PROVEN: a cloud picture is read twice at two scales, each copy drifting its own
way, and the sun's shadow is the smaller of the shadow map and this value. The
ambient document's <CloudShadowParams> give scale, speed, density and intensity.
Its <InvertCloudShadows> reaches the shader turned round: Anno1800.exe
0x141e9e596 sets cInvertCloudShadows to 0 when the document says 1. Documents
with 0 (Old World) get dark patches, those with 1 (New World) bright ones.

The drift is added up each frame from where the session began (0x141e9e5c6 to
0x141e9e6b6): seconds * speed * the wind * four numbers of the exe, each kept
within one picture. The picture is the alpha of the water's caustics
(0x141ec353e loads it, 0x141e798ff binds it as cCloudTex); the cloud_layer
picture is only for the clouds one sees.

Numbers come from the exe, the shipped shader and the ambient document. When one
is missing there are no cloud shadows, and the log says so.
"""
from __future__ import annotations

import re
from typing import NamedTuple

import debug_tools
import engine_runtime
import shader_sources
import ssao_glsl

GAME = "1800"
SOURCE = "data/shaders/include/functions_shadow.fxh"
_PICTURE = 0x14520D420      # the path, read by the lea at 0x141ec353e
_LIT = (0x141E9E554, "f30f1005")                        # movss: cInvertCloudShadows ...
_TURNED = (0x141E9E596, "80b9740800000074030f57c0")     # ... and 0 if the document's flag is set
# movss/mulss: what the wind is multiplied by for cCloudShadowsDeltas.xyzw. x
# and w share a number but not an instruction.
_DRIFT = {"x": (0x141E9E608, "f3440f590d"), "z": (0x141E9E611, "f30f5935"),
          "w": (0x141E9E61D, "f3440f5905"), "y": (0x141E9E626, "f30f593d")}

_N = r"([0-9]*\.?[0-9]+)f?"
_READS = re.compile(
    r"cCloudTex\s*,\s*cLinearWrapSampler\s*,\s*positionWS\.xz\s*\*\s*" + _N +
    r"\s*\*\s*cCloudShadows\.x\s*-\s*cCloudShadowsDeltas\.(xy|zw)\s*,\s*0\s*\)\s*\.a\s*\*\s*" + _N)
_VALUE = re.compile(
    r"return saturate\(AbsPow\(invert - saturate\(lerp\(1\.0, cloudShadowNoise, " + _N +
    r" \* cCloudShadows\.z\)\), \(" + _N + r" \+ cInvertCloudShadows\) \* cCloudShadows\.w\)\);")
_BRIGHTER = re.compile(
    r"return 1\.0 \+ CalculateCloudShadow\(cloudShadowNoise, cInvertCloudShadows\) \* "
    r"\(1\.0 - cInvertCloudShadows\) \* \(" + _N + r" \+ cCloudShadows\.w\);")


class Rules(NamedTuple):
    """The numbers of the exe and the shader."""
    picture: str        # the cloud picture's path
    unturned: float     # cInvertCloudShadows of a document with flag 0, and 1
    turned: float
    drift: tuple        # what the wind (x, z, x, z) is multiplied by
    scales: tuple       # of the two reads
    weights: tuple
    density: float
    power: float
    brighter: float


class Clouds(NamedTuple):
    """The clouds of one light, ready for the shader."""
    picture: str
    scales: tuple       # texture units a metre of the two reads, then their weights
    form: tuple         # lerp share, cInvertCloudShadows, exponent, gain of bright patches
    drift: tuple        # texture units a second at wind strength 1 blowing along (1, 1)


def of_ambient(flag, params, read_text=None, rules=None):
    """The :class:`Clouds` of an ambient document with *flag* InvertCloudShadows
    and *params* CloudShadowParams (x, y, z, w), or None (reported)."""
    if flag is None or params is None:
        _missing("InvertCloudShadows/CloudShadowParams of the ambient document")
        return None
    rules = rules or load_rules(read_text)
    if rules is None:
        return None
    scale, speed, density, intensity = params
    invert = rules.turned if flag else rules.unturned
    return Clouds(
        rules.picture,
        (*(factor * scale for factor in rules.scales), *rules.weights),
        (rules.density * density, invert, (rules.power + invert) * intensity,
         (1.0 - invert) * (rules.brighter + intensity)),
        tuple(factor * speed for factor in rules.drift))


def moved(clouds, way):
    """cCloudShadowsDeltas after the wind has blown *way*: (x, z) direction x
    strength, added up over the seconds (weather_1800 ``travelled``)."""
    return tuple(along * factor % 1.0
                 for along, factor in zip((*way, *way), clouds.drift))


def sun_share(clouds, noise):
    """``(limit of the shadow, factor of the sun)`` where the picture gives
    *noise*: what the shader computes, for tests and measuring."""
    share, invert, exponent, gain = clouds.form
    dense = min(max(1.0 + share * (noise - 1.0), 0.0), 1.0)
    value = min(abs(invert - dense) ** exponent, 1.0)
    return value + (1.0 - invert), 1.0 + value * gain


def load_rules(read_text=None, reader=None):
    """The :class:`Rules` of the installed game, or None (reported)."""
    source = shader_sources.source_text(GAME, SOURCE, read=read_text)
    shader = _shader_numbers(source) if source else None
    if shader is None:
        _missing("cloud shadow functions", path=SOURCE)
        return None
    reader = reader or engine_runtime.open_reader(GAME, engine_runtime.installed_root(GAME))
    drift = tuple(reader.rip_float(*_DRIFT[name], "CloudShadowDrift." + name) for name in "xyzw")
    picture = reader.wide_string(_PICTURE, "cloud shadow picture")
    lit = reader.rip_float(*_LIT, "cInvertCloudShadows")
    turned = reader.zeroed(*_TURNED, "cInvertCloudShadows of InvertCloudShadows 1")
    if None in (*drift, picture, lit, turned):
        _missing("cloud shadow constants of the exe")
        return None
    return Rules(picture, lit, float(turned), drift, *shader)


def _shader_numbers(source):
    text = shader_sources.strip_comments(source)
    noise, value, brighter = (
        ssao_glsl.function_text(text, r"float\s+%s\s*\(" % name) for name in
        ("CalculateCloudShadowNoise", "CalculateCloudShadow", "CalculateInverseCloudShadowFac"))
    reads = {read[1]: read for read in _READS.findall(noise)}
    value, brighter = _VALUE.search(value), _BRIGHTER.search(brighter)
    if set(reads) != {"xy", "zw"} or value is None or brighter is None:
        return None
    reads = reads["xy"], reads["zw"]
    return (tuple(float(read[0]) for read in reads), tuple(float(read[2]) for read in reads),
            float(value[1]), float(value[2]), float(brighter[1]))


def _missing(what, **fields):
    debug_tools.log("lighting", f"Anno 1800 {what} NOT FOUND; cloud shadows are not drawn",
                    level="WARN", code="NF-CLOUD-SHADOW-1800", **fields)
