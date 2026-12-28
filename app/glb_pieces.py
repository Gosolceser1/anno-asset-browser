"""A GLB that the app makes for its own viewer, in the pieces it was made of.

A GLB file is one text and one long buffer. That of a wonder has a gigabyte: joined for
the viewer, which takes it apart again at once, every picture and every shape was copied
four times on its way to the graphics card. Here whoever asks for a stretch of the buffer
gets the very object that was put there.
"""
from __future__ import annotations

import json
from bisect import bisect_right

import glb_io


class Pieces:
    """A GLB's buffer as the list of what was put into it. Slices like its bytes."""

    def __init__(self, first=b""):
        self._starts, self._pieces, self._size = [], [], 0
        if len(first):
            self.put(first)

    def __len__(self):
        return self._size

    def put(self, data):
        """Add *data* on the next border of four bytes; returns where it begins."""
        start = self._size + -self._size % 4
        self._starts.append(start)
        self._pieces.append(data)
        self._size = start + len(data)
        return start

    def __getitem__(self, stretch):
        """What is between two places: the piece itself where it is a whole one."""
        start, stop, step = stretch.indices(self._size)
        at = bisect_right(self._starts, start) - 1
        if at >= 0 and step == 1:
            first, piece = self._starts[at], self._pieces[at]
            if start == first and stop - start == len(piece):
                return piece
            if stop <= first + len(piece):
                return memoryview(piece)[start - first:max(stop, start) - first]
        return bytes(self)[stretch]

    def __bytes__(self):
        found, size = [], 0
        for start, piece in zip(self._starts, self._pieces):
            found += bytes(start - size), piece
            size = start + len(piece)
        return b"".join(found)


def made(doc, binary):
    """The glb_io.Glb of a document and its buffer, as reading their file would give it:
    with lists for tuples, and nothing of it belongs to anyone else."""
    return glb_io.Glb(json.loads(json.dumps(doc)), binary, [(glb_io.BIN_CHUNK, binary)])


def opened(source):
    """The glb_io.Glb of *source*: one already, or a GLB's bytes or the file it names."""
    if isinstance(source, glb_io.Glb):
        return source
    data = glb_io.glb_bytes(source)
    if data[:4] != b"glTF":
        raise ValueError("not a GLB file")
    return glb_io.parse_glb(data)


def label(source):
    """How a log names *source*."""
    return (f"<{len(source.binary)} bytes in pieces>" if isinstance(source, glb_io.Glb)
            else glb_io.glb_label(source))
