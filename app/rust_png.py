"""Pictures written as PNG files by rust/files (png.rs), on all cores.

Pillow packs a picture on one thread, which was most of the time of an export. The files differ
from Pillow's in their packing, not in their pixels. Without the library Pillow writes them.
"""
from __future__ import annotations

import ctypes
import io
import struct
import zlib

import rust_library
import rust_names

_CHANNELS = {"L": 1, "RGB": 3, "RGBA": 4}
_HEAD = 33                  # bytes: the signature and the IHDR chunk
_KEPT_BY_PILLOW = {"icc_profile", "transparency", "exif", "xmp"}


def written(image, notes=None):
    """*image*, a Pillow picture, as the bytes of a quickly packed PNG file with the chunks of
    *notes*, a PngInfo."""
    pixels = None if _KEPT_BY_PILLOW & image.info.keys() else _packed(image)
    if pixels is None:
        out = io.BytesIO()
        image.save(out, "PNG", compress_level=1, pnginfo=notes)
        return out.getvalue()
    if notes is None:
        return pixels
    chunks = b"".join(struct.pack(">I", len(data)) + kind + data
                      + struct.pack(">I", zlib.crc32(kind + data))
                      for kind, data, *_after in notes.chunks)
    return pixels[:_HEAD] + chunks + pixels[_HEAD:]


def _packed(image):
    channels = _CHANNELS.get(image.mode)
    library = channels and rust_library.load("files", rust_names.VERSION)
    if not library:
        return None
    pixels = image.tobytes()
    found, length = ctypes.c_void_p(), ctypes.c_size_t()
    if library.anno_files_png(pixels, ctypes.c_size_t(len(pixels)),
                              ctypes.c_size_t(image.width), ctypes.c_size_t(channels),
                              ctypes.byref(found), ctypes.byref(length)) != rust_library.DONE:
        return None
    try:
        return ctypes.string_at(found, length.value)
    finally:
        library.anno_files_text_free(found, length)
