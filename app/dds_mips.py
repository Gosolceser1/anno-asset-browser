"""Shipped DDS block payloads and mip chains for the OpenGL viewer.

The engine never decodes a shipped model DDS on the CPU: ``0x141db9090`` reads
the 128-byte header (+20-byte DX10 header), keeps the payload pointer and
copies the compressed block stream, every shipped mip level included, into the
D3D12 texture (``ANNO1800-05-TEXTURES-DDS-PNG.md`` §4.1).  The viewer used to
keep only mip 0 (decoded to RGBA8) and regenerate the chain with
``glGenerateMipmap``; that discards the game's own filtered levels and turns
BC7/DXT blocks into uncompressed RGBA.

This module parses the compressed 2D layouts both games ship for model maps and
returns the per-level block payloads plus the OpenGL internal format.  The GL
uploader uses it when the driver exposes the matching extension and otherwise
falls back to the decoded RGBA8 image.
"""
from __future__ import annotations

import struct

# DDS constants (dds.h / dxgiformat.h).
_DDS_MAGIC = b"DDS "
_DDS_HEADER_SIZE = 128
_DDS_DX10_HEADER_SIZE = 20
_DDPF_FOURCC = 0x4
_DDSCAPS2_CUBEMAP = 0x200
_DDSCAPS2_VOLUME = 0x200000
_D3D10_RESOURCE_DIMENSION_TEXTURE2D = 3

# DXGI_FORMAT values mapped by the engine's DDS reader (READER-DDS §3).
_DX10_FORMATS = {
    71: ("bc1", False),   # BC1_UNORM
    72: ("bc1", True),    # BC1_UNORM_SRGB
    74: ("bc2", False),   # BC2_UNORM
    75: ("bc2", True),    # BC2_UNORM_SRGB
    77: ("bc3", False),   # BC3_UNORM
    78: ("bc3", True),    # BC3_UNORM_SRGB
    80: ("bc4", False),   # BC4_UNORM
    83: ("bc5", False),   # BC5_UNORM
    98: ("bc7", False),   # BC7_UNORM
    99: ("bc7", True),    # BC7_UNORM_SRGB
}

# Legacy FourCC strings the engine accepts for model textures.
_LEGACY_FORMATS = {
    b"DXT1": ("bc1", False),
    b"DXT3": ("bc2", False),
    b"DXT5": ("bc3", False),
    b"BC4U": ("bc4", False),
    b"ATI1": ("bc4", False),
    b"BC5U": ("bc5", False),
    b"ATI2": ("bc5", False),
}

_BLOCK_BYTES = {
    "bc1": 8, "bc2": 16, "bc3": 16, "bc4": 8, "bc5": 16, "bc7": 16,
}

# OpenGL sized internal formats.
_GL_FORMATS = {
    ("bc1", False): 0x83F1,  # GL_COMPRESSED_RGBA_S3TC_DXT1_EXT
    ("bc1", True): 0x8C4D,   # GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT
    ("bc2", False): 0x83F2,  # GL_COMPRESSED_RGBA_S3TC_DXT3_EXT
    ("bc2", True): 0x8C4E,
    ("bc3", False): 0x83F3,  # GL_COMPRESSED_RGBA_S3TC_DXT5_EXT
    ("bc3", True): 0x8C4F,
    ("bc4", False): 0x8DBB,  # GL_COMPRESSED_RED_RGTC1
    ("bc5", False): 0x8DBD,  # GL_COMPRESSED_RG_RGTC2
    ("bc7", False): 0x8E8C,  # GL_COMPRESSED_RGBA_BPTC_UNORM
    ("bc7", True): 0x8E8D,   # GL_COMPRESSED_SRGB_ALPHA_BPTC_UNORM
}

# Extension names that expose each family in a core-profile WGL context.
_REQUIRED_EXTENSIONS = {
    "bc1": ("GL_EXT_texture_compression_s3tc", "GL_ARB_texture_compression_s3tc",
            "GL_EXT_texture_compression_dxt1"),
    "bc2": ("GL_EXT_texture_compression_s3tc", "GL_ARB_texture_compression_s3tc"),
    "bc3": ("GL_EXT_texture_compression_s3tc", "GL_ARB_texture_compression_s3tc"),
    "bc4": ("GL_ARB_texture_compression_rgtc", "GL_EXT_texture_compression_rgtc"),
    "bc5": ("GL_ARB_texture_compression_rgtc", "GL_EXT_texture_compression_rgtc"),
    "bc7": ("GL_ARB_texture_compression_bptc", "GL_EXT_texture_compression_bptc"),
}


