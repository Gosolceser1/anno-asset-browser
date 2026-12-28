"""Pure helpers for converting Anno island map values into Blender RGBA pixels."""
from __future__ import annotations

from array import array


def _pixel_count(width, height):
    width = int(width)
    height = int(height)
    if width <= 0 or height <= 0:
        raise ValueError(f"map dimensions must be positive, got {width}x{height}")
    return width * height


def bitmask_rgba(width, height, text):
    """Expand little-bit-first bytes to grayscale RGBA pixels."""
    count = _pixel_count(width, height)
    values = [int(token) for token in text.split()]
    if len(values) * 8 < count:
        raise ValueError(f"bit map has {len(values) * 8} bits; expected at least {count}")
    pixels = array("f")
    for index in range(count):
        value = float((values[index // 8] >> (index % 8)) & 1)
        pixels.extend((value, value, value, 1.0))
    return pixels


def packed_values_rgba(width, height, text):
    """Split packed 16-bit map values into high/low-byte red/green channels."""
    count = _pixel_count(width, height)
    values = [int(token) for token in text.split()]
    if len(values) < count:
        raise ValueError(f"value map has {len(values)} values; expected at least {count}")
    pixels = array("f")
    for packed in values[:count]:
        value = packed & 0xFFFF
        high = ((value >> 8) & 0xFF) / 255.0
        low = (value & 0xFF) / 255.0
        pixels.extend((high, low, 0.0, 1.0))
    return pixels
