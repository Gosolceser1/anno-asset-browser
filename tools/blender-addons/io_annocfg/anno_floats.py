"""Number formatting for the cfg/ifo/cf7 writers (no Blender import).

Kept in its own module so the shortest-round-trip rule can be unit-tested
without Blender: :func:`format_float` is used by every exporter and a wrong
format silently changes every numeric field.
"""
from __future__ import annotations

import struct


def format_float(value):
    """The shortest plain decimal that still means this float32 in the game.

    Blender stores cfg floats as 32-bit values, so printing eight decimals
    exposes noise (``0.95`` became ``0.94999999``, ``-2.143782`` became
    ``-2.1437819``). Six decimals hid it but rounded real source digits. Walk
    one to nine decimals and keep the first text that parses back to the same
    float32: the shipped ``0.95``, ``0.3`` and ``-2.143782`` come back exactly,
    as do the nine-digit values some cfgs carry. No exponent, as the game's
    parsers expect plain decimals. Small magnitudes can need more than nine
    decimal places to name their float32 exactly (``-0.00041077382`` needs
    eleven); the walk stops at fifteen and otherwise prints the doubly
    rounded value.
    """
    number = float(value)
    if number == 0.0:
        return "0"
    packed = struct.pack("<f", number)
    for digits in range(1, 16):
        text = f"{number:.{digits}f}".rstrip("0").rstrip(".")
        if text in ("", "-0"):
            continue
        try:
            if struct.pack("<f", float(text)) == packed:
                return text
        except (OverflowError, ValueError):
            break
    return f"{number:.15f}".rstrip("0").rstrip(".")

