"""A line of the card whose text is amounts of goods, drawn as the game does: the
picture of each good with its amount."""
from __future__ import annotations

import tkinter as tk
from tkinter import font as fonts
from tkinter import ttk
from typing import NamedTuple

import asset_facts
import late_picture
from tooltip import ToolTip

APART = "9p"            # between two goods; in points, as the letters are
NAMED = 2               # so many goods have room for their names too


class GoodsLine(NamedTuple):
    """*text* begins with *goods* in words; what follows them stands behind them."""
    label: str
    text: str
    goods: tuple        # ((amount, name, icon file), ...)


def of(facts):
    """The lines of *facts* (asset_facts.Facts), those of goods as GoodsLines."""
    goods = dict(facts.goods)
    return tuple(GoodsLine(line[0], line[1], goods[line[0]]) if line[0] in goods else line
                 for line in facts.lines)


class GoodsRow(tk.Frame):
    """The goods of one GoodsLine, in as many rows as *wide* pixels need.
    *ask*(icon file, done, absent, size) gives the pictures, None: there are none;
    *copy*(text) is what a click does."""

    def __init__(self, parent, line, ask, copy, wide, colors, **look):
        super().__init__(parent, background=parent.cget("background"))
        self._ask, self._copy, self._wide, self._colors = ask, copy, wide, colors
        self._text, self._look = line.text, look
        self._font = fonts.Font(root=self, font=look["font"])
        self._size, self._apart = self._font.metrics("linespace"), self.winfo_pixels(APART)
        self._row, self._taken = None, 0
        for amount, name, icon in line.goods:
            self._add(f"{amount} {name}" if len(line.goods) <= NAMED else amount,
                      f"{amount} {name}", icon)
        behind = line.text[len(asset_facts.in_words(line.goods)):].strip()
        if behind:
            self._label(behind, self._font.measure(behind))

    def _add(self, text, whole, icon):
        if self._ask is None or not icon:
            self._label(whole, self._font.measure(whole))
            return
        label = self._label(f" {text}", self._size + self._font.measure(f" {text}"),
                            compound="left")
        late_picture.fill(label, icon, self._size, self._ask, text=whole)
        if text != whole:
            ToolTip(label, whole, self._colors)

    def _label(self, text, wide, **options):
        if self._row is None or self._taken + wide > self._wide:
            self._row, self._taken = tk.Frame(self, background=self.cget("background")), 0
            self._row.pack(anchor="w")
        label = ttk.Label(self._row, text=text, cursor="hand2", **self._look, **options)
        label.pack(side="left", padx=(0, self._apart))
        label.bind("<Button-1>", lambda _event: self._copy(self._text))
        self._taken += wide + self._apart
        return label
