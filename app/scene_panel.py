"""Arrange Scene panel: move, turn and remove the scene's assets.

One row per asset with its X / Z position (metres, viewer space) and its
turn (the game's quarter turns). The view follows once the changes pause,
because every update rebuilds the whole scene package (about 4 s for two
houses).
"""

from __future__ import annotations

import posixpath
import tkinter as tk
from dataclasses import replace
from tkinter import ttk

import scene_layout
from mesh_viewer import _diag
from tooltip import ToolTip


PAUSE_MS = 700          # typing or clicking on: one rebuild, not one per step
LIST_ROWS = 8           # more scroll
NAME_LETTERS = 28       # a longer name is cut; its hint has all of it
RESTING = "Shift+drag in the view moves an object too"


def short_name(name):
    return name if len(name) <= NAME_LETTERS else name[:NAME_LETTERS - 1].rstrip() + "…"


def shown_metres(value):
    """A place as text; never "-0"."""
    return f"{round(value, 3) + 0.0:g}"


class ScenePanel(tk.Toplevel):
    """*extent(cfg, yaw)* gives an asset's turned footprint ``(min_x, max_x)``;
    *on_apply(entries)* receives the edited ``SceneEntry`` list; *on_add()* lets
    the user pick another asset."""

    def __init__(self, master, entries, extent, on_apply, colors=None,
                 name_of=posixpath.basename, on_add=None):
        super().__init__(master)
        self.withdraw()             # until open_at: Windows would pick a place
        self.title("Arrange scene")
        self.transient(master)
        self.colors = colors or {}
        self._extent = extent
        self._on_apply = on_apply
        self._name_of = name_of
        self.snap = tk.BooleanVar(value=True)
        self._rows = []
        self._pending = None        # the waiting update
        self._applied = list(entries)
        self._filling = False

        bg = self.colors.get("bg", "#1c2026")
        panel = self.colors.get("panel", "#242930")
        try:
            self.configure(bg=bg)
        except tk.TclError:
            pass
        try:
            self._body = ttk.Frame(self, style="Panel.TFrame", padding=(12, 10))
        except tk.TclError:
            self._body = ttk.Frame(self, padding=(12, 10))
        self._body.pack(fill="both", expand=True, padx=10, pady=(10, 0))
        self._body.columnconfigure(0, weight=1)

        canvas_wrap = ttk.Frame(self._body)
        canvas_wrap.grid(row=0, column=0, sticky="nsew")
        self._body.rowconfigure(0, weight=1)
        canvas_wrap.columnconfigure(0, weight=1)
        canvas_wrap.rowconfigure(0, weight=1)
        try:
            self._canvas = tk.Canvas(
                canvas_wrap, bg=panel, highlightthickness=0, borderwidth=0,
                yscrollincrement=24)
        except tk.TclError:
            self._canvas = tk.Canvas(canvas_wrap)
        self._canvas.grid(row=0, column=0, sticky="nsew")
        self._scroll = ttk.Scrollbar(canvas_wrap, orient="vertical",
                                     command=self._canvas.yview)
        self._canvas.configure(yscrollcommand=self._scroll.set)
        self._grid = ttk.Frame(self._canvas, style="Panel.TFrame", padding=(8, 6))
        self._grid.columnconfigure(0, weight=1)
        self._grid_window = self._canvas.create_window((0, 0), window=self._grid,
                                                       anchor="nw")
        self._grid.bind("<Configure>", self._sync_scrollregion)
        self._canvas.bind("<Configure>", self._sync_canvas_width)
        for sequence in ("<MouseWheel>", "<Button-4>", "<Button-5>"):
            self._canvas.bind(sequence, self._on_mousewheel, add="+")

        bar = ttk.Frame(self, padding=(12, 8, 12, 10))
        # First in line for the room: the list above scrolls, the buttons cannot.
        bar.pack(side="bottom", fill="x", before=self._body)
        self._status = ttk.Label(bar, text=RESTING, style="Soft.TLabel")
        self._status.pack(side="bottom", anchor="w", pady=(8, 0))
        if on_add is not None:
            ttk.Button(bar, text="Add object…", style="Compact.TButton",
                       command=on_add).pack(side="left", padx=(0, 8))
        line_up = ttk.Button(bar, text="Line up", style="Compact.TButton",
                             command=self.line_up)
        line_up.pack(side="left")
        ToolTip(line_up, "Put all objects in one row, from left to right", self.colors)
        ttk.Checkbutton(bar, text=f"Snap to {scene_layout.SNAP:g} m tiles",
                        variable=self.snap, command=self._changed).pack(side="left", padx=12)
        ttk.Button(bar, text="Close", style="Compact.TButton",
                   command=self.close).pack(side="right")
        self.bind("<Escape>", lambda _event: self.close())
        self.bind("<Return>", lambda _event: self.apply())
        self.protocol("WM_DELETE_WINDOW", self.close)
        self.load(entries)

    def open_at(self, x, y) -> None:
        self.geometry(f"+{x}+{y}")
        self.deiconify()

    def _sync_scrollregion(self, _event=None):
        try:
            self._canvas.configure(scrollregion=self._canvas.bbox("all"))
        except tk.TclError:
            pass

    def _sync_canvas_width(self, event):
        try:
            self._canvas.itemconfigure(self._grid_window, width=event.width)
        except tk.TclError:
            pass

    def _on_mousewheel(self, event):
        if len(self._rows) <= LIST_ROWS:
            return "break"
        if getattr(event, "num", None) == 4:
            units = -3
        elif getattr(event, "num", None) == 5:
            units = 3
        else:
            units = -3 if getattr(event, "delta", 0) > 0 else 3
        try:
            self._canvas.yview_scroll(units, "units")
        except tk.TclError:
            pass
        return "break"

    def apply_theme(self, colors):
        """Follow the App's theme; ttk widgets update through the shared style."""
        self.colors = colors or {}
        try:
            self.configure(bg=self.colors.get("bg", "#1c2026"))
            self._canvas.configure(bg=self.colors.get("panel", "#242930"))
            self._status.configure(foreground=self.colors.get("soft", "#a4aebc"))
        except (AttributeError, tk.TclError):
            pass

    # -- rows ----------------------------------------------------------
    def load(self, entries) -> None:
        for child in self._grid.winfo_children():
            child.destroy()
        self._rows = []
        headers = ("Object", "X (m)", "Z (m)", "Turn (°)", "")
        for column, heading in enumerate(headers):
            if not heading:
                continue
            ttk.Label(self._grid, text=heading,
                      style="PaneHeading.TLabel").grid(
                          row=0, column=column, sticky="w", padx=3, pady=(0, 6))
        for index, entry in enumerate(entries, 1):
            row = {"entry": entry,
                   "x": tk.StringVar(value=shown_metres(entry.x)),
                   "z": tk.StringVar(value=shown_metres(entry.z)),
                   "turn": tk.StringVar(value=f"{entry.yaw_degrees:g}")}
            name = self._name_of(entry.cfg)
            label = ttk.Label(self._grid, text=short_name(name), style="Panel.TLabel")
            label.grid(row=index, column=0, sticky="w", padx=(3, 12), pady=3)
            if short_name(name) != name:
                ToolTip(label, name, self.colors)
            for column, key in ((1, "x"), (2, "z")):
                field = row["field_" + key] = ttk.Spinbox(
                    self._grid, textvariable=row[key], width=8, from_=-1000, to=1000,
                    increment=scene_layout.SNAP)
                field.grid(row=index, column=column, padx=3, pady=3)
            ttk.Combobox(self._grid, textvariable=row["turn"], width=5,
                         state="readonly",
                         values=[str(turn) for turn in scene_layout.TURNS]).grid(
                             row=index, column=3, padx=3, pady=3)
            away = ttk.Button(self._grid, text="×", width=2, style="Compact.TButton",
                              command=lambda i=index - 1: self.remove(i))
            away.grid(row=index, column=4, padx=(6, 0))
            ToolTip(away, f"Remove {name} (Ctrl+Z brings it back)", self.colors)
            for key in ("x", "z", "turn"):
                row[key].trace_add("write", self._changed)
            self._rows.append(row)
        self._grid.update_idletasks()
        line = self._grid.winfo_reqheight() // (len(self._rows) + 1)
        self._canvas.configure(
            width=self._grid.winfo_reqwidth(),
            height=min(self._grid.winfo_reqheight(), line * (LIST_ROWS + 1)))
        if len(self._rows) > LIST_ROWS:
            self._scroll.grid(row=0, column=1, sticky="ns")
        else:
            self._scroll.grid_remove()
        self._sync_scrollregion()

    def entries(self) -> list:
        """The rows as SceneEntry, snapped when Snap is on; a field that is not
        a number keeps the asset's previous value."""
        result = []
        for row in self._rows:
            entry = row["entry"]
            entry = replace(entry, x=_number(row["x"].get(), entry.x),
                            z=_number(row["z"].get(), entry.z),
                            yaw_degrees=_number(row["turn"].get(), entry.yaw_degrees) % 360)
            result.append(scene_layout.snapped(entry) if self.snap.get() else entry)
        return result

    # -- actions -------------------------------------------------------
    def follow(self, entries) -> None:
        """The scene changed elsewhere (dragged in the view, one added)."""
        self._applied = list(entries)
        self.load(entries)
        self._set_status("")

    def shown(self) -> None:
        """The view has caught up."""
        if self._pending is None:
            self._set_status("")

    def _changed(self, *_event) -> None:
        if self._filling:
            return
        if self._pending is not None:
            self.after_cancel(self._pending)
        self._pending = self.after(PAUSE_MS, self.apply)
        self._set_status("")

    def remove(self, index) -> None:
        entries = self.entries()
        del entries[index]
        self.load(entries)
        self.apply()
        if not entries:
            self.destroy()

    def line_up(self) -> None:
        """Every asset back in one row, from left to right as they stand,
        keeping its turn."""
        entries = sorted(self.entries(), key=lambda entry: entry.x)
        extents = [self._extent(entry.cfg, entry.yaw_degrees) for entry in entries]
        self.load(scene_layout.lined_up(entries, extents))
        self.apply()

    def apply(self) -> None:
        """Show the rows in the view; unchanged ones cost nothing."""
        if self._pending is not None:
            self.after_cancel(self._pending)
            self._pending = None
        entries = self.entries()
        if entries == self._applied:
            return
        self._applied = entries
        _diag("scene", "arrange applied", assets=len(entries))
        self._show_values(entries)
        self._set_status("The view follows in a few seconds…")
        self._on_apply(entries)

    def _show_values(self, entries) -> None:
        """Snapped numbers in the fields, but not under the user's typing."""
        try:
            typing = str(self.focus_get() or "")
        except KeyError:            # a combobox's own list
            typing = ""
        self._filling = True
        try:
            for row, entry in zip(self._rows, entries):
                row["entry"] = entry
                for key, value in (("x", entry.x), ("z", entry.z)):
                    if str(row["field_" + key]) != typing:
                        row[key].set(shown_metres(value))
        finally:
            self._filling = False

    def close(self) -> None:
        """A change still waiting is shown, not lost."""
        if self._pending is not None:
            self.apply()
        self.destroy()

    def _set_status(self, text: str) -> None:
        try:
            self._status.configure(text=text or RESTING)
        except (AttributeError, tk.TclError):
            pass


def _number(text, fallback) -> float:
    try:
        return float(str(text).strip())
    except ValueError:
        return fallback
