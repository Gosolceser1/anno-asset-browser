"""One picture to look at closely: the wheel zooms, dragging moves, and each
colour channel can be seen alone (Anno packs data in them)."""
from __future__ import annotations

import tkinter as tk
from tkinter import ttk

import open_history
import tooltip
from one_line_label import OneLineLabel

LARGEST = 4096          # pixels a side that are kept; a larger picture is reduced
STEP = 1.25             # one turn of the wheel
CLOSEST = 32.0          # screen pixels per picture pixel
HELP = "Wheel: zoom · Drag: move · Double-click: fit · Ctrl+C: copy"


def fitted(width, height, room_w, room_h):
    """Zoom at which the whole picture shows; a small one is not blown up
    more than four times."""
    return min(room_w / width, room_h / height, 4.0)


def zoomed(zoom, left, top, x, y, factor, least):
    """New (zoom, left, top) so that what is under *x*, *y* stays there.
    *left*, *top*: where the picture's corner is on screen."""
    new = min(CLOSEST, max(least, zoom * factor))
    return new, x - (x - left) * new / zoom, y - (y - top) * new / zoom


def kept_in_view(corner, length, room):
    """The picture's corner so that it is centred, or leaves no empty edge."""
    if length <= room:
        return (room - length) / 2
    return min(0.0, max(room - length, corner))


def channels(image):
    """The choices for *image*: alpha only when it says something."""
    names = ["All", "R", "G", "B"]
    if "A" in image.getbands() and image.getchannel("A").getextrema() != (255, 255):
        names.append("A")
    return names


