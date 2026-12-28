"""The bottleneck finder: what holds the pictures up, and what would make them faster.

It goes three ways, while the view plays or turns:

1. It watches some seconds as they are: which threads work, where Python is (thread_watch),
   how busy the card is (card_load), and which pictures came late and why (hitches).
2. It times every drawing pass, in Python and on the card (frame_passes).
3. It leaves one thing out at a time (what_if), in random order and several rounds, and looks
   how much faster the pictures come. That is the proof: a guess from 1 and 2 may be wrong.

In 2 and 3 no picture waits for the screen.
"""
from __future__ import annotations

import gc
import json
import os
import random
import time

import card_clock
import card_load
import frame_passes
import hitches
import screen_pace
import thread_watch
import what_if

WATCHES = 4.0           # seconds of the first part
ROUNDS = 3
# Pictures after each change: until it has settled, one after the other as fast as they come,
# those that show Python's work, and those that show the card's.
SKIPPED, PLAIN, ALONE, ON_CARD = 3, 8, 4, 3
AT_LAST = 10.0          # seconds without a picture: it gives up
LISTED = 14
NAME = "bottleneck"
BUSY_BEFORE = 0.05      # of a core: threads below are not listed


class Measured:
    """What was found of the pictures while one thing was left out."""

    def __init__(self, name):
        self.name = name
        self.gaps, self.python, self.card = [], [], []

    def numbers(self):
        """``(pictures a second, Python's seconds, the card's or None)``."""
        gap = _middle(self.gaps)
        return 1.0 / gap if gap else 0.0, _middle(self.python), _middle(self.card)


