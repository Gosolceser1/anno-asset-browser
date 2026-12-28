"""Reads uncompressed half-float scanline OpenEXR images (Anno 117's colour tables)."""
from __future__ import annotations

import struct

MAGIC = b"v/1\x01"
TILED_FLAG = 0x200
NO_COMPRESSION = 0
HALF = 1
HALF_BYTES = 2
CHUNK_HEADER_BYTES = 8     # scanline number, data size


class ExrError(ValueError):
    """The file is damaged or uses an EXR feature this reader does not have."""


def read_rgb_rows(data, width, height):
    """The top-left *width* x *height* pixels as rows of packed half-float RGB."""
    try:
        return _read_rgb_rows(data, width, height)
    except (struct.error, IndexError, UnicodeDecodeError) as exc:
        raise ExrError(f"damaged EXR: {exc}") from exc


def _read_rgb_rows(data, width, height):
    if data[:4] != MAGIC:
        raise ExrError("not an EXR image")
    if struct.unpack_from("<I", data, 4)[0] & TILED_FLAG:
        raise ExrError("tiled EXR images are not supported")
    attributes, offsets_at = _attributes(data)
    compression = attributes["compression"][0] if "compression" in attributes else None
    if compression != NO_COMPRESSION:
        raise ExrError(f"EXR compression {compression} is not supported")
    left, top, right, bottom = struct.unpack("<4i", attributes.get("dataWindow", b""))
    full_width, full_height = right - left + 1, bottom - top + 1
    if full_width < width or full_height < height:
        raise ExrError(f"image is {full_width}x{full_height}, needs {width}x{height}")
    channels = _half_channels(attributes.get("channels", b""))
    missing = [name for name in "RGB" if name not in channels]
    if missing:
        raise ExrError(f"missing channels {missing}")
    offsets = struct.unpack_from(f"<{height}Q", data, offsets_at)
    plane_bytes = full_width * HALF_BYTES
    rows = []
    for offset in offsets:
        row = bytearray(width * 3 * HALF_BYTES)
        for component, name in enumerate("RGB"):
            start = offset + CHUNK_HEADER_BYTES + channels.index(name) * plane_bytes
            plane = data[start:start + width * HALF_BYTES]
            if len(plane) != width * HALF_BYTES:
                raise ExrError("image data ends early")
            row[component * 2::6] = plane[0::2]
            row[component * 2 + 1::6] = plane[1::2]
        rows.append(bytes(row))
    return rows


def _attributes(data):
    """``({name: value bytes}, offset of the scanline table)``."""
    attributes, position = {}, 8
    while data[position]:
        name, position = _text(data, position)
        _kind, position = _text(data, position)
        size = struct.unpack_from("<i", data, position)[0]
        position += 4
        attributes[name] = data[position:position + size]
        position += size
    return attributes, position + 1


def _half_channels(table):
    """Channel names in storage order; every one must be unsubsampled half float."""
    names, position = [], 0
    while table[position]:
        name, position = _text(table, position)
        kind, _linear, step_x, step_y = struct.unpack_from("<iIii", table, position)
        position += 16
        if (kind, step_x, step_y) != (HALF, 1, 1):
            raise ExrError(f"channel {name} is not full-resolution half float")
        names.append(name)
    return names


def _text(data, position):
    end = data.find(b"\0", position)
    if end < 0:
        raise ExrError("damaged EXR: unterminated name")
    return data[position:end].decode("ascii"), end + 1