def _mip_size(width: int, height: int, block: int) -> int:
    return max(1, (width + 3) // 4) * max(1, (height + 3) // 4) * block


def _complete_chain(width: int, height: int, count: int) -> bool:
    """True when *count* levels reach 1x1 (required for mipmap filtering)."""
    w, h = width, height
    levels = 1
    while w > 1 or h > 1:
        w, h = max(1, w // 2), max(1, h // 2)
        levels += 1
    return count >= levels


def parse_compressed_dds(data):
    """Parse a single-surface compressed 2D DDS into uploadable mip levels.

    Returns ``{width, height, format, srgb, gl_format, complete, data_offset,
    levels}`` where ``levels`` is ``[(level_width, level_height, block_bytes),
    ...]`` and ``data_offset`` the length of the headers before the first level,
    or ``None`` for unsupported / malformed / non-2D data.  Every level's
    payload is sliced directly from *data* (no block decoding).
    """
    try:
        view = memoryview(data)
    except TypeError:
        return None
    if len(view) < _DDS_HEADER_SIZE or bytes(view[:4]) != _DDS_MAGIC:
        return None
    if struct.unpack_from("<I", view, 4)[0] != 124:
        return None
    height, width = struct.unpack_from("<II", view, 12)
    if width <= 0 or height <= 0:
        return None
    mip_count = struct.unpack_from("<I", view, 28)[0] or 1
    if mip_count > 16:
        return None
    pf_flags, fourcc = struct.unpack_from("<I4s", view, 80)
    if not (pf_flags & _DDPF_FOURCC):
        return None
    offset = _DDS_HEADER_SIZE
    fmt_srgb = None
    caps2 = struct.unpack_from("<I", view, 112)[0]
    if caps2 & (_DDSCAPS2_CUBEMAP | _DDSCAPS2_VOLUME):
        return None
    if fourcc == b"DX10":
        if len(view) < _DDS_HEADER_SIZE + _DDS_DX10_HEADER_SIZE:
            return None
        dxgi, dimension, misc, array_size = struct.unpack_from(
            "<IIII", view, _DDS_HEADER_SIZE)
        if dimension != _D3D10_RESOURCE_DIMENSION_TEXTURE2D:
            return None
        if misc & 0x4:  # D3D10_RESOURCE_MISC_TEXTURECUBE
            return None
        if array_size not in (0, 1):
            return None
        fmt_srgb = _DX10_FORMATS.get(dxgi)
        offset += _DDS_DX10_HEADER_SIZE
    else:
        fmt_srgb = _LEGACY_FORMATS.get(fourcc)
    if fmt_srgb is None:
        return None
    fmt, srgb = fmt_srgb
    key = (fmt, srgb if (fmt, srgb) in _GL_FORMATS else False)
    gl_format = _GL_FORMATS.get(key)
    if gl_format is None:
        return None
    # The engine's ValidateDesc rejects block formats whose top level is not a
    # multiple of the 4x4 block (4 shipped files: blanks_1/2, expedition_marker).
    if width % 4 or height % 4:
        return None
    block = _BLOCK_BYTES[fmt]
    levels = []
    w, h = width, height
    cursor = offset
    for _level in range(mip_count):
        size = _mip_size(w, h, block)
        if cursor + size > len(view):
            return None
        levels.append((w, h, bytes(view[cursor:cursor + size])))
        cursor += size
        w, h = max(1, w // 2), max(1, h // 2)
    return {
        "width": width,
        "height": height,
        "format": fmt,
        "srgb": srgb,
        "gl_format": gl_format,
        "complete": _complete_chain(width, height, mip_count),
        "data_offset": offset,
        "levels": levels,
    }


def small_copy(data, least):
    """*data* as a DDS of only the smallest shipped level with a side of at least
    *least* pixels; None when that is the picture itself or its layout is another."""
    parsed = parse_compressed_dds(data)
    if parsed is None:
        return None
    # Blocks are 4x4: a level of another size cannot stand as a picture of its own.
    fitting = [level for level in parsed["levels"][1:]
               if max(level[:2]) >= least and not level[0] % 4 and not level[1] % 4]
    if not fitting:
        return None
    width, height, blocks = fitting[-1]
    header = bytearray(data[:parsed["data_offset"]])
    struct.pack_into("<III", header, 12, height, width, len(blocks))
    struct.pack_into("<I", header, 28, 1)
    return bytes(header) + blocks


def supported_extensions(fmt: str):
    """Extension names, any one of which lets the driver upload *fmt*."""
    return _REQUIRED_EXTENSIONS.get(fmt, ())