class Finder:
    """Looks at one viewer from start() on, then gives done(report, path)."""

    def __init__(self, viewer, folder, done):
        self.viewer, self._folder, self._done = viewer, folder, done
        self.on = False

    def start(self):
        viewer = self.viewer
        self.on, self._usual = True, viewer._moving_picture
        self.pace, self._goal = viewer._pace(), screen_pace.frame_ms()
        if self.pace is not None:
            self._goal = self.pace.refresh_ms() or self._goal
        self._turned = not viewer.is_moving() and not viewer.exploded.turntable.on
        self.pictures, self.cleanings, self._cleaning = [], [], None
        self.watch, self.load = thread_watch.ThreadWatch(), card_load.CardLoad()
        self.passes, self._plan, self._back = None, None, None
        self._count, self._last = 0, None
        self._worked = thread_watch.Worked()
        self._clock = card_clock.CardClock(viewer._gl.gl)
        self._begun = self._seen = time.perf_counter()
        gc.callbacks.append(self._cleans)
        self.waits = frame_passes.Passes()
        self.waits.start(viewer._gl, light=True)
        viewer._moving_picture = self._picture
        self.watch.start()
        if self._turned:
            viewer.exploded.turntable.switch(True)
        self._say("watching")
        self._look()

    # -- the pictures --------------------------------------------------------
    def _picture(self, draw):
        if not self.on:
            return self._usual(draw)
        passes = self.waits if self.passes is None else self.passes
        measures = self._plan is not None
        card = measures and self._count >= SKIPPED + PLAIN + ALONE
        if measures and SKIPPED + PLAIN <= self._count < SKIPPED + PLAIN + ALONE:
            # With a card that lags behind, its driver waits busily within any call, which
            # looks like Python's own work. With nothing left to draw it does not.
            self._clock.reached(self._clock.mark(), screen_pace.CARD_WAITS)
        began, worked = time.perf_counter(), self._worked()
        before = sum(passes.waits.values())
        passes.begin(card)
        try:
            return self._usual(draw)
        finally:
            passes.end()
            ended = time.perf_counter()
            self._seen = ended
            waited = sum(passes.waits.values()) - before
            self._note(began, ended, waited, min(ended - began - waited,
                                                 self._worked() - worked), card)

    def _note(self, began, ended, waited, worked, card):
        if self._plan is None:
            self.pictures.append(hitches.Picture(
                began, ended, waited, self._shown_at(ended),
                self.viewer._anim_time / self.viewer._speed()))
            if ended - self._begun > WATCHES:
                self._watched()
            return
        if SKIPPED <= self._count < SKIPPED + PLAIN:
            if self._last is not None:
                self._now.gaps.append(began - self._last)
            self._last = began
        elif self._count >= SKIPPED and not card:
            self._now.python.append(worked)
        self._count += 1
        if self._count >= SKIPPED + PLAIN + ALONE + ON_CARD:
            self._next()

    def _shown_at(self, ended):
        """When the picture that is over now comes to the screen."""
        shown = None if self.pace is None else self.pace.shown
        return ended if shown is None else shown

    def _watched(self):
        """The first part is over."""
        self.threads, self.card_shares = self.watch.busy(), self.load.shares() or {}
        self.watch.stop()
        self.load.close()
        self.waits.stop()
        self.late = hitches.find(self.pictures, self.cleanings, self.watch)
        looks = self.watch.between(self.pictures[0].began, self.pictures[-1].ended)
        self.places = self.watch.places(looks)
        self.waited = _middle([one.waited for one in self.pictures])
        if self.pace is not None:
            self._paced = self.pace.on
            self.pace.on, self.pace.rests = False, True
        self.all_passes = frame_passes.Passes()
        self.passes = self.all_passes
        self.passes.start(self.viewer._gl)
        found = what_if.tries(self.viewer)
        self.results = [Measured("as it is"), *(Measured(one.name) for one in found)]
        slower, self.slower = what_if.slower(self.viewer), Measured("slower")
        self._plan = [None]             # first all passes, of the picture as it is
        for _round in range(ROUNDS):
            order = [*zip(found, self.results[1:]), (slower, self.slower)]
            random.shuffle(order)
            for number, step in enumerate(order):
                if number % 3 == 0:
                    self._plan.append((None, self.results[0]))
                self._plan.append(step)
        self._steps, self._now = len(self._plan), Measured("")
        self._count, self._last = 0, None
        self._say("timing every drawing step")

    def _next(self):
        """One slice is over: put its thing in again and leave out the next."""
        if self.passes is self.all_passes:
            self.passes.stop()
            self.passes = frame_passes.Passes()
            self.passes.start(self.viewer._gl, light=True)
        else:
            card, _waited = self.passes.take()
            if card is not None:
                self._now.card.append(card)
        self._put_back()
        del self._plan[0]
        if not self._plan:
            self.stop()
            return
        one, self._now = self._plan[0]
        if one is not None:
            self._back = one.out()
        self._count, self._last = 0, None
        done = 100 * (self._steps - len(self._plan)) // self._steps
        self._say(f"{done} %, " + (f"without: {one.name}" if one else "as it is"))

    def _put_back(self):
        if self._back is not None:
            back, self._back = self._back, None
            back()

    # -- from outside ----------------------------------------------------------
    def _look(self):
        """Now and then: does it still go on?"""
        if not self.on:
            return
        if self.viewer._destroyed or self.viewer._gl is None:
            self.stop(tell=False)
        elif time.perf_counter() - self._seen > AT_LAST:
            self.stop(tell=False)
            self.viewer._flash_hint("No pictures were drawn, so no bottleneck was looked for")
        else:
            self.viewer.after(500, self._look)

    def _say(self, what):
        self.viewer._flash_hint(f"Looking for the bottleneck: {what}")

    def _cleans(self, phase, _info):
        now = time.perf_counter()
        if phase == "start":
            self._cleaning = now
        elif self._cleaning is not None:
            self.cleanings.append((self._cleaning, now))

    def stop(self, tell=True):
        """Leave everything as it was; the report, when all was measured."""
        if not self.on:
            return
        self.on = False
        self._put_back()
        gc.callbacks.remove(self._cleans)
        self.watch.stop()
        viewer = self.viewer
        viewer.__dict__.pop("_moving_picture", None)
        for passes in (self.waits, self.passes):
            if passes is not None and viewer._gl is not None:
                passes.stop()
        if self._plan is not None and self.pace is not None:
            self.pace.on, self.pace.rests = self._paced, False
        if self._turned and not viewer._destroyed:
            viewer.exploded.turntable.switch(False)
        if tell:
            report = "\n".join(self.report()) + "\n"
            self._done(report, self._save(report))

    # -- the report --------------------------------------------------------------
    def report(self):
        shown, python, card = self.results[0].numbers()
        yield from self._answer(shown, python, card)
        yield from ("", "WHAT EACH THING COSTS",
                    "  (left out for a moment, the most gained first)",
                    "  pictures a second      Python        card   left out",
                    f"  {shown:8.1f}         {1000 * python:8.1f} ms {_ms(card)}   nothing")
        for name, now, less_python, less_card in self._gains():
            yield (f"  {now:8.1f} {now - shown:+6.1f}  {-1000 * less_python:+8.1f} ms "
                   f"{_ms(None if less_card is None else -less_card, '+')}   {name}")
        yield from ("", "EVERY DRAWING STEP", *self.all_passes.lines())
        yield from ("", "WHO WORKS", "  (share of one processor core)")
        yield from (f"  {share:5.0%}  {name}" for share, name in self.threads
                    if share >= BUSY_BEFORE)
        for kind, share in sorted(self.card_shares.items(), key=lambda one: -one[1]):
            if share >= 0.01:
                yield f"  {share:5.0%}  graphics card, {kind}"
        yield from ("", "WHERE PYTHON IS", "  (share of the time, with all that it calls)")
        own = [(share, thread_watch.place(code)) for code, share in self.places.items()
               if thread_watch.own_code(code) and code.co_filename != __file__]
        yield from (f"  {share:5.0%}  {name}"
                    for share, name in sorted(own, reverse=True)[:LISTED * 2])
        yield from ("", "LATE PICTURES")
        yield from hitches.lines(self.late, self._begun)
        if not self.late:
            yield "  None in these seconds"

    def _worth(self):
        """The share of a longer work of Python that the pictures came later, or None."""
        usual, slower = _middle(self.results[0].gaps), _middle(self.slower.gaps)
        if not usual or not slower:
            return None
        return min(1.0, max(0.0, (slower - usual) / what_if.SLOWER))

    def _gains(self):
        """``(name, pictures a second, seconds less of Python, of the card)``."""
        _shown, python, card = self.results[0].numbers()
        found = []
        for one in self.results[1:]:
            now, own, on_card = one.numbers()
            found.append((one.name, now, python - own,
                          None if None in (card, on_card) else card - on_card))
        return sorted(found, key=lambda gain: -gain[1])

    def _answer(self, shown, python, card):
        apart = [b.began - a.began for a, b in zip(self.pictures, self.pictures[1:])]
        now = 1.0 / _middle(apart) if apart else 0.0
        goal = self._goal / 1000.0
        limit = card is not None and card > python
        if max(python, card or 0.0) <= goal:
            yield f"Fast enough: {now:.0f} pictures a second, the screen shows {1 / goal:.0f}"
        elif limit:
            yield "The graphics card holds the pictures up"
        else:
            yield "Python holds the pictures up"
        yield ""
        yield (f"  {now:.0f} pictures a second as you see them, {shown:.0f} when none waits for "
               "the screen.")
        yield (f"  For each picture Python works {1000 * python:.1f} ms"
               + (f" and the graphics card {1000 * card:.1f} ms" if card is not None else "")
               + f"; the screen wants one every {self._goal:.1f} ms.")
        worth = self._worth()
        if worth is not None:
            yield (f"  1 ms less work for Python brings each picture {worth:.1f} ms earlier (tried "
                   f"with {1000 * what_if.SLOWER:.0f} ms more).")
        uneven = sorted(hitches.unevenness(self.pictures))
        if uneven:
            yield (f"  Movement and screen are {1000 * _middle(uneven):.1f} ms apart from picture "
                   f"to picture, one in twenty {1000 * uneven[len(uneven) * 19 // 20]:.1f} ms "
                   "or more.")
        gains = self._gains()
        side = 3 if limit else 2
        best = [one for one in sorted(gains, key=lambda gain: -(gain[side] or 0.0))
                if (one[side] or 0.0) > 0.0005][:3]
        if best:
            yield ("  Most to gain " + ("on the card" if limit else "in Python") + ": "
                   + ", ".join(f"{one[0]} ({1000 * one[side]:.1f} ms)" for one in best) + ".")
        if self.late:
            yield f"  {len(self.late)} pictures came late, see below."

    def _save(self, report):
        os.makedirs(self._folder, exist_ok=True)
        path = os.path.join(self._folder, NAME + ".txt")
        with open(path, "w", encoding="utf-8") as out:
            out.write(report)
        with open(os.path.join(self._folder, NAME + ".json"), "w", encoding="utf-8") as out:
            json.dump({one.name: one.numbers() for one in self.results}, out, indent=1)
        return path


def _middle(values):
    return sorted(values)[len(values) // 2] if values else None


def _ms(seconds, sign=""):
    return f"{1000 * seconds:{sign}8.1f} ms" if seconds is not None else "    unknown"
