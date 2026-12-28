"""A resizable, scrollable report window for long diagnostic text.

Replaces a plain messagebox, which cuts long reports and cannot be scrolled,
searched or copied from. The first line is the verdict; lines that are not
indented are section titles; "(...)" lines explain the section.
"""
from __future__ import annotations

import os
import tkinter as tk
from tkinter import ttk

import text_find
from ui_fonts import sized

WIDTH, HEIGHT = 760, 520       # px at 100 % screen scale
BG = "#0f141b"
PANEL = "#161d26"
FG = "#d7dee8"
SOFT = "#8a9bb0"
OK = "#7cc47f"
WARN = "#e0b050"
TITLE = "#9fc6e6"


def line_tag(index, line, previous=""):
    """Text tag for one report line (pure, so it can be tested without Tk).

    A section title is an unindented line after a blank one; the summary block
    right under the verdict (index 2 on) stays plain.
    """
    if index == 0:
        return "ok" if line.startswith("OK") else "warn"
    stripped = line.strip()
    if not stripped:
        return ""
    if stripped.startswith("(") and stripped.endswith(")"):
        return "note"
    if index > 2 and not previous.strip() and not line.startswith(" "):
        return "title"
    return ""


try:
    import debug_tools
except Exception:  # noqa: BLE001 - optional diagnostics, mirrors anno_asset_browser
    debug_tools = None


def _open_path(path):
    """Open a saved report or its folder; return an error message, or ""."""
    try:
        os.startfile(path)  # noqa: S606 - the user's own report file/folder
    except (OSError, AttributeError) as exc:
        if debug_tools is not None:
            debug_tools.log("debug", "could not open report path", path=path,
                            error=f"{type(exc).__name__}: {exc}")
        return f"Could not open {path}: {exc}"
    return ""


def _palette(colors):
    if not isinstance(colors, dict) or not colors:
        return {
            "bg": BG, "panel": PANEL, "fg": FG, "soft": SOFT,
            "ok": OK, "warn": WARN, "title": TITLE,
            "accent": "#2f6198", "accent_fg": "#ffffff",
            "selected": "#304d6c", "border": "#373e48",
        }
    return {
        "bg": colors.get("bg", BG),
        "panel": colors.get("log_bg", colors.get("panel", PANEL)),
        "fg": colors.get("fg", FG),
        "soft": colors.get("soft", SOFT),
        "ok": colors.get("ok", OK),
        "warn": colors.get("warn", WARN),
        "title": colors.get("accent_hover", colors.get("accent", TITLE)),
        "accent": colors.get("accent", "#2f6198"),
        "accent_fg": colors.get("accent_fg", "#ffffff"),
        "selected": colors.get("selected", "#304d6c"),
        "border": colors.get("border", "#373e48"),
    }


def show_report(parent, title, text, files=(), colors=None, verdict=True):
    """Show ``text`` in a themed, scrollable window; ``files`` are saved paths.
    ``verdict``: the first line says whether all is well."""
    pal = _palette(colors)
    window = tk.Toplevel(parent)
    window.title(title)
    window.configure(bg=pal["bg"])
    window.transient(parent)
    scale = window.winfo_fpixels("1i") / 96
    window.minsize(500, 320)

    body = tk.Frame(window, bg=pal["bg"])
    body.pack(fill="both", expand=True, padx=10, pady=(10, 4))
    view = tk.Text(body, wrap="word", bg=pal["panel"], fg=pal["fg"],
                   insertbackground=pal["fg"],
                   relief="flat", padx=12, pady=10, font="TkFixedFont",
                   highlightthickness=1, highlightbackground=pal["border"],
                   highlightcolor=pal["accent"],
                   selectbackground=pal["selected"],
                   selectforeground=pal["fg"])
    scroll = ttk.Scrollbar(body, orient="vertical", command=view.yview)
    view.configure(yscrollcommand=scroll.set)
    scroll.pack(side="right", fill="y")
    view.pack(side="left", fill="both", expand=True)
    view.tag_configure("ok", foreground=pal["ok"], font=sized("TkDefaultFont", 12, "bold"))
    view.tag_configure("warn", foreground=pal["warn"], font=sized("TkDefaultFont", 12, "bold"))
    view.tag_configure("title", foreground=pal["title"], font=sized("TkFixedFont", 11, "bold"))
    view.tag_configure("note", foreground=pal["soft"], font=sized("TkFixedFont", 9, "italic"))
    view.tag_configure("find_hit", background=pal["accent"],
                       foreground=pal["accent_fg"])
    lines = text.split("\n")
    if files:
        lines += ["", "Saved:"] + [f"  {path}" for path in files]
    previous = ""
    for index, line in enumerate(lines):
        tag = line_tag(index, line, previous) if verdict or index else "title"
        view.insert("end", line + "\n", tag or ())
        previous = line
    # Read-only, but still selectable and copyable.
    view.configure(state="disabled")

    bar = tk.Frame(window, bg=pal["bg"])
    bar.pack(side="bottom", fill="x", padx=10, pady=(4, 10), before=body)

    def copy():
        window.clipboard_clear()
        window.clipboard_append("\n".join(lines))
        copy_button.configure(text="Copied")
        window.after(1200, lambda: copy_button.configure(text="Copy all"))

    copy_button = ttk.Button(bar, text="Copy all", command=copy)
    copy_button.pack(side="left")
    text_file = next((path for path in files if path.endswith(".txt")), "")
    problem = tk.Label(bar, text="", bg=pal["bg"], fg=pal["warn"])

    def open_and_report(path):
        problem.configure(text=_open_path(path))

    if text_file:
        ttk.Button(bar, text="Open report",
                   command=lambda: open_and_report(text_file)).pack(side="left", padx=6)
        ttk.Button(bar, text="Open folder",
                   command=lambda: open_and_report(os.path.dirname(text_file))
                   ).pack(side="left")
    close = ttk.Button(bar, text="Close", command=window.destroy)
    close.pack(side="right")
    problem.pack(side="left", padx=8)

    find = text_find.FindBar(window, view, view.get("1.0", "end-1c"),
                             {"hover": pal["selected"], **pal})
    find.pack(side="bottom", fill="x", before=body)
    window.bind("<Escape>", lambda _event: window.destroy())
    window.bind("<Control-f>", lambda _event: (find.focus(), "break")[-1])
    window.bind("<F3>", lambda _event: find.step(1))
    window.update_idletasks()
    over = parent.winfo_toplevel()
    wide = min(round(WIDTH * scale), max(500, over.winfo_width() - 80))
    high = min(round(HEIGHT * scale), max(320, over.winfo_height() - 80))
    x = over.winfo_rootx() + (over.winfo_width() - wide) // 2
    y = over.winfo_rooty() + (over.winfo_height() - high) // 2
    window.geometry(f"{wide}x{high}+{x}+{y}")
    close.focus_set()
    return window
