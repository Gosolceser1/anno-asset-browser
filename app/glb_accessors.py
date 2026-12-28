"""The numbers of a GLB file, read accessor by accessor."""
from __future__ import annotations

import struct
from array import array
from itertools import chain

import columns

# glTF 2.0: componentType -> (struct letter, bytes); type -> how many numbers.
_COMPONENT = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2),
              5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
_COUNT = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
_NORM_MAX = {"b": 127.0, "B": 255.0, "h": 32767.0, "H": 65535.0, "I": 4294967295.0}


class Accessors:
    """Gives the values of an accessor by its number; each is decoded once."""

    def __init__(self, accessors, views, binary):
        self._accessors, self._views, self._binary = accessors, views, binary
        self._known, self._columns = {}, {}

    @property
    def decoded(self):
        """How many were asked for."""
        return len(self._known.keys() | self._columns)

    def count(self, number):
        """How many values accessor *number* has."""
        return self._accessors[number]["count"]

    def __call__(self, number):
        """The values of accessor *number*, a tuple each."""
        found = self._known.get(number)
        if found is None:
            found = self._known[number] = self._values(number)
        return found

    def columns(self, number):
        """The values of accessor *number* as columns.py has them, one for each of the
        numbers of a value."""
        found = self._columns.get(number)
        if found is None:
            accessor = self._accessors[number]
            if accessor.get("normalized"):
                numbers = array("f", chain.from_iterable(self(number)))
            else:
                numbers = self.stored(number)
                if numbers.typecode != "f":
                    numbers = array("f", numbers)
            found = self._columns[number] = columns.split(numbers, _COUNT[accessor["type"]])
        return found

    def single(self, number):
        """The values of accessor *number*, which holds one number each, as an array."""
        accessor = self._accessors[number]
        if accessor["type"] != "SCALAR" or accessor.get("normalized"):
            return array("I", map(int, chain.from_iterable(self(number))))
        return self.stored(number)

    def stored(self, number):
        """The numbers of all values of accessor *number*, one after another, as they
        are in the file."""
        accessor = self._accessors[number]
        letter, size = _COMPONENT[accessor["componentType"]]
        size *= _COUNT[accessor["type"]]
        found = array(letter)
        if accessor.get("bufferView") is None:
            found.frombytes(bytes(size * accessor["count"]))
            return found
        data, stride = self._data(number, size)
        if stride == size:
            found.frombytes(data)
        else:
            for at in range(0, stride * accessor["count"], stride):
                found.frombytes(data[at:at + size])
        return found

    def _data(self, number, size):
        """``(its bytes, how many there are from one value to the next)``; *size*: of
        a value."""
        accessor = self._accessors[number]
        view = self._views[accessor["bufferView"]]
        stride = view.get("byteStride") or size
        start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        count = accessor["count"]
        needed = start + (count - 1) * stride + size if count > 0 else start
        if start < 0 or needed > len(self._binary):
            raise ValueError(
                f"accessor {number} needs {needed} bytes; buffer has {len(self._binary)}")
        return self._binary[start:needed], stride

    def _values(self, number):
        accessor = self._accessors[number]
        letter, size = _COMPONENT[accessor["componentType"]]
        width, count = _COUNT[accessor["type"]], accessor["count"]
        if accessor.get("bufferView") is None:
            return [(0.0,) * width] * count
        data, stride = self._data(number, size * width)
        unpacker = struct.Struct("<" + letter * width)
        if stride == size * width:
            values = list(unpacker.iter_unpack(data))
        else:
            values = [unpacker.unpack_from(data, at * stride) for at in range(count)]
        if accessor.get("normalized") and letter in _NORM_MAX:
            # Few different numbers, many of them: each is divided once.
            scale = _NORM_MAX[letter]
            shares = {value: max(value / scale, -1.0)
                      for value in set(chain.from_iterable(values))}
            in_turn = map(shares.__getitem__, chain.from_iterable(values))
            values = list(zip(*[in_turn] * width))
        return values
