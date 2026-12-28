"""What hangs on a building while an effect moves it, worked out by rust/crowd (sway.rs) in one call
a picture; the rules are those of loose_things.Swinging, which does it without the library.
"""
from __future__ import annotations

import ctypes
import struct
import weakref
from functools import cache

import piece_rows
import rust_library
import tumbling

_LAMP, _HOST = struct.Struct("<4d"), struct.Struct("<12dI4x")
_SWUNG = struct.Struct("<10dI4x")


class _Moment(ctypes.Structure):
    _fields_ = [("hosts", ctypes.c_char_p), ("count", ctypes.c_size_t),
                ("seconds", ctypes.c_double)]


@cache
def _library():
    library = piece_rows.compiled()
    if library is not None:
        library.anno_crowd_sway.restype = ctypes.c_void_p
        library.anno_crowd_sway.argtypes = ctypes.c_char_p, ctypes.c_size_t
        library.anno_crowd_sway_free.argtypes = ctypes.c_void_p,
        library.anno_crowd_sway_free.restype = None
        library.anno_crowd_sway_step.argtypes = (*(ctypes.c_void_p,) * 3, ctypes.c_size_t)
    return library


def of(hanging, boxes, host_of):
    """The Swaying of all *hanging* (loose_things.find); *boxes*: the box of each, *host_of*(its
    number): the piece it is on. None without the library, or when nothing hangs."""
    return Swaying(hanging, boxes, host_of) if hanging and _library() is not None else None


class Swaying:
    def __init__(self, hanging, boxes, host_of):
        self._lamps = [(number, host_of(number), point) for number, point in hanging.items()]
        told = b"".join(_LAMP.pack(*point, max(1e-3, point[1] - boxes[number].low[1]))
                        for number, _host, point in self._lamps)
        self._sway = _library().anno_crowd_sway(told, len(self._lamps))
        self._found = ctypes.create_string_buffer(_SWUNG.size * len(self._lamps))
        weakref.finalize(self, _library().anno_crowd_sway_free, self._sway)

    def step(self, seconds, offsets, turns, wind_at):
        """Go on by *seconds*, 0: only ask; *offsets* and *turns* of the pieces, *wind_at*(x, z):
        the wind. ``{number: (how much further than its piece, tumbling.Spin, angle)}`` of those
        that do not hang still."""
        hosts = bytearray()
        for _number, host, point in self._lamps:
            wind = wind_at(point[0], point[2]) if seconds > 0.0 else (0.0, 0.0)
            spin, angle = turns.get(host) or _NONE
            hosts += _HOST.pack(*offsets[host], *spin.axis, angle, *spin.pivot, *wind,
                                spin is not _NONE[0])
        moment = _Moment(bytes(hosts), len(self._lamps), seconds)
        done = _library().anno_crowd_sway_step(
            self._sway, ctypes.addressof(moment), ctypes.addressof(self._found), len(self._lamps))
        if done != rust_library.DONE:
            raise RuntimeError(f"anno_crowd said {done}")
        return {number: ((x, y, z), tumbling.Spin((a, b, c), point, 1.0), angle)
                for (number, _host, point), (x, y, z, a, b, c, angle, *_pivot, swings)
                in zip(self._lamps, _SWUNG.iter_unpack(self._found)) if swings}


_NONE = tumbling.Spin((0.0, 1.0, 0.0), (0.0, 0.0, 0.0), 0.0), 0.0
