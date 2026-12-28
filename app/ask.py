"""Questions and notices in the look of the app.

The buttons say what they do ("Choose folder…", "Cancel"), so the text above
need not explain a Yes and a No.
"""
from __future__ import annotations

import re
import tkinter as tk
import tkinter.font as tkfont
from tkinter import ttk

import plain_error
import popup_menu
from ui_fonts import sized

WIDTH = 400             # px at 100 % screen scale; a longer line of text is broken
CANCEL = ("Cancel", None)
CLOSE = ("Close", None)


def broken(text, measure, width):
    """*text* with words wider than *width* (paths) broken behind a slash: Tk
    breaks them at any letter."""
    def pieces(word):
        lines = [""]
        for part in re.findall(r"[^\\/]*[\\/]|[^\\/]+", word):
            if lines[-1] and measure(lines[-1] + part) > width:
                lines.append("")
            lines[-1] += part
        return "\n".join(lines)

    return re.sub(r"\S+", lambda found: pieces(found.group())
                  if measure(found.group()) > width else found.group(), text)


def _window(owner, heading, detail):
    colors = owner.colors
    detail = plain_error.words(detail)
    window = tk.Toplevel(owner)
    window.withdraw()
    width = round(WIDTH * window.winfo_fpixels("1i") / 96)
    window.title("Anno Asset Browser")
    window.transient(owner.winfo_toplevel())
    window.resizable(False, False)
    window.configure(bg=colors["bg"], padx=22, pady=18)
    tk.Label(window, text=heading, bg=colors["bg"], fg=colors["fg"], justify="left",
             wraplength=width, font=sized("TkDefaultFont", 12, "bold")).pack(anchor="w")
    if detail:
        detail = broken(detail, tkfont.nametofont("TkDefaultFont").measure, width)
        tk.Label(window, text=detail, bg=colors["bg"], fg=colors["soft"], justify="left",
                 wraplength=width).pack(anchor="w", pady=(8, 0))
    return window


def _run(owner, window, buttons, first, answer, ready=None):
    """Show *window* until a button, Esc or × ends it; what the button stands
    for, None for Esc and ×. The keyboard goes back to where it was. *ready*
    gets the first button before it is shown."""
    given = []
    before = owner.focus_get()

    def end(value):
        given.append(answer(value))
        window.destroy()

    row = ttk.Frame(window)
    row.pack(anchor="e", pady=(18, 0))
    made = []
    for number, (label, value) in enumerate(buttons):
        button = ttk.Button(row, text=label, command=lambda v=value: end(v),
                            style="CompactAccent.TButton" if number == 0 else "Compact.TButton")
        button.pack(side="left", padx=(8 if number else 0, 0))
        button.bind("<Return>", lambda _event, b=button: (b.invoke(), "break")[-1])
        made.append(button)
    for number, button in enumerate(made):
        for key, by in (("<Left>", -1), ("<Right>", 1)):
            button.bind(key, lambda _event, n=number, d=by: made[(n + d) % len(made)].focus_set())
    window.bind("<Escape>", lambda _event: (window.destroy(), "break")[-1])
    if first is not None:
        first.bind("<Return>", lambda _event: (made[0].invoke(), "break")[-1])
    if ready is not None:
        ready(made[0])
    window.update_idletasks()
    over = owner.winfo_toplevel()
    x = over.winfo_rootx() + (over.winfo_width() - window.winfo_reqwidth()) // 2
    y = over.winfo_rooty() + (over.winfo_height() - window.winfo_reqheight()) // 3
    high = window.winfo_reqheight()
    x, y = popup_menu.placed(x, y, window.winfo_reqwidth(), high,
                             popup_menu.screen_room(over, x, y), y + high)
    window.geometry(f"+{x}+{y}")
    window.deiconify()
    window.lift()
    window.grab_set()
    (first or made[0]).focus_force()
    owner.wait_window(window)
    try:
        if before is not None and before.winfo_exists():
            before.focus_set()
    except tk.TclError:         # the app closes
        pass
    return given[0] if given else None


def choose(owner, heading, detail="", buttons=(CLOSE,)):
    """The value of the pressed one of *buttons* ((label, value), the usual one
    first); None when the question was left. *owner*: a widget with colors."""
    return _run(owner, _window(owner, heading, detail), buttons, None, lambda value: value)


def tell(owner, heading, detail=""):
    choose(owner, heading, detail)


def text(owner, heading, detail="", button="OK", initial=""):
    """What was typed, "" for nothing or when the question was left."""
    window = _window(owner, heading, detail)
    typed = tk.StringVar(window, initial)
    entry = ttk.Entry(window, textvariable=typed, width=52)
    entry.pack(fill="x", pady=(12, 0))
    entry.select_range(0, "end")

    def ready(done):
        """Nothing typed: nothing to do."""
        def look(*_args):
            done.state(["!disabled" if typed.get().strip() else "disabled"])
        typed.trace_add("write", look)
        look()

    return _run(owner, window, ((button, True), CANCEL), entry,
                lambda value: typed.get().strip() if value else "", ready) or ""
