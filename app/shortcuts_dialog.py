"""The keyboard shortcuts, in groups, with aligned keys."""
from __future__ import annotations

import tkinter as tk
from tkinter import ttk

from entry_hint import EntryHint
from ui_fonts import sized

GROUPS = (
    ("App", (
        ("Ctrl+K", "Find any object or command"), ("?", "This list"),
        ("Ctrl+O", "Choose the game folder"), ("Alt+F", "Menu"),
        ("F1", "Read the manual"), ("Ctrl+Q", "Quit"))),
    ("Extract and check", (
        ("F5", "Extract everything"), ("F6", "Trial run (saves nothing)"),
        ("F7", "Check the game files"), ("F8", "Patched files"),
        ("F9", "Folder sizes"), ("Esc", "Stop the running job"))),
    ("3D view", (
        ("Drag", "Turn"), ("Right-drag", "Move"), ("Right-click", "Menu for a part"), ("Wheel", "Zoom"),
        ("Home  F", "Reset the view"), ("F11", "Full screen"),
        ("Space", "Play or pause"), ("←  →", "One frame back or on"),
        ("F12", "Save a picture"), ("Ctrl+C", "Copy the picture"))),
    ("3D view: more", (
        ("1  3  7", "Front, right, top (Ctrl: opposite side)"),
        ("5", "Perspective on or off"), (".", "Zoom to the selected part"),
        ("H", "Hide the selected part"), ("Alt+H", "Show all parts"),
        ("/", "Show only the selected part"), ("N", "Parts and properties"),
        ("E", "Exploded view"),
        ("Double-click", "Exploded view: open one part or floor alone"),
        ("PgUp  PgDn", "Exploded view: next or previous part"),
        ("Ctrl+PgDn  Ctrl+PgUp", "Exploded view: take a floor off, or put it back"),
        ("Shift+drag", "Exploded view: move a part"),
        ("T", "Exploded view: turn by itself"),
        ("G", "Ground grid on or off"), ("W", "Wireframe"),
        ("R", "Plain or full shading"), ("L", "Next light"),
        ("O", "Light and particle markers"))),
    ("Objects", (
        ("Ctrl+F", "Search the asset list"), ("Ctrl+B", "Show or hide the asset list"),
        ("→  ←", "In the list: open or close a group"),
        ("Ctrl+D", "Add to favorites, or remove"),
        ("I", "Info about the object, or close it"),
        ("Alt+←  Alt+→", "Previous or next object"),
        ("Ctrl+Z", "Undo the last change to a scene"))),
)
COLUMNS = ((0, 1), (2, 4), (3,))      # groups under each other, left to right
NARROWER = (((0, 1, 4), (2, 3)), ((0, 1, 4, 2, 3),))    # where these do not fit side by side
GAP = 26                            # between two columns


MARGIN = 8                          # kept free around the window, inside the app's


def fits(wanted, title, key, action):
    """Whether a row has every word of *wanted*; "ctrl k" finds Ctrl+K."""
    words = wanted.lower().replace("+", " ").split()
    held = f"{title} {key} {action}".lower().replace("+", " ")
    return all(word in held for word in words)


