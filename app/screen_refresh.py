"""The refreshes of the screen that a window stands on, and when a picture has to be there.

Windows puts all windows together itself, at the refreshes of the fastest screen, and takes
the picture that a window has at that moment. On that screen every picture has to come between
the same two refreshes. A slower screen shows, at each refresh of its own, what Windows had
put together last: there a picture has to come right after the refresh that shows the one
before. All that holds only while Windows is awake (screen_beat). Measured 2026-12-25 on
Windows 11 with 159.975 and 59.997 Hz: docs/shared/fixes/performance.md.
"""
from __future__ import annotations

import ctypes
import functools
import sys
import time
from ctypes import wintypes
from dataclasses import dataclass

TAKEN = 0.0012                  # seconds after a refresh the last picture has been taken surely
COPIED = 0.001                  # seconds the card needs at most to copy a picture into the window
PUT_TOGETHER = 0.0025           # seconds Windows needs for the picture of the whole screen
IN_GOOD_TIME = 0.0024, 0.004    # seconds before it is too late: Windows' own screen, another
SAME_RATE = 0.01                # screens that differ by less than this share go alike
RATES_HOLD = 1.0                # seconds: then Windows is asked for the screens' rates again
RECENT = 5.0                    # seconds: a refresh this long ago still tells when the next is
DRIFT = 1e-4                    # seconds a second: how much less exactly it does by then
ACTIVE_PATHS, SOURCE_NAME, NEAREST = 2, 1, 2


