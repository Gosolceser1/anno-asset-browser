"""Numbers of Anno 117's small water waves, read from the installed game.

``model_water.fx`` takes its ripples and caustics from the highest band of the
engine's ocean simulation (``cWaveGradients``, slice ``NUM_OCEAN_BANDS - 1``).
Every number behind that slice is read here:

* the band's patch, wave number limits, grid size, mip count, start time and
  first wind direction: Anno117.exe, found by the bytes of the instruction;
* the sea state (coastal waves): ``<Water>`` of the region's ambient file;
* the formula's numbers: the shipped shader sources, found by the statement
  they stand in, so a changed formula is reported and not drawn wrongly;
* ``NUM_OCEAN_BANDS``: a compiler define in the shipped ``.fxo`` files.

The game turns the wind: a session starts at a random angle and drifts. That
angle is in no file, so the direction the wind object is constructed with is
used. Drawing: water_ripples_117.
"""
from __future__ import annotations

import re
import struct
from collections.abc import Mapping
from dataclasses import dataclass
from typing import NamedTuple

import exe_instructions
import shader_sources

GAME = "117"

_SIMULATION = "data/shaders/fx/ocean_simulation.fx"
_MODEL_WATER = "data/shaders/fx/model_water.fx"
_FUNCTIONS = "data/shaders/include/functions.fxh"
_FUNCTIONS_WATER = "data/shaders/include/functions_water.fxh"
_CONSTANTS_WATER = "data/shaders/include/constants_water.fxh"
_DEFINES = "data/shaders/include/defines.fxh"

# Shipped statements; an @name stands where a number is read.
_STATEMENTS = (
    (_SIMULATION, "float gamma = @gamma; float sigma = (omega <= omegaP) ? "
                  "@sigma_below : @sigma_above;"),
    (_SIMULATION, "float g = @gravity;"),
    (_SIMULATION, "return alpha * g2/omega5 * exp(@peak_falloff * frac4) * pow(gamma, r);"),
    (_SIMULATION, "if (omega_h <= @shallow_end)"),
    (_SIMULATION, "phi = omega_h2/@shallow_divisor;"),
    (_SIMULATION, "else if (omega_h < @deep_start)"),
    (_SIMULATION, "phi = 1.0 - @deep_curve * (@deep_centre - omega_h)*(2.0 - omega_h);"),
    (_SIMULATION, "if (frac < @spread_low_end) { beta = @spread_low_scale * "
                  "pow(frac, @spread_low_power); } else if (frac < @spread_mid_end) "
                  "{ beta = @spread_mid_scale * pow(frac, @spread_mid_power); } else "
                  "{ beta = pow(@spread_high_base, @spread_high_offset + @spread_high_scale "
                  "* exp(@spread_high_decay * log(frac * frac))); }"),
    (_SIMULATION, "float donelanBanner = @spread_share * beta * sechValue * sechValue "
                  "/ tanhValue;"),
    (_SIMULATION, "float alpha = @alpha_scale * pow((U * U) / (F * g), @alpha_power);"),
    (_SIMULATION, "float omegaP = @peak_scale * pow((g * g)/(U * F), @peak_power);"),
    (_SIMULATION, "h0 *= sqrt(@energy_scale * tmaWavenumber * dirSpread * deltaK * deltaK);"),
    (_SIMULATION, "float distX = @difference_span * gridSpacing;"),
    (_FUNCTIONS, "uint TeaRand(uint v0, uint v1) { const uint delta = @tea_delta; "
                 "const uint k[4] = { @tea_key0, @tea_key1, @tea_key2, @tea_key3 }; "
                 "v0 += ((v1 << @tea_left) + k[0]) ^ (v1 + delta) ^ ((v1 >> @tea_right) + k[1]);"),
    (_FUNCTIONS_WATER, "if (u1 < @gauss_floor)"),
    (_FUNCTIONS_WATER, "return sqrt(@gauss_scale * log(u1)) * cos(2*PI * u2);"),
    (_DEFINES, "#define METERS_PER_WORLD_UNIT @meters_per_unit"),
    (_CONSTANTS_WATER, "#define IOR_AIR @ior_air"),
    (_CONSTANTS_WATER, "#define IOR_WATER @ior_water"),
    (_MODEL_WATER, "const float offsetWS = @caustic_step * cBand3PatchDims / (scale * "
                   "GetTextureSize(cWaveGradients).x * METERS_PER_WORLD_UNIT);"),
    (_MODEL_WATER, "return @caustic_base + @caustic_share * pow(@caustic_top - "
                   "min(sum / weight, 1), @caustic_power);"),
)
_NUMBER = r"([-+]?(?:0[xX][0-9a-fA-F]+|[0-9]*\.?[0-9]+))f?"


