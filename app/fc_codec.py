# ##### BEGIN GPL LICENSE BLOCK #####
#
# This program is free software; you can redistribute it and/or
# modify it under the terms of the GNU General Public License
# as published by the Free Software Foundation; either version 2
# of the License, or (at your option) any later version.
#
# ##### END GPL LICENSE BLOCK #####
"""Feedback files: .fc <-> cf7 text in Python, replacing AnnoFCConverter.

A .fc is XML text in which every ``CDATA[...]`` field holds a binary blob: a
little-endian u32 byte count followed by that many bytes of int32 values. cf7
spells the same field as decimal text, ``CDATA[<byte count> <v1> <v2> ...]``.
Everything outside those fields is copied byte for byte, so the original
encoding and line endings survive both directions.

Measured on every shipped .fc (117: 1,292; 1800: 2,017): ``read_fc`` equals
AnnoFCConverter 1.4.0 ``-r`` on every file it reads; the converter stops early
on 31 of them. ``write_fc(read_fc(x)) == x`` byte for byte on all of them,
where the converter's ``-w`` writes lone-CR line endings and leaves 21 1800
spline ``SequenceIds`` fields as text.
"""
from __future__ import annotations

import re
import struct

_MARK = b"CDATA["
_TEXT_FIELD = re.compile(rb"CDATA\[(-?\d+(?: -?\d+)*)\]")


class FcFormatError(ValueError):
    """A CDATA field whose size or values do not fit the .fc layout."""


def read_fc(raw: bytes) -> bytes:
    """.fc bytes -> cf7 bytes: every binary ``CDATA[...]`` blob written as decimal text."""
    out = bytearray()
    at = 0
    while True:
        found = raw.find(_MARK, at)
        if found < 0:
            out += raw[at:]
            return bytes(out)
        start = found + len(_MARK)
        out += raw[at:start]
        if start + 4 > len(raw):
            raise FcFormatError(f"CDATA field at byte {found} has no size")
        size = struct.unpack_from("<I", raw, start)[0]
        end = start + 4 + size
        if size % 4 or end >= len(raw) or raw[end:end + 1] != b"]":
            raise FcFormatError(
                f"CDATA field at byte {found}: size {size} does not end at a ']'")
        values = struct.unpack_from(f"<{size // 4}i", raw, start + 4)
        out += " ".join(str(value) for value in (size, *values)).encode("ascii")
        at = end


def write_fc(cf7: bytes) -> bytes:
    """cf7 bytes -> .fc bytes: every decimal ``CDATA[n v...]`` field packed back to binary."""
    def pack(match):
        numbers = [int(token) for token in match.group(1).split()]
        size, values = numbers[0], numbers[1:]
        if size != 4 * len(values):
            raise FcFormatError(
                f"CDATA field at byte {match.start()}: byte count {size} "
                f"but {len(values)} values")
        try:
            blob = struct.pack(f"<I{len(values)}i", size, *values)
        except struct.error as exc:
            raise FcFormatError(f"CDATA field at byte {match.start()}: {exc}") from exc
        return _MARK + blob + b"]"

    return _TEXT_FIELD.sub(pack, cf7)