@dataclass(frozen=True)
class Refresh:
    """A screen that shows a new picture every *step* seconds, once at the moment *at*
    (time.perf_counter). The picture for a refresh may come from *opens* to *closes* seconds
    after it, and should come at *wants*; below 0 is before it."""
    step: float
    at: float
    opens: float
    wants: float
    closes: float

    def after(self, moment):
        """The first refresh that is not before *moment*."""
        return self.at - ((self.at - moment) // self.step) * self.step


def of(window):
    """The Refresh of the screen *window* (its handle) stands on; None if Windows does not say."""
    if sys.platform != "win32":
        return None
    try:
        return _of(window)
    except (OSError, AttributeError, ValueError):
        return None


def _of(window):
    calls = _calls()
    name, screens = calls.screen_of(window), calls.rates(int(time.perf_counter() / RATES_HOLD))
    if name not in screens:
        return None
    rate, high, lines = screens[name]
    # Windows' own figure (DwmGetCompositionTimingInfo) is half of that at times.
    step, whole = 1.0 / rate, 1.0 / max(screen[0] for screen in screens.values())
    at = calls.last_refresh(name, step, high, lines)
    if at is None:
        return None
    if step < whole * (1.0 + SAME_RATE):
        return Refresh(step, at, TAKEN - step, -COPIED - IN_GOOD_TIME[0], -COPIED)
    closes = max(TAKEN, step - whole - PUT_TOGETHER)
    return Refresh(step, at, TAKEN, max(TAKEN, closes - IN_GOOD_TIME[1]), closes)


@functools.cache
def _calls():
    return _Calls()


class _Structure(ctypes.Structure):
    _pack_ = 1


class _Ratio(_Structure):
    _fields_ = [("over", wintypes.UINT), ("under", wintypes.UINT)]


class _Monitor(_Structure):     # MONITORINFOEXW
    _fields_ = [("size", wintypes.DWORD), ("all", wintypes.RECT), ("work", wintypes.RECT),
                ("flags", wintypes.DWORD), ("name", wintypes.WCHAR * 32)]


class _Path(_Structure):        # DISPLAYCONFIG_PATH_INFO
    _fields_ = [("adapter", ctypes.c_ubyte * 8), ("source", wintypes.UINT),
                ("source_mode", wintypes.UINT), ("source_flags", wintypes.UINT),
                ("target_adapter", ctypes.c_ubyte * 8), ("target", wintypes.UINT),
                ("mode", wintypes.UINT), ("shape", wintypes.UINT * 3), ("rate", _Ratio),
                ("rest", wintypes.UINT * 4)]


class _Mode(_Structure):        # DISPLAYCONFIG_MODE_INFO of a target: its signal
    _fields_ = [("kind", wintypes.UINT), ("id", wintypes.UINT), ("adapter", ctypes.c_ubyte * 8),
                ("pixels", ctypes.c_uint64), ("lines_rate", _Ratio), ("rate", _Ratio),
                ("shown", wintypes.UINT * 2), ("total", wintypes.UINT * 2),
                ("rest", wintypes.UINT * 2)]


class _SourceName(_Structure):  # DISPLAYCONFIG_SOURCE_DEVICE_NAME
    _fields_ = [("asks", wintypes.UINT), ("size", wintypes.UINT),
                ("adapter", ctypes.c_ubyte * 8), ("source", wintypes.UINT),
                ("name", wintypes.WCHAR * 32)]


class _Opened(ctypes.Structure):    # D3DKMT_OPENADAPTERFROMHDC
    _fields_ = [("hdc", ctypes.c_void_p), ("adapter", wintypes.UINT),
                ("luid", wintypes.DWORD * 2), ("source", wintypes.UINT)]


class _Line(ctypes.Structure):      # D3DKMT_GETSCANLINE
    _fields_ = [("adapter", wintypes.UINT), ("source", wintypes.UINT),
                ("blank", ctypes.c_ubyte), ("line", wintypes.UINT)]


class _Calls:
    """What is asked of Windows."""

    def __init__(self):
        self._user, self._gdi = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32")
        self._user.MonitorFromWindow.restype = ctypes.c_void_p
        self._user.MonitorFromWindow.argtypes = [ctypes.c_void_p, wintypes.DWORD]
        self._user.GetMonitorInfoW.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
        self._gdi.CreateDCW.restype = ctypes.c_void_p
        self._gdi.CreateDCW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.LPCWSTR,
                                        ctypes.c_void_p]
        self._gdi.DeleteDC.argtypes = [ctypes.c_void_p]
        self._rates = (None, {})
        self._lines = {}        # by screen: what asks for its line, (its last refresh, its doubt)

    def screen_of(self, window):
        """The name of the screen most of *window* is on."""
        found = _Monitor()
        found.size = ctypes.sizeof(_Monitor)
        monitor = self._user.MonitorFromWindow(window, NEAREST)
        self._user.GetMonitorInfoW(monitor, ctypes.byref(found))
        return found.name

    def rates(self, when):
        """Per screen (refreshes a second, lines it shows, lines it counts), asked again
        when *when* is another."""
        if self._rates[0] != when:
            self._rates = when, self._ask_rates()
        return self._rates[1]

    def _ask_rates(self):
        paths, modes, found = wintypes.UINT(), wintypes.UINT(), {}
        self._user.GetDisplayConfigBufferSizes(ACTIVE_PATHS, ctypes.byref(paths),
                                               ctypes.byref(modes))
        path, mode = (_Path * paths.value)(), (_Mode * modes.value)()
        if self._user.QueryDisplayConfig(ACTIVE_PATHS, ctypes.byref(paths), path,
                                         ctypes.byref(modes), mode, None):
            return found
        for one in path[:paths.value]:
            name = _SourceName(SOURCE_NAME, ctypes.sizeof(_SourceName), one.adapter, one.source)
            if (self._user.DisplayConfigGetDeviceInfo(ctypes.byref(name)) == 0
                    and one.rate.under and one.mode < modes.value):
                signal, rate = mode[one.mode], one.rate.over / one.rate.under
                if rate > 1.0 and signal.total[1]:
                    found[name.name] = (rate, signal.shown[1], signal.total[1])
        return found

    def last_refresh(self, name, step, high, lines):
        """A refresh of the screen *name*, from the line it draws at this moment. When Windows
        took long to answer, an earlier answer tells it better."""
        line, known = self._lines.get(name) or (self._open(name), None)
        if line is None:
            return None
        started = time.perf_counter()
        failed = self._gdi.D3DKMTGetScanLine(ctypes.byref(line))
        ended = time.perf_counter()
        if failed:
            self._lines.pop(name, None)     # another screen now: opened again next time
            return None
        if known is not None and ended - known[0] > RECENT:
            known = None
        doubt = (ended - started) / 2.0
        # Between two pictures the lines are not counted on.
        if not line.blank and (known is None or doubt < known[1] + DRIFT * (ended - known[0])):
            known = started + doubt - (line.line - high) * step / lines, doubt
        self._lines[name] = line, known
        return known and known[0]

    def _open(self, name):
        hdc = self._gdi.CreateDCW(name, None, None, None)
        if not hdc:
            return None
        opened = _Opened(hdc=hdc)
        failed = self._gdi.D3DKMTOpenAdapterFromHdc(ctypes.byref(opened))
        self._gdi.DeleteDC(hdc)
        return None if failed else _Line(opened.adapter, opened.source)
