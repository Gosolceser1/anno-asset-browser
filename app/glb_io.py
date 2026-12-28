"""Binary glTF (GLB) container reading and writing.

One implementation of the GLB chunk layout for the app and the Blender add-on
(the add-on ships an identical copy; tests/test_vendored_sync.py keeps them
equal). Only the container is handled here: the JSON document is returned as
a dict and the BIN chunk as a zero-copy ``memoryview``.

Layout: 12-byte header (magic, version 2, total length), then chunks of
``(length, kind)`` + payload. JSON is padded with spaces and BIN with zeros to
4 bytes; a BIN chunk is written only when there is binary data.
"""
from __future__ import annotations

import json
import os
import struct
from dataclasses import dataclass, field

GLB_MAGIC = 0x46546C67
GLB_VERSION = 2
JSON_CHUNK = 0x4E4F534A
BIN_CHUNK = 0x004E4942
HEADER_SIZE = 12
CHUNK_HEADER_SIZE = 8
_JSON_PADDING = b" \t\r\n\x00"


class GlbFormatError(ValueError):
    """The data is not a well-formed GLB container."""

    def __init__(self, message: str, **details):
        super().__init__(message)
        self.details = details


@dataclass
class Glb:
    """A parsed GLB: its JSON document, BIN payload and every chunk in order."""
    doc: dict | None
    binary: memoryview
    chunks: list = field(default_factory=list)

    @property
    def extra_chunks(self) -> list:
        """Chunks other than JSON and BIN (kept when a GLB is rewritten)."""
        return [(kind, payload) for kind, payload in self.chunks
                if kind not in (JSON_CHUNK, BIN_CHUNK)]

    def count(self, kind: int) -> int:
        return sum(1 for chunk_kind, _payload in self.chunks if chunk_kind == kind)


def check_header(data, *, exact_size: bool = True) -> int:
    """Validate the 12-byte header; return the declared total length."""
    if len(data) < HEADER_SIZE:
        raise GlbFormatError("truncated GLB header", bytes=len(data))
    magic, version, declared = struct.unpack_from("<III", data, 0)
    if magic != GLB_MAGIC:
        raise GlbFormatError("bad magic", bytes=len(data))
    if version != GLB_VERSION:
        raise GlbFormatError(f"unsupported GLB version {version}", bytes=len(data))
    if exact_size and declared != len(data):
        raise GlbFormatError("declared GLB size mismatch", bytes=len(data),
                             declared_bytes=declared)
    return declared


def parse_glb(data, *, strict: bool = False) -> Glb:
    """Split ``data`` into chunks and decode the JSON chunk.

    Lenient (default): no header check; chunk headers are read while 8 bytes
    remain and a short last chunk is taken as it is. ``doc`` is None when
    there is no JSON chunk. Strict: the header must be valid with the exact
    file size, every chunk must fit, and no bytes may follow the last chunk.
    When a kind repeats, the last JSON / BIN chunk wins.
    """
    view = memoryview(data)
    if strict:
        check_header(view)
    doc = None
    binary = memoryview(b"")
    chunks = []
    offset = HEADER_SIZE
    while offset + CHUNK_HEADER_SIZE <= len(view):
        length, kind = struct.unpack_from("<II", view, offset)
        offset += CHUNK_HEADER_SIZE
        end = offset + length
        if strict and end > len(view):
            raise GlbFormatError("GLB chunk extends past file", bytes=len(view),
                                 offset=offset, chunk_bytes=length)
        payload = view[offset:end]
        offset = end
        chunks.append((kind, payload))
        if kind == JSON_CHUNK:
            try:
                doc = json.loads(bytes(payload).rstrip(_JSON_PADDING).decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError) as exc:
                if strict:
                    raise GlbFormatError("invalid GLB JSON chunk", bytes=len(view),
                                         offset=offset - length) from exc
                raise
            if strict and not isinstance(doc, dict):
                raise GlbFormatError("GLB JSON root must be an object", bytes=len(view),
                                     offset=offset - length)
        elif kind == BIN_CHUNK:
            binary = payload
    if strict and offset != len(view):
        raise GlbFormatError("truncated GLB chunk header", bytes=len(view), offset=offset)
    return Glb(doc, binary, chunks)


