"""When the pictures of a test really came to the screen, and how the graphics card is.

All the work is done by a program of its own beside the test, tools/dev/anno_screen.exe
(rust/screen): Windows tells it when the screen changed, and it needs no special rights. Here it
is only started, told when the test gave a picture away, and listened to.

    python tools/dev/tracing/screen_times.py <window handle> <seconds>      watches a window
"""
from __future__ import annotations

import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import NamedTuple

WATCHER = Path(__file__).resolve().parents[1] / "anno_screen.exe"
NO_WINDOW = 0x08000000


class Seen(NamedTuple):
    """The last seconds: pictures a second on the screen, the same for the slowest 1 of 100, and
    the ms between the pictures."""
    rate: float = 0.0
    worst: float = 0.0
    gaps: tuple = ()


class ScreenTimes:
    """Of the window with that *handle* from now until ``close``. ``seen``, ``card`` and ``why``
    (what does not work) are always the last that is known."""

    def __init__(self, handle):
        self.seen, self.card, self.why, self._told = Seen(), "", "", []
        try:
            self._watcher = subprocess.Popen(
                [str(WATCHER), str(handle)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, text=True, bufsize=1, creationflags=NO_WINDOW)
        except OSError as error:
            self._watcher, self.why = None, str(error)
            return
        self._reader = threading.Thread(target=self._read, daemon=True)
        self._reader.start()

    def _read(self):
        for line in self._watcher.stdout:
            what, _, words = line.rstrip("\n").partition(" ")
            if what == "now":
                rate, worst, *gaps = map(float, words.split())
                self.seen = Seen(rate, worst, tuple(gaps))
            elif what == "card":
                self.card = words.replace(" C", " \u00b0C", 1)
            elif what == "told":
                self._told.append(words)
            else:
                self.why = words

    def gave(self, at):
        """The test gave a picture away at that second of time.perf_counter."""
        self._say(f"{at:.7f}")

    def _say(self, line):
        if self._watcher is not None and not self.why:
            try:
                self._watcher.stdin.write(line + "\n")
            except OSError as error:
                self.why = str(error)

    def close(self, folder=None):
        """The lines that sum it up; with *folder* all pictures go to its screen.csv."""
        if self._watcher is not None:
            time.sleep(0.1)                     # the last picture is still on its way
            if folder is not None:
                self._say(f"table {Path(folder) / 'screen.csv'}")
            try:
                self._watcher.stdin.close()
                self._watcher.wait(5.0)
            except (OSError, subprocess.TimeoutExpired) as error:
                self.why = str(error)
                self._watcher.kill()
            self._reader.join(5.0)
        return ([f"screen: {self.why}"] if self.why else []) + self._told


if __name__ == "__main__":
    watched = ScreenTimes(int(sys.argv[1]))
    time.sleep(float(sys.argv[2]))
    print(*watched.close(), sep="\n")
    print(f"at the end {watched.seen.rate:.1f} pictures a second, the slowest 1 of 100 "
          f"{watched.seen.worst:.1f}; card {watched.card}")
