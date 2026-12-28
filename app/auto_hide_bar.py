"""Full screen: the player bar lies over the picture and goes away while the
mouse rests, as in a video player."""
from __future__ import annotations

import time
import tkinter as tk

import gl_surface

REST_SECONDS = 2.5
CHECK_MS = 150


def should_hide(rested, over_picture):
    """A mouse on the bar or in one of its menus keeps the bar."""
    return over_picture and rested >= REST_SECONDS


class AutoHideBar:
    def __init__(self, bar, divider, picture):
        self.bar, self.divider, self.picture = bar, divider, picture
        self._job = None
        self._pointer = None
        self._moved = 0.0

    @property
    def active(self):
        return self._job is not None

    def covers(self):
        """How high the lower edge of the picture is that belongs to the bar in full screen,
        also while the bar is away."""
        return self.bar.winfo_reqheight() if self.active else 0

    def start(self):
        if self.active:
            return
        self.bar.grid_remove()
        self.divider.grid_remove()
        self._show()
        self._pointer, self._moved = None, time.monotonic()
        self._check()

    def stop(self):
        if not self.active:
            return
        self.cancel()
        self.bar.place_forget()
        self.picture.configure(cursor="")
        self.divider.grid()
        self.bar.grid()

    def cancel(self):
        """Stop the timer only; for a view that is being destroyed."""
        if self._job is not None:
            try:
                self.bar.after_cancel(self._job)
            except tk.TclError:
                pass
            self._job = None

    def _show(self):
        self.bar.place(relx=0.0, rely=1.0, anchor="sw", relwidth=1.0)
        self.picture.configure(cursor="")

    def _check(self):
        try:
            pointer = self.bar.winfo_pointerxy()
            if pointer != self._pointer:
                self._pointer, self._moved = pointer, time.monotonic()
                if not self.bar.winfo_ismapped():
                    self._show()
            elif self.bar.winfo_ismapped() and should_hide(
                    time.monotonic() - self._moved, self._over_picture(pointer)):
                self.bar.place_forget()
                self.picture.configure(cursor="none")
            self._job = self.bar.after(CHECK_MS, self._check)
        except tk.TclError:
            self._job = None        # the view is gone

    def _over_picture(self, pointer):
        try:
            return gl_surface.shows(self.picture, self.picture.winfo_containing(*pointer))
        except KeyError:            # a menu, which Tkinter has no widget for
            return False
