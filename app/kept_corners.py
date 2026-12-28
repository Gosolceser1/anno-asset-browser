"""The corners of a building that is unpacked twice.

A package with a crowd is loaded in two steps (first_stage): the building alone,
then the same building with its people. The second step takes the building's
primitives from the first instead of unpacking them again.
"""
from __future__ import annotations


class KeptCorners:
    """What the first step unpacked, known by the bytes it came from."""

    def __init__(self):
        self._kept = {}

    def get(self, key):
        """The model_triangles.Primitive with this *key*, or None."""
        return self._kept.get(key)

    def put(self, key, primitive):
        self._kept[key] = primitive


class Marks:
    """Tells the accessors of one file apart by what is in them."""

    def __init__(self, accessors, views, binary):
        self._accessors, self._views, self._binary = accessors, views, binary
        self._known = {}

    def of(self, number):
        """A mark that equal accessors share, also those of another file."""
        found = self._known.get(number)
        if found is None:
            accessor = dict(self._accessors[number])
            view = accessor.pop("bufferView", None)
            data = None
            if view is not None:
                view = self._views[view]
                start = view.get("byteOffset", 0)
                # The very object it was in the first step, if both came in pieces.
                data = bytes(self._binary[start:start + view["byteLength"]])
            found = self._known[number] = (
                data, None if data is None else view.get("byteStride"),
                *(accessor.get(name) for name in (
                    "byteOffset", "componentType", "type", "count", "normalized")))
        return found
