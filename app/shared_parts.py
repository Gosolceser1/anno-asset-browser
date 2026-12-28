"""Converted parts held in memory with every distinct payload stored once.

A package's parts embed their own copy of each texture. 1800 ``harbor_03``
has 4.4 GB of part buffers for 320 MB of distinct textures and meshes, so
keeping the part GLBs until the merge took 11 GB. ``PartStore`` splits a part
into its buffer views as soon as it is converted and lets equal views of all
parts share one ``bytes`` object. ``package_glb`` merges these parts as it
merges GLB files.
"""
from __future__ import annotations

import hashlib
import threading
from dataclasses import dataclass

import glb_io


@dataclass(frozen=True)
class SharedPart:
    """A part GLB's document and the bytes of each of its buffer views."""
    doc: dict
    payloads: tuple


class PartStore:
    """Interns buffer views. Safe to use from the conversion threads."""

    # A payload is first sorted by its length and a hash of its two ends,
    # then matched by comparing whole bytes: the same result as hashing it
    # whole, without hashing every copy of every texture (Processing 08:
    # 437 views, ~1.2 GB of SHA-1 per build).
    SAMPLE = 4096
    # A group of distinct payloads with equal length and ends (zero-ended
    # vertex streams, masks with equal borders) is compared one by one only
    # while it is small; past this many it is keyed by full hashes instead,
    # so the work never grows with the square of the group.
    MAX_SCAN = 8

    def __init__(self):
        self._payloads = {}  # (length, ends hash) -> [distinct payloads]
        self._own = {}       # id -> a payload that stands for its equals
        self._lock = threading.Lock()

    def add(self, part):
        """The GLB *part* (glb_io.Glb or bytes) as a SharedPart, or unchanged when it
        has no document."""
        glb = part if isinstance(part, glb_io.Glb) else glb_io.parse_glb(part)
        if not glb.doc:
            return part
        return SharedPart(glb.doc, tuple(
            self.intern(view_bytes(glb.doc, glb.binary, index))
            for index in range(len(glb.doc.get("bufferViews", [])))))

    def intern(self, data):
        """The one ``bytes`` object that stands for *data* here."""
        if self._own.get(id(data)) is data:
            return data
        found = self._same(data)
        self._own[id(found)] = found
        return found

    def _same(self, data):
        view = memoryview(data)
        ends = hashlib.sha1(view[:self.SAMPLE])
        ends.update(view[-self.SAMPLE:])
        key = (len(data), ends.digest())
        # Views of a parsed GLB are memoryviews; memoryview == bytes compares
        # item by item (~0.5 GB/s, slower than hashing). A copy is a memcpy
        # and bytes == bytes a memcmp.
        blob = data if isinstance(data, bytes) else bytes(data)
        with self._lock:
            group = self._payloads.setdefault(key, [])
            seen = list(group) if isinstance(group, list) else None
        if seen is None:
            return self._intern_hashed(key, blob)
        for payload in seen:  # compared outside the lock
            if payload == blob:
                return payload
        with self._lock:
            group = self._payloads[key]
            if isinstance(group, list):
                for payload in group[len(seen):]:  # added meanwhile
                    if payload == blob:
                        return payload
                if len(group) < self.MAX_SCAN:
                    group.append(blob)
                    return blob
        return self._intern_hashed(key, blob)

    def _intern_hashed(self, key, blob):
        """*blob* in a large group: matched by its full SHA-1."""
        digest = hashlib.sha1(blob).digest()
        with self._lock:
            group = self._payloads[key]
            if isinstance(group, list):
                group = self._payloads[key] = {
                    hashlib.sha1(payload).digest(): payload for payload in group}
            return group.setdefault(digest, blob)


def open_part(source):
    """``(document, buffer)`` of a part: a SharedPart, a glb_io.Glb, GLB bytes or a file."""
    if isinstance(source, SharedPart):
        return source.doc, source.payloads
    glb = (source if isinstance(source, glb_io.Glb)
           else glb_io.parse_glb(glb_io.glb_bytes(source)))
    return glb.doc, glb.binary


def view_bytes(doc, buffer, index):
    """The bytes of buffer view ``index``; ``buffer`` is the part's whole
    buffer or a SharedPart's payloads."""
    if isinstance(buffer, tuple):
        return buffer[index]
    view = doc["bufferViews"][index]
    start = view.get("byteOffset", 0)
    return buffer[start:start + view.get("byteLength", 0)]
