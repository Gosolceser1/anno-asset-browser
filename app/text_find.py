"""The search bar under a text on show."""
from __future__ import annotations

import bisect
import tkinter as tk
from tkinter import ttk

from entry_hint import EntryHint

MARKED = 2000           # found places that are coloured; stepping knows them all
WAIT_MS = 200


def places(text, wanted):
    """Offsets of *wanted* in *text*, upper and lower case alike."""
    low, wanted = text.lower(), wanted.lower()
    if len(low) != len(text):           # a letter whose small form is longer
        low = text
    found, at = [], low.find(wanted) if wanted else -1
    while at >= 0:
        found.append(at)
        at = low.find(wanted, at + len(wanted))
    return found


class FindBar(ttk.Frame):
    def __init__(self, parent, widget, text, colors, partial=False):
        """*partial*: *text* is only the beginning of a longer file."""
        super().__init__(parent, style="MenuBar.TFrame", padding=(8, 4))
        self._widget, self._text, self._partial = widget, text, partial
        self._lines = [0]
        at = text.find("\n")
        while at >= 0:
            self._lines.append(at + 1)
            at = text.find("\n", at + 1)
        self._found, self._at, self._job = [], 0, None
        self.query = tk.StringVar(self)
        self.entry = ttk.Entry(self, textvariable=self.query, width=28)
        self.entry.pack(side="left")
        EntryHint(self.entry, self.query, "Find in this text (Ctrl+F)")
        for sign, by in (("‹", -1), ("›", 1)):
            ttk.Button(self, text=sign, width=3, style="Compact.TButton",
                       command=lambda b=by: self.step(b)).pack(side="left", padx=(4, 0))
        self.count = ttk.Label(self, style="MenuBarSoft.TLabel")
        self.count.pack(side="left", padx=10)
        lines = len(self._lines)
        ttk.Label(self, text=(f"First {lines:,} lines" if partial else
                              f"{lines:,} line" + ("s" if lines != 1 else "")),
                  style="MenuBarSoft.TLabel").pack(side="right")
        self.query.trace_add("write", self._typed)
        self.entry.bind("<Return>", lambda _event: self.step(1))
        self.entry.bind("<Shift-Return>", lambda _event: self.step(-1))
        self.entry.bind("<Escape>", self._clear)
        self.apply_theme(colors)

    def apply_theme(self, colors):
        self._widget.tag_configure("found", background=colors["hover"])
        self._widget.tag_configure("found-now", background=colors["accent"],
                                   foreground=colors["accent_fg"])
        self._widget.tag_raise("found-now")

    def focus(self):
        self.entry.focus_set()
        self.entry.select_range(0, "end")

    def _clear(self, _event=None):
        self.query.set("")
        self._widget.focus_set()
        return "break"

    def _typed(self, *_args):
        if self._job is not None:
            self.after_cancel(self._job)
        self._job = self.after(WAIT_MS, self._search)

    def _index(self, offset):
        line = bisect.bisect_right(self._lines, offset) - 1
        return f"{line + 1}.{offset - self._lines[line]}"

    def _search(self):
        if self._job is not None:
            self.after_cancel(self._job)
        self._job = None
        self._widget.tag_remove("found", "1.0", "end")
        query = self.query.get()
        self._length = len(query)
        self._found, self._at = places(self._text, query), 0
        spans = []
        for offset in self._found[:MARKED]:
            spans += [self._index(offset), self._index(offset + self._length)]
        if spans:
            self._widget.tag_add("found", *spans)
        self._show()

    def step(self, by):
        if self._job is not None:           # Enter right after typing
            self._search()
        elif self._found:
            self._at = (self._at + by) % len(self._found)
            self._show()
        return "break"

    def _show(self):
        self._widget.tag_remove("found-now", "1.0", "end")
        if not self._found:
            missing = "Not in the part shown" if self._partial else "Not found"
            self.count.configure(text=missing if self.query.get() else "")
            return
        offset = self._found[self._at]
        first = self._index(offset)
        self._widget.tag_add("found-now", first, self._index(offset + self._length))
        self._widget.see(first)
        self.count.configure(text=f"{self._at + 1:,} of {len(self._found):,}")
