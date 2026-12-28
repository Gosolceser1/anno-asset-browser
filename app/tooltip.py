"""The small hint shared by the app's bars and the 3D viewer.

It comes when the pointer rests on a control or Tab moves to it, stays while the
pointer is on either, and goes with Esc, a click or a key (WCAG 2.2, 1.4.13).
"""
from __future__ import annotations

import time
import tkinter as tk

from focus_ring import RINGED
from popup_menu import screen_room
from ui_fonts import sized

PANEL = "#161d26"
FG = "#d7dee8"
BORDER = "#373e48"
REST_MS = 500           # passing over a bar shows nothing
NEXT_WITHIN_S = 0.6     # after one hint its neighbour's comes at once
LEAVE_MS = 150          # time to move onto the hint


class _State:
    showing = None      # the hint on screen, one at a time
    gone_at = float("-inf")


def dismiss():
    """Esc: put the hint on screen away. False when there is none."""
    tip = _State.showing
    if tip is None or tip.tip is None:
        return False
    tip.hide()
    _State.gone_at = float("-inf")
    return True


class ToolTip:
    _job = None

    def __init__(self, widget, text, colors):
        self.widget = widget
        self.text = text            # or a function that gives it when it is shown
        self.colors = colors
        self.tip = None
        widget.bind("<Enter>", self._rest, add="+")
        widget.bind("<Leave>", self._left, add="+")
        # Where a widget does something on a click itself, Tk runs only what is bound to
        # that very button.
        for gone in ("<ButtonPress>", "<Button-1>", "<Destroy>"):
            widget.bind(gone, self.hide, add="+")
        # Tk makes a Tab stop of any widget with such bindings, labels too.
        if widget.winfo_class() in RINGED or getattr(widget, "ringed", False):
            widget.bind("<FocusIn>", self._focused, add="+")
            widget.bind("<FocusOut>", self.hide, add="+")
            widget.bind("<KeyPress>", self._typed, add="+")

    def _later(self, wait, action):
        self._cancel()
        self._job = self.widget.after(wait, action)

    def _cancel(self):
        if self._job is not None:
            try:
                self.widget.after_cancel(self._job)
            except tk.TclError:
                pass
            self._job = None

    def _rest(self, _event=None):
        if self.tip is None:
            warm = (_State.showing is not None
                    or time.monotonic() - _State.gone_at < NEXT_WITHIN_S)
            self._later(1 if warm else REST_MS, self.show)

    def _focused(self, _event=None):
        """Only where Tab went: a click needs no hint."""
        ring = getattr(self.widget.nametowidget("."), "_focus_ring", None)
        if ring is not None and ring.by_key:
            self._rest()

    def _typed(self, event):
        if event.keysym != "Escape":    # the app's: it only puts the hint away
            self.hide()

    def _left(self, _event=None):
        if self.tip is None:
            self._cancel()
        else:
            self._later(LEAVE_MS, self._leave)

    def _leave(self):
        self._job = None
        if self.tip is None:
            return
        try:
            under = str(self.widget.winfo_containing(*self.widget.winfo_pointerxy()))
        except (tk.TclError, KeyError):
            under = ""
        if under == str(self.widget) or under.startswith(str(self.tip)):
            self._later(LEAVE_MS, self._leave)
        else:
            self.hide()

    def show(self, _event=None):
        self._cancel()
        text = self.text() if callable(self.text) else self.text
        if self.tip or not text:
            return
        try:
            if not self.widget.winfo_viewable():
                return
            left, top = self.widget.winfo_rootx(), self.widget.winfo_rooty()
            below = top + self.widget.winfo_height()
        except tk.TclError:
            return
        if _State.showing is not None:
            _State.showing.hide()
        self.tip = tk.Toplevel(self.widget)
        _State.showing = self
        self.tip.wm_overrideredirect(True)
        try:
            self.tip.attributes("-topmost", True)
        except tk.TclError:
            pass
        label = tk.Label(
            self.tip, text=text, justify="left", padx=9, pady=6,
            background=self.colors.get("panel", PANEL),
            foreground=self.colors.get("fg", FG),
            highlightbackground=self.colors.get("border", BORDER),
            highlightthickness=1, relief="flat", wraplength=340,
            font=sized("TkDefaultFont", 9))
        label.pack()
        self.tip.update_idletasks()
        self.tip.wm_geometry("+{}+{}".format(*beside(
            left, top, below, self.tip.winfo_reqwidth(), self.tip.winfo_reqheight(),
            screen_room(self.widget, left, top))))

    def hide(self, _event=None):
        self._cancel()
        if self.tip is not None:
            try:
                self.tip.destroy()
            except tk.TclError:
                pass
            self.tip = None
            _State.gone_at = time.monotonic()
        if _State.showing is self:
            _State.showing = None


def beside(left, top, below, width, height, room):
    """Where the hint goes: under the control, above it when there is no space,
    on the control's own screen (*room*: left, top, right, bottom)."""
    x = max(room[0] + 8, min(left + 18, room[2] - width - 12))
    y = below + 6
    if y + height + 12 > room[3]:
        y = max(room[1] + 8, top - height - 6)
    return x, y
