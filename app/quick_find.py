"""Ctrl+K: one box that finds any object of the game and any command of the menu."""
from __future__ import annotations

import tkinter as tk
from tkinter import ttk
from typing import Callable, NamedTuple

import near_names
from asset_icons import SIZE as ICON_SIZE
from ui_fonts import sized

SHOWN = 10
GUESS_MS = 250      # rest after typing before similar names are looked for


class Entry(NamedTuple):
    name: str
    where: str                  # its section, or the menu it is in
    run: Callable[[], object]
    key: str = ""               # its keyboard shortcut
    path: str = ""              # the object's CFG, for its icon


def menu_entries(menu, where="Menu", dim=""):
    """Every usable command below *menu*, its submenus included; a switch says
    whether it is on. *dim*: the text colour of entries that do nothing now."""
    refresh = str(menu.cget("postcommand"))
    if refresh:
        menu.tk.call(refresh)
    found = []
    last = menu.index("end")
    for index in range(0 if last is None else last + 1):
        kind = menu.type(index)
        if kind in ("separator", "tearoff"):
            continue
        label = menu.entrycget(index, "label")
        if kind == "cascade":
            found += menu_entries(menu.nametowidget(menu.entrycget(index, "menu")), label, dim)
            continue
        if (str(menu.entrycget(index, "state")) == "disabled"
                or (kind == "command" and not str(menu.entrycget(index, "command")))
                or (dim and str(menu.entrycget(index, "foreground")) == dim)):
            continue
        place = where
        if kind == "checkbutton":
            on = (str(menu.getvar(str(menu.entrycget(index, "variable"))))
                  == str(menu.entrycget(index, "onvalue")))
            place += " · on" if on else " · off"
        found.append(Entry(label, place, lambda i=index: menu.invoke(i),
                           str(menu.entrycget(index, "accelerator"))))
    return found


def find(query, entries, limit=SHOWN):
    """Entries with every word of *query*; names that begin with it come first."""
    query = " ".join(query.lower().split())
    words = query.split()
    hits = []
    for order, entry in enumerate(entries):
        name = entry.name.lower()
        if all(word in name or word in entry.where.lower() for word in words):
            rank = (not name.startswith(query), query not in name, len(name) if query else 0)
            hits.append((rank, order, entry))
    return [entry for _rank, _order, entry in sorted(hits, key=lambda hit: hit[:2])[:limit]]


