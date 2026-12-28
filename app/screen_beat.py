"""Keeps Windows awake while something moves, so that every picture gets its turn in time.

Windows puts the pictures of all windows together itself, once for a refresh of the screen.
Where nothing new came for a refresh it dozes, and wakes up for the next picture now at once
and now a refresh later. A model that turns, drawn for every second refresh, is then seen for
one refresh, for three, for two: it seems to tear. So a window of a single pixel gets a new
picture for every refresh, from a thread of its own, and Windows stays in step. Measured
2026-12-25: docs/shared/fixes/performance.md.
"""
from __future__ import annotations

import ctypes
import functools
import sys
import threading
import time
import uuid
from ctypes import wintypes

AWAKE = 0.5                     # seconds from the last picture of a movement on
REST = 5.0                      # seconds after a failure: the driver may be back then
WS_CHILD, WS_VISIBLE, WS_DISABLED = 0x40000000, 0x10000000, 0x08000000

D3D_DRIVER_TYPE_HARDWARE, D3D11_SDK_VERSION = 1, 7
DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_USAGE_RENDER_TARGET_OUTPUT = 28, 0x20
DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_ALPHA_MODE_IGNORE = 4, 3
LEAVE_THE_KEYS = 7              # DXGI_MWA_...: no full screen by Alt+Enter, no printing
BUFFERS = 4                     # some pictures ahead: the thread may come late

DXGI_DEVICE = "54ec77fa-1377-44e6-8c32-88fd5f44c84c"
DXGI_FACTORY_2 = "50c83a1c-e072-4c48-87b0-3630fa36a6d0"
# Places in the tables of methods (d3d11.h, dxgi1_2.h).
QUERY_INTERFACE, RELEASE, PARENT, ADAPTER = 0, 2, 6, 7
PRESENT, ASSOCIATE, CREATE_CHAIN = 8, 8, 15

Pointer, Count = ctypes.c_void_p, wintypes.UINT


class _Chain(ctypes.Structure):         # DXGI_SWAP_CHAIN_DESC1
    _fields_ = [(name, Count) for name in (
        "width", "height", "format", "stereo", "samples", "quality", "usage", "buffers",
        "scaling", "effect", "alpha", "flags")]


class Beat:
    """The pixel of one window. A single thread serves all of them, the last one that moved."""

    def __init__(self, window):
        self._parent, self._pixel = window, None

    def goes(self):
        """Something moves in the window: keep Windows awake for a while. False as long as
        it is not yet, or where that cannot be done."""
        if sys.platform != "win32":
            return False
        if self._pixel is None:
            self._pixel = _pixel(self._parent)
        return bool(self._pixel) and _thread().keep(self._pixel)


def _pixel(parent):
    """A window of one pixel in the corner of *parent*; it goes with that."""
    make = ctypes.WinDLL("user32").CreateWindowExW
    make.restype = Pointer
    make.argtypes = [wintypes.DWORD, wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.DWORD,
                     *(ctypes.c_int,) * 4, *(Pointer,) * 4]
    return make(0, "STATIC", None, WS_CHILD | WS_VISIBLE | WS_DISABLED, 0, 0, 1, 1, parent,
                None, None, None)


@functools.cache
def _thread():
    return _Thread()


class _Thread:
    def __init__(self):
        self._news = threading.Condition()
        self._wanted, self._until = None, 0.0
        self._beats = None              # the window that gets its pictures now
        threading.Thread(target=self._run, name="Screen beat", daemon=True).start()

    def keep(self, window):
        with self._news:
            self._wanted, self._until = window, time.perf_counter() + AWAKE
            self._news.notify()
        return self._beats == window

    def _run(self):
        while True:
            with self._news:
                while time.perf_counter() >= self._until:
                    self._beats = None
                    self._news.wait()
            try:
                self._beat()
            except OSError:             # no Direct3D, or its driver was stopped
                self._beats = None
                _device.cache_clear()
                time.sleep(REST)

    def _beat(self):
        """A picture for every refresh, as long as the same window wants it."""
        window = self._wanted
        chain = _make_chain(window)
        try:
            show = _method(chain, PRESENT, Count, Count)
            while self._wanted == window and time.perf_counter() < self._until:
                _check(show(1, 0), "Present")       # waits when some are ahead
                self._beats = window
        finally:
            _release(chain)


@functools.cache
def _device():
    """Direct3D 11 for the thread: 0.1 to 0.2 seconds, once."""
    device = Pointer()
    _check(ctypes.WinDLL("d3d11").D3D11CreateDevice(
        None, D3D_DRIVER_TYPE_HARDWARE, None, 0, None, 0, D3D11_SDK_VERSION,
        ctypes.byref(device), None, None), "D3D11CreateDevice")
    return device


def _make_chain(window):
    want = _Chain(1, 1, DXGI_FORMAT_R8G8B8A8_UNORM, samples=1, buffers=BUFFERS,
                  usage=DXGI_USAGE_RENDER_TARGET_OUTPUT, alpha=DXGI_ALPHA_MODE_IGNORE,
                  effect=DXGI_SWAP_EFFECT_FLIP_DISCARD)
    known = _known_as(_device(), DXGI_DEVICE)
    adapter = _asked(known, ADAPTER, "GetAdapter")
    factory = _known_as(adapter, DXGI_FACTORY_2, PARENT)
    try:
        chain = _asked(factory, CREATE_CHAIN, "CreateSwapChainForHwnd", _device(), window,
                       ctypes.byref(want), None, None, types=(Pointer,) * 5)
        _method(factory, ASSOCIATE, Pointer, Count)(window, LEAVE_THE_KEYS)
        return chain
    finally:
        _release(factory, adapter, known)


def _method(this, index, *types, result=ctypes.c_long):
    """Method *index* of the COM object *this*."""
    table = ctypes.cast(this, ctypes.POINTER(ctypes.POINTER(Pointer)))[0]
    return functools.partial(ctypes.WINFUNCTYPE(result, Pointer, *types)(table[index]), this)


def _check(result, what):
    if result < 0:
        raise OSError(f"{what} failed: {result & 0xffffffff:08x}")


def _asked(this, index, what, *args, types=()):
    """The object that a method gives through its last parameter."""
    found = Pointer()
    _check(_method(this, index, *types, Pointer)(*args, ctypes.byref(found)), what)
    return found


def _known_as(this, name, index=QUERY_INTERFACE):
    return _asked(this, index, name, uuid.UUID(name).bytes_le, types=(ctypes.c_char_p,))


def _release(*objects):
    for one in objects:
        _method(one, RELEASE)()
