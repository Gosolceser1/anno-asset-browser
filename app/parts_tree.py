"""The parts tree beside an exploded model: building, floors, pieces and small things.

A click on a row chooses that in the picture and a click in the picture finds its row;
a double click opens it alone, the eye hides it. What the rows are is part_rows.py.
"""
from __future__ import annotations

import tkinter as tk
from tkinter import font as tkfont
from tkinter import ttk

import tree_style
from one_line_label import fit_middle
from part_rows import PartRows

WIDE = 270              # pixels, the column of the names
EYE_ON, EYE_OFF = "●", "○"
TITLE = "Parts tree"
TIP = ("Lists the building, its floors, pieces and small things. Click a row to find it in "
       "the picture, double-click to open it alone.")
WAITS = "Finding the parts…"
FILLER = "filler"       # the end of the name of a row that is not read yet


class PartsTree(ttk.Frame):
    """The list of one MeshViewer. *tool*: its ExplodedTool."""

    def __init__(self, viewer, tool):
        super().__init__(viewer, padding=(6, 5))
        self.viewer, self._tool = viewer, tool
        self.rows = None                # part_rows.PartRows of what is listed
        self._listed = None             # what it was listed for
        self._keys, self._items = {}, {}        # row -> key and back
        self._names = {}                # row -> its whole name
        self._eyes = self._chosen = None        # what the eyes and the choice stand for
        self._syncing = False
        self._build()
        self.apply_theme(viewer.colors)

    def _build(self):
        self.columnconfigure(0, weight=1)
        self.rowconfigure(0, weight=1)
        self.tree = tree = ttk.Treeview(self, columns=("eye", "tris"), show="tree headings",
                                        selectmode="browse", style=tree_style.STYLE)
        measure = self._bold().measure
        tree.heading("#0", text=TITLE, anchor="w")
        tree.heading("tris", text="Triangles", anchor="e")
        tree.column("#0", width=WIDE, stretch=True)
        tree.column("eye", width=26, anchor="center", stretch=False)
        tree.column("tris", width=max(measure("Triangles"), measure("888,888")) + 20,
                    anchor="e", stretch=False)
        scroll = ttk.Scrollbar(self, orient="vertical", command=tree.yview)
        tree.configure(yscrollcommand=scroll.set)
        tree.grid(row=0, column=0, sticky="nsew")
        scroll.grid(row=0, column=1, sticky="ns")
        tree.bind("<<TreeviewOpen>>", lambda _event: self._fill(tree.focus()))
        tree.bind("<<TreeviewSelect>>", self._selected)
        tree.bind("<ButtonRelease-1>", self._released)
        tree.bind("<Double-Button-1>", self._twice)
        tree.bind("<Triple-Button-1>", lambda _event: "break")  # it would go back out
        tree.bind("<Return>", self._open_focused)
        tree.bind("<space>", self._eye_of_focused)
        tree.bind("<Motion>", self._moved)
        tree.bind("<Leave>", lambda _event: self._tool.hover.point(None))
        tree.bind("<Configure>", lambda _event: self.after_idle(self._fit))
        for key in ("Escape", "KeyPress-h", "Alt-KeyPress-h", "KeyPress-slash", "KeyPress-e",
                    "KeyPress-f", "KeyPress-t"):
            tree.bind(f"<{key}>", self._viewer_key)

    def apply_theme(self, colors):
        tree_style.paint(self, colors)
        self.tree.tag_configure("hidden", foreground=colors.get("dis_fg", "#77808c"))
        self.tree.tag_configure("alone", font=self._bold())

    def _bold(self):
        font = tkfont.Font(font="TkDefaultFont")
        font.configure(weight="bold")
        self._kept_font = font          # Tk forgets a font that Python lets go
        return font

    # -- what it lists ---------------------------------------------------
    def sync(self):
        """Follow the picture; asked after every frame, so it only looks for changes."""
        explosion = self.viewer.explosion
        now = explosion, explosion and explosion.way.group, self._tool.labels.changes
        if self._listed is None or any(a is not b for a, b in zip(now[:2], self._listed)) or (
                now[2] != self._listed[2]):
            self._list(now)
        if explosion is None:
            return
        eyes = explosion.gone, (explosion.part, explosion.unit, explosion.piece,
                                explosion.shown_things)
        if eyes != self._eyes:
            self._eyes = eyes
            for item in self._keys:
                self._paint_row(item)
        chosen = self._tool.chosen_key(self.rows)
        if chosen != self._chosen:
            self._chosen = chosen
            self._choose(chosen)

    def _list(self, now):
        opened = ([key for item, key in self._keys.items() if self.tree.item(item, "open")]
                  if self._listed is not None and self._listed[1] is now[1] else None)
        self._listed, self._eyes, self._chosen = now, None, None
        self.tree.delete(*self.tree.get_children())
        self._keys, self._items, self._names = {}, {}, {}
        explosion = now[0]
        if explosion is None:
            self.rows = None
            self.tree.insert("", "end", text=WAITS)
            return
        self.rows = PartRows(explosion, self._tool.labels, self.viewer.model.triangles)
        roots = self.rows.roots()
        self._insert("", roots)
        if opened is None:              # at first the floors of the building show
            opened = [roots[0].key]
        for key in opened:              # outer ones were listed, so they come first
            if key in self._items:
                self._fill(self._items[key])
                self.tree.item(self._items[key], open=True)
        self._fit()

    def _insert(self, parent, rows):
        for row in rows:
            item = self.tree.insert(parent, "end", text=row.text,
                                    values=(EYE_ON, f"{row.triangles:,}"))
            self._keys[item], self._items[row.key] = row.key, item
            self._names[item] = row.text
            if row.opens:
                self.tree.insert(item, "end", iid=item + FILLER)
            self._paint_row(item)

    def _fill(self, item):
        """The rows in *item*, listed when it is opened for the first time."""
        if self.tree.exists(item + FILLER):
            self.tree.delete(item + FILLER)
            self._insert(item, self.rows.inside(self._keys[item]))
            self._fit(item)

    def _fit(self, item=""):
        """Cut names that are too long in their middle, in *item* and below."""
        if not self.winfo_exists():
            return
        measure = tkfont.nametofont("TkDefaultFont").measure
        step = self.winfo_pixels(str(ttk.Style(self).lookup("Treeview", "indent") or 20))
        width, depth, above = self.tree.column("#0", "width"), 1, item
        while above:
            above, depth = self.tree.parent(above), depth + 1

        def fit(item, depth):
            for child in self.tree.get_children(item):
                if child in self._names:
                    self.tree.item(child, text=fit_middle(
                        self._names[child], width - step * depth - 8, measure))
                    fit(child, depth + 1)
        fit(item, depth)

    def _paint_row(self, item):
        explosion, key = self.viewer.explosion, self._keys[item]
        hidden = explosion.is_hidden(self.rows.pieces(key)) or (
            key[3] is not None and explosion.split.piece_with(key[3]) in explosion.gone)
        alone = explosion.part is not None and key == (
            explosion.part, explosion.unit, explosion.piece,
            next(iter(explosion.shown_things), None))
        self.tree.set(item, "eye", EYE_OFF if hidden else EYE_ON)
        self.tree.item(item, tags=("hidden",) * hidden + ("alone",) * alone)

    def _choose(self, key):
        """Show the row of *key*, opening what it is in."""
        self._syncing = True
        try:
            if key is None:
                self.tree.selection_set(())
                return
            for outer in self.rows.chain(key)[:-1]:
                if outer in self._items:
                    self._fill(self._items[outer])
            item = self._items.get(key)
            if item is not None:
                self.tree.see(item)
                self.tree.selection_set(item)
                self.tree.focus(item)
        finally:
            self.after_idle(self._synced)       # Tk tells of the selection later

    def _synced(self):
        self._syncing = False

    # -- what the user does -------------------------------------------------
    def _selected(self, _event=None):
        key = self._keys.get(next(iter(self.tree.selection()), None))
        if self._syncing or key is None or key == self._chosen:
            return
        self._chosen = key
        self._tool.choose_row(self.rows, key)

    def _released(self, event):
        if self.tree.identify_column(event.x) == "#1" and self.tree.identify_row(event.y):
            self._switch_eye(self.tree.identify_row(event.y))

    def _twice(self, event):
        """A double click opens it alone; on the little arrow or an eye it does not."""
        item = self.tree.identify_row(event.y)
        if item in self._keys and self.tree.identify_column(event.x) == "#0" and (
                "indicator" not in self.tree.identify_element(event.x, event.y)):
            self._tool.open_row(self._keys[item])
            return "break"
        return None

    def _open_focused(self, _event=None):
        key = self._keys.get(self.tree.focus())
        if key is not None:
            self._tool.open_row(key)
        return "break"

    def _eye_of_focused(self, _event=None):
        self._switch_eye(self.tree.focus())
        return "break"

    def _switch_eye(self, item):
        if item in self._keys:
            self._tool.show_row(self.rows, self._keys[item],
                                self.tree.set(item, "eye") == EYE_OFF)

    def _moved(self, event):
        self._tool.hover.point(self._keys.get(self.tree.identify_row(event.y)))

    def _viewer_key(self, event):
        self.viewer._key(event)
        return "break"
