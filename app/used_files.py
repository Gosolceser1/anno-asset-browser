"""The files an object uses, as a table: what is missing first, then by kind."""
from __future__ import annotations

import posixpath
import tkinter as tk
from tkinter import font as tkfont, ttk

from entry_hint import EntryHint
from ui_fonts import sized

NOT_FOUND = "Not found in the game files"
OTHER = "Other files"
KINDS = (                       # in the order of the table
    ("Models", (".rdm", ".fbx", ".bfg")),
    ("Textures", (".dds", ".png", ".tga", ".jpg", ".bmp", ".psd")),
    ("Effects", (".rdp",)),
    ("Objects and settings", (".cfg", ".prp", ".fc", ".ifo", ".xml")),
)
PICTURES = dict(KINDS)["Textures"]
MANY = 60                       # a group longer than this starts closed


def kind_of(path):
    suffix = posixpath.splitext(path)[1].lower()
    return next((title for title, suffixes in KINDS if suffix in suffixes), OTHER)


def groups(resolved, missing):
    """[(title, [(path, size, archive)])], empty ones left out. *resolved*:
    (kind, path, archive, bytes); *missing*: (as asked for, where looked for)."""
    rows = {}
    for asked, target in missing:
        rows.setdefault(NOT_FOUND, {})[(target or asked).lower()] = (target or asked, None, "")
    for _kind, path, archive, size in resolved:
        rows.setdefault(kind_of(path), {})[path.lower()] = (path, size, archive)
    order = (NOT_FOUND, *(title for title, _suffixes in KINDS), OTHER)
    return [(title, sorted(rows[title].values(), key=lambda row: posixpath.basename(row[0]).lower()))
            for title in order if title in rows]


def summary(found):
    """"42 files · 3 not found": the page in one line; the size goes after it."""
    files = sum(len(rows) for title, rows in found if title != NOT_FOUND)
    lost = sum(len(rows) for title, rows in found if title == NOT_FOUND)
    return f"{files:,} file{'' if files == 1 else 's'}" + (f" · {lost:,} not found" if lost else "")


def narrowed(found, wanted):
    """*found* with only the files whose path has every word of *wanted*."""
    words = wanted.lower().split()
    kept = [(title, [row for row in rows if all(word in row[0].lower() for word in words)])
            for title, rows in found]
    return [(title, rows) for title, rows in kept if rows]


