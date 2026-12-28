"""The app's icon: a small house, drawn here so that no picture file is needed."""
from __future__ import annotations

import os
import tkinter as tk

SIZES = (256, 64, 48, 32, 16)
APP_ID = "AnnoAssetBrowser.App"
BACK, WALL, SHADE, ROOF, ROOF_SHADE, DOOR = (
    "#2f6198", "#f1e6d2", "#d3c2a4", "#c8553d", "#9e3f2d", "#3a2f28")


def draw(size=256):
    """The icon as a PIL image of *size* pixels."""
    from PIL import Image, ImageDraw
    image = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    pen.rounded_rectangle((4, 4, 252, 252), 46, fill=BACK)
    pen.polygon(((52, 128), (92, 72), (132, 128), (132, 204), (52, 204)), fill=WALL)
    pen.polygon(((132, 128), (206, 128), (206, 204), (132, 204)), fill=SHADE)
    pen.polygon(((92, 60), (172, 60), (220, 134), (140, 134)), fill=ROOF)
    pen.line(((40, 138), (92, 64), (142, 136)), fill=ROOF_SHADE, width=15, joint="curve")
    pen.rectangle((78, 154, 106, 204), fill=DOOR)
    pen.rectangle((154, 154, 184, 180), fill=DOOR)
    return image if size == 256 else image.resize((size, size), Image.Resampling.LANCZOS)


def use(window):
    """Give *window* and every later window the icon."""
    try:
        from PIL import ImageTk
        window._icon_images = [ImageTk.PhotoImage(draw(size), master=window) for size in SIZES]
        window.iconphoto(True, *window._icon_images)
    except (ImportError, tk.TclError):      # the app works without it
        pass


def own_taskbar_button():
    """Windows would otherwise show the app under Python's icon."""
    if os.name == "nt":
        import ctypes
        try:
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(APP_ID)
        except OSError:
            pass


def call_attention(window):
    """Flash the taskbar button until the window is used: a long job ended."""
    if os.name != "nt":
        return
    import ctypes
    from ctypes import wintypes

    class FlashInfo(ctypes.Structure):
        _fields_ = [("cbSize", wintypes.UINT), ("hwnd", wintypes.HWND),
                    ("dwFlags", wintypes.DWORD), ("uCount", wintypes.UINT),
                    ("dwTimeout", wintypes.DWORD)]

    hwnd = ctypes.windll.user32.GetParent(window.winfo_id()) or window.winfo_id()
    tray_until_used = 2 | 12            # FLASHW_TRAY | FLASHW_TIMERNOFG
    info = FlashInfo(ctypes.sizeof(FlashInfo), hwnd, tray_until_used, 0, 0)
    ctypes.windll.user32.FlashWindowEx(ctypes.byref(info))
