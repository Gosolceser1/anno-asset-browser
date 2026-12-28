"""Which pictures came far later than the others, and why.

A picture is late when it, or the pause before it, took much longer than usual just then. What
was going on meanwhile is laid beside what is usual, and whatever took the most extra time is
the cause: a wait, Python cleaning its memory, a function, or code that let nobody else run.
"""
from __future__ import annotations

from collections import deque
from typing import NamedTuple

RECENT = 30             # pictures that tell what is usual
FEWEST = 5
TIMES, MORE = 1.8, 0.008        # so many times the usual, and so many seconds more
MOST_OF = 0.8           # a function within another one that explains this share is named instead
BLIND = 0.012           # seconds without a look at Python: something held it alone


class Picture(NamedTuple):
    began: float
    ended: float
    waited: float       # seconds for the card or the screen
    shown: float = 0.0  # when it came to the screen, as far as that is known
    moment: float = 0.0     # of the movement, in seconds of the clock on the wall


def unevenness(pictures):
    """Seconds that the movement of each picture goes on more or less than the time it takes to
    come to the screen: the eye sees that as a jerk, also with many pictures a second."""
    return [abs((after.moment - before.moment) - (after.shown - before.shown))
            for before, after in zip(pictures, pictures[1:])
            if after.moment > before.moment]    # else it stands or begins again


class Hitch(NamedTuple):
    at: float
    took: float
    usual: float
    causes: list        # [(extra seconds, what)], the most first


def find(pictures, cleanings=(), watch=None):
    """The Hitches among *pictures*. *cleanings*: ``(began, ended)`` of Python's memory
    cleaning; *watch*: a thread_watch.ThreadWatch that looked on."""
    found, recent, last = [], deque(maxlen=RECENT), None
    for one in pictures:
        begins = one.began if last is None else last.ended
        took = one.ended - begins
        if len(recent) >= FEWEST:
            usual = sorted(recent, key=lambda old: old[1])[len(recent) // 2]
            if took > TIMES * usual[1] and took > usual[1] + MORE:
                found.append(Hitch(begins, took, usual[1], _causes(
                    begins, one, usual, cleanings, watch)))
        recent.append((one, took, begins))
        last = one
    return found


def _causes(begins, one, usual, cleanings, watch):
    normal, took, _begins = usual
    causes = [(one.waited - normal.waited, "waiting for the graphics card or the screen"),
              (sum(max(0.0, min(end, one.ended) - max(start, begins))
                   for start, end in cleanings), "Python cleaned its memory")]
    if watch is not None:
        causes += _seen(begins, one.ended, usual, watch)
    return sorted((cause for cause in causes if cause[0] > MORE / 4), reverse=True)


def _seen(begins, ends, usual, watch):
    looks = watch.between(begins, ends)
    moments = [begins, *(look.moment for look in looks), ends]
    blind = max(b - a for a, b in zip(moments, moments[1:]))
    causes = [(blind, "something kept Python to itself, nobody else could run")
              ] if blind > BLIND else []
    before = watch.places(watch.between(usual[2], usual[0].ended))
    extra = {code: share * (ends - begins) - before.get(code, 0.0) * usual[1]
             for code, share in watch.places(looks).items()}
    from thread_watch import own_code, place
    extra = {code: more for code, more in extra.items() if own_code(code)}
    if extra:
        most = max(extra.values())
        depth = {}
        for look in looks:
            for inward, code in enumerate(look.stacks.get(watch.main, ())):
                depth[code] = min(inward, depth.get(code, inward))
        deepest = min((code for code, more in extra.items() if more >= MOST_OF * most),
                      key=lambda code: depth.get(code, 0))
        causes.append((extra[deepest], place(deepest)))
    return causes


def lines(found, since):
    """Each of the hitches *found* in a line, seconds after *since*."""
    for one in found:
        why = "; ".join(f"{what} ({1000 * more:.0f} ms)" for more, what in one.causes[:2])
        yield (f"  {one.at - since:6.2f} s: {1000 * one.took:.0f} ms instead of "
               f"{1000 * one.usual:.0f}. {why or 'Cause not seen'}")