class FilesView(ttk.Frame):
    """*human(bytes)* words a size, *open_file(path)* shows one file,
    *report()* the full text, *copy(paths)* gets the chosen rows' paths."""

    def __init__(self, parent, found, colors, human, open_file, report, copy):
        super().__init__(parent, style="MenuBar.TFrame")
        self._found, self._human, self._open_file, self._copy = found, human, open_file, copy
        self._paths, self._job = {}, None
        bar = ttk.Frame(self, style="MenuBar.TFrame", padding=(8, 4))
        bar.pack(side="bottom", fill="x")
        self.query = tk.StringVar(self)
        self.entry = ttk.Entry(bar, textvariable=self.query, width=28)
        self.entry.pack(side="left")
        EntryHint(self.entry, self.query, "Find a file (Ctrl+F)")
        self._facts = ttk.Label(bar, style="MenuBarSoft.TLabel")
        self._facts.pack(side="left", padx=12)
        ttk.Button(bar, text="Full report", style="Compact.TButton", command=report).pack(
            side="right")
        body = ttk.Frame(self)
        body.pack(side="top", fill="both", expand=True)
        self.tree = tree = ttk.Treeview(
            body, columns=("size", "folder", "archive"), style="Files.Treeview",
            selectmode="extended")
        scale = self.winfo_fpixels("1i") / 96
        for column, title, width, anchor, stretch in (
                ("#0", "File", 300, "w", True), ("size", "Size", 80, "e", False),
                ("folder", "Folder", 300, "w", True), ("archive", "Archive", 150, "w", False)):
            tree.heading(column, text=title, anchor=anchor)
            tree.column(column, width=round(width * scale), minwidth=round(60 * scale), anchor=anchor, stretch=stretch)
        scroll = ttk.Scrollbar(body, orient="vertical", command=tree.yview)
        tree.configure(yscrollcommand=scroll.set)
        scroll.pack(side="right", fill="y")
        tree.pack(side="left", fill="both", expand=True)
        tree.bind("<Double-Button-1>", self._chosen)
        tree.bind("<Return>", self._chosen)
        tree.bind("<Control-c>", self._copied)
        self.entry.bind("<Down>", lambda _event: self._into())
        self.entry.bind("<Return>", lambda _event: self._into())
        self.entry.bind("<Escape>", self._clear)
        self.query.trace_add("write", self._typed)
        self.apply_theme(colors)
        self._fill()

    def apply_theme(self, colors):
        style = ttk.Style(self)
        row = tkfont.nametofont("TkDefaultFont").metrics("linespace") + 8
        style.configure("Files.Treeview", background=colors["log_bg"], borderwidth=0,
                        fieldbackground=colors["log_bg"], foreground=colors["fg"], rowheight=row,
                        font="TkDefaultFont")
        style.map("Files.Treeview", background=[("selected", colors["accent"])],
                  foreground=[("selected", colors["accent_fg"])])
        style.configure("Files.Treeview.Heading", background=colors["panel"],
                        foreground=colors["soft"], relief="flat", borderwidth=0, padding=(6, 3),
                        font=sized("TkDefaultFont", 9, "bold"))
        style.map("Files.Treeview.Heading", background=[("active", colors["panel"])])
        self.tree.tag_configure("group", foreground=colors["soft"])
        self.tree.tag_configure("lost", foreground=colors.get("warn", colors["fg"]))

    def _fill(self):
        self._job = None
        tree, wanted = self.tree, self.query.get().strip()
        tree.delete(*tree.get_children())
        self._paths = {}
        found = narrowed(self._found, wanted)
        for title, rows in found:
            lost = title == NOT_FOUND
            size = sum(row[1] or 0 for row in rows)
            head = tree.insert("", "end", text=f"{title} · {len(rows):,}",
                               values=("" if lost else self._human(size), "", ""),
                               tags=("lost" if lost else "group",),
                               open=lost or bool(wanted) or len(rows) <= MANY)
            for path, size, archive in rows:
                row = tree.insert(head, "end", text=posixpath.basename(path), values=(
                    "" if size is None else self._human(size), posixpath.dirname(path), archive))
                self._paths[row] = path
        total = sum(row[1] or 0 for _title, rows in found for row in rows)
        self._facts.configure(
            text=f"{summary(found)} · {self._human(total)}" if found else "Nothing found")

    def _typed(self, *_args):
        if self._job is not None:
            self.after_cancel(self._job)
        self._job = self.after(150, self._fill)

    def _clear(self, _event):
        if not self.query.get():
            return None             # Esc is the app's again
        self.query.set("")
        return "break"

    def _into(self):
        row = next(iter(self._paths), None)
        if row is not None:
            self.select(self._paths[row])
        return "break"

    def select(self, path):
        """Put the keyboard on *path*, as after coming back from it."""
        row = next((row for row, held in self._paths.items() if held.lower() == path.lower()), None)
        if row is not None:
            self.tree.item(self.tree.parent(row), open=True)
            self.tree.selection_set(row)
            self.tree.focus(row)
            self.tree.see(row)
            self.tree.focus_set()

    def is_lost(self, row):
        return "lost" in self.tree.item(self.tree.parent(row), "tags")

    def _chosen(self, event):
        row = self.tree.focus()
        if event.type == tk.EventType.ButtonPress and self.tree.identify_row(event.y) != row:
            return None
        if row not in self._paths:
            return None             # a group: the table opens or closes it
        if not self.is_lost(row):
            self._open_file(self._paths[row])
        return "break"

    def _copied(self, _event):
        paths = [self._paths[row] for row in self.tree.selection() if row in self._paths]
        if paths:
            self._copy(paths)
        return "break"
