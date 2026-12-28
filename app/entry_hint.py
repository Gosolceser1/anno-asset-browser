"""A grey hint inside an empty entry, such as what can be searched for."""
from __future__ import annotations

from tkinter import ttk


class EntryHint:
    def __init__(self, entry, variable, text):
        self.entry, self.variable = entry, variable
        self.label = ttk.Label(entry, text=text, style="EntryHint.TLabel", cursor="xterm")
        self.label.bind("<Button-1>", lambda _event: entry.focus_set())
        variable.trace_add("write", self.refresh)
        self.refresh()

    def refresh(self, *_args):
        if self.variable.get():
            self.label.place_forget()
        else:
            self.label.place(x=7, rely=0.5, anchor="w")