def glb_bytes(source) -> bytes:
    """A GLB's bytes: ``source`` itself when it is bytes (an in-memory
    conversion), else the file it names."""
    if isinstance(source, (bytes, bytearray, memoryview)):
        return bytes(source)
    with open(source, "rb") as fh:
        return fh.read()


def glb_label(source) -> str:
    """How a log names a GLB source: its path, or its size when in memory."""
    if isinstance(source, (bytes, bytearray, memoryview)):
        return f"<memory {len(source)} bytes>"
    return str(source)


def read_glb_file(path, *, strict: bool = False) -> Glb:
    with open(path, "rb") as fh:
        return parse_glb(fh.read(), strict=strict)


def has_valid_header(path) -> bool:
    """True when ``path`` starts with a GLB 2 header whose length matches the file."""
    try:
        size = os.path.getsize(path)
        with open(path, "rb") as fh:
            header = fh.read(HEADER_SIZE)
        if len(header) != HEADER_SIZE:
            return False
        magic, version, declared = struct.unpack("<III", header)
        return magic == GLB_MAGIC and version == GLB_VERSION and declared == size
    except (OSError, struct.error):
        return False


def encode_glb_chunks(doc: dict, binary=b"", extra_chunks=()) -> tuple[list, int]:
    """``([(kind, padded payload)], total length)`` for ``doc`` and ``binary``."""
    payload = json.dumps(doc, separators=(",", ":")).encode("utf-8")
    payload += b" " * ((-len(payload)) % 4)
    chunks = [(JSON_CHUNK, payload)]
    if binary:
        binary = bytes(binary)
        chunks.append((BIN_CHUNK, binary + b"\x00" * ((-len(binary)) % 4)))
    chunks.extend(extra_chunks)
    total = HEADER_SIZE + sum(CHUNK_HEADER_SIZE + len(chunk) for _kind, chunk in chunks)
    return chunks, total


def encode_glb(doc: dict, binary=b"", extra_chunks=()) -> bytes:
    return join_glb_chunks(*encode_glb_chunks(doc, binary, extra_chunks))


def join_glb_chunks(chunks, total: int) -> bytes:
    """The GLB bytes of already-encoded chunks (``encode_glb_chunks``)."""
    parts = [struct.pack("<III", GLB_MAGIC, GLB_VERSION, total)]
    for kind, chunk in chunks:
        parts.append(struct.pack("<II", len(chunk), kind))
        parts.append(bytes(chunk))
    return b"".join(parts)


def join_glb_pieces(doc: dict, pieces) -> bytes:
    """The GLB bytes of ``doc`` and a binary buffer given as *pieces* whose
    sizes are multiples of 4, copied once into the result. A big scene's
    buffer is gigabytes: joining it first held it twice in memory."""
    size = sum(len(piece) for piece in pieces)
    chunks, total = encode_glb_chunks(doc)
    payload = chunks[0][1]
    head = [struct.pack("<II", len(payload), JSON_CHUNK), payload]
    if size:
        total += CHUNK_HEADER_SIZE + size
        head.append(struct.pack("<II", size, BIN_CHUNK))
    return b"".join([struct.pack("<III", GLB_MAGIC, GLB_VERSION, total), *head, *pieces])


def write_glb_chunks(path, chunks, total: int, *, atomic: bool = False) -> int:
    """Write already-encoded chunks (from ``encode_glb_chunks``) without joining them."""
    target = f"{path}.{os.getpid()}.tmp" if atomic else path
    try:
        with open(target, "wb") as fh:
            fh.write(struct.pack("<III", GLB_MAGIC, GLB_VERSION, total))
            for kind, chunk in chunks:
                fh.write(struct.pack("<II", len(chunk), kind))
                fh.write(chunk)
        if atomic:
            os.replace(target, path)
    finally:
        if atomic:
            try:
                os.remove(target)
            except FileNotFoundError:
                pass
    return total


def write_glb_file(path, doc: dict, binary=b"", extra_chunks=(), *,
                   atomic: bool = False) -> int:
    """Write a GLB; return its byte length. ``atomic`` writes a temp file and replaces."""
    chunks, total = encode_glb_chunks(doc, binary, extra_chunks)
    return write_glb_chunks(path, chunks, total, atomic=atomic)
