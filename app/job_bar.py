"""The line at the bottom of the window: what runs, how far it is, how it ended."""
from __future__ import annotations

from tkinter import ttk

import plain_error
from one_line_label import OneLineLabel


def time_left(seconds):
    if seconds < 60:
        return f"{seconds} s left"
    minutes = round(seconds / 60)
    return f"{minutes} min left" if minutes < 60 else f"{minutes // 60} h {minutes % 60} min left"


def progress_text(name, done, total, eta=0):
    """`Extract Bakery · 13 of 18 files · 72 % · 5 s left`"""
    parts = [name, f"{done:,} of {total:,} files" if total else f"{done:,} files"]
    if total:
        parts.append(f"{min(100, 100 * done // total)} %")
    if eta:
        parts.append(time_left(eta))
    return " · ".join(parts)


def end_text(name, code, stopped, details="", problem=""):
    """`Done: Extract Bakery · 18 files`; *details* is what follows the name,
    *problem* what the job itself said went wrong."""
    if problem and code and not stopped:
        return f"{name} did not finish: {problem}"
    how = "Stopped" if stopped else "Done" if code == 0 else "Ended with problems"
    return f"{how}: {name}{details}"


def problem_in(line):
    """The reason in a job's output *line*, or ""."""
    for start in ("error: ", "unsupported: ", "Could not start job: "):
        if line.startswith(start):
            return plain_error.words(line[len(start):].strip())
    return ""


class JobBar(ttk.Frame):
    """While a job runs: progress, text, Stop. After an extraction: how it
    ended, with Open folder and Details, until it is closed. After saving a
    file: its name, with Show in folder."""

    def __init__(self, parent, on_stop, on_open, on_details, on_show):
        super().__init__(parent, style="MenuBar.TFrame", padding=(8, 3))
        self.columnconfigure(1, weight=1)
        self.progress = ttk.Progressbar(self, mode="determinate", maximum=100, length=200)
        self.progress.grid(row=0, column=0, padx=(0, 10))
        self.text = OneLineLabel(self, text="", style="MenuBarSoft.TLabel", anchor="w")
        self.text.follow_width()
        self.text.grid(row=0, column=1, sticky="ew")
        self._buttons = {
            name: ttk.Button(self, text=label, style="Compact.TButton", command=command)
            for name, label, command in (
                ("stop", "Stop", on_stop), ("open", "Open folder", on_open),
                ("show", "Show in folder", on_show),
                ("details", "Details", on_details), ("close", "×", self.grid_remove))}
        self._buttons["close"].configure(width=3)

    def _show(self, *names):
        for name, button in self._buttons.items():
            button.grid_remove()
            if name in names:
                button.grid(row=0, column=2 + list(self._buttons).index(name), padx=(6, 0))

    def say(self, text):
        self.text.configure(text=text)

    def begin(self, name, details):
        """*details*: offer the log; not when it is open anyway."""
        self.say(f"{name}…")
        self._show("stop", *(("details",) if details else ()))
        self.progress.configure(mode="indeterminate", value=0)
        self.progress.grid()
        self.progress.start(12)
        self.grid()

    def advance(self, percent):
        self.progress.stop()
        self.progress.configure(mode="determinate", value=percent)

    def end(self, text, folder):
        """*folder*: there is one to open."""
        self.progress.stop()
        self.progress.grid_remove()
        self.say(text)
        self._show("details", "close", *(("open",) if folder else ()))

    def saved(self, text):
        """A file was written."""
        self.progress.stop()
        self.progress.grid_remove()
        self.say(text)
        self._show("show", "close")
        self.grid()