class ShortcutList(tk.Toplevel):
    def __init__(self, parent, colors):
        super().__init__(parent)
        self.withdraw()
        self.title("Keyboard shortcuts")
        self.transient(parent)
        self.resizable(False, False)
        self.configure(bg=colors["bg"], padx=22, pady=12)
        self._colors, self._rows, self._titles, self._frames = colors, [], [], []
        self.query = tk.StringVar(self)
        top = tk.Frame(self, bg=colors["bg"])
        top.pack(side="top", fill="x", pady=(0, 10))
        self.entry = ttk.Entry(top, textvariable=self.query, width=34)
        self.entry.pack(side="left")
        EntryHint(self.entry, self.query, "Search: a key or what it does")
        ttk.Button(top, text="Close", style="Compact.TButton", command=self.destroy).pack(
            side="right")
        self._scroll = ttk.Scrollbar(self, orient="vertical")
        self._canvas = tk.Canvas(self, bg=colors["bg"], highlightthickness=0, borderwidth=0,
                                 yscrollcommand=self._scroll.set)
        self._scroll.configure(command=self._canvas.yview)
        self._canvas.pack(side="left", fill="both", expand=True)
        self._body = tk.Frame(self._canvas, bg=colors["bg"])
        self._canvas.create_window((0, 0), window=self._body, anchor="nw")
        self._none = tk.Label(self._body, bg=colors["bg"], fg=colors["soft"])
        # The app's own title bar is as high as this window's.
        caption = max(0, parent.winfo_rooty() - parent.winfo_y())
        width = parent.winfo_width() - 2 * MARGIN
        height = parent.winfo_height() - 2 * MARGIN - caption
        beside = 2 * 22 + self._scroll.winfo_reqwidth()
        for columns in (COLUMNS, *NARROWER):
            self._fill(columns)
            if self._body.winfo_reqwidth() + beside <= width:
                break
        self._canvas.configure(width=self._body.winfo_reqwidth(),
                               height=self._body.winfo_reqheight())
        self.update_idletasks()
        over = self.winfo_reqheight() - height
        if over > 0:
            self._canvas.configure(height=max(200, self._body.winfo_reqheight() - over))
            self._scroll.pack(side="right", fill="y", before=self._canvas)
        self.query.trace_add("write", self._narrow)
        self.bind("<Escape>", self._escape)
        self.bind("<MouseWheel>", lambda event: self._by(-3 if event.delta > 0 else 3))
        for key, by, what in (("<Up>", -2, "units"), ("<Down>", 2, "units"),
                              ("<Prior>", -1, "pages"), ("<Next>", 1, "pages")):
            self.bind(key, lambda _event, b=by, w=what: self._by(b, w))
        self._see_all()
        self.update_idletasks()
        x = parent.winfo_rootx() + (parent.winfo_width() - self.winfo_reqwidth()) // 2
        y = parent.winfo_rooty() + (
            parent.winfo_height() - self.winfo_reqheight() - caption) // 2
        self.geometry(f"+{x}+{max(0, y)}")
        self.deiconify()
        self.entry.focus_set()

    def _fill(self, columns):
        colors, body = self._colors, self._body
        for frame in self._frames:
            frame.destroy()
        self._rows, self._titles, self._frames = [], [], []
        for column, groups in enumerate(columns):
            frame = tk.Frame(body, bg=colors["bg"])
            frame.grid(row=0, column=column, sticky="n", padx=(GAP if column else 0, 0))
            self._frames.append(frame)
            row = 0
            for index in groups:
                title, entries = GROUPS[index]
                heading = tk.Label(frame, text=title, bg=colors["bg"], fg=colors["fg"],
                                   font=sized("TkDefaultFont", 11, "bold"))
                heading.grid(row=row, column=0, columnspan=2, sticky="w",
                             pady=(12 if row else 0, 4))
                self._titles.append((heading, title))
                row += 1
                for key, action in entries:
                    cap = tk.Label(frame, text=key, bg=colors["panel"], fg=colors["fg"],
                                   padx=7, pady=1, highlightthickness=1,
                                   highlightbackground=colors["border"])
                    cap.grid(row=row, column=0, sticky="w", pady=1)
                    words = tk.Label(frame, text=action, bg=colors["bg"], fg=colors["soft"])
                    words.grid(row=row, column=1, sticky="w", padx=(12, 0))
                    self._rows.append((title, key, action, (cap, words)))
                    row += 1
        body.update_idletasks()

    def _narrow(self, *_args):
        wanted, left = self.query.get(), set()
        for title, key, action, labels in self._rows:
            shown = fits(wanted, title, key, action)
            for label in labels:
                label.grid() if shown else label.grid_remove()
            if shown:
                left.add(title)
        for heading, title in self._titles:
            heading.grid() if title in left else heading.grid_remove()
        first = True
        for frame in self._frames:
            if any(title in left for heading, title in self._titles if heading.master is frame):
                frame.grid(padx=(0 if first else GAP, 0))
                first = False
            else:
                frame.grid_remove()
        if left:
            self._none.grid_remove()
        else:
            self._none.configure(text=f"No shortcut for “{wanted.strip()}”")
            self._none.grid(row=1, column=0, sticky="w")
        self._see_all()

    def _see_all(self):
        self._body.update_idletasks()
        self._canvas.configure(scrollregion=(
            0, 0, self._body.winfo_reqwidth(), self._body.winfo_reqheight()))
        self._canvas.yview_moveto(0)

    def _by(self, number, what="units"):
        if self._canvas.yview() != (0.0, 1.0):
            self._canvas.yview_scroll(number, what)
        return "break"

    def _escape(self, _event):
        """Esc empties the search first."""
        if self.query.get():
            self.query.set("")
        else:
            self.destroy()
        return "break"


def show_shortcuts(parent, colors):
    """Open the window, or bring the open one forward."""
    window = getattr(parent, "_shortcut_list", None)
    if window is not None and window.winfo_exists():
        window.lift()
        window.entry.focus_set()
        return window
    parent._shortcut_list = window = ShortcutList(parent, colors)
    return window