# The analysed older build has every one of them once as well, elsewhere:
# 0x14260A087, 0x14235212C, 0x142352414, 0x14AE4B67B, 0x1425700FF.
_INSTRUCTIONS = {
    "band": exe_instructions.Instruction("c702????????c74204????????c74208????????48834424780ceb",
                         0x14260B1D7, "<2xf3xf3xf"),
    "size": exe_instructions.Instruction("c745c7????????4c8941304c8d791849bd", 0x14235325C, "<3xI"),
    "mips": exe_instructions.Instruction("c7442420????????41b11e450fb6c1b21c", 0x142353544, "<4xI"),
    "start": exe_instructions.Instruction("c783????????????????c783????????ffffffffc5f877488b5c2430",
                          0x14AFAA0F3, "<6xf"),
    "wind": exe_instructions.Instruction("48c74754????????c74744????????c74748????????"
                         "48c7475c????????89776448c74768", 0x14257124F, "<4xi"),
}
_SEA_TAGS = {"fetch": "CoastalWaveFetch", "wind_speed": "CoastalWaveWindSpeed",
             "directionality": "CoastalWaveDirectionality",
             "ocean_depth": "CoastalWaveOceanDepth", "seed": "WaveSeed"}


class Caustics(NamedTuple):
    """What CalculateModelWaterCausticIntensity needs besides the texture."""
    tiles_per_unit: float   # METERS_PER_WORLD_UNIT / cBand3PatchDims
    step: float             # offsetWS for a cSmallWaveTexScale of 1, in world units
    refraction: float       # IOR_AIR / IOR_WATER
    base: float
    share: float
    top: float
    power: float


@dataclass(frozen=True)
class WaveSettings:
    """One region's highest wave band; every field was read, none is a default."""
    size: int               # texels a side
    mips: int
    patch: float            # metres a side
    min_k: float            # rad/m
    max_k: float
    band: int               # the slice of cWaveGradients, also the phases' seed
    start_seconds: float    # cWaveTime when a session starts
    wind: tuple[float, float]
    fetch: float
    wind_speed: float
    directionality: float
    ocean_depth: float
    seed: int
    numbers: Mapping[str, float | int]      # the @names of _STATEMENTS

    def caustics(self) -> Caustics:
        numbers = self.numbers
        meters = numbers["meters_per_unit"]
        return Caustics(meters / self.patch,
                        numbers["caustic_step"] * self.patch / (self.size * meters),
                        numbers["ior_air"] / numbers["ior_water"],
                        *(numbers["caustic_" + name]
                          for name in ("base", "share", "top", "power")))


def load(game, read_bytes, ambient_path, install_root=None) -> WaveSettings | None:
    """The wave settings of *ambient_path*'s region, or None when *game* is not
    Anno 117 or a number is NOT FOUND (logged)."""
    if str(game) != GAME:
        return None
    sea = _sea_state(read_bytes, ambient_path)
    numbers = _shader_numbers()
    engine = _engine_numbers(install_root)
    bands = shader_sources.compiled_define(GAME, "NUM_OCEAN_BANDS")
    if sea is None or numbers is None or engine is None or bands is None:
        return None
    patch, min_k, max_k = engine["band"]
    # A 64-bit store of a sign-extended 32-bit number: x, and y above it.
    wind = struct.unpack("<2f", struct.pack("<q", engine["wind"][0]))
    return WaveSettings(
        size=engine["size"][0], mips=engine["mips"][0], patch=patch, min_k=min_k,
        max_k=max_k, band=int(bands) - 1, start_seconds=engine["start"][0],
        wind=wind, numbers=numbers, **sea)


def _not_found(name, **fields):
    shader_sources._log("water.ripples", f"Anno 117 wave setting {name} NOT FOUND; "
                        "no value substituted", level="WARN", code="NF-WAVES-117",
                        name=name, **fields)


def _sea_state(read_bytes, ambient_path):
    """The coastal wave fields of the ambient file, or None."""
    data = None
    if ambient_path:
        try:
            data = read_bytes(ambient_path)
        except (OSError, ValueError, KeyError) as exc:
            _not_found("ambient file", path=ambient_path, error=str(exc))
            return None
    if not data:
        _not_found("ambient file", path=ambient_path or "")
        return None
    text = bytes(data).decode("utf-8", "replace") if not isinstance(data, str) else data
    # Closing tags are written "</>", so the block's end cannot be searched for.
    water = text.partition("<Water>")[2]
    sea = {}
    for field, tag in _SEA_TAGS.items():
        match = re.search(rf"<{tag}>\s*([-+0-9.eE]+)\s*<", water)
        if match is None:
            _not_found(tag, path=ambient_path)
            return None
        sea[field] = float(match.group(1))
    sea["seed"] = int(sea["seed"])
    return sea


def _statement_pattern(statement):
    """*statement* as a pattern that ignores spacing, and its @names in order."""
    names, parts = [], []
    for token in re.findall(r"@\w+|\w+|\S", statement):
        if token.startswith("@"):
            names.append(token[1:])
            parts.append(_NUMBER)
        else:
            parts.append(re.escape(token))
    return r"\s*".join(parts), names


def _parse_number(raw):
    try:
        return int(raw, 0)
    except ValueError:
        return float(raw)


def _shader_numbers():
    """@name -> number of every shipped statement, or None."""
    numbers = {}
    for path, statement in _STATEMENTS:
        pattern, names = _statement_pattern(statement)
        for group, name in enumerate(names, 1):
            numbers[name] = shader_sources.source_constant(
                GAME, path, pattern, f"wave {name}", group=group, parse=_parse_number)
    return None if None in numbers.values() else numbers


def _engine_numbers(install_root):
    """name -> operands of every _INSTRUCTIONS entry, or None."""
    return exe_instructions.read_all(GAME, _INSTRUCTIONS, _not_found, install_root)
