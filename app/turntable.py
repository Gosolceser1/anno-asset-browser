"""The turntable: the exploded view turns slowly by itself, to show a model from
all sides. How fast is the viewer's own choice, no value of the games."""
from __future__ import annotations

import math
import time
from tkinter import ttk

ROUND_SECONDS = 45.0
LONGEST_STEP = 0.1          # seconds: a slow frame does not make it jump
HIDDEN_MS = 500             # how often to look whether the view shows again
TIP = "Turn the model slowly by itself (T). It waits while you drag."


class Turntable:
    """The turntable of one MeshViewer, asked before and after each frame."""

    def __init__(self, viewer):
        self.viewer = viewer
        self.on = False
        self.button = None
        self._last = self._wait = None

    def build(self, bar, button_style):
        self.button = ttk.Button(bar, text="Turn", width=5, style=button_style,
                                 command=self.switch)
        self.button.pack(side="left", padx=(4, 0))
        self.viewer._tip(self.button, TIP)

    def switch(self, on=None):
        """Turn it *on* or off; None: the other way round."""
        self.on = not self.on if on is None else on
        self._last = None
        if self.button is not None:
            self.button.configure(text="Stop" if self.on else "Turn")
        if self.on:
            self.viewer._schedule_drag_render()

    def before_frame(self, now=None):
        """Turn the camera on to the moment *now* (seconds)."""
        if not self.on:
            return
        now = time.perf_counter() if now is None else now
        if self._last is not None and self.viewer.drag is None:
            step = min(LONGEST_STEP, now - self._last) / ROUND_SECONDS
            self.viewer.yaw += step * math.tau
        self._last = now

    def after_frame(self):
        """Ask for the next frame, if the picture does not play anyway."""
        if not self.on or self.viewer.is_moving():
            return
        if self.viewer._viewer_visible():
            self.viewer._schedule_drag_render()
        elif self._wait is None:
            self._wait = self.viewer.after(HIDDEN_MS, self._look)

    def _look(self):
        self._wait = None
        if not self.viewer._destroyed:
            self.after_frame()

    def close(self):
        """The view is destroyed."""
        self.on = False
        if self._wait is not None:
            self.viewer.after_cancel(self._wait)
            self._wait = None
