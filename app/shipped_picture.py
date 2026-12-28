"""A texture that goes to the graphics card as the game ships it.

A preview's GLB holds such a texture as the original DDS, which gl_viewer
uploads unchanged. The pixels are unpacked only when something asks for them,
such as the drawing without a graphics card. Exports carry PNG copies instead.
"""
from __future__ import annotations

import struct

import dds_mips
import rust_textures

# DDS header fields (the "DDS " magic included in the offsets).
_SIZE_AT, _MIPS_AT = 12, 28


class ShippedPicture:
    """Stands in for the RGBA image of the texture *dds*.

    ``size``, ``mode`` and ``anno_dds`` are known at once; anything else of a
    PIL image unpacks it each time and keeps nothing, so a model in memory
    holds the packed bytes alone.
    """
    mode = "RGBA"

    def __init__(self, dds):
        self.anno_dds = dds
        height, width = struct.unpack_from("<II", dds, _SIZE_AT)
        self.size = (width, height)

    @property
    def width(self):
        return self.size[0]

    @property
    def height(self):
        return self.size[1]

    @property
    def stored_bytes(self):
        """Memory this picture holds."""
        return len(self.anno_dds)

    def unpack(self):
        """The RGBA image."""
        return self._decoded(self.anno_dds)

    def _decoded(self, data):
        with rust_textures.opened(data) as image:
            return image.convert(self.mode)

    def __getattr__(self, name):
        # Only names the class does not have come here.
        if name.startswith(("anno_", "_")):
            raise AttributeError(name)
        return getattr(self.unpack(), name)

    def small_copy(self, limit):
        """The largest shipped mip level of at most *limit* pixels a side, or
        None when the file has none or Pillow cannot read its format."""
        parsed = dds_mips.parse_compressed_dds(self.anno_dds)
        for width, height, blocks in (parsed or {}).get("levels", ()):
            if max(width, height) <= limit and width % 4 == 0 and height % 4 == 0:
                break
        else:
            return None
        header = bytearray(self.anno_dds[:parsed["data_offset"]])
        struct.pack_into("<II", header, _SIZE_AT, height, width)
        struct.pack_into("<I", header, _MIPS_AT, 1)
        try:
            return self._decoded(bytes(header) + blocks)
        except (OSError, SyntaxError, ValueError, NotImplementedError):
            return None


def goes_as_shipped(data):
    """True when *data* is a DDS the graphics card takes unchanged."""
    return dds_mips.parse_compressed_dds(data) is not None


def mime_type(data):
    """The glTF mimeType of the picture bytes *data*, a PNG or a DDS."""
    return "image/vnd-ms.dds" if data[:4] == b"DDS " else "image/png"


def any_picture(data):
    """The picture in *data*, a shipped DDS or a PNG; None without any."""
    if not data:
        return None
    if goes_as_shipped(data):
        return ShippedPicture(data)
    return rust_textures.opened(data).convert("RGBA")
