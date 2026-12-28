"""What a test window shows: a strip that says it is a test, and a panel of numbers beside it.

    import window; banner = window.show(app, "Anno 117", "Town hall", "Catapult attack")
    banner.say("Rebuilding"); banner.at(0.4); banner.gone()

Both are windows of their own over the picture, so pictures taken from the graphics card never
hold them. They are as large as their words need at the scale of the screen; cut_off tells
whether something still does not fit.
"""
import collections
import ctypes
import textwrap
import time
import tkinter as tk
import tkinter.font as tkfont
from ctypes import wintypes

import places

GROUND, TEXT, SOFT, BAR = "#14181f", "#f2f4f8", "#93a0b4", "#3d7bd9"
SLOW = "#e5484d"                # what took too long
WIDE = 620                      # the least width of the strip, at a scale of 100 %
PREVIOUS = 3                    # GetWindow: the window right over that one
OWNER = -8                      # SetWindowLongPtr: the window it always lies over
STAYS = 0x0001 | 0x0002 | 0x0010        # SetWindowPos: its size, its place, and no focus
EDGE, BARS = 20, 64             # from the edges of the picture; so high are the program's own bars


def say_game(app, game):
    """Have the list of games of the program say the *game* that the test opened."""
    for index, (own, _path) in enumerate(getattr(app, "installs", ())):
        if own == game:
            app.install_box.current(index)


def scale_of(app):
    """Pixels for one at a scale of 100 %."""
    return app.winfo_fpixels("1i") / 96.0


def cut_off(top):
    """The words in the window *top* that have less room than they need, or lie outside it."""
    top.update_idletasks()
    found, asked = [], [top]
    while asked:
        one = asked.pop()
        asked += one.winfo_children()
        if isinstance(one, (tk.Label, tk.Button, tk.Canvas)) and (
                one.winfo_width() < one.winfo_reqwidth()
                or one.winfo_height() < one.winfo_reqheight()
                or one.winfo_rootx() + one.winfo_width() > top.winfo_rootx() + top.winfo_width()
                or one.winfo_rooty() + one.winfo_height() > top.winfo_rooty() + top.winfo_height()):
            found.append(one.cget("text") if not isinstance(one, tk.Canvas) else "graph")
    return found


def _top(app, scale):
    """How far down it may begin: under the bars of the program, where it shows them."""
    return app.winfo_rooty() + round((EDGE if getattr(app, "full_view", False) else BARS) * scale)


def _over(app):
    """An empty window without a frame that stays right over the *app*, and with it behind the
    windows that lie over the app: over all windows it looked as if it belonged to those."""
    top = tk.Toplevel(app, bg=GROUND)
    top.withdraw()
    top.overrideredirect(True)
    top.attributes("-alpha", 0.92)
    top.deiconify()
    top.update_idletasks()
    app.bind(places.NEW_FRAME, lambda _event: top.winfo_exists() and _own(top, 0), add="+")
    return top


def _own(top, frame):
    """Have the window *top* belong to that *frame* of the app, 0: to none."""
    ctypes.WinDLL("user32").SetWindowLongPtrW(      # Tk does not do so for such a window
        wintypes.HWND(int(top.wm_frame(), 16)), OWNER, ctypes.c_void_p(frame))


def _right_over(app, top):
    """Put *top* between the *app* and the window that lies over that."""
    top.update_idletasks()
    _own(top, int(app.wm_frame(), 16))
    user, number = ctypes.WinDLL("user32"), int(top.wm_frame(), 16)
    user.GetWindow.restype = ctypes.c_void_p
    before = user.GetWindow(wintypes.HWND(int(app.wm_frame(), 16)), PREVIOUS)
    if before and before != number:
        user.SetWindowPos(wintypes.HWND(number), wintypes.HWND(before), 0, 0, 0, 0, STAYS)


