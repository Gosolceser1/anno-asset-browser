"""A line of text as a small picture, drawn by Windows in a Tk font.

The names in the exploded view belong into the 3D picture: as windows of their
own they came to the screen a moment after it and wobbled against their lines.
"""
from __future__ import annotations

import ctypes as c
from ctypes import wintypes as w

PAD_X, PAD_Y = 4, 1             # around the text, in pixels
_OPAQUE_RECTANGLE = 0x0002      # ETO_OPAQUE
_NORMAL, _BOLD = 400, 700
_ANY_CHARSET = 1                # DEFAULT_CHARSET: other scripts come from other fonts


class Tag:
    """*text* in *ink* on *paper* (#rrggbb): its size and its pixels."""

    def __init__(self, text, font, ink, paper):
        self.text = text
        self.width = font.measure(text) + 2 * PAD_X
        self.height = font.metrics("linespace") + 2 * PAD_Y
        self._look = font, ink, paper
        self._pixels = None

    @property
    def size(self):
        return self.width, self.height

    @property
    def pixels(self):
        """Four bytes a pixel (blue, green, red, unused), the top row first."""
        if self._pixels is None:
            self._pixels = _drawn(self.text, self.size, *self._look)
        return self._pixels


class _BitmapHeader(c.Structure):
    _fields_ = [("size", w.DWORD), ("width", w.LONG), ("height", w.LONG), ("planes", w.WORD),
                ("bits", w.WORD), ("compression", w.DWORD), ("image", w.DWORD),
                ("across", w.LONG), ("down", w.LONG), ("used", w.DWORD), ("important", w.DWORD)]


def _library():
    gdi = c.WinDLL("gdi32")
    for name, result, *takes in (
            ("CreateCompatibleDC", w.HDC, w.HDC),
            ("CreateDIBSection", w.HBITMAP, w.HDC, c.c_void_p, w.UINT, c.c_void_p, w.HANDLE,
             w.DWORD),
            ("CreateFontW", w.HFONT, *(c.c_int,) * 5, *(w.DWORD,) * 8, w.LPCWSTR),
            ("SelectObject", w.HGDIOBJ, w.HDC, w.HGDIOBJ),
            ("SetTextColor", w.COLORREF, w.HDC, w.COLORREF),
            ("SetBkColor", w.COLORREF, w.HDC, w.COLORREF),
            ("ExtTextOutW", w.BOOL, w.HDC, c.c_int, c.c_int, w.UINT, c.POINTER(w.RECT),
             w.LPCWSTR, w.UINT, c.c_void_p),
            ("GdiFlush", w.BOOL),
            ("DeleteObject", w.BOOL, w.HGDIOBJ), ("DeleteDC", w.BOOL, w.HDC)):
        function = getattr(gdi, name)
        function.restype, function.argtypes = result, takes
    return gdi


def _drawn(text, size, font, ink, paper):
    gdi = _library()
    width, height = size
    header = _BitmapHeader(size=c.sizeof(_BitmapHeader), width=width, height=-height,
                           planes=1, bits=32)
    bits = c.c_void_p()
    context = gdi.CreateCompatibleDC(None)
    picture = gdi.CreateDIBSection(context, c.byref(header), 0, c.byref(bits), None, 0)
    look = font.actual()
    letters = gdi.CreateFontW(
        font.metrics("linespace"), 0, 0, 0, _BOLD if look["weight"] == "bold" else _NORMAL,
        look["slant"] == "italic", bool(look["underline"]), bool(look["overstrike"]),
        _ANY_CHARSET, 0, 0, 0, 0, look["family"])
    before = [gdi.SelectObject(context, thing) for thing in (picture, letters)]
    try:
        gdi.SetTextColor(context, _colour(ink))
        gdi.SetBkColor(context, _colour(paper))
        gdi.ExtTextOutW(context, PAD_X, PAD_Y, _OPAQUE_RECTANGLE,
                        c.byref(w.RECT(0, 0, width, height)), text,
                        len(text.encode("utf-16-le")) // 2, None)
        gdi.GdiFlush()
        return c.string_at(bits, width * height * 4)
    finally:
        for thing in before:
            gdi.SelectObject(context, thing)
        for thing in (picture, letters):
            gdi.DeleteObject(thing)
        gdi.DeleteDC(context)


def _colour(name):
    """#rrggbb as 0x00bbggrr."""
    return int.from_bytes(bytes.fromhex(name.lstrip("#")), "little")
