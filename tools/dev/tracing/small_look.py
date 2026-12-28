"""Small copies of the finished pictures, without a wait for the graphics card.

The card makes a copy smaller by itself and lays it aside; Python fetches it some pictures
later, when it has long been there. To read the whole picture at once held up a 4K test by
about 70 ms each time, and the test then looked rougher than the viewer is.
"""
from __future__ import annotations

import collections
import ctypes

from PIL import Image

SIZE = 960, 540
LATER = 4               # pictures after which a copy is fetched: more than the card is behind
_READ, _DRAW, _NOW_READ, _NOW_DRAW = 0x8CA8, 0x8CA9, 0x8CAA, 0x8CA6   # framebuffers
_COLOUR, _TEXTURE, _LINEAR, _RGBA8 = 0x8CE0, 0x0DE1, 0x2601, 0x8058
_RGBA, _BYTE, _PACK, _STREAM_READ = 0x1908, 0x1401, 0x88EB, 0x88E1
_FRONT, _SCISSOR, _TEXTURE_NOW, _COLOUR_BIT = 0x0404, 0x0C11, 0x8069, 0x4000


class SmallLooks:
    """Of the viewer's *renderer*. ``ask`` after a picture, ``fetch`` after each one."""

    def __init__(self, renderer):
        self.renderer, self.gl = renderer, renderer.gl
        self._sizes = [(2 * SIZE[0], 2 * SIZE[1]), SIZE]        # by halves, so nothing is missed
        self._targets, self._asked = [], collections.deque()    # (pictures to wait, buffer, what)
        self._free = []

    def _number(self, make):
        value = ctypes.c_uint()
        make(1, ctypes.byref(value))
        return value.value

    def _bound(self, name):
        value = ctypes.c_int()
        self.gl.glGetIntegerv(name, ctypes.byref(value))
        return value.value

    def _make(self):
        gl, texture = self.gl, self._bound(_TEXTURE_NOW)
        for width, height in self._sizes:
            number, target = self._number(gl.glGenTextures), self._number(gl.glGenFramebuffers)
            gl.glBindTexture(_TEXTURE, number)
            gl.glTexImage2D(_TEXTURE, 0, _RGBA8, width, height, 0, _RGBA, _BYTE, None)
            gl.glBindFramebuffer(_DRAW, target)
            gl.glFramebufferTexture2D(_DRAW, _COLOUR, _TEXTURE, number, 0)
            self._targets.append(target)
        gl.glBindTexture(_TEXTURE, texture)

    def ask(self, what):
        """Have the picture on the screen copied; *what* comes back with it."""
        gl = self.gl
        gl.make_current()
        was = self._bound(_NOW_READ), self._bound(_NOW_DRAW)
        cut = gl.glIsEnabled(_SCISSOR) if hasattr(gl, "glIsEnabled") else False
        if not self._targets:
            self._make()
        gl.glDisable(_SCISSOR)
        gl.glBindFramebuffer(_READ, 0)
        gl.glReadBuffer(_FRONT)
        size = gl.client_size()
        for target, smaller in zip(self._targets, self._sizes):
            gl.glBindFramebuffer(_DRAW, target)
            gl.glBlitFramebuffer(0, 0, *size, 0, 0, *smaller, _COLOUR_BIT, _LINEAR)
            gl.glBindFramebuffer(_READ, target)
            size = smaller
        buffer = self._free.pop() if self._free else self._number(gl.glGenBuffers)
        length = 4 * SIZE[0] * SIZE[1]
        gl.glBindBuffer(_PACK, buffer)
        gl.glBufferData(_PACK, length, None, _STREAM_READ)
        gl.glReadPixels(0, 0, *SIZE, _RGBA, _BYTE, None)
        gl.glBindBuffer(_PACK, 0)
        gl.glBindFramebuffer(_READ, was[0])
        gl.glBindFramebuffer(_DRAW, was[1])
        if cut:
            gl.glEnable(_SCISSOR)
        self._asked.append([LATER, buffer, what])

    def fetch(self):
        """``(what, picture)`` of the oldest copy that is there, or None."""
        for one in self._asked:
            one[0] -= 1
        if not self._asked or self._asked[0][0] > 0:
            return None
        _wait, buffer, what = self._asked.popleft()
        data = (ctypes.c_ubyte * (4 * SIZE[0] * SIZE[1]))()
        gl = self.gl
        gl.make_current()
        gl.glBindBuffer(_PACK, buffer)
        gl.glGetBufferSubData(_PACK, 0, ctypes.sizeof(data), data)
        gl.glBindBuffer(_PACK, 0)
        self._free.append(buffer)
        return what, data


def picture(data):
    return Image.frombuffer("RGBA", SIZE, data, "raw", "RGBA", 0, -1).convert("RGB")