class Banner:
    def __init__(self, app, game, model, what):
        self.app, self.top, self.scale = app, _over(app), scale_of(app)
        family = tkfont.nametofont("TkDefaultFont").actual("family")
        gap = round(18 * self.scale)
        tk.Frame(self.top, bg=GROUND, width=round(WIDE * self.scale), height=1).pack()
        words = tk.Frame(self.top, bg=GROUND)
        words.pack(fill="x", padx=gap, pady=(gap // 2, 0))
        tk.Label(words, text=game, bg=BAR, fg=TEXT, padx=gap // 2,
                 font=(family, 11, "bold")).pack(side="left", padx=(0, gap // 2))
        tk.Label(words, text=f"{model}  \u00b7  {what}", bg=GROUND, fg=TEXT,
                 font=(family, 13, "bold")).pack(side="left")
        self.line = tk.Label(self.top, text="Automatic test", bg=GROUND, fg=SOFT,
                             font=(family, 10))
        self.line.pack(anchor="w", padx=gap, pady=(gap // 4, gap // 2))
        track = tk.Frame(self.top, bg="#242c38", height=max(3, round(4 * self.scale)))
        track.pack(fill="x", side="bottom")
        self.bar = tk.Frame(track, bg=BAR)
        self.bar.place(x=0, y=0, relheight=1.0, relwidth=0.0)
        self.place()
        app.bind("<Configure>", self._moved, add="+")

    def _moved(self, event):
        if event.widget is self.app and self.top.winfo_exists():
            self.app.after_idle(lambda: self.top.winfo_exists() and self.place())

    def place(self):
        app, top = self.app, self.top
        top.update_idletasks()
        top.geometry(f"+{app.winfo_rootx() + (app.winfo_width() - top.winfo_reqwidth()) // 2}"
                     f"+{_top(app, self.scale)}")
        _right_over(app, top)

    def say(self, words):
        self.line.config(text=f"Automatic test  \u00b7  {words}")

    def at(self, share):
        self.bar.place_configure(relwidth=max(0.0, min(1.0, share)))

    def gone(self):
        self.top.destroy()


def show(app, game, model, what):
    say_game(app, game.split()[-1])
    app.title(f"TEST - {game} - {model} - {what}")
    return Banner(app, game, model, what)


class Panel:
    """For whoever reads the test: times, phase, light, dust, memory, errors, and sudden changes.

    ``panel.frame(ms, phase=..., left=..., ...)`` after each picture; ``panel.picture(image)`` now
    and then keeps the last seconds and looks for jumps in brightness, which costs time: leave it
    out where the speed is measured.
    """
    KEPT, SLOW, JUMP = 240, 33.0, 3.0
    FULL = 70.0                 # ms that fill the graph
    LONG = 36                   # letters in a line; longer ones go on in the next

    def __init__(self, app, folder):
        self.app, self.folder = app, folder
        self.times = collections.deque(maxlen=self.KEPT)
        self.pictures = collections.deque(maxlen=24)
        self.jumps, self.errors, self.worst, self._drawn, self._mean = [], 0, 0.0, 0.0, None
        self.top, self.scale, self._lines = _over(app), scale_of(app), 0
        gap = round(12 * self.scale)
        self.words = tk.Label(self.top, bg=GROUND, fg=TEXT, justify="left", anchor="nw",
                              width=self.LONG, font=("Consolas", 10))
        self.wide, self.high = self.words.winfo_reqwidth(), round(84 * self.scale)
        self.graph = tk.Canvas(self.top, width=self.wide, height=self.high, bg="#0d1016",
                               highlightthickness=0)
        self.rate = tk.Label(self.top, bg=GROUND, fg=TEXT, anchor="w", text="-",
                             font=(tkfont.nametofont("TkDefaultFont").actual("family"), 26, "bold"))
        self.rate.pack(fill="x", padx=gap, pady=(gap // 2, 0))
        self.told = tk.Label(self.top, bg=GROUND, fg=SOFT, justify="left", anchor="w",
                             font=("Consolas", 10), width=self.LONG)
        self.told.pack(padx=gap)
        self.graph.pack(padx=gap, pady=(gap // 2, gap // 2))
        self.words.pack(padx=gap)
        tk.Button(self.top, text="Save the last seconds", command=self.save, bg="#242c38",
                  fg=TEXT, relief="flat", activebackground=BAR).pack(fill="x", padx=gap, pady=gap)
        self._place()
        app.bind("<Configure>", self._moved, add="+")

    def _moved(self, event):
        if event.widget is self.app and self.top.winfo_exists():
            self.app.after_idle(lambda: self.top.winfo_exists() and self._place())

    def _place(self):
        """At the right edge of the picture, as large as it has to be."""
        app, top, edge = self.app, self.top, round(EDGE * self.scale)
        top.update_idletasks()
        top.geometry(f"+{app.winfo_rootx() + app.winfo_width() - top.winfo_reqwidth() - edge}"
                     f"+{_top(app, self.scale)}")
        _right_over(app, top)

    def frame(self, ms, seen=None, why="", **values):
        """*seen*: the screen_times.Seen of the last seconds; without it, for the reason *why*,
        the panel tells the times at which the program gave its pictures away."""
        self.times.append(ms)
        self.worst = max(self.worst, ms)
        now = time.perf_counter()
        if now - self._drawn < 0.25:        # four times a second is enough to read
            return
        self._drawn = now
        gaps = seen.gaps if seen is not None else ()
        self._headline(seen if gaps else None, why)
        self._draw((gaps or tuple(self.times))[-self.KEPT:])
        middle = sorted(self.times)[len(self.times) // 2]
        rows = {"picture": f"{middle:.1f} ms, worst {self.worst:.0f} ms", **values,
                "memory": f"{_memory():.1f} GB", "errors": self.errors, "jumps": len(self.jumps)}
        lines = []
        for name, value in rows.items():
            first, *rest = textwrap.wrap(str(value), self.LONG - 11) or [""]
            lines += [f"{name:<10} {first}", *(" " * 11 + more for more in rest)]
        self.words.config(text="\n".join(lines))
        if len(lines) != self._lines:       # else it is where it was, and as large
            self._lines = len(lines)
            self._place()

    def _headline(self, seen, why):
        if seen is None:
            self.rate.config(text="-", fg=SOFT)
            self.told.config(text=textwrap.shorten(why or "nothing new on the screen", self.LONG))
            return
        slow = 1000.0 / seen.worst > self.SLOW
        self.rate.config(text=f"{seen.rate:.0f} a second", fg=SLOW if slow else TEXT)
        self.told.config(text=f"on the screen, slowest 1 % {seen.worst:.0f}\n"
                              f"longest wait {max(seen.gaps):.0f} ms")

    def _draw(self, times):
        """The ms between the pictures, the newest at the right."""
        self.graph.delete("all")
        step, up = self.wide / self.KEPT, self.high / self.FULL
        hill = [0, self.high]               # one shape: a line for each took time itself
        for at, one in enumerate(times):
            top = self.high - min(self.FULL, one) * up
            hill += [at * step, top, (at + 1) * step, top]
            if one > self.SLOW:
                self.graph.create_line(at * step, self.high, at * step, top, fill=SLOW,
                                       width=max(1, round(step)))
        shape = self.graph.create_polygon(*hill, len(times) * step, self.high, fill=BAR)
        self.graph.tag_lower(shape)
        for each, words in ((1000 / 60, "60 a second"), (1000 / 30, "30")):
            high = self.high - each * up
            self.graph.create_line(0, high, self.wide, high, fill="#4b5666")
            self.graph.create_text(self.wide - 3, high - 1, text=words, anchor="se", fill=SOFT,
                                   font=("Consolas", 8))

    def picture(self, image, label=""):
        from PIL import ImageStat
        small = image.convert("RGB").resize((960, 540))
        self.pictures.append((label, small))
        mean = sum(ImageStat.Stat(small).mean) / 3.0
        if self._mean is not None and abs(mean - self._mean) > self.JUMP:
            self.jumps.append((label, self._mean, mean))
            self.graph.config(bg="#5a1a1d")
            self.app.after(400, lambda: self.graph.winfo_exists() and self.graph.config(
                bg="#0d1016"))
        self._mean = mean

    def save(self):
        import os
        for number, (label, image) in enumerate(self.pictures):
            image.save(os.path.join(self.folder, f"last_{number:02d}_{label}.png"))

    def gone(self):
        self.top.destroy()


def _memory():
    """GB of this program."""
    class Counters(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD),
                    *((name, ctypes.c_size_t) for name in "abcdefgh")]
    found = Counters(cb=ctypes.sizeof(Counters))
    kernel = ctypes.WinDLL("kernel32")
    kernel.GetCurrentProcess.restype = wintypes.HANDLE
    kernel.K32GetProcessMemoryInfo.argtypes = wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD
    kernel.K32GetProcessMemoryInfo(kernel.GetCurrentProcess(), ctypes.byref(found), found.cb)
    return found.b / 2 ** 30