class QuickFind(tk.Toplevel):
    """The box over the app. Enter or a click runs a row; Esc or a click elsewhere closes."""

    def __init__(self, parent, colors, entries, first=(), icon=None,
                 asks="Type an object or a command", does="opens"):
        """*first*: what is offered before anything is typed.
        *icon*(path, done): calls done(picture) if the object has one.
        *asks*, *does*: what to type, and what Enter does with it."""
        super().__init__(parent)
        self.withdraw()
        self.overrideredirect(True)
        self.configure(bg=colors["border"], padx=1, pady=1)
        self._entries, self._first, self._hits = entries, list(first), []
        self._icon = icon
        self._guess_job = None
        body = tk.Frame(self, bg=colors["panel"], padx=10, pady=10)
        body.pack(fill="both", expand=True)
        self.query = tk.StringVar(self)
        self.box = tk.Entry(
            body, textvariable=self.query, bg=colors["log_bg"], fg=colors["fg"],
            insertbackground=colors["fg"], relief="flat", highlightthickness=1,
            highlightbackground=colors["border"], highlightcolor=colors["accent"],
            font=sized("TkDefaultFont", 12))
        self.box.pack(fill="x", ipady=5)
        style = ttk.Style(self)
        style.configure("Find.Treeview", background=colors["panel"], borderwidth=0,
                        fieldbackground=colors["panel"], foreground=colors["fg"],
                        rowheight=ICON_SIZE + 4, font="TkDefaultFont")
        style.map("Find.Treeview", background=[("selected", colors["accent"])],
                  foreground=[("selected", colors["accent_fg"])])
        style.layout("Find.Treeview", [("Treeview.treearea", {"sticky": "nswe"})])
        self.rows = ttk.Treeview(body, style="Find.Treeview", show="tree", height=SHOWN,
                                 columns=("where", "key"), selectmode="browse")
        self.rows.column("#0", width=330)
        self.rows.column("where", width=210)
        self.rows.column("key", width=70, anchor="e")
        self.rows.pack(fill="both", expand=True, pady=(8, 6))
        self._blank = tk.PhotoImage(master=self, width=ICON_SIZE, height=ICON_SIZE)
        tk.Label(body, text=f"{asks} · ↑ ↓ choose · Enter {does} · Esc closes",
                 bg=colors["panel"], fg=colors["soft"], anchor="w").pack(fill="x")
        self.query.trace_add("write", self._refresh)
        for key, step in (("<Down>", 1), ("<Up>", -1)):
            self.box.bind(key, lambda _event, by=step: self._move(by))
        self.box.bind("<Return>", lambda _event: self._run())
        self.box.bind("<Escape>", lambda _event: self._close())
        self.box.bind("<FocusOut>", lambda _event: self.after(1, self._close_if_left))
        self.rows.bind("<ButtonRelease-1>", lambda event: self._row_at(event.y) is None or self._run())
        self.rows.bind("<Motion>", lambda event: self._choose(self._row_at(event.y)))
        self._refresh()
        self.update_idletasks()
        x = parent.winfo_rootx() + (parent.winfo_width() - self.winfo_reqwidth()) // 2
        self.geometry(f"+{x}+{parent.winfo_rooty() + 90}")
        self.deiconify()
        self.lift()
        self.box.focus_force()

    def _refresh(self, *_args):
        query = self.query.get().strip()
        self._hits = find(query, self._entries) if query else self._first[:SHOWN]
        self._cancel_guess()
        self._show_hits()
        if query and not self._hits:
            self.rows.insert("", "end", iid="none", text=" Nothing found", image=self._blank)
            self._guess_job = self.after(GUESS_MS, self._guess, query)

    def _cancel_guess(self):
        if self._guess_job is not None:
            self.after_cancel(self._guess_job)
            self._guess_job = None

    def _guess(self, query):
        """Nothing has these words: offer the names spelled nearly like them."""
        self._guess_job = None
        by_name = {}
        for entry in self._entries:
            by_name.setdefault(entry.name, entry)
        self._hits = [by_name[name] for name in near_names.near(query, by_name)]
        if self._hits:
            self._show_hits("Did you mean this?")

    def _show_hits(self, note=""):
        self.rows.delete(*self.rows.get_children())
        for index, entry in enumerate(self._hits):
            self.rows.insert("", "end", iid=str(index), text=f" {entry.name}",
                             image=self._blank, values=(note or entry.where, entry.key))
            if entry.path and self._icon is not None:
                self._icon(entry.path, lambda picture, i=index, e=entry: self._draw(i, e, picture))
        self._choose(0)

    def _draw(self, index, entry, picture):
        """The icon came: the row may show something else by now."""
        if self.winfo_exists() and index < len(self._hits) and self._hits[index] is entry:
            self.rows.item(str(index), image=picture)

    def _row_at(self, y):
        row = self.rows.identify_row(y)
        return int(row) if row.isdigit() else None

    def _chosen(self):
        chosen = self.rows.selection()
        return int(chosen[0]) if chosen and chosen[0].isdigit() else None

    def _choose(self, index):
        if index is not None and 0 <= index < len(self._hits):
            self.rows.selection_set(str(index))

    def _move(self, by):
        chosen = self._chosen()
        if self._hits:
            self._choose(((-1 if chosen is None else chosen) + by) % len(self._hits))
        return "break"

    def _run(self):
        if not self.winfo_exists():
            return "break"
        chosen = self._chosen()
        if chosen is not None:
            entry = self._hits[chosen]
            self._close()
            self.master.after(10, entry.run)    # once this box is gone
        return "break"

    def _close_if_left(self):
        try:
            if self.focus_get() not in (self.box, self.rows):
                self._close()
        except (KeyError, tk.TclError):
            self._close()

    def _close(self):
        try:
            if self.winfo_exists():
                self._cancel_guess()
                self.destroy()
        except tk.TclError:
            pass
        return "break"
