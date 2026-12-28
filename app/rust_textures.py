"""Shipped BC7 pictures, unpacked by rust/files (bc7.rs).

Pillow does it one block after another on one thread, about ten times slower than the other
formats of the games. Anything else, and all of it without the library, goes to Pillow, which
gives the same pixels.
"""
from __future__ import annotations

import ctypes
import io
import struct

import rust_library
import rust_names

_BC7 = (98, 99)             # DXGI_FORMAT_BC7_UNORM and _SRGB
_HEAD = 148                 # bytes before the blocks: magic, header, DX10 header


def opened(data, limit=None):
    """The picture file *data* as a Pillow picture. One that has more than *limit* pixels
    (None: Pillow's own limit) comes from Pillow, which unpacks it later or refuses it."""
    from PIL import Image
    if limit is None:
        limit = 2 * Image.MAX_IMAGE_PIXELS if Image.MAX_IMAGE_PIXELS else float("inf")
    return _unpacked(data, limit) or Image.open(io.BytesIO(data))


def _unpacked(data, limit):
    """The largest level of a BC7 .dds (RGBA), or None."""
    if len(data) < _HEAD or data[:4] != b"DDS " or data[84:88] != b"DX10" \
            or struct.unpack_from("<I", data, 128)[0] not in _BC7:
        return None
    height, width = struct.unpack_from("<II", data, 12)
    size = (width + 3) // 4 * ((height + 3) // 4) * 16
    library = rust_library.load("files", rust_names.VERSION)
    if library is None or not 0 < width * height <= limit or len(data) < _HEAD + size:
        return None
    from PIL import Image
    blocks = bytes(memoryview(data)[_HEAD:_HEAD + size])
    pixels = ctypes.create_string_buffer(width * height * 4)
    if library.anno_files_bc7(blocks, ctypes.c_size_t(size), ctypes.c_size_t(width),
                              pixels, ctypes.c_size_t(len(pixels))) != rust_library.DONE:
        return None
    return Image.frombuffer("RGBA", (width, height), pixels, "raw", "RGBA", 0, 1)
