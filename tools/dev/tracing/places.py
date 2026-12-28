"""Which part of the main screen a test has, so that no two tests of any chat lie on each other.

    place = places.take(); app = ...; place.fit(app)      # and place.free() at the end

A test that is by itself has the whole screen. As soon as another one starts it goes to its own
quarter, and the other one takes a free quarter; a fifth waits. ``take(alone=True)`` is for
measuring speed: it waits until no other test is there, and all others wait until it is done.
Windows keeps the account in named locks, so a test that ends in any way gives its place back.
All of a Place belongs to the thread that took it.
"""
import ctypes
import time
from ctypes import wintypes

# The user on 2026-12-25: first all of the program moves to Rust, then it is tested. Only the user
# lifts this: then it is "".
PAUSED = "no tests of the Python program: the user wants it moved to Rust first"
COLUMNS, ROWS = 2, 2
WHOLE, WAITS = "AnnoTest.whole", "AnnoTest.waits"
GOT = 0x00, 0x80                # WaitForSingleObject: free, or its owner ended without a word
SYNCHRONIZE = 0x00100000
WORK_AREA = 0x0030              # SystemParametersInfo: the main screen without the taskbar
KEEPS = 0x0004 | 0x0010         # SetWindowPos: what lies over what, and no focus
NEW_FRAME = "<<NewFrame>>"      # the app gets one: what belongs to the old one dies with it
LOOKS = 0.2                     # seconds between two looks

_kernel, _user = ctypes.WinDLL("kernel32"), ctypes.WinDLL("user32")
for _name, _kinds in (("CreateMutexW", (ctypes.c_void_p, wintypes.BOOL, wintypes.LPCWSTR)),
                      ("CreateEventW", (ctypes.c_void_p, wintypes.BOOL, wintypes.BOOL,
                                        wintypes.LPCWSTR)),
                      ("OpenEventW", (wintypes.DWORD, wintypes.BOOL, wintypes.LPCWSTR))):
    getattr(_kernel, _name).argtypes = _kinds
    getattr(_kernel, _name).restype = wintypes.HANDLE
for _name in ("ReleaseMutex", "CloseHandle"):
    getattr(_kernel, _name).argtypes = (wintypes.HANDLE,)
_kernel.WaitForSingleObject.argtypes = wintypes.HANDLE, wintypes.DWORD
_user.SetWindowPos.argtypes = (wintypes.HWND, wintypes.HWND, *(ctypes.c_int,) * 4, wintypes.UINT)


class Lock:
    """One named lock of Windows, that one program at a time can have."""

    def __init__(self, name):
        self._handle, self.had = _kernel.CreateMutexW(None, False, name), False

    def take(self, seconds=0.0):
        if not self.had:
            self.had = _kernel.WaitForSingleObject(self._handle, round(1000 * seconds)) in GOT
        return self.had

    def free(self):
        if self.had:
            _kernel.ReleaseMutex(self._handle)
            self.had = False

    def close(self):
        self.free()
        _kernel.CloseHandle(self._handle)


def _somebody_waits():
    handle = _kernel.OpenEventW(SYNCHRONIZE, False, WAITS)
    if handle:
        _kernel.CloseHandle(handle)
    return bool(handle)


def quarter(number, area):
    """``(left, top, width, height)`` of that part of the *area* (left, top, right, bottom)."""
    left, top, right, bottom = area
    wide, high = (right - left) // COLUMNS, (bottom - top) // ROWS
    return left + number % COLUMNS * wide, top + number // COLUMNS * high, wide, high


def _work_area():
    found = wintypes.RECT()
    _user.SystemParametersInfoW(WORK_AREA, 0, ctypes.byref(found), 0)
    return found.left, found.top, found.right, found.bottom


class Place:
    def __init__(self, alone, whole, quarters):
        self.alone, self._whole, self._quarters = alone, whole, quarters
        self._looks = False
        self.number = next(n for n, one in enumerate(quarters) if one.had)

    @property
    def full(self):
        return self._whole.had

    def fit(self, app):
        """Put the window of the *app* there, and make room when another test wants to start."""
        app.attributes("-fullscreen", self.full)
        if not self.full:
            self._to_quarter(app)
        elif not self.alone and not self._looks:
            self._looks = True
            app.after(round(1000 * LOOKS), self._look, app)

    def _look(self, app):
        if not self.full:
            return
        if _somebody_waits():
            app.event_generate(NEW_FRAME)
            app.attributes("-fullscreen", False)
            self._to_quarter(app)
            self._whole.free()              # only now may the other one open its window
        else:
            app.after(round(1000 * LOOKS), self._look, app)

    def _to_quarter(self, app):
        app.update_idletasks()
        _user.SetWindowPos(int(app.wm_frame(), 16), None, *quarter(self.number, _work_area()),
                           KEEPS)
        app.update_idletasks()

    def free(self):
        for one in (*self._quarters, self._whole):
            one.close()


def take(alone=False, log=print):
    """The Place of a test that starts now; waits for it as long as it needs."""
    if PAUSED:
        raise SystemExit(PAUSED)
    whole, quarters = Lock(WHOLE), [Lock(f"AnnoTest.{n}") for n in range(COLUMNS * ROWS)]
    if not whole.take():
        log("waits for a place on the screen", flush=True)
        waits = _kernel.CreateEventW(None, True, False, WAITS)
        while not whole.take(LOOKS):
            pass
        _kernel.CloseHandle(waits)
    # Whoever has the whole is the only one that takes quarters, so these only get free.
    if alone:
        while not all([one.take() for one in quarters]):
            time.sleep(LOOKS)
        return Place(True, whole, quarters)
    while not any([one.take() for one in quarters]):
        time.sleep(LOOKS)
    others = not all(one.had for one in quarters)
    first = next(one for one in quarters if one.had)
    for one in quarters:
        if one is not first:
            one.free()
    if others:
        whole.free()
    return Place(False, whole, quarters)
