"""Dark or light Windows title bar for a window of the app."""
from __future__ import annotations

import ctypes
import os


def set_dark(window, dark):
    """Colour the title bar of *window*; other systems keep their own."""
    if os.name != "nt":
        return
    hwnd = ctypes.windll.user32.GetParent(window.winfo_id()) or window.winfo_id()
    value = ctypes.c_int(1 if dark else 0)
    for attribute in (20, 19):          # DWMWA_USE_IMMERSIVE_DARK_MODE, and before 20H1
        ctypes.windll.dwmapi.DwmSetWindowAttribute(
            hwnd, attribute, ctypes.byref(value), ctypes.sizeof(value))
