"""Finds the code that makes frames slow: a diagnostic of the viewer, off by default.

Every third frame is only timed: how long it took, what each drawing pass cost Python
(frame_passes) and how long the viewer did nothing. In every third one the graphics card is
timed pass by pass. These are the numbers to go by. Python's own profiler watches the others and
names the functions that cost the most,
by file and line, with how often a frame calls them. Watching costs time itself, so those
milliseconds are too high; their order is what counts. No frame waits for its moment on the
screen meanwhile (screen_pace), or that would count as slow.

The report begins with the answer: whether Python, the graphics card or a wait holds the
frames up, where, and whether other programs were busy, which spoils every number.
"""
from __future__ import annotations

import cProfile
import gc
import os
import time
from collections import Counter

import frame_passes
import processor_load
import screen_pace

SLOW = 25.0             # milliseconds: under 40 frames a second
LISTED = 45             # functions in a list
WORST = 5               # frames that are listed one by one
NAME = "slow_frames.txt"
OTHERS = 0.2            # of the processor: with other programs that busy, measure again
BEHIND = 0.15           # of a frame: with the card done that much later, it is what is slow
MANY_DRAWS = 300        # a pass that asks for more spends its time on asking


def place(code):
    """What cProfile's *code* is called: "function  file.py:line"."""
    if isinstance(code, str):       # built in
        return code.strip("<>")
    return f"{code.co_name}  {os.path.basename(code.co_filename)}:{code.co_firstlineno}"


class Costs:
    """The time of some frames by function."""

    def __init__(self):
        self.frames = 0
        self.calls, self.own, self.whole = Counter(), Counter(), Counter()

    def add(self, stats):
        self.frames += 1
        for entry in stats:
            if getattr(entry.code, "co_filename", None) == frame_passes.__file__:
                continue                # the debugger itself
            name = place(entry.code)
            self.calls[name] += entry.callcount
            self.own[name] += entry.inlinetime
            self.whole[name] += entry.totaltime

    def lines(self, by, listed=LISTED):
        """The functions that cost most *by* ``own`` or ``whole``, each per frame."""
        frames = max(1, self.frames)
        yield "  own ms  with calls  times a frame  function"
        for name, _seconds in getattr(self, by).most_common(listed):
            own, whole = (1000 * of[name] / frames for of in (self.own, self.whole))
            yield f"{own:8.2f}  {whole:10.2f}  {self.calls[name] / frames:13.1f}  {name}"


