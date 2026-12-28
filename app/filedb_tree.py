"""The game's binary tag files (FileDB) as a tree, in the three layouts they ship in.

A file is a run of nodes and, at its end, the names of the tags and of the
attributes. A tag opens, holds nodes and is closed by an empty node; an
attribute holds bytes. The last eight bytes tell the layout: two marked ones
with 32-bit nodes padded to eight bytes, and an unmarked one with 16-bit nodes.
"""
from __future__ import annotations

import struct

_FIRST_ATTRIBUTE = 0x8000       # ids from here on are attributes
_UNNAMED = "None"               # id 1 of the tags and 0x8000 of the attributes: a list's entry
_MARKS = (b"\x08\0\0\0\xfd\xff\xff\xff", b"\x08\0\0\0\xfe\xff\xff\xff")
_PADDING = 8


class BadFile(ValueError):
    """Bytes that are no FileDB file."""


def parse(data):
    """The nodes of *data*: a list of ``(name, bytes or list of nodes)``."""
    data = bytes(data)
    try:
        if data[-8:] in _MARKS:
            tags, attributes = struct.unpack_from("<II", data, len(data) - 16)
            names = {**_table(data, tags), **_table(data, attributes)}
            return _tree(_wide_nodes(data, tags), names)
        tags, = struct.unpack_from("<I", data, len(data) - 4)
        found, after = _short_table(data, tags)
        names = {**found, **_short_table(data, after)[0]}
        return _tree(_short_nodes(data, tags), names)
    except (struct.error, IndexError, ValueError) as wrong:
        raise BadFile(str(wrong)) from wrong


def children(nodes, *path):
    """The nodes under *path* (first match of each name), or None."""
    for name in path:
        nodes = next((held for found, held in nodes
                      if found == name and isinstance(held, list)), None)
        if nodes is None:
            return None
    return nodes


def _tree(nodes, names):
    root = []
    open_tags = [root]
    for number, content in nodes:
        if number == 0:
            if len(open_tags) == 1:
                break               # the end of the outermost level
            open_tags.pop()
            continue
        name = names.get(number, _UNNAMED)
        if number < _FIRST_ATTRIBUTE:
            held = []
            open_tags[-1].append((name, held))
            open_tags.append(held)
        else:
            open_tags[-1].append((name, content))
    return root


def _wide_nodes(data, end):
    at = 0
    while at + 8 <= end:
        size, number = struct.unpack_from("<ii", data, at)
        at += 8
        if size < 0 or at + size > end:
            raise ValueError(f"node at {at - 8} is {size} bytes long")
        yield number, data[at:at + size]
        at += -(-size // _PADDING) * _PADDING


def _table(data, at):
    """id -> name: a count, that many ids, then the names."""
    count, = struct.unpack_from("<I", data, at)
    numbers = struct.unpack_from(f"<{count}H", data, at + 4)
    names = data[at + 4 + 2 * count:].split(b"\0", count)
    return {number: name.decode("utf-8", "replace") for number, name in zip(numbers, names)}


def _short_nodes(data, end):
    at = 0
    while at + 2 <= end:
        number, = struct.unpack_from("<H", data, at)
        at += 2
        if number < _FIRST_ATTRIBUTE:
            yield number, b""
            continue
        size, at = _length(data, at)
        if at + size > end:
            raise ValueError(f"attribute at {at} is {size} bytes long")
        yield number, data[at:at + size]
        at += size


def _short_table(data, at):
    """``(id -> name, what follows)``: a count, then each name with its id."""
    count, at = _length(data, at)
    names = {}
    for _ in range(count):
        stop = data.index(b"\0", at)
        number, = struct.unpack_from("<H", data, stop + 1)
        names[number] = data[at:stop].decode("utf-8", "replace")
        at = stop + 3
    return names, at


def _length(data, at):
    """A number in groups of seven bits, lowest first; the top bit says more follow."""
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, at
        shift += 7
