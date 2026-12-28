"""The position slider of the player bar: a thin line with a knob."""
from __future__ import annotations

import tkinter as tk

import open_history
from ui_fonts import sized

HEIGHT = 20
LINE = 4
KNOB = 6         # radius
LAST = 0.999     # of the whole: at its very end a loop is at its start again
SHORT = 10.0     # seconds: a clip up to this long is read in tenths


def clock(seconds, whole):
    """*seconds* as players write them, "2:05"; tenths when the *whole* is short."""
    if whole < SHORT:
        return f"{seconds:.1f}"
    minutes, left = divmod(int(seconds), 60)
    hours, minutes = divmod(minutes, 60)
    return f"{hours}:{minutes:02}:{left:02}" if hours else f"{minutes}:{left:02}"


def position(seconds, whole):
    """Where a clip of *whole* seconds is: "0:42 / 2:05" or "1.3 / 4.0 s"."""
    return (f"{clock(seconds, whole)} / {clock(whole, whole)}"
            + (" s" if whole < SHORT else ""))


def key_step(key, value, to):
    """The position after *key*: a second (a twentieth of a short clip), a
    tenth of the whole, or an end. None for any other key."""
    small = min(1.0, to / 20)
    moved = {"Left": value - small, "Right": value + small, "Prior": value - to / 10,
             "Next": value + to / 10, "Home": 0.0, "End": to}.get(key)
    return None if moved is None else min(to, max(0.0, moved))


def share_at(x, width):
    """Position 0 to 1 of canvas *x* on a slider *width* pixels wide."""
    room = max(1, width - 2 * KNOB)
    return min(1.0, max(0.0, (x - KNOB) / room))


class ScrubBar(tk.Canvas):
    """Shows *variable* between 0 and *to*; *command* gets the picked value.

    *held*(True) is called when the user takes the knob and *held*(False) when
    it is let go. Over the pointer stands the time that a click there goes to."""

    ringed = True       # focus_ring: shows where the keyboard is

    def __init__(self, parent, *, to, variable, command, colors,
                 held=lambda _taken: None):
        super().__init__(parent, height=HEIGHT, width=60, highlightthickness=0,
                         borderwidth=0, cursor="hand2", takefocus=1)
        self.to = to
        self.command = command
        self.held = held
        self._bubble = self._bubble_text = None
        self._shown = None
        self._value = float(variable.get())
        # The view retires the variable itself, so it is only written here.
        self._variable = variable
        self._track = self.create_line(0, 0, 0, 0, width=LINE, capstyle="round")
        self._done = self.create_line(0, 0, 0, 0, width=LINE, capstyle="round")
        self._knob = self.create_oval(0, 0, 0, 0, width=0)
        self.apply_theme(colors)
        self.bind("<Configure>", lambda _event: self._place(force=True))
        self.bind("<Button-1>", self._take)
        self.bind("<B1-Motion>", self._pick)
        self.bind("<ButtonRelease-1>", self._let_go)
        self.bind("<Motion>", self._point)
        self.bind("<Leave>", self._point_no_more)
        self.bind("<Unmap>", self._point_no_more)
        self.bind("<Destroy>", self._point_no_more)
        self.bind("<Key>", self._press)
        open_history.let_through(self)

    def apply_theme(self, colors):
        self.configure(bg=colors.get("menu_bar", colors.get("panel", "#161d26")))
        self._colors = colors
        accent = colors.get("accent", "#3d7ea6")
        self.itemconfigure(self._track, fill=colors.get("border", "#373e48"))
        self.itemconfigure(self._done, fill=accent)
        self.itemconfigure(self._knob, fill=colors.get("fg", "#d7dee8"))

    def show(self, value):
        self._value = value
        self._place()

    def _press(self, event):
        value = key_step(event.keysym, self._value, self.to)
        if value is None:
            return None
        self.held(True)
        self._go(value)
        self.held(False)
        return "break"      # Home and the arrows mean other things in the view

    def _take(self, event):
        self.held(True)
        self._pick(event)

    def _let_go(self, event):
        self.held(False)
        if not (0 <= event.x < self.winfo_width() and 0 <= event.y < self.winfo_height()):
            self._point_no_more()

    def _pick(self, event):
        self._go(share_at(event.x, self.winfo_width()) * self.to)
        self._point(event)

    def _point(self, event):
        """The time under the pointer, in a small box over it."""
        x = min(self.winfo_width() - KNOB, max(KNOB, event.x))
        if self._bubble is None:
            self._bubble = tk.Toplevel(self)
            self._bubble.wm_overrideredirect(True)
            self._bubble.attributes("-topmost", True)
            self._bubble_text = tk.Label(
                self._bubble, padx=6, pady=2, highlightthickness=1,
                bg=self._colors.get("panel"), fg=self._colors.get("fg"),
                highlightbackground=self._colors.get("border"),
                font=sized("TkDefaultFont", 9))
            self._bubble_text.pack()
        self._bubble_text.configure(text=clock(
            share_at(x, self.winfo_width()) * self.to, self.to))
        width, height = self._bubble_text.winfo_reqwidth(), self._bubble_text.winfo_reqheight()
        self._bubble.wm_geometry(
            f"+{self.winfo_rootx() + x - width // 2}+{self.winfo_rooty() - height - 4}")

    def _point_no_more(self, _event=None):
        bubble, self._bubble = self._bubble, None
        if bubble is not None:
            bubble.destroy()

    def _go(self, value):
        value = min(value, self.to * LAST)
        self._variable.set(value)
        self.show(value)
        self.command(value)

    def _place(self, force=False):
        width, middle = self.winfo_width(), HEIGHT // 2
        share = min(1.0, max(0.0, self._value / self.to)) if self.to else 0.0
        x = round(KNOB + share * max(1, width - 2 * KNOB))
        if x == self._shown and not force:
            return          # most frames of a long clip move it less than a pixel
        self._shown = x
        self.coords(self._track, KNOB, middle, width - KNOB, middle)
        self.coords(self._done, KNOB, middle, x, middle)
        self.coords(self._knob, x - KNOB, middle - KNOB, x + KNOB, middle + KNOB)
