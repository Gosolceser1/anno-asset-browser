"""Reads Anno 117's binary tag documents (gamedata.data, rd3d.data) as a tree.

Version 3 of the format: records ``u32 size, u32 id``. Ids from 0x8000 on are
values, padded to 8 bytes; other ids open a node, and id 0 closes it. The last
16 bytes hold where the node names and the value names stand, then the version.
A value can be such a document itself (AreaManagerData's Data).
"""
from __future__ import annotations

import struct

_VALUE_IDS = 0x8000
_ENDING = struct.pack("<Ii", 8, -3)


def is_document(data):
    """Whether *data* is a version 3 tag document."""
    return len(data) > 16 and data[-8:] == _ENDING


def read(data):
    """*data* as ``[(name, value bytes or child list), ...]``, in file order."""
    if not is_document(data):
        raise ValueError("not a version 3 tag document")
    nodes, values = struct.unpack_from("<II", data, len(data) - 16)
    names = {**_names(data, nodes), **_names(data, values)}
    root, at = [], 0
    open_nodes = [root]
    while open_nodes:
        size, number = struct.unpack_from("<II", data, at)
        at += 8
        if number == 0:
            open_nodes.pop()
            continue
        name = names.get(number, number)
        if number >= _VALUE_IDS:
            open_nodes[-1].append((name, data[at:at + size]))
            at += (size + 7) & ~7
        else:
            node = []
            open_nodes[-1].append((name, node))
            open_nodes.append(node)
    return root


def _names(data, at):
    count, = struct.unpack_from("<I", data, at)
    numbers = struct.unpack_from(f"<{count}H", data, at + 4)
    at += 4 + 2 * count
    found = {}
    for number in numbers:
        end = data.index(b"\0", at)
        found[number] = data[at:end].decode("utf-8", "replace")
        at = end + 1
    return found


def nodes(tree):
    """Every node of *tree* as a dict of its named children, those of documents
    held in values included. Of children with one name the last is kept."""
    waiting = [tree]
    while waiting:
        node = waiting.pop()
        yield dict(node)
        for _name, value in node:
            if isinstance(value, list):
                waiting.append(value)
            elif is_document(value):
                waiting.append(read(value))


def at(tree, *path):
    """The value or child list at *path* under *tree*, or None."""
    for name in path:
        tree = dict(tree).get(name) if isinstance(tree, list) else None
    return tree
