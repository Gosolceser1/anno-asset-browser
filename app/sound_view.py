"""One sound file of the game to listen to."""
from __future__ import annotations

import array
import ctypes
import re
import threading
import tkinter as tk
from tkinter import ttk

import sound_output
from scrub_bar import ScrubBar, position

TICK_MS = 50


def spoken_in(path):
    """"German" for a file in a folder "de_de" (speech in both games lies in one
    folder a language), "" for a sound without one. Windows knows the names."""
    folder = path.replace("\\", "/").split("/")[-2:-1]
    if not folder or not re.fullmatch(r"[a-z]{2}_[a-z]{2}", folder[0].lower()):
        return ""
    name = ctypes.create_unicode_buffer(80)
    try:
        # 0x1001: LOCALE_SENGLISHLANGUAGENAME
        ctypes.windll.kernel32.GetLocaleInfoEx(folder[0].replace("_", "-"), 0x1001, name, 80)
    except (AttributeError, OSError):       # not Windows: the folder's own name
        pass
    return name.value or folder[0]


class ClipFeed:
    """What a ``sound_output.StreamPlayer`` plays: one clip, from any place."""

    def __init__(self, clip):
        self.clip = clip
        self.volume = 1.0
        self.frame = 0
        self._lock = threading.Lock()

    def seek(self, seconds):
        with self._lock:
            self.frame = max(0, min(self.clip.frames, int(seconds * sound_output.OUTPUT_RATE)))

    @property
    def seconds(self):
        return self.frame / sound_output.OUTPUT_RATE

    @property
    def ended(self):
        return self.frame >= self.clip.frames

    def render(self, frames):
        with self._lock:
            part = array.array("h", self.clip.samples[2 * self.frame:2 * (self.frame + frames)])
            self.frame = min(self.clip.frames, self.frame + frames)
        part.frombytes(bytes(4 * frames - 2 * len(part)))
        return part


class SoundView(ttk.Frame):
    def __init__(self, parent, clip, facts, colors, player=sound_output.StreamPlayer):
        super().__init__(parent)
        self.feed = ClipFeed(clip)
        self._make_player, self._player = player, None
        self._playing = False
        self._tick = None
        row = ttk.Frame(self)
        row.pack(fill="x")
        self.button = ttk.Button(row, text="▶  Play", width=10, style="CompactAccent.TButton",
                                 command=self.toggle)
        self.button.pack(side="left")
        self.at = tk.DoubleVar(self, value=0.0)
        self.bar = ScrubBar(row, to=max(clip.seconds, 0.001), variable=self.at,
                            command=self._picked, colors={**colors, "menu_bar": colors["log_bg"]})
        self.bar.configure(width=360)
        self.bar.pack(side="left", padx=12)
        self.time = ttk.Label(row, style="Soft.TLabel", width=16)
        self.time.pack(side="left")
        ttk.Label(self, text=facts, style="Soft.TLabel").pack(anchor="w", pady=(10, 0))
        self.button.bind("<space>", lambda _event: (self.toggle(), "break")[-1])
        self.bind("<Destroy>", self._gone)
        self._show()

    def toggle(self):
        self._playing = not self._playing
        if self._playing:
            if self.feed.ended:
                self.feed.seek(0)
            if self._player is None:
                self._player = self._make_player(self.feed, label="sound file")
        if self._player is not None:
            self._player.set_running(self._playing)
        self._show()

    def _picked(self, _value=None):
        self.feed.seek(self.at.get())
        self._show()

    def _show(self):
        if self._tick is not None:
            self.after_cancel(self._tick)
            self._tick = None
        if self._player is not None and self._player.error:
            self._playing = False
            self.time.configure(text="No sound output")
            self.button.configure(text="▶  Play")
            return
        if self._playing and self.feed.ended:
            self._playing = False
            # Time for what is queued to sound, then the stream rests.
            self.after(700, self._rest)
        self.button.configure(text="❚❚  Pause" if self._playing else "▶  Play")
        self.bar.show(self.feed.seconds)
        self.time.configure(text=position(self.feed.seconds, self.feed.clip.seconds))
        if self._playing:
            self._tick = self.after(TICK_MS, self._show)

    def _rest(self):
        if self._player is not None and not self._playing:
            self._player.set_running(False)

    def _gone(self, event):
        if event.widget is self and self._player is not None:
            player, self._player = self._player, None
            threading.Thread(target=player.close, daemon=True).start()
