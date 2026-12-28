"""The bar under the 3D view: one row while there is room, else two.

In one row the position bar takes the space the rest leaves. When that gets too
short to aim at, play, position and time have a row of their own, as in video
players, and the pickers and menus stand below it.
"""
from __future__ import annotations

import tkinter.font as tkfont

LINE_ROOM = 220     # pixels the position bar needs to stay in the one row
GAP = 10
PICKER_LETTERS = 14     # the animation picker, when even its own row is full


def rows_for(width, play, time, pickers, tools, line):
    """1 or 2: rows for a bar *width* pixels wide, from the widths of its parts;
    *line*: what the position bar needs, 0 without one."""
    return 1 if play + time + pickers + tools + line + 3 * GAP <= width else 2


class BarRows:
    """Lays out *bar*. ``put`` gives it its parts as they are made."""

    def __init__(self, bar):
        self.bar = bar
        self.parts = {}
        self.rows = 0
        self._job = None
        self._picker = None         # (combobox, its full width in letters, pixels a letter)
        bar.columnconfigure(1, weight=1)
        bar.bind("<Configure>", self._soon, add="+")
        bar.bind("<Destroy>", self._stop, add="+")

    def put(self, name, widget):
        """*name*: play, line, time, pickers or tools."""
        self.parts[name] = widget
        widget.bind("<Configure>", self._soon, add="+")
        self.rows = 0
        self.arrange()

    def narrows(self, box):
        """*box* may get narrower when the pickers do not fit."""
        letter = tkfont.nametofont("TkTextFont").measure("0")   # ttk's unit of width
        self._picker = box, int(box.cget("width")), max(1, letter)

    def _soon(self, _event=None):
        if self._job is None:
            self._job = self.bar.after_idle(self.arrange)

    def _stop(self, event):
        if event.widget is self.bar and self._job is not None:
            self.bar.after_cancel(self._job)
            self._job = None

    def _width(self, name):
        part = self.parts.get(name)
        return part.winfo_reqwidth() if part is not None else 0

    def _pickers_whole(self):
        """The pickers' width with the animation picker at its full width."""
        if self._picker is None:
            return self._width("pickers")
        box, full, letter = self._picker
        return self._width("pickers") + (full - int(box.cget("width"))) * letter

    def _room(self):
        """Pixels between the edges of the bar, before it is shown any number."""
        left = self.bar.tk.splitlist(self.bar.cget("padding") or 0)
        return self.bar.winfo_width() - 2 * int(str(left[0]))

    def arrange(self):
        self._job = None
        shown = self.bar.winfo_width() > 1
        line = LINE_ROOM if "line" in self.parts else 0
        rows = (rows_for(self._room(), self._width("play"), self._width("time"),
                         self._pickers_whole(), self._width("tools"), line) if shown else 1)
        if rows != self.rows:
            self.rows = rows
            self._place(two=rows == 2)
        if shown:
            self._fit_picker(two=rows == 2)

    def _place(self, two):
        # Below, both lie over the whole row, one at each end: what they need
        # does not push the row above apart.
        below = dict(row=1, column=0, columnspan=5)
        spots = {
            "play": dict(row=0, column=0),
            "line": dict(row=0, column=1, sticky="ew", padx=(8, 0)),
            "time": dict(row=0, column=2, sticky="e", padx=(GAP, 0)),
            "pickers": dict(row=0, column=3, columnspan=1, padx=(GAP, 8)),
            "tools": dict(row=0, column=4, columnspan=1)}
        if two:
            spots["pickers"], spots["tools"] = dict(below, padx=0), below
        for name, part in self.parts.items():
            part.grid(**{"sticky": "w" if name == "pickers" else "e", **spots[name]})

    def _fit_picker(self, two):
        """The animation picker gives way before a menu is cut off."""
        if self._picker is None:
            return
        box, full, letter = self._picker
        letters = full
        if two:
            over = self._pickers_whole() + self._width("tools") + GAP - self._room()
            letters = max(min(full, PICKER_LETTERS), full - max(0, -(-over // letter)))
        if letters != int(box.cget("width")):
            box.configure(width=letters)
