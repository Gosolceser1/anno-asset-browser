"""A line of times over the 3D picture, switched on under View > Inspect: how many pictures
come, what one costs Python and the graphics card, and what the Rust parts take of it.

It asks for nothing that a picture would wait for. bottleneck.py finds out what holds the
pictures up; this only shows how they come.
"""
from __future__ import annotations

import ctypes
import os
import sys
import time
import tkinter.font as tkfont
from ctypes import wintypes

import card_load
import name_tag
import rust_library
import thread_watch

EVERY = 0.5             # seconds that one line sums up: shorter ones cannot be read
RESTS = 0.25            # seconds without a picture: nothing moved, so that is not counted
EDGE = 12               # pixels from the upper right corner
AREAS = {"picture": "people", "crowd": "crowd", "cloth": "cloth", "effects": "effects",
         "files": "files"}      # library of rust/ -> its name in the line
NOTHING_YET = "Times come as soon as something moves"


class RustTimes:
    """What the compiled parts take, on all threads (rust/bridge/src/spent.rs)."""

    def __init__(self, folder=rust_library.FOLDER):
        self._folder = folder
        self._before = {}

    def _calls(self):
        """The counts of the libraries that are in use: none is loaded for this."""
        if sys.platform != "win32":
            return {}
        handle_of = ctypes.WinDLL("kernel32").GetModuleHandleW
        handle_of.restype, handle_of.argtypes = wintypes.HMODULE, (wintypes.LPCWSTR,)
        found = {}
        for area in AREAS:
            path = os.path.join(self._folder, f"anno_{area}.dll")
            handle = handle_of(path)
            count = handle and getattr(ctypes.CDLL(path, handle=handle), "anno_spent", None)
            if count:                       # an older library does not count
                count.restype, count.argtypes = ctypes.c_uint64, (ctypes.c_bool,)
                found[area] = count
        return found

    def take(self, counts=True):
        """{area: seconds since the last take()} of those that count since then. *counts*:
        whether they go on."""
        now = {area: count(counts) for area, count in self._calls().items()}
        taken = {area: (spent - self._before[area]) * 1e-9
                 for area, spent in now.items() if area in self._before}
        self._before = now if counts else {}
        return taken


class SpeedLine:
    """The line of one viewer."""

    def __init__(self, viewer, clock=time.perf_counter):
        self._viewer, self._clock = viewer, clock
        self.on, self._load, self._away = False, None, False
        self._rust = RustTimes()
        self._tag, self.text = None, NOTHING_YET

    def switch(self, on):
        if on == self.on:
            return
        self.on, self.text = on, NOTHING_YET
        if on:
            self._worked, self._load = thread_watch.Worked(), card_load.CardLoad()
            self._begin(self._clock())
        else:
            self._load.close()
            self._rust.take(counts=False)
            self._load = self._tag = None

    def _begin(self, now):
        self._since = self._last = now
        self._pictures, self._work = 0, self._worked()
        self._rust.take()
        self._load.shares()

    def picture(self):
        """One was drawn just now."""
        if not self.on:
            return
        now, last = self._clock(), self._last
        self._last = now
        if now - last > RESTS:
            self._begin(now)
            return
        self._pictures += 1
        if now - self._since >= EVERY:
            self.text = told((now - self._since) / self._pictures,
                             (self._worked() - self._work) / self._pictures,
                             (self._load.shares() or {}).get("3D"),
                             {area: spent / self._pictures
                              for area, spent in self._rust.take().items()})
            self._since, self._pictures, self._work = now, 0, self._worked()

    def tags(self, width):
        """The line for a picture that is *width* pixels wide (gl_name_tags)."""
        if not self.on or self._away:
            return []
        if self._tag is None or self._tag.text != self.text:
            colors = self._viewer.colors
            font = tkfont.Font(root=self._viewer, font="TkDefaultFont")
            self._tag = name_tag.Tag(self.text, font, colors["fg"], colors["bg"])
        return [(self._tag, (max(0, width - self._tag.width - EDGE), EDGE))]


def without(viewer, capture):
    """*capture*(), a picture of *viewer*'s view, without this line in it."""
    line = getattr(viewer, "speed_line", None)
    if not isinstance(line, SpeedLine) or not line.on:
        return capture()
    line._away = True
    try:
        viewer.render()
        return capture()
    finally:
        line._away = False
        viewer.render()


def told(every, python, card, rust):
    """The line: *every*, *python* and what is in *rust* in seconds for one picture; *card*: the
    share of the time that the graphics card worked, None where Windows does not say."""
    parts = [f"{1.0 / every:.0f} pictures a second", f"one every {_ms(every)}",
             f"Python {_ms(python)}"]
    if card is not None:
        parts.append(f"card {_ms(card * every)}")
    if rust:
        took = [f"{AREAS[area]} {_ms(spent)}" for area, spent in rust.items() if spent]
        parts.append("Rust: " + (", ".join(took) or "nothing to do"))
    else:
        parts.append("Rust: not in use")
    return "  ·  ".join(parts)


def _ms(seconds):
    return f"{seconds * 1000.0:.{1 if seconds >= 0.001 else 2}f} ms"
