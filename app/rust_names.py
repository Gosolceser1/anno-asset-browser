"""Which files belong to one asset, worked out by rust/files (names.rs) for a whole list at once.

The rules and their word lists are those of anno_asset_browser.group_asset_paths, whose Python
does the work when this answers None.
"""
from __future__ import annotations

import ctypes

import rust_library

VERSION = 6                     # of the calls of rust/files


def groups(paths, folders, endings, kinds):
    """``(keys, assets)``: the asset key of each of *paths*, and for each asset the numbers of
    its files, the leading one first. *folders*: those that hold an asset's parts; *endings*:
    what part names end in; *kinds*: file kinds, the leading one first. Or None."""
    library = rust_library.load("files", VERSION)
    if library is None or not paths:
        return None
    count = len(paths)
    texts = []
    for lines in (paths, folders, endings, kinds):
        text = "\n".join(lines)
        if not text.isascii():
            return None
        texts += text.encode(), ctypes.c_size_t(len(text))
    numbers = ctypes.c_uint32 * count
    order, sizes, found = numbers(), numbers(), ctypes.c_size_t()
    room = ctypes.c_size_t(len(texts[0]) + 2 * count)       # a key adds at most a slash
    keys = ctypes.create_string_buffer(room.value)
    answer = library.anno_files_groups(
        *texts[:2], ctypes.c_size_t(count), *texts[2:], order, sizes, ctypes.byref(found),
        keys, ctypes.byref(room))
    if answer != rust_library.DONE:
        return None
    order, assets, start = order[:], [], 0
    for size in sizes[:found.value]:
        assets.append(order[start:start + size])
        start += size
    return ctypes.string_at(keys, room.value).decode("ascii").split("\n"), assets
