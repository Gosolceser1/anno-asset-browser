"""The look of the lists beside a 3D view (outliner_panel.py, parts_tree.py)."""
from __future__ import annotations

from tkinter import font as tkfont
from tkinter import ttk

from ui_fonts import sized

STYLE = "Outliner.Treeview"


def paint(widget, colors):
    """Give STYLE the theme's *colors*."""
    bg = colors.get("input", colors.get("panel", "#161d26"))
    head_bg = colors.get("header", colors.get("panel", "#161d26"))
    fg = colors.get("fg", "#d7dee8")
    style = ttk.Style(widget)
    style.configure(STYLE, background=bg, fieldbackground=bg, foreground=fg, borderwidth=0,
                    rowheight=tkfont.nametofont("TkDefaultFont").metrics("linespace") + 7,
                    font="TkDefaultFont")
    style.map(STYLE, background=[("selected", colors.get("accent", "#3d7ea6"))],
              foreground=[("selected", colors.get("accent_fg", "#ffffff"))])
    style.configure(f"{STYLE}.Heading", background=head_bg,
                    foreground=colors.get("soft", fg), relief="flat", padding=(4, 2),
                    font=sized("TkDefaultFont", 9, "bold"))
    style.map(f"{STYLE}.Heading", background=[("active", colors.get("hover", head_bg))],
              foreground=[("active", fg)])
