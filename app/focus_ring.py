"""A frame around the control that has the keyboard.

Shown only when a key moved there, as in Windows' own apps: a mouse user
never sees it, and Tab never leaves you guessing where you are.
"""
from __future__ import annotations

import tkinter as tk

THICK = 2
GAP = 1             # between the control and the ring
WATCH_MS = 120      # a control may move, scroll or go while it has the keyboard
RINGED = {"TButton", "TMenubutton", "TCheckbutton", "TRadiobutton", "TCombobox",
          "TSpinbox", "TEntry", "TScale", "Listbox", "Treeview"}


def sides(x, y, width, height):
    """The four bars (x, y, width, height) around a control placed there."""
    left, top = x - GAP - THICK, y - GAP - THICK
    wide, high = width + 2 * (GAP + THICK), height + 2 * (GAP + THICK)
    return ((left, top, wide, THICK), (left, top + high - THICK, wide, THICK),
            (left, top, THICK, high), (left + wide - THICK, top, THICK, high))


class FocusRing:
    """*color()* gives the ring's colour in the theme on show."""

    def __init__(self, app, color):
        self._app, self._color = app, color
        self.by_key = False
        self._bars, self._widget, self._place, self._job = (), None, None, None
        for sequence in ("<<NextWindow>>", "<<PrevWindow>>"):
            app.bind_all(sequence, self._key, add="+")
        app.bind_all("<ButtonPress>", self._mouse, add="+")
        app.bind_all("<FocusIn>", self._moved, add="+")

    def _key(self, _event):
        self.by_key = True

    def _mouse(self, _event):
        self.by_key = False
        self.hide()

    def _moved(self, event):
        widget = event.widget
        if widget in self._bars or isinstance(widget, str):
            return
        self.hide()
        if self.by_key and (widget.winfo_class() in RINGED or getattr(widget, "ringed", False)):
            self._widget = widget
            self._follow()

    def _follow(self):
        self._job = None
        widget = self._widget
        try:
            if widget is None or not widget.winfo_viewable() \
                    or self._app.focus_get() is not widget:
                self.hide()
                return
            top = widget.winfo_toplevel()
            place = (widget.winfo_rootx() - top.winfo_rootx(),
                     widget.winfo_rooty() - top.winfo_rooty(),
                     widget.winfo_width(), widget.winfo_height())
            if place != self._place:
                self._place = place
                if not self._bars:
                    self._bars = tuple(tk.Frame(top, bg=self._color(), bd=0, takefocus=0)
                                       for _side in range(4))
                for bar, (x, y, width, height) in zip(self._bars, sides(*place)):
                    bar.place(x=x, y=y, width=width, height=height)
                    bar.lift()
        except (tk.TclError, KeyError):     # gone, or a combobox's own list
            self.hide()
            return
        self._job = self._app.after(WATCH_MS, self._follow)

    def hide(self):
        if self._job is not None:
            self._app.after_cancel(self._job)
        for bar in self._bars:
            try:
                bar.destroy()
            except tk.TclError:
                pass                        # went with its window
        self._bars, self._widget, self._place, self._job = (), None, None, None
