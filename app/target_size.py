"""Controls high enough to hit: WCAG 2.2 (2.5.8) asks for 24 pixels, counted at
100 % screen scale."""
from __future__ import annotations

import math
from tkinter import ttk

LEAST = 24
STYLES = (
    (ttk.Button, "TButton", ("", "Compact.", "Accent.", "CompactAccent.", "Seg.", "SegActive.",
                             "Flat.", "Symbol.Flat.", "Menu.", "Chip.")),
    (ttk.Menubutton, "TMenubutton", ("",)),
    (ttk.Combobox, "TCombobox", ("",)),
    (ttk.Entry, "TEntry", ("",)),
    (ttk.Checkbutton, "TCheckbutton", ("", "Panel.", "MenuBar.")),
    (ttk.Radiobutton, "TRadiobutton", ("", "Panel.")),
)


def pixels(root):
    return math.ceil(LEAST * root.winfo_fpixels("1i") / 96)


def sides(root, padding):
    """A ttk padding as (left, top, right, bottom): it may name one to four."""
    parts = [root.winfo_pixels(part) for part in root.tk.splitlist(padding or "0")]
    left = parts[0]
    top = parts[1] if len(parts) > 1 else left
    return left, top, parts[2] if len(parts) > 2 else left, parts[3] if len(parts) > 3 else top


def ensure(root, style):
    """Add what a style lacks above and below its text; nothing is made lower.
    Call it after the styles are set: they start from their own padding."""
    need = pixels(root)
    for widget, kind, names in STYLES:
        for name in names:
            probe = widget(root, style=name + kind)
            if "text" in probe.keys():
                probe.configure(text="Ag")
            short = need - probe.winfo_reqheight()
            probe.destroy()
            if short > 0:
                left, top, right, bottom = sides(root, style.lookup(name + kind, "padding"))
                style.configure(name + kind, padding=(
                    left, top + short // 2, right, bottom + short - short // 2))
