"""How long the graphics card was at work for this program: Windows' own count, as in the Task
Manager. The time from a picture's first draw to its last says less: the card may stand idle
in between because Python has not asked for more yet."""
from __future__ import annotations

import ctypes
import os
import re
import sys
from ctypes import wintypes

PATH = r"\GPU Engine(pid_{}_*)\Utilization Percentage"
AS_NUMBER, MORE = 0x200, 0x800007D2     # PDH_FMT_DOUBLE, PDH_MORE_DATA
ENGINE = re.compile(r"engtype_(\w+)")


class _Value(ctypes.Structure):         # PDH_FMT_COUNTERVALUE
    _fields_ = [("status", wintypes.DWORD), ("number", ctypes.c_double)]


class _Item(ctypes.Structure):          # PDH_FMT_COUNTERVALUE_ITEM_W
    _fields_ = [("name", wintypes.LPWSTR), ("value", _Value)]


class CardLoad:
    """From its making or the last shares() on."""

    def __init__(self):
        self._query = None
        if sys.platform != "win32":
            return
        try:
            self._calls = ctypes.WinDLL("pdh")
        except OSError:
            return
        query, self._counter = ctypes.c_void_p(), ctypes.c_void_p()
        if self._calls.PdhOpenQueryW(None, 0, ctypes.byref(query)):
            return
        if self._calls.PdhAddEnglishCounterW(query, PATH.format(os.getpid()), 0,
                                             ctypes.byref(self._counter)):
            self._calls.PdhCloseQuery(query)
            return
        self._query = query
        self._calls.PdhCollectQueryData(query)

    def shares(self):
        """{kind of engine: share of the time, 0 to 1, that it worked for us}, "3D" is the
        drawing; None where Windows does not say."""
        if self._query is None:
            return None
        self._calls.PdhCollectQueryData(self._query)
        size, count = wintypes.DWORD(), wintypes.DWORD()
        ask = self._calls.PdhGetFormattedCounterArrayW
        told = ask(self._counter, AS_NUMBER, ctypes.byref(size), ctypes.byref(count), None)
        if told & 0xFFFFFFFF != MORE:
            return None
        room = ctypes.create_string_buffer(size.value)
        if ask(self._counter, AS_NUMBER, ctypes.byref(size), ctypes.byref(count), room):
            return None
        found = {}
        for one in ctypes.cast(room, ctypes.POINTER(_Item))[:count.value]:
            kind = ENGINE.search(one.name or "")
            if kind and not one.value.status:
                found[kind[1]] = max(found.get(kind[1], 0.0), one.value.number / 100.0)
        return found

    def close(self):
        if self._query is not None:
            self._calls.PdhCloseQuery(self._query)
            self._query = None
