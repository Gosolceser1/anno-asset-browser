"""A narrow column beside a Tk list with one icon per row: a Listbox itself
can only show text."""
from __future__ import annotations

import tkinter as tk

SIZE = 16


class ListIcons(tk.Canvas):
    def __init__(self, parent, listbox, ask):
        """*ask*(row index, done): calls done(picture) if that row has an icon."""
        super().__init__(parent, width=SIZE + 6, highlightthickness=0, borderwidth=0,
                         background=listbox.cget("background"))
        self._list, self._ask = listbox, ask
        self._job = None
        self._drawing = 0
        listbox.bind("<Configure>", self.refresh, add="+")
        for event in ("<MouseWheel>", "<Button-4>", "<Button-5>"):
            self.bind(event, self._pass_wheel)

    def _pass_wheel(self, event):
        self._list.event_generate("<MouseWheel>", delta=event.delta)

    def refresh(self, _event=None):
        """The rows moved or changed; many calls in a row draw once."""
        if self._job is None:
            self._job = self.after_idle(self._draw)

    def _draw(self):
        self._job = None
        self._drawing += 1
        self.delete("all")
        self.configure(background=self._list.cget("background"))
        if not self._list.size():
            return
        for index in range(self._list.nearest(0), self._list.nearest(self._list.winfo_height()) + 1):
            box = self._list.bbox(index)
            if box:
                middle = box[1] + box[3] // 2
                self._ask(index, lambda picture, y=middle, now=self._drawing:
                          self._put(now, y, picture))

    def _put(self, drawing, y, picture):
        """An icon came; the list may have moved on since it was asked for."""
        if drawing == self._drawing and self.winfo_exists():
            self.create_image(3 + SIZE // 2, y, image=picture)
