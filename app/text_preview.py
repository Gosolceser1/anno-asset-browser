"""What the preview pane shows for a text-like file: readable text, never raw blobs.

Anno's XML-like files embed binary fields as ``CDATA[<u32 byte count><bytes>]``.
Decoded as UTF-8 those bytes become garbage and NULs, which is why .rdp files
fell through to the hex dump although they are XML text.

* ``.fc``: every blob is int32 values; shown as AnnoFCConverter's cf7 text
  (``fc_codec.read_fc``, byte-exact on every shipped .fc).
* Anything else with blobs (.rdp): the field types differ per tag (u16 frame
  numbers, RGBA bytes, half floats) and are documented nowhere, so the blob is
  shown as its size and hex bytes instead of guessed numbers. Measured: all
  5,139 .rdp blobs (117: 2,955; 1800: 2,184) end exactly at their ``]``.
* Files outside the known text extensions are sniffed: text when, with blobs
  rendered, the start holds no NUL and almost no control bytes (.a7me, .a7te,
  .fx, .fxh, .pfx, .dectest, .html, ...).
"""
from __future__ import annotations

import struct

import fc_codec

_MARK = b"CDATA["
SNIFF_BYTES = 65536


def blobs_as_hex(raw: bytes) -> tuple[bytes, int]:
    """*raw* with every size-framed ``CDATA[...]`` blob written as ``<n> bytes: hex``.

    Returns the new bytes and the number of blobs rendered. A field that does
    not frame (no size, or no ``]`` where the size says) is left as it is.
    """
    out = bytearray()
    at = 0
    count = 0
    while True:
        found = raw.find(_MARK, at)
        if found < 0:
            out += raw[at:]
            return bytes(out), count
        start = found + len(_MARK)
        out += raw[at:start]
        at = start
        if start + 4 > len(raw):
            continue
        size = struct.unpack_from("<I", raw, start)[0]
        end = start + 4 + size
        if end >= len(raw) or raw[end:end + 1] != b"]":
            continue
        out += f"{size} bytes: ".encode("ascii") + raw[start + 4:end].hex(" ").encode("ascii")
        at = end
        count += 1


def _decode(raw: bytes) -> str:
    """UTF-8 when most non-ASCII text decodes as UTF-8, else cp1252.

    1800 texts_chinese.xml is UTF-8 with a few broken bytes: one bad byte must
    not turn the whole file into cp1252 mojibake. A cp1252 file (a shader's
    "\xa9") has no valid multi-byte sequences, so it goes to cp1252.
    """
    text = raw.decode("utf-8-sig", errors="replace")
    broken = text.count("\ufffd")
    if not broken:
        return text
    decoded = sum(1 for char in text if "\x80" <= char != "\ufffd")
    if decoded >= broken:
        return text
    return raw.decode("cp1252", errors="replace")


def readable(path: str, raw: bytes, limit: int | None = None) -> tuple[str, str]:
    """``(text, note)`` for the preview pane; *note* says how blobs were shown ("" if none).

    Blobs are rendered on the whole file and only then cut to *limit* bytes: a
    cut inside a blob left the rest of 117 fireworks_anno2_03.rdp as binary.
    """
    shown, note = raw, ""
    if path.lower().endswith(".fc"):
        try:
            shown = fc_codec.read_fc(raw)
            if shown != raw:
                note = "CDATA fields shown as int32 values (cf7 text)"
        except fc_codec.FcFormatError:
            shown = raw  # not the int32 layout; use the generic rendering
    if not note:
        shown, blobs = blobs_as_hex(raw)
        note = f"{blobs} binary CDATA field(s) shown as size + hex bytes" if blobs else ""
    if limit is not None and len(shown) > limit:
        shown = shown[:limit]
        note = (note + "   |   " if note else "") + f"first {limit:,} bytes"
    return _decode(shown), note


_CONTROL = bytes(range(0x09)) + b"\x0b\x0c" + bytes(range(0x0e, 0x20))


def looks_like_text(raw: bytes) -> bool:
    """True when the start of *raw*, blobs rendered, has no NUL and almost no control bytes.

    UTF-8 and cp1252 both count (shaders carry cp1252 "\xa9"). Blobs are
    rendered on the whole file: a large blob crossing the sniff window would
    otherwise leave its raw bytes in it.
    """
    head = blobs_as_hex(raw)[0][:SNIFF_BYTES] if _MARK in raw else raw[:SNIFF_BYTES]
    if not head or b"\x00" in head:
        return False
    controls = len(head) - len(head.translate(None, _CONTROL))
    return controls * 1000 <= len(head)
