"""Sizes and weights of Tk's named fonts.

Tk reads ``("TkDefaultFont", 9, "bold")`` as a font *family* of that name, which
no computer has, and draws Arial. Ask for the family behind the name instead.
"""
from __future__ import annotations

import tkinter as tk
from tkinter import font as tkfont


def sized(name, size, *styles):
    """Font tuple with the family of the named font *name*."""
    try:
        return (tkfont.nametofont(name).actual("family"), size, *styles)
    except (tk.TclError, RuntimeError):      # no window yet
        return (name, size, *styles)


def use_console_font():
    """Consolas for fixed-width text: Tk's own choice is the thin Courier New."""
    try:
        if "Consolas" in tkfont.families():
            tkfont.nametofont("TkFixedFont").configure(family="Consolas")
    except (tk.TclError, RuntimeError):
        pass


def larger_text_wanted():
    """Whether Windows' "Make text bigger" is in use; until the user chooses in
    the app, its own larger text follows it."""
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Accessibility") as key:
            return int(winreg.QueryValueEx(key, "TextScaleFactor")[0]) > 100
    except (ImportError, OSError, ValueError):      # not set: normal size
        return False
