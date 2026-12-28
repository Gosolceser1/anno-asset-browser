"""The textures of one line of the card, large, one after the other, over the 3D view."""
from __future__ import annotations

from pathlib import PurePosixPath
from tkinter import ttk

from image_view import ImageView
from one_line_label import OneLineLabel
from tooltip import ToolTip

BACK = "← 3D view"
NOT_READ = "No picture of {} could be read."


class LargeTexture:
    """Over one MeshViewer, whose *on_large_texture*((CFG, path), done) reads one and then
    calls *done*(picture, whether its alpha is data), without a picture when there is none."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.view = None            # the ImageView on show
        self._page = None           # what it is in
        self._shown = None          # (texture_strip.TexturesLine, number) of it
        self._wanted = None         # the one to show
        self._look = None           # which part of it (ImageView.look) when it is the first
        self._reading = None        # the one that is being read
        self._step = 0              # which way the user goes from one to the next

    def state(self):
        """What ``show`` takes to show the same over another view, None for nothing."""
        if self._wanted is None:
            return None
        return (*self._wanted, self._look if self.view is None else self.view.look())

    def is_coming(self):
        """One is being read, and none is on show yet."""
        return self._reading is not None and self.view is None

    def show(self, line, number, look=None, step=0):
        """Show texture *number* of the TexturesLine *line* once it is read; *look* is the part
        of it, None for all. One without a picture is passed over the way that *step* goes."""
        self._wanted, self._look, self._step = (line, number % len(line.files)), look, step
        self._read()

    def close(self):
        """Back to the 3D view."""
        self._wanted = self._shown = None
        if self._page is not None:
            self._page.destroy()
            self._page = self.view = None
            self.viewer.canvas.focus_set()
            self.viewer.cover(False)

    def _read(self):
        """One at a time: of those that an arrow key runs through, only the last counts."""
        if self._reading is None and self._wanted and self.viewer.on_large_texture is not None:
            line, number = self._reading = self._wanted
            self.viewer.on_large_texture(line.files[number], self._ready)

    def _ready(self, picture, solid):
        read, self._reading = self._reading, None
        if not self.viewer.winfo_exists():
            return
        if read != self._wanted:
            self._read()
        elif picture is not None:
            self._put(picture, solid)
        else:
            self._pass_over(*read)

    def _pass_over(self, line, number):
        following = line, (number + self._step) % len(line.files)
        if self._step and following != self._shown:
            self.show(*following, step=self._step)
            return
        self._wanted = self._shown      # there is no other, or it was a click on this one
        if self._shown is None:
            self.viewer._flash_hint(NOT_READ.format(PurePosixPath(line.files[number][1]).name))

    def _put(self, picture, solid):
        """Put *picture* in the place of the one on show."""
        before, look = self._page, self._look if self.view is None else self.view.look()
        line, _number = self._shown = self._wanted
        self._page, self.view = page, view = self._built(*self._shown, picture, solid)
        page.place(x=0, y=0, relwidth=1.0, relheight=1.0)
        if before is None or not line.same_kind:    # all of one material: the same place in each
            view.look_at(look)
        if before is None:
            self.viewer.cover(True)
            return
        page.lower(before)          # until it is drawn
        page.update_idletasks()
        before.destroy()

    def _built(self, line, number, picture, solid):
        """The page with *picture*, which is texture *number* of *line*, under its name and
        the way back; and the ImageView in it."""
        file, count = PurePosixPath(line.files[number][1]), len(line.files)
        page = ttk.Frame(self.viewer, style="MenuBar.TFrame")
        head = ttk.Frame(page, style="MenuBar.TFrame", padding=(8, 4))
        head.pack(side="top", fill="x")
        ttk.Button(head, text=BACK, style="CompactAccent.TButton", command=self.close).pack(
            side="left")
        ttk.Label(head, text=file.name, style="MenuBar.TLabel").pack(side="left", padx=(10, 0))
        folder = OneLineLabel(head, text=f"in {file.parent}", style="MenuBarSoft.TLabel")
        folder.tooltip = ToolTip(folder, "", self.viewer.colors)
        folder.follow_width()
        folder.pack(side="left", fill="x", expand=True, padx=(6, 0))
        view = ImageView(
            page, picture, self.viewer.colors, solid=solid,
            others=(-1, 1, f"{number + 1} of {count}") if count > 1 else None,
            show=lambda step: self.show(line, self._wanted[1] + step, step=step),
            back=self.close)
        view.canvas.bind("<ButtonPress-1>", lambda _event: view.canvas.focus_set(), add="+")
        view.pack(side="top", fill="both", expand=True)
        return page, view
