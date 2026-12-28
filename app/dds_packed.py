"""Terrain material maps: six 5-bit fields packed in each R16G16_UINT texel.

Island ``materialmaps/<lod>/matid.dds`` and ``matalpha.dds`` are integer
textures (DXGI R16G16_UINT; older files R32_UINT). The engine unpacks them in
``data/shaders/include/functions_terrain_internal.fxh`` (SampleMaterialIDs and
SampleMaterialAlphas): ``packed = (g << 16) | r``, then six 5-bit fields at
shifts 0, 5, 10, 15, 20, 25 (material IDs 0..31, or alphas / 31).

Converting them to 8-bit UNORM (texconv, Pillow) saturates every value, so a
preview showed flat yellow. Here the first three fields become R, G and B
(``field * 255 / 31``): for matalpha the three slot alphas, for matid the
three slot material IDs.

Also here: ``alpha_only_dds`` for A8 textures (DDPF_ALPHA), whose data lives
in alpha alone; converters give them black RGB, so a preview looked empty.
"""
from __future__ import annotations

import struct

DXGI_R16G16_UINT = 36
DXGI_R32_UINT = 42
_PACKED_FORMATS = frozenset((DXGI_R16G16_UINT, DXGI_R32_UINT))
_DATA_OFFSET = 128 + 20  # DDS header + DX10 extension
_FIELD_BITS = 5
_FIELD_MASK = (1 << _FIELD_BITS) - 1
_FIELD_TO_BYTE = bytes(round(value * 255 / _FIELD_MASK) for value in range(_FIELD_MASK + 1))


def packed_map_size(data: bytes) -> tuple[int, int] | None:
    """(width, height) when ``data`` is a packed terrain material map, else None."""
    if len(data) < _DATA_OFFSET or data[:4] != b"DDS " or data[84:88] != b"DX10":
        return None
    if struct.unpack_from("<I", data, 128)[0] not in _PACKED_FORMATS:
        return None
    height, width = struct.unpack_from("<II", data, 12)
    if width <= 0 or height <= 0 or len(data) < _DATA_OFFSET + width * height * 4:
        return None
    return width, height


_DDPF_ALPHA = 0x2


def alpha_only_dds(data: bytes) -> bool:
    """True for a legacy DDS whose pixel format is alpha only (A8)."""
    return (len(data) >= 128 and data[:4] == b"DDS "
            and struct.unpack_from("<I", data, 80)[0] == _DDPF_ALPHA)


def decode_packed_map(data: bytes, max_side: int):
    """RGBA preview of a packed map, nearest-sampled to fit ``max_side``."""
    from PIL import Image

    size = packed_map_size(data)
    if size is None:
        raise ValueError("not a packed terrain material map (R16G16_UINT / R32_UINT DDS)")
    width, height = size
    # Nearest sampling straight to the preview size: resampling an ID map
    # later would blend unrelated material IDs into colours that mean nothing.
    scale = min(1.0, max(1, max_side) / max(width, height))
    out_w, out_h = max(1, round(width * scale)), max(1, round(height * scale))
    columns = [column * width // out_w for column in range(out_w)]
    texels = memoryview(data)[_DATA_OFFSET:_DATA_OFFSET + width * height * 4].cast("I")
    if struct.pack("=I", 1) != struct.pack("<I", 1):  # cast() reads native order
        texels = struct.unpack(f"<{width * height}I", texels.tobytes())
    lut = _FIELD_TO_BYTE
    pixels = bytearray(out_w * out_h * 4)
    index = 0
    for row in range(out_h):
        start = (row * height // out_h) * width
        for column in columns:
            value = texels[start + column]
            pixels[index] = lut[value & _FIELD_MASK]
            pixels[index + 1] = lut[(value >> 5) & _FIELD_MASK]
            pixels[index + 2] = lut[(value >> 10) & _FIELD_MASK]
            pixels[index + 3] = 255
            index += 4
    return Image.frombytes("RGBA", (out_w, out_h), bytes(pixels))


# Uncompressed DDS layouts Pillow 13 rejects, seen in the shipped archives
# (sweep of 4,000 textures per game, 2026-12-14): 117's ``*.exr.dds`` vertex
# animation maps (legacy D3DFMT 113, half-float RGBA) and SMAA's area map
# (DXGI R8G8_UNORM). texconv decoded them by writing a temporary file; the
# viewer reads them here in memory instead (AGENT_PRINCIPLES 2.7).
_D3DFMT_A16B16G16R16F = 113
_DXGI_R16G16B16A16_FLOAT = 10
_DXGI_R8G8_UNORM = 49


def _uncompressed_layout(data: bytes):
    """(width, height, data offset, kind) of a DDS ``decode_uncompressed``
    reads, else None."""
    if len(data) < 128 or data[:4] != b"DDS ":
        return None
    height, width = struct.unpack_from("<II", data, 12)
    fourcc = data[84:88]
    if fourcc == b"DX10" and len(data) >= _DATA_OFFSET:
        kind = {_DXGI_R16G16B16A16_FLOAT: "rgba16f",
                _DXGI_R8G8_UNORM: "rg8"}.get(struct.unpack_from("<I", data, 128)[0])
        offset = _DATA_OFFSET
    elif struct.unpack_from("<I", data, 84)[0] == _D3DFMT_A16B16G16R16F:
        kind, offset = "rgba16f", 128
    else:
        return None
    texel = {"rgba16f": 8, "rg8": 2}.get(kind)
    if not texel or width <= 0 or height <= 0 or len(data) < offset + width * height * texel:
        return None
    return width, height, offset, kind


def decode_uncompressed(data: bytes):
    """An RGBA Pillow image of a DDS layout Pillow rejects (see above), or
    None when ``data`` is another format. Half floats clamp to 0..1 as
    texconv's R8G8B8A8_UNORM conversion did; R8G8 shows as red/green."""
    from PIL import Image

    layout = _uncompressed_layout(data)
    if layout is None:
        return None
    width, height, offset, kind = layout
    count = width * height
    if kind == "rg8":
        rg = data[offset:offset + count * 2]
        pixels = bytearray(count * 4)
        pixels[0::4] = rg[0::2]
        pixels[1::4] = rg[1::2]
        pixels[3::4] = b"\xff" * count
        return Image.frombytes("RGBA", (width, height), bytes(pixels))
    values = struct.unpack_from(f"<{count * 4}e", data, offset)
    pixels = bytes(0 if not v > 0.0 else 255 if v >= 1.0 else int(v * 255.0 + 0.5)
                   for v in values)
    return Image.frombytes("RGBA", (width, height), pixels)
