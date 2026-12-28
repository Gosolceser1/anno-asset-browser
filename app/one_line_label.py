"""A label that always stays one line: text that does not fit its width is
shortened with an ellipsis and the full text goes to its tooltip.

The preview's action hint used to wrap (``wraplength``): a long selection
summary became two lines, the bar under the 3D view grew, the view shrank and
was resized and redrawn, and the next click's shorter text shrank it back -
the picture flickered and jumped on every click.

``follow_width()`` makes the label cut its text to the width it is given
instead of asking for the width its text needs (the top-bar status chip: its
width followed each selection summary and shifted the chips beside it).
"""
import tkinter as tk
import tkinter.font as tkfont
from tkinter import ttk

ELLIPSIS = "…"


def fit_text(text, max_width, measure):
    """The longest prefix of *text* (plus an ellipsis) whose *measure* is at
    most *max_width*; *text* itself when it fits or no width is set."""
    if not max_width or measure(text) <= max_width:
        return text
    low, high = 0, len(text)
    while low < high:
        middle = (low + high + 1) // 2
        if measure(text[:middle].rstrip() + ELLIPSIS) <= max_width:
            low = middle
        else:
            high = middle - 1
    return text[:low].rstrip() + ELLIPSIS


def elide_middle(text, max_chars):
    """Trim a long label in the middle so both its kind prefix and distinguishing suffix stay visible."""
    if not text or len(text) <= max_chars or max_chars < 8:
        return text
    tail_budget = max(5, (max_chars - 1) // 2)
    head_budget = max(2, max_chars - 1 - tail_budget)
    return f"{text[:head_budget].rstrip()}…{text[-tail_budget:].lstrip()}"


def fit_middle(text, width, measure):
    """*text* cut in its middle to *width* pixels, only when it is wider."""
    chars = len(text)
    while chars > 8 and measure(elide_middle(text, chars)) > width:
        chars -= 1
    return elide_middle(text, chars)


class OneLineLabel(ttk.Label):
    """ttk.Label whose ``wraplength`` is a maximum width, never a wrap."""

    def __init__(self, master=None, **options):
        self._max_width = options.pop("wraplength", None)
        self._full_text = self._one_line(options.pop("text", ""))
        self.tooltip = None  # set by the owner; gets the full text when cut
        self._detail = ""    # longer wording for the tooltip, goes with the text
        self._follow = False
        super().__init__(master, **options)
        # Any resize, also one from a font change (View > Larger text), cuts
        # the text again for the font now in use.
        self.bind("<Configure>", self._on_resize, add="+")
        self._show()

    @staticmethod
    def _one_line(text):
        return " ".join(str(text or "").split())

    @property
    def full_text(self):
        return self._full_text

    def cget(self, key):
        if key == "text":
            return self._full_text
        return super().cget(key)

    __getitem__ = cget

    def __setitem__(self, key, value):
        self.configure(**{key: value})

    def refit(self):
        """Cut the text again (after a font or style change)."""
        self._show()

    def follow_width(self):
        """Fit the text to the label's own width, updated on every resize.
        The owner packs or grids it to fill the space it should take; the
        label then asks for one character of width, whatever its text."""
        self._follow = True
        super().configure(width=1)

    def _chrome_width(self, font):
        """Border and padding around the text: the requested width at one
        character (width=1) less that character."""
        try:
            return max(0, self.winfo_reqwidth() - font.measure("0"))
        except tk.TclError:
            return 0

    def _on_resize(self, event):
        if self._follow:
            self._max_width = max(1, int(event.width) - self._chrome_width(self._font()))
        self._show()

    def configure(self, cnf=None, **options):
        if isinstance(cnf, dict):
            options = {**cnf, **options}
            cnf = None
        if cnf is not None or not options:
            return super().configure(cnf, **options)
        changed = False
        if "wraplength" in options:
            self._max_width = options.pop("wraplength")
            changed = True
        if "text" in options:
            self._full_text = self._one_line(options.pop("text"))
            self._detail = options.pop("detail", "")
            changed = True
        result = super().configure(**options) if options else None
        if changed:
            self._show()
        return result

    config = configure

    def _font(self):
        try:
            style = str(super().cget("style") or "TLabel")
            name = ttk.Style(self).lookup(style, "font") or "TkDefaultFont"
            return tkfont.nametofont(name) if isinstance(name, str) and " " not in name \
                else tkfont.Font(self, font=name)
        except (tk.TclError, RuntimeError):
            return tkfont.nametofont("TkDefaultFont")

    def _show(self):
        try:
            font = self._font()
            shown = fit_text(self._full_text, self._max_width, font.measure)
            if str(super().cget("text")) != shown:
                super().configure(text=shown)
        except tk.TclError:
            return
        if self.tooltip is not None:
            self.tooltip.text = self._detail or (
                self._full_text if shown != self._full_text else "")
