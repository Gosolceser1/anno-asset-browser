"""The stored file index of a game, read without freezing the window.

One pickle of 430,000 files is one step for Python: every other thread, the
window's too, stands still for half a second. In pieces the others get their
turn in between.
"""
from __future__ import annotations

import gc
import io
import pickle
import zlib
from itertools import islice

PIECE = 4000        # files; some 5 ms each


def packed(winner: dict) -> bytes:
    out, items = io.BytesIO(), iter(winner.items())
    while piece := dict(islice(items, PIECE)):
        pickle.dump(piece, out, protocol=5)
    return zlib.compress(out.getvalue(), 1)


def unpacked(data: bytes) -> tuple[dict, bool]:
    """(index, whether it was stored in pieces); one stored whole, by an
    earlier version of the app, is read as well."""
    source, winner, pieces, names = io.BytesIO(zlib.decompress(data)), {}, 0, {}
    collecting = gc.isenabled()
    gc.disable()            # nothing here is garbage, and there is much to walk
    try:
        while True:
            try:
                piece = pickle.load(source)
            except EOFError:
                break
            pieces += 1
            for key, (archive, entry) in piece.items():     # one text per archive
                winner[key] = (names.setdefault(archive, archive), entry)
    finally:
        if collecting:
            gc.enable()
    return winner, pieces > 1 or len(winner) <= PIECE


def suffixes(winner: dict) -> set[str]:
    """The kinds of files the game has."""
    found = set()
    for key in winner:
        leaf = key.rsplit("/", 1)[-1]
        if "." in leaf:
            found.add(leaf.rsplit(".", 1)[-1].lower())
    return found
