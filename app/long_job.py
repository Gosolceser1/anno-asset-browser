"""While a job runs: Windows stays awake, and the taskbar button shows how far
it is, for whoever works in another window meanwhile."""
from __future__ import annotations

import ctypes
import os

ES_CONTINUOUS, ES_SYSTEM_REQUIRED = 0x80000000, 0x1
NO_PROGRESS, UNKNOWN, NORMAL, ERROR = 0, 1, 2, 4            # TBPFLAG
CLSID_TASKBAR = "{56FDF344-FD6D-11D0-958A-006097C9A090}"
IID_TASKBAR3 = "{EA1AFB91-9E28-4B86-90E9-9E9F8A5EEFAF}"
HR_INIT, SET_VALUE, SET_STATE = 3, 9, 10                    # places in ITaskbarList3's table


def keep_awake(on):
    """No sleep by itself until switched off again; the screen may go dark and
    the user can still send the computer to sleep. Call both from one thread."""
    if os.name != "nt":
        return False
    call = ctypes.WinDLL("kernel32").SetThreadExecutionState
    call.argtypes, call.restype = (ctypes.c_uint,), ctypes.c_uint
    return bool(call(ES_CONTINUOUS | (ES_SYSTEM_REQUIRED if on else 0)))


class TaskbarButton:
    """The progress in a window's taskbar button; nothing where there is none."""

    def __init__(self, window):
        self._window, self._list, self._hwnd = window, None, None

    def _call(self, place, *args, types=()):
        table = ctypes.cast(self._list, ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
        return ctypes.WINFUNCTYPE(ctypes.c_long, ctypes.c_void_p, *types)(table[place])(
            self._list, *args)

    def _ready(self):
        if self._list is not None:
            return bool(self._list)
        self._list = False
        if os.name != "nt":
            return False
        try:
            ole = ctypes.WinDLL("ole32")
            ole.CoInitialize(None)
            ids = [(ctypes.c_byte * 16)(), (ctypes.c_byte * 16)()]
            for text, raw in zip((CLSID_TASKBAR, IID_TASKBAR3), ids):
                ole.CLSIDFromString(ctypes.c_wchar_p(text), raw)
            made = ctypes.c_void_p()
            if ole.CoCreateInstance(ids[0], None, 1, ids[1], ctypes.byref(made)) or not made:
                return False
            self._list = made
            self._hwnd = int(self._window.wm_frame(), 16)
            if self._call(HR_INIT):
                self._list = False
        except (OSError, ValueError):
            self._list = False
        return bool(self._list)

    def state(self, flag):
        """True when Windows took it."""
        return self._ready() and self._call(
            SET_STATE, self._hwnd, flag, types=(ctypes.c_void_p, ctypes.c_int)) == 0

    def share(self, percent):
        return self._ready() and self._call(
            SET_VALUE, self._hwnd, int(percent * 10), 1000,
            types=(ctypes.c_void_p, ctypes.c_ulonglong, ctypes.c_ulonglong)) == 0
