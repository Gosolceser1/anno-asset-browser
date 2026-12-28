"""The graphics driver's own messages (OpenGL debug output, KHR_debug): faults, and what it finds
slow, such as a shader that it builds again while drawing.

They are fetched after a picture, not called back: a call from the driver in the middle of
another could wait for Python for ever.
"""
from __future__ import annotations

import ctypes

GL_DEBUG_OUTPUT, GL_DEBUG_OUTPUT_SYNCHRONOUS, GL_DONT_CARE = 0x92E0, 0x8242, 0x1100
KINDS = {0x824C: "error", 0x824D: "deprecated", 0x824E: "undefined", 0x824F: "portability",
         0x8250: "slow", 0x8251: "other"}
LEVELS = {0x9146: "high", 0x9147: "medium", 0x9148: "low"}       # 0x826B: only a remark
AT_ONCE, LONG = 32, 16384


class DriverLog:
    """Of the OpenGL context in use now. ``works``: whether the driver has such a log."""

    def __init__(self, gl):
        library = ctypes.WinDLL("opengl32")
        find = library.wglGetProcAddress
        find.restype, find.argtypes = ctypes.c_void_p, (ctypes.c_char_p,)
        gl.make_current()
        fetch, control = (find(name) for name in (b"glGetDebugMessageLog",
                                                  b"glDebugMessageControl"))
        self.works = bool(fetch and control)
        self.said = {}          # (kind, level, words) -> how often
        if not self.works:
            return
        whole = ctypes.POINTER(ctypes.c_uint)
        self._fetch = ctypes.WINFUNCTYPE(
            ctypes.c_uint, ctypes.c_uint, ctypes.c_int, whole, whole, whole, whole,
            ctypes.POINTER(ctypes.c_int), ctypes.c_char_p)(fetch)
        choose = ctypes.WINFUNCTYPE(None, *(ctypes.c_uint,) * 3, ctypes.c_int, whole,
                                    ctypes.c_ubyte)(control)
        library.glEnable(GL_DEBUG_OUTPUT)
        library.glEnable(GL_DEBUG_OUTPUT_SYNCHRONOUS)
        choose(GL_DONT_CARE, GL_DONT_CARE, GL_DONT_CARE, 0, None, 1)
        choose(GL_DONT_CARE, GL_DONT_CARE, 0x826B, 0, None, 0)
        self._numbers = [(ctypes.c_uint * AT_ONCE)() for _ in range(4)]
        self._lengths, self._words = (ctypes.c_int * AT_ONCE)(), ctypes.create_string_buffer(LONG)

    def take(self):
        """``[(kind, level, words)]`` since the last time that were not said before."""
        fresh = []
        while self.works:
            count = self._fetch(AT_ONCE, LONG, *self._numbers, self._lengths, self._words)
            at = 0
            for number in range(count):
                long = self._lengths[number]
                words = self._words.raw[at:at + long].rstrip(b"\0").decode("utf-8", "replace")
                at += long
                one = (KINDS.get(self._numbers[1][number], "?"),
                       LEVELS.get(self._numbers[3][number], "?"), words.strip())
                if one not in self.said:
                    fresh.append(one)
                self.said[one] = self.said.get(one, 0) + 1
            if count < AT_ONCE:
                break
        return fresh