class FrameTrace:
    """Watches the frames of one viewer from start() to stop()."""

    def __init__(self):
        self.on = False
        self._clear()

    def _clear(self):
        self.every, self.slow = Costs(), Costs()
        self.took = []              # milliseconds of each frame
        self.worst = []             # (milliseconds, seconds since the start, its Costs)
        self.cleanings = []         # milliseconds of each run of Python's memory cleaning
        self.plain = []             # milliseconds of the frames that were only timed
        self.apart = []             # from the beginning of each of those to the next frame's
        self.passes, self.load, self.busy = frame_passes.Passes(), None, None
        self._last = None           # (the last frame began, it was only timed)
        self._pace = None           # the screen_pace.Pace that rests meanwhile
        self._goal = screen_pace.frame_ms()
        self._inside = False
        self._began = self._cleaning = 0.0

    def start(self, renderer=None):
        """Watch from now on, also the passes of *renderer*."""
        if not self.on:
            self._clear()
            self.load = processor_load.Load()
            if renderer is not None:
                self.passes.start(renderer)
                self._rest(getattr(renderer.gl, "pace", None))
            self.on, self._began = True, time.perf_counter()
            gc.callbacks.append(self._cleans)

    def _rest(self, pace):
        if pace is not None:
            self._goal = pace.refresh_ms() or self._goal
            self._pace, pace.rests = pace, True

    def stop(self):
        """Stop watching; the report."""
        if self.on:
            self.on = False
            if self._pace is not None:
                self._pace.rests = False
            gc.callbacks.remove(self._cleans)
            self.passes.stop()
            self.busy = self.load.shares()
        return self.report()

    def _cleans(self, phase, _info):
        now = time.perf_counter()
        if phase == "start":
            self._cleaning = now
        elif self._cleaning:
            self.cleanings.append((now - self._cleaning) * 1000)

    def frame(self, draw):
        """Draw a frame with *draw*() and watch it. One within another belongs to that."""
        if not self.on or self._inside:
            return draw()
        started, kind = time.perf_counter(), len(self.took) % 3
        timed = kind == 1
        if self._last is not None and self._last[1]:
            self.apart.append((started - self._last[0]) * 1000)
        self._last, self._inside = (started, timed), True
        try:
            return self._time(draw, started, kind == 2) if kind else self._profile(draw, started)
        finally:
            self._inside = False

    def _time(self, draw, started, card):
        self.passes.begin(card)
        try:
            return draw()
        finally:
            took = (time.perf_counter() - started) * 1000
            if self.on:             # else it was switched off within the frame
                self.passes.end()
            self.took.append(took)
            if not card:            # that one began with empty work for the card
                self.plain.append(took)

    def _profile(self, draw, started):
        profile = cProfile.Profile()
        try:
            profile.enable()
        except ValueError:          # another profiler runs already
            return draw()
        try:
            return draw()
        finally:
            profile.disable()
            self._note(profile.getstats(), started, (time.perf_counter() - started) * 1000)

    def _note(self, stats, started, took):
        self.took.append(took)
        self.every.add(stats)
        if took < SLOW:
            return
        self.slow.add(stats)
        if len(self.worst) < WORST or took > self.worst[-1][0]:
            own = Costs()
            own.add(stats)
            self.worst = sorted([*self.worst, (took, started - self._began, own)],
                                key=lambda one: -one[0])[:WORST]

    def summary(self):
        """One line for the picture."""
        if not self.took:
            return "No frames were drawn"
        name = next(iter((self.slow if self.slow.frames else self.every).own.most_common(1)),
                    ("nothing",))[0]
        return (f"{len(self.took)} frames, {self.slow.frames} of them slow. "
                f"{self.answer()[0]} Most time: {name}")

    def answer(self):
        """What holds the frames up, in sentences, the most important first."""
        if not self.plain:
            return ["Too few frames to say."]
        took, apart = _middle(self.plain), _middle(self.apart) if self.apart else 0.0
        behind = 1000 * _middle(self.passes.behind) if self.passes.behind else 0.0
        waits = 1000 * sum(self.passes.waits.values()) / max(1, self.passes.frames)
        python, goal = max(0.0, took - waits), self._goal
        card = 1000 * sum(one.card for key, one in self.passes.found.items()
                          if len(key) == 1) / max(1, self.passes.card_frames)
        dearest = self.passes.dearest()
        found = []
        if max(took, apart) <= goal * 1.1:
            found.append(f"As fast as the screen ({1000 / goal:.0f} a second).")
        elif ((self.passes.exact or behind > BEHIND * took) and card >= took
              or waits > python):
            by = max(self.passes.found.items(), default=None, key=lambda item: (
                item[1].card if len(item[0]) == 2 else -1.0))
            found.append("The graphics card is the limit"
                         + (f", most of it in: {by[0][-1]}." if by else "."))
        elif took > goal:
            found.append("Python is the limit.")
        else:
            found.append("The wait between the frames is the limit, not the drawing.")
        found.append(f"A frame: Python {python:.1f} ms, waiting for the card {waits:.1f} ms, "
                     f"the card {'' if self.passes.exact else 'at most '}{card:.1f} ms and "
                     f"done {behind:.1f} ms after Python, "
                     f"between frames {max(0.0, apart - took):.1f} ms. The screen wants one "
                     f"every {goal:.1f} ms.")
        if dearest is not None:
            key, one = dearest
            frames = max(1, self.passes.frames)
            many = one.draws / frames > MANY_DRAWS
            found.append(f"The dearest pass for Python: {key[-1]}, "
                         f"{1000 * one.python / frames:.1f} ms with {one.draws / frames:.0f} draws"
                         + (": bundle them or leave some out." if many else "."))
            inside = sum(one.python for key, one in self.passes.found.items() if len(key) == 1)
            found.append(f"Outside the picture (poses, cloth, exploded view, names): "
                         f"{max(0.0, _mean(self.plain) - 1000 * inside / frames):.1f} ms.")
        if self.cleanings and max(self.cleanings) > goal:
            found.append(f"A hitch: Python cleaned its memory for {max(self.cleanings):.0f} ms.")
        if self.busy is not None and self.busy[1] > OTHERS:
            found.insert(0, f"MEASURE AGAIN: other programs took {self.busy[1]:.0%} of the "
                            "processor, so the milliseconds are too high.")
        elif self.busy is not None:
            found.append(f"Other programs took {self.busy[1]:.0%} of the processor.")
        return found

    def report(self):
        if not self.took:
            return "No frames were drawn while the trace was on.\n"
        took, cleanings = sorted(self.plain or self.took), sorted(self.cleanings)
        lines = ["ANSWER", *(f"  {said}" for said in self.answer()), "",
                 f"{len(self.took)} frames watched, {self.slow.frames} slower than {SLOW:.0f} ms",
                 f"middle {took[len(took) // 2]:.1f} ms, 19 of 20 under "
                 f"{took[int(len(took) * 0.95)]:.1f} ms, worst {took[-1]:.1f} ms",
                 f"Python cleaned its memory {len(cleanings)} times, "
                 f"at most {cleanings[-1] if cleanings else 0.0:.1f} ms"]
        if self.passes.found:
            lines += ["", "PASSES, of the frames that were only timed", *self.passes.lines()]
        for title, costs in (("SLOW FRAMES", self.slow), ("ALL FRAMES", self.every)):
            if costs.frames:
                lines += ["", f"{title}: the functions' own time", *costs.lines("own"),
                          "", f"{title}: with everything they call", *costs.lines("whole")]
        for took, at, costs in self.worst:
            lines += ["", f"WORST: {took:.1f} ms, {at:.2f} s after the start",
                      *costs.lines("own", LISTED // 3), "",
                      *costs.lines("whole", LISTED)]
        return "\n".join(lines) + "\n"

    def save(self, folder):
        """Stop, and write the report into *folder*; its path."""
        report, path = self.stop(), os.path.join(folder, NAME)
        os.makedirs(folder, exist_ok=True)
        with open(path, "w", encoding="utf-8") as out:
            out.write(report)
        return path


def _middle(values):
    return sorted(values)[len(values) // 2]


def _mean(values):
    return sum(values) / len(values)