class ImageView(ttk.Frame):
    def __init__(self, parent, image, colors, solid=False, others=None, show=None, back=None):
        """*solid*: alpha is data, so "All" shows the colours without it.
        *others*: (path before, path after, place in words); *show* opens one."""
        super().__init__(parent, style="MenuBar.TFrame")
        self._image = image if image.mode == "RGBA" else image.convert("RGBA")
        self._source = getattr(image, "anno_source", image.size)
        self._zoom, self._left, self._top = 1.0, 0.0, 0.0
        self._fits = True           # follows the window until it is zoomed
        self._solid = solid
        self._drag = None
        self._job = None
        self._photo = None
        self.canvas = tk.Canvas(self, highlightthickness=0, borderwidth=0, cursor="fleur")
        bar = ttk.Frame(self, style="MenuBar.TFrame", padding=(8, 4))
        bar.pack(side="bottom", fill="x")
        self.canvas.pack(side="top", fill="both", expand=True)
        if others is not None:
            before, after, place = others
            for text, path, key in (("‹", before, "<Left>"), ("›", after, "<Right>")):
                ttk.Button(bar, text=text, width=3, style="Compact.TButton",
                           command=lambda p=path: show(p)).pack(side="left", padx=(0, 2))
                self.canvas.bind(key, lambda _event, p=path: show(p))
            open_history.let_through(self.canvas)
            ttk.Label(bar, text=place, style="MenuBarSoft.TLabel").pack(side="left", padx=(4, 14))
            self.canvas.focus_set()     # the arrow keys work at once
        self._buttons = {}
        for name in channels(self._image):
            self._buttons[name] = ttk.Button(bar, text=name, width=4 if name == "All" else 3,
                                             command=lambda n=name: self.show_channel(n))
            self._buttons[name].pack(side="left", padx=(0, 1))
        ttk.Button(bar, text="Fit", style="Compact.TButton", command=self.fit).pack(side="right")
        ttk.Button(bar, text="1:1", style="Compact.TButton",
                   command=lambda: self.zoom_to(1.0)).pack(side="right", padx=4)
        self._facts = ttk.Label(bar, style="MenuBarSoft.TLabel")
        self._facts.pack(side="right", padx=(0, 8))
        self._help = OneLineLabel(bar, text=HELP + (" · Esc: back" if back else ""),
                                  style="MenuBarSoft.TLabel")
        self._help.tooltip = tooltip.ToolTip(self._help, "", colors)
        self._help.follow_width()
        # The last to get room: a narrow window cuts the help and not the buttons.
        self._help.pack(side="left", fill="x", expand=True, padx=(14, 8))
        if back is not None:            # to the pictures it was opened from
            def leave(_event):
                if not tooltip.dismiss():       # Esc puts a hint away first
                    back()
                return "break"
            self.canvas.focus_set()
            for key in ("<Escape>", "<BackSpace>"):
                self.canvas.bind(key, leave)
        self.canvas.bind("<Configure>", self._resized)
        self.canvas.bind("<MouseWheel>", lambda event: self._wheel(event, event.delta > 0))
        self.canvas.bind("<Button-4>", lambda event: self._wheel(event, True))
        self.canvas.bind("<Button-5>", lambda event: self._wheel(event, False))
        self.canvas.bind("<ButtonPress-1>", self._grab)
        self.canvas.bind("<B1-Motion>", self._move)
        self.canvas.bind("<Double-Button-1>", lambda _event: self.fit())
        self.apply_theme(colors)
        self.show_channel("All")

    def apply_theme(self, colors):
        self.canvas.configure(background=colors["log_bg"])
        self._help.tooltip.colors = colors
        self._backdrop = tuple(value // 257 for value in self.winfo_rgb(colors["log_bg"]))
        if self._photo is not None:
            self.show_channel(self._channel)

    def show_channel(self, name):
        from PIL import Image
        self._channel = name
        for other, button in self._buttons.items():
            button.configure(style="SegActive.TButton" if other == name else "Seg.TButton")
        if name == "All" and self._solid:
            self._shown = self._image.convert("RGB")
        elif name == "All":
            self._shown = Image.new("RGBA", self._image.size, (*self._backdrop, 255))
            self._shown.alpha_composite(self._image)
            self._shown = self._shown.convert("RGB")
        else:
            self._shown = self._image.getchannel(name)
        self._later()

    def picture(self):
        """What Copy picture takes: the whole picture, as the chosen channel."""
        return self._image if self._channel == "All" and not self._solid else self._shown

    def _least(self):
        room = self.canvas.winfo_width(), self.canvas.winfo_height()
        return min(1.0, fitted(*self._image.size, *room))

    def fit(self):
        self._fits = True
        self._later()

    def look(self):
        """Which part of the picture is on show, for ``look_at``; None for all of it."""
        return None if self._fits else (self._zoom * self._image.width, self._left, self._top)

    def look_at(self, look):
        """Show what ``look`` told of another picture, of the same place in this one."""
        if look is not None:
            width, self._left, self._top = look
            self._zoom, self._fits = width / self._image.width, False
            self._later()

    def zoom_to(self, percent):
        """*percent*: 1.0 is one screen pixel for each pixel of the game's file."""
        zoom = percent * self._source[0] / self._image.width
        self._zoom_at(self.canvas.winfo_width() / 2, self.canvas.winfo_height() / 2,
                      zoom / self._zoom)

    def _wheel(self, event, closer):
        self._zoom_at(event.x, event.y, STEP if closer else 1 / STEP)
        return "break"

    def _zoom_at(self, x, y, factor):
        self._zoom, self._left, self._top = zoomed(
            self._zoom, self._left, self._top, x, y, factor, self._least())
        self._fits = self._zoom <= self._least()
        self._later()

    def _grab(self, event):
        self._drag = event.x - self._left, event.y - self._top

    def _move(self, event):
        if self._drag is not None:
            self._left, self._top = event.x - self._drag[0], event.y - self._drag[1]
            self._later()

    def _resized(self, _event):
        self._later()

    def _later(self):
        if self._job is None:
            self._job = self.after_idle(self._draw)

    def _draw(self):
        from PIL import Image, ImageTk
        self._job = None
        room_w, room_h = self.canvas.winfo_width(), self.canvas.winfo_height()
        if room_w < 2 or room_h < 2:
            return
        width, height = self._image.size
        if self._fits:
            self._zoom = fitted(width, height, room_w, room_h)
        zoom = self._zoom
        self._left = kept_in_view(self._left, width * zoom, room_w)
        self._top = kept_in_view(self._top, height * zoom, room_h)
        # Only the part on screen is scaled, whole picture pixels at its edges.
        x0, y0 = int(max(0, -self._left / zoom)), int(max(0, -self._top / zoom))
        x1 = min(width, int((room_w - self._left) / zoom) + 1)
        y1 = min(height, int((room_h - self._top) / zoom) + 1)
        size = max(1, round((x1 - x0) * zoom)), max(1, round((y1 - y0) * zoom))
        # Close up the pixels stay sharp squares: this is for looking at them.
        how = Image.Resampling.NEAREST if zoom >= 2 else Image.Resampling.BILINEAR
        self._photo = ImageTk.PhotoImage(
            self._shown.resize(size, how, box=(x0, y0, x1, y1), reducing_gap=2.0), master=self)
        self.canvas.delete("all")
        self.canvas.create_image(round(self._left + x0 * zoom), round(self._top + y0 * zoom),
                                 image=self._photo, anchor="nw")
        percent = 100 * zoom * width / self._source[0]
        self._facts.configure(text=f"{self._source[0]} × {self._source[1]} · {percent:.0f} %")
