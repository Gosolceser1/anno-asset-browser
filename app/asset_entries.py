"""Where the entries of an assets.xml are, as both games' loaders take them.

An asset is an <Asset> of an <Assets> list (117 0x142a2c580, 1800 0x142034ae0). An
entry can hold more <Asset> elements, a plain reference or a whole asset made
inside it, and those belong to it. Its GUID is the one of its own Standard property.
"""
from __future__ import annotations

import ctypes
import functools
import re
import struct
from typing import NamedTuple

import rust_library
import rust_names

_VERSION = rust_names.VERSION                    # of the calls of rust/files
_ROW = struct.Struct("=7qQ")    # Entry in rust/files/src/assets.rs
_HEAD = 400                     # template and parent stand in so many characters of an entry
_BYTES, _CHARACTERS, _TEXT_BY_BYTES = range(3)      # Reading in rust/files/src/assets.rs
_ANY = ~0                       # not looked for: every tag may be in the entry
_TEMPLATE = re.compile(r"<Template>(\w+)</Template>")
_BASE = re.compile(r"<BaseAssetGUID>\s*(\d+)")
_TAGS = r"<(/?)Asset>"
_OWN = r"<Standard>(?:(?!</Standard>).)*?<GUID>\s*(-?\d+)\s*</GUID>"


class Entry(NamedTuple):
    """One entry of an assets.xml: *start* and *end* of what is inside its <Asset>."""
    guid: int
    start: int
    end: int
    template: str
    base: "int | None"          # its BaseAssetGUID
    section: int                # where its first <section> begins, -1 without one
    tags: int                   # bit n clear: the tag n that was asked for is not in it


class Document:
    """An assets.xml as it was read. Its whole text, which takes twice the room of Anno 1800's
    289 MB, is made only for those who ask for it."""

    def __init__(self, data):
        self._data = data
        self._by_bytes = True       # what the positions of the entries count

    @functools.cached_property
    def text(self):
        return self._data.decode("utf-8", "replace")

    def entries(self, section, tags=()):
        """An iterator over the Entry of each asset that has a GUID; ``cut`` gives the text
        of a place. *section*: the name of an element; *tags*: what the caller would look for
        in an entry, such as "<Building", so that it can leave out those without it."""
        rows = _rust_rows(self._data, f"<{section}>", tags, _TEXT_BY_BYTES)
        self._by_bytes = rows is not None
        if rows is None:
            return _python_entries(self.text, f"<{section}>")
        return (Entry(guid, start, end, self.cut(name, name_end), None if base < 0 else base,
                      at, bits)
                for guid, start, end, name, name_end, base, at, bits in rows)

    def cut(self, start, end):
        return (self._data[start:end].decode("utf-8", "replace") if self._by_bytes
                else self.text[start:end])


class Excerpt:
    """The assets that have one of *tags*, as the text of an assets.xml of their own: a table
    for the pass over the whole file."""

    def __init__(self, *tags):
        self.tags = tags
        self._blocks = []

    def add(self, _guid, _template, _base, block):
        if any(tag in block for tag in self.tags):
            self._blocks.append(f"<Asset>{block}</Asset>")

    @property
    def text(self):
        return "".join(self._blocks)


def _python_entries(text, opening):
    for guid, start, end in _python_places(text):
        head = text[start:min(end, start + _HEAD)]
        template, base = _TEMPLATE.search(head), _BASE.search(head)
        yield Entry(guid, start, end, template.group(1) if template else "",
                    int(base.group(1)) if base else None, text.find(opening, start, end), _ANY)


def places(text):
    """Iterate over ``(guid, start, end)`` of each entry of *text* (str or bytes) with a
    GUID; start and end are those of what is inside its <Asset>."""
    rows = _rust_rows(text)
    return _python_places(text) if rows is None else (row[:3] for row in rows)


def _rust_rows(text, opening="", tags=(), reading=None):
    """What rust/files finds, one tuple for each entry; None where Python has to look."""
    library = rust_library.load("files", _VERSION)
    if library is None:
        return None
    if reading is None:
        reading = _CHARACTERS if isinstance(text, str) else _BYTES
    try:
        data = text.encode() if isinstance(text, str) else bytes(text)
    except UnicodeEncodeError:
        return None
    opening, tags = opening.encode(), "\n".join(tags).encode()
    found, count = ctypes.c_void_p(), ctypes.c_size_t()
    answer = library.anno_files_assets(
        data, ctypes.c_size_t(len(data)), ctypes.c_uint32(reading),
        opening, ctypes.c_size_t(len(opening)), tags, ctypes.c_size_t(len(tags)),
        ctypes.byref(found), ctypes.byref(count))
    if answer != rust_library.DONE:
        return None
    try:
        rows = ctypes.string_at(found, count.value * _ROW.size)
    finally:
        library.anno_files_assets_free(found, count)
    return _ROW.iter_unpack(rows)


def _python_places(text):
    tags, own = _patterns(text)
    depth, start = 0, 0
    for tag in tags.finditer(text):
        if not tag.group(1):
            depth += 1
            if depth == 1:
                start = tag.end()
        elif depth:
            depth -= 1
            if depth == 0:
                found = own.search(text, start, tag.start())
                if found:
                    yield int(found.group(1)), start, tag.start()


def _patterns(text):
    kind = (lambda pattern: pattern.encode()) if isinstance(text, bytes) else str
    return re.compile(kind(_TAGS)), re.compile(kind(_OWN), re.S)
