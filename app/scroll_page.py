"""A page that scrolls when it is higher than the window, and only then."""
from __future__ import annotations

import tkinter as tk
from tkinter import ttk

OWN_WHEEL = ("Text", "Listbox", "Treeview", "Canvas")
STEP = 40           # pixels of one wheel notch, times 2
ROOM = 8            # kept around the control that Tab moved to


class ScrollPage(ttk.Frame):
    """Put the content into *inside*."""

    def __init__(self, parent, style="TFrame"):
        super().__init__(parent, style=style)
        self.columnconfigure(0, weight=1)
        self.rowconfigure(0, weight=1)
        self._canvas = tk.Canvas(self, highlightthickness=0, borderwidth=0,
                                 yscrollincrement=1, width=1, height=1)
        self._canvas.grid(row=0, column=0, sticky="nsew")
        self._bar = ttk.Scrollbar(self, orient="vertical", command=self._canvas.yview)
        self._canvas.configure(yscrollcommand=self._bar.set)
        self._sheet = ttk.Frame(self._canvas, style=style)
        self._item = self._canvas.create_window((0, 0), window=self._sheet, anchor="nw")
        # Placed: packed, it would be cut to the sheet and never seen to grow.
        self.inside = ttk.Frame(self._sheet, style=style)
        self.inside.place(x=0, y=0, relwidth=1.0)
        self._waits = False
        self._canvas.bind("<Configure>", self._fit_soon)
        self.inside.bind("<Configure>", self._fit_soon)
        window = self.winfo_toplevel()
        window.bind("<MouseWheel>", self._wheel, add="+")
        window.bind("<FocusIn>", self._follow, add="+")

    def scrolls(self):
        return bool(self._bar.winfo_manager())

    def _fit_soon(self, _event=None):
        """After the layout that is going on: fitted in the middle of it, a page
        that was short the first time never came on screen (measured, Tk 9)."""
        if not self._waits:
            self._waits = True
            self.after_idle(self._fit)

    def _fit(self):
        self._waits = False
        width, height = self._canvas.winfo_width(), self._canvas.winfo_height()
        wanted = self.inside.winfo_reqheight()
        # As high as the window at least: no other colour shows below.
        self._canvas.itemconfigure(self._item, width=width, height=max(wanted, height))
        self._canvas.configure(scrollregion=(0, 0, width, max(wanted, height)))
        if wanted > height:
            self._bar.grid(row=0, column=1, sticky="ns")
        else:
            self._bar.grid_remove()
            self._canvas.yview_moveto(0)

    def _holds(self, widget):
        return str(widget).startswith(str(self.inside) + ".")

    def _wheel(self, event):
        if (self.scrolls() and self._holds(event.widget)
                and event.widget.winfo_class() not in OWN_WHEEL):
            self._canvas.yview_scroll(-2 * STEP if event.delta > 0 else 2 * STEP, "units")

    def _follow(self, event):
        """Tab never moves to a control out of sight."""
        if not self.scrolls() or not self._holds(event.widget):
            return
        top = event.widget.winfo_rooty() - self._canvas.winfo_rooty()
        below = top + event.widget.winfo_height() - self._canvas.winfo_height()
        if top < ROOM:
            self._canvas.yview_scroll(top - ROOM, "units")
        elif below > -ROOM:
            self._canvas.yview_scroll(below + ROOM, "units")
