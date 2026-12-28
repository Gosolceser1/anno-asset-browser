"""The engine's shared water textures, per game, for the viewer's model_water.fx port.

``model_water.fx`` with USE_SMALL_WAVE_TEXTURE samples ``cSmallWaveGradientMap``,
which Anno 1800 rebuilds every frame (water_gradients_1800) from the shipped
small-wave height volume (BC6H, one slice a moment). The foam map
(``cWaterFoamMap``) and noise (``cNoiseTex2``) are shipped files too.

Anno 1800: every path and number is read from the installed Anno1800.exe, at the
instruction that uses it. Anno 117: paths only (its waves: wave_settings_117).
"""
from __future__ import annotations

import struct
from dataclasses import dataclass

import engine_runtime

GAME = "1800"

ENGINE_WATER_FILES_117 = {
    "foam": "data/base/graphics/engine/water/foam01_0.dds",
    "noise": "data/base/graphics/engine/noise/noise01_0.dds",
}
# role -> the ``lea rdx, [path]`` in front of the texture manager's load.
_PATHS_1800 = {
    "foam": 0x141EC35B9,        # water object +0x90, cWaterFoamMap
    "noise": 0x141E6679A,       # cNoiseTex2
    "waves": 0x141D169A0,       # cSmallWaveDisplacementMapY
}
_LEA_RDX = "488d15"             # then the distance to the path, 4 bytes
_LEA_BYTES = 7
# 0x141daa5b0, the wave clock: clock += frame milliseconds / divisor * rate.
_CLOCK_DIVISOR = (0x141DAA5DA, "f30f5e05")      # divss xmm0, [..]
_CLOCK_RATE = (0x141DAA5E2, "f30f5905")         # mulss xmm0, [..]
# 0x141d157b0 describes both gradient textures at once: or eax, <mip levels>.
_GRADIENT_MIPS = (0x141D1623A, "83c8", 1)
MILLISECONDS = 1000.0           # in one second: the clock's own unit

DXGI_BC6H_UF16 = 95
DXGI_BC6H_SF16 = 96
_BC6H_BLOCK_BYTES = 16

_READERS = {}


def _reader(install_root=None):
    """The reader of the installed Anno1800.exe; it reports what is NOT FOUND."""
    root = engine_runtime.installed_root(GAME, install_root)
    if root not in _READERS:
        _READERS[root] = engine_runtime.open_reader(GAME, root)
    return _READERS[root]


def engine_water_file(game, role, install_root=None):
    """The path of the engine's *role* texture ("foam", "noise", "waves") for
    *game*, or "" when that game has none or it is NOT FOUND."""
    if str(game) != GAME:
        return ENGINE_WATER_FILES_117.get(role, "") if str(game) == "117" else ""
    instruction = _PATHS_1800.get(role)
    if instruction is None:
        return ""
    reader = _reader(install_root)
    name = "WaterTexture" + role.title()
    distance = reader.immediate(instruction, _LEA_RDX, 4, name + "Distance")
    if distance is None:
        return ""
    return reader.wide_string(instruction + _LEA_BYTES + distance, name) or ""


@dataclass(frozen=True)
class WaveClock:
    """How Anno 1800 turns the wave volume into its gradient texture."""
    rate: float         # cWaveTime per second
    mips: int           # of cSmallWaveGradientMap


def wave_clock(game, install_root=None):
    """The :class:`WaveClock` of *game*, or None: not Anno 1800, or NOT FOUND."""
    if str(game) != GAME:
        return None
    reader = _reader(install_root)
    divisor = reader.rip_float(*_CLOCK_DIVISOR, "WaterWaveClockDivisor")
    rate = reader.rip_float(*_CLOCK_RATE, "WaterWaveClockRate")
    mips = reader.immediate(*_GRADIENT_MIPS, "WaterGradientMips")
    if not divisor or rate is None or not mips:
        return None
    return WaveClock(MILLISECONDS / divisor * rate, mips)


@dataclass(frozen=True)
class WaveVolume:
    """A BC6H volume: *depth* slices of *width* x *height*, one compressed
    slice after another in *data* (as DDS stores a single-mip volume)."""
    width: int
    height: int
    depth: int
    signed: bool
    data: bytes

    @property
    def slice_bytes(self):
        return ((self.width + 3) // 4) * ((self.height + 3) // 4) * _BC6H_BLOCK_BYTES


def read_wave_volume(dds: bytes) -> WaveVolume:
    """Parse a DX10 DDS holding a BC6H volume (mip 0 only is kept).

    Raises ValueError for anything else, so a changed file is reported
    instead of drawn as noise."""
    if len(dds) < 148 or dds[:4] != b"DDS ":
        raise ValueError("not a DDS file")
    height, width = struct.unpack_from("<2I", dds, 12)
    depth = struct.unpack_from("<I", dds, 24)[0] or 1
    if dds[84:88] != b"DX10":
        raise ValueError("DDS has no DX10 header (BC6H needs one)")
    dxgi = struct.unpack_from("<I", dds, 128)[0]
    if dxgi not in (DXGI_BC6H_UF16, DXGI_BC6H_SF16):
        raise ValueError(f"DXGI format {dxgi} is not BC6H")
    volume = WaveVolume(width, height, depth, dxgi == DXGI_BC6H_SF16, b"")
    size = volume.slice_bytes * depth
    data = dds[148:148 + size]
    if len(data) != size:
        raise ValueError(f"DDS holds {len(data)} bytes of {size} for {width}x{height}x{depth}")
    return WaveVolume(width, height, depth, volume.signed, data)
