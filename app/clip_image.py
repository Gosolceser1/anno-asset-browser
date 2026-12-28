"""Put a picture on the Windows clipboard, for pasting into other programs."""
from __future__ import annotations

import ctypes
import io
import os

CF_DIB = 8
GMEM_MOVEABLE = 2


def formats(image):
    """[(format, bytes)]: "PNG" keeps the transparency for programs that know
    it; the plain bitmap, on white, is for all others."""
    from PIL import Image
    png = io.BytesIO()
    image.save(png, "PNG")
    flat = image.convert("RGB")
    if "A" in image.getbands():
        flat = Image.new("RGB", image.size, "white")
        flat.paste(image, mask=image.getchannel("A"))
    bitmap = io.BytesIO()
    flat.save(bitmap, "BMP")
    return [("PNG", png.getvalue()), (CF_DIB, bitmap.getvalue()[14:])]   # without its file header


def copy(image, window):
    """True when *image* is on the clipboard. *window*: the owner's handle."""
    if os.name != "nt":
        return False
    parts = formats(image)
    user, kernel = ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32")
    handle = ctypes.c_void_p
    kernel.GlobalAlloc.restype = kernel.GlobalLock.restype = handle
    kernel.GlobalAlloc.argtypes = (ctypes.c_uint, ctypes.c_size_t)
    kernel.GlobalLock.argtypes = kernel.GlobalUnlock.argtypes = kernel.GlobalFree.argtypes = (handle,)
    user.OpenClipboard.argtypes = (handle,)
    user.SetClipboardData.argtypes = (ctypes.c_uint, handle)
    user.SetClipboardData.restype = handle
    if not user.OpenClipboard(window):
        return False                    # another program holds it just now
    try:
        user.EmptyClipboard()
        done = False
        for kind, data in parts:
            number = kind if isinstance(kind, int) else user.RegisterClipboardFormatW(kind)
            memory = kernel.GlobalAlloc(GMEM_MOVEABLE, len(data))
            if not memory:
                continue
            ctypes.memmove(kernel.GlobalLock(memory), data, len(data))
            kernel.GlobalUnlock(memory)
            if user.SetClipboardData(number, memory):
                done = True             # Windows owns the memory now
            else:
                kernel.GlobalFree(memory)
        return done
    finally:
        user.CloseClipboard()
