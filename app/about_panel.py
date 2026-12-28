"""The panel at the right of the 3D view: what the game says about the object,
and the buildings its goods come from and go to, each one a click away."""
from __future__ import annotations

import tkinter as tk
import tkinter.font
from tkinter import ttk

from scroll_page import ScrollPage
from ui_fonts import sized

WIDTH = 270             # px at 100 % screen scale
LEAST_VIEW = 520        # px at 100 % that stay for the picture; else it is not opened
SIDES, GAP = 30, 10     # px at 100 %: left and right of it all; after the labels
FEW = 6                 # buildings listed before "Show n more"
READING = "Reading the game's data…"
NOTHING = "The game's data says nothing about this object."


class AboutPanel(ttk.Frame):
    """*ask(path, done)* gives done(asset_facts.Facts or None); *go(path, name)*
    opens another object, *has(path)* tells whether there is one; *copy(text)*
    copies it."""

    def __init__(self, parent, colors, ask, go, has, copy):
        super().__init__(parent, style="Panel.TFrame")
        self._scale = self.winfo_fpixels("1i") / 96
        self.colors, self._ask, self._go, self._has, self._copy = colors, ask, go, has, copy
        self.path = ""
        self._shown = None              # the path whose facts it holds or waits for
        self.columnconfigure(1, weight=1)
        self.rowconfigure(0, weight=1)
        self._edge = tk.Frame(self, width=1, background=colors["border"])
        self._edge.grid(row=0, column=0, sticky="ns")
        self._page = ScrollPage(self, style="Panel.TFrame")
        self._page.grid(row=0, column=1, sticky="nsew")
        self._page.columnconfigure(0, minsize=self.width())
        self._body = None
        self._wrap = 0                  # px for a text beside its label
        self._said = None, ""           # what _fill showed last

    def apply_theme(self, colors):
        self.colors = colors
        self._edge.configure(background=colors["border"])
        self._fill(*self._said)

    def width(self):
        return round(WIDTH * self._scale)

    def fits(self, room):
        """Whether *room* pixels hold it and a picture."""
        return room >= self.width() + LEAST_VIEW * self._scale

    def follow(self, path):
        """It is about the CFG *path* now; read when it is on show."""
        self.path = path
        if self.winfo_manager() and path != self._shown:
            self._shown = path
            self._fill(None, READING)
            if path:
                self._ask(path, lambda facts, _people=None: self._told(path, facts))

    def _told(self, path, facts):
        if self.winfo_exists() and path == self._shown:     # not of the one before
            self._fill(facts, "" if facts is not None else NOTHING)

    def _fill(self, facts, note):
        self._said = facts, note
        if self._body is not None:
            self._body.destroy()
        self._body = body = ttk.Frame(self._page.inside, style="Panel.TFrame", padding=(12, 10))
        body.pack(fill="both", expand=True)
        if note:
            self._text(body, note, "PanelSoft.TLabel").pack(anchor="w")
        if facts is None:
            return
        if facts.name:
            self._text(body, facts.name, "Panel.TLabel",
                       font=sized("TkDefaultFont", 11, "bold")).pack(anchor="w")
        if facts.description:
            self._text(body, facts.description, "PanelSoft.TLabel").pack(anchor="w", pady=(4, 0))
        table = ttk.Frame(body, style="Panel.TFrame")
        table.pack(anchor="w", fill="x", pady=(8, 0))
        labels = [label for label, *_rest in (*facts.lines, *facts.links, *facts.entry)]
        measure = tkinter.font.nametofont("TkDefaultFont").measure
        aside = max(map(measure, labels), default=0) + round(GAP * self._scale)
        table.columnconfigure(0, minsize=aside)
        self._wrap = self.width() - round(SIDES * self._scale) - aside

        def cell(label, first=False):
            """The place beside *label* in a new row."""
            row, above = table.grid_size()[1], 10 if first else 3
            self._text(table, label, "PanelSoft.TLabel").grid(
                row=row, column=0, sticky="nw", pady=(above, 0))
            place = ttk.Frame(table, style="Panel.TFrame")
            place.grid(row=row, column=1, sticky="nw", pady=(above, 0))
            return place

        for label, text in facts.lines:
            self._text(cell(label), text, "Panel.TLabel", wraplength=self._wrap).pack(anchor="w")
        for label, links in facts.links:
            self._links(cell(label, first=label == facts.links[0][0]), links)
        for number, (label, text, *more) in enumerate(facts.entry):
            self._pressed(cell(label, first=not number), text,
                          lambda said=more[0] if more else text: self._copy(said),
                          self.colors["fg"])

    def _text(self, parent, text, style, **options):
        options.setdefault("wraplength", self.width() - round(SIDES * self._scale))
        return ttk.Label(parent, text=text, style=style, justify="left", **options)

    def _links(self, holder, links):
        def add(some):
            for link in some:
                if self._has(link.path):
                    self._pressed(holder, link.name, lambda link=link: self._go(
                        link.path, link.name), self.colors["fg"], link=True)
                else:
                    self._text(holder, link.name, "Panel.TLabel",
                               wraplength=self._wrap).pack(anchor="w")

        def rest():
            more.destroy()
            add(links[FEW:])

        many = len(links) > FEW + 1         # "Show 1 more" takes the room of that one
        add(links[:FEW] if many else links)
        if many:
            more = self._pressed(holder, f"Show {len(links) - FEW} more", rest,
                                 self.colors["soft"], link=True)

    def _pressed(self, parent, text, action, color, link=False):
        """A text that does *action* on a click, Return or the space bar. A *link*
        leads somewhere and is always underlined, else only under the pointer."""
        label = self._text(parent, text, "Panel.TLabel", foreground=color, cursor="hand2",
                           takefocus=True, wraplength=self._wrap)
        under = sized("TkDefaultFont", tkinter.font.nametofont("TkDefaultFont").actual("size"),
                      "underline")
        plain = under if link else "TkDefaultFont"
        label.configure(font=plain)
        for sequence in ("<Enter>", "<FocusIn>"):
            label.bind(sequence, lambda _event: label.configure(font=under))
        for sequence in ("<Leave>", "<FocusOut>"):
            label.bind(sequence, lambda _event: label.configure(font=plain))
        for sequence in ("<Button-1>", "<Return>", "<space>"):
            label.bind(sequence, lambda _event: (action(), "break")[-1])
        label.pack(anchor="w")
        return label
