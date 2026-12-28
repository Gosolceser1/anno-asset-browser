"""Opening a large object without Python's search for unused objects.

The search walks everything that was made so far, again and again while more is
made: with the hippodrome's 3 million triangles that was 9 of 77 seconds. What
an opening makes is kept, so there is next to nothing to find meanwhile.
"""
from __future__ import annotations

import gc
import threading
import time
import weakref
from contextlib import contextmanager

LONGEST_REST = 20.0      # seconds; what moves for longer has the search again
LOOK_MS = 100            # between two looks whether a view is in the picture
LONG_SEARCH = 0.02      # seconds: such a search is seen as a stop of the picture

_lock = threading.Lock()
_running = 0            # how many openings go on now, in all threads
_was_on = False
_settled = False        # objects of a view that is still there were set aside
_views = weakref.WeakSet()      # the 3D views that are not gone yet
_search_began = 0.0


@contextmanager
def undisturbed():
    """The search rests until the last opening that uses this has ended."""
    global _running, _was_on
    with _lock:
        if not _running:
            _was_on = gc.isenabled()
            gc.disable()
        _running += 1
    try:
        yield
    finally:
        with _lock:
            _running -= 1
            if not _running and _was_on:
                gc.enable()


class Rest:
    """The search rests while something moves in the picture: with a large object it
    stopped the flying pieces for 0.04 to 0.17 s."""

    def __init__(self):
        self._held, self._since = None, None

    def follow(self, moving):
        """Call this every frame, and with False when there are no more."""
        now = time.monotonic()
        self._since = (now if self._since is None else self._since) if moving else None
        rests = moving and now - self._since < LONGEST_REST
        if rests and self._held is None:
            self._held = undisturbed()
            self._held.__enter__()
        elif not rests and self._held is not None:
            settle()
            self._end()

    def close(self):
        """The view is destroyed, and only the search can take it away."""
        if self._held is not None:
            self._end()
        let_go()

    def _end(self):
        held, self._held = self._held, None
        held.__exit__(None, None, None)


def settle():
    """Set aside what is here now, as the pieces have come to rest: the search would walk
    the whole object at once and stop the picture. ``let_go`` undoes it."""
    global _settled
    gc.freeze()
    _settled = True


def let_go():
    """What ``settle`` set aside may be taken away again."""
    global _settled
    if _settled:
        gc.unfreeze()
        _settled = False


def before_view():
    """Call this before a 3D view is built. The search walked 2.7 million objects,
    nearly all of them the lists of the game's files, and stopped a moving picture
    for 0.4 s. What is here now is left out of it from here on, but not while an
    older view is: only the search can take one of those away."""
    let_go()
    gc.collect()
    if not _views:
        gc.freeze()


def view_built(view):
    """*view* is one that ``before_view`` looks for."""
    _views.add(view)
    if _searched not in gc.callbacks:
        gc.callbacks.append(_searched)


def once_shown(after, view, before=None):
    """When *view* is in the picture and the view *before* it is closed: take that one away
    and set the rest aside. Else the search did it later, four times 0.25 s while a
    colosseum played. *after*: Tk's."""
    old = None if before is None else weakref.ref(before)

    def look():
        if view._destroyed:
            return
        gone = old is None or old() is None or not old().winfo_exists()
        if not gone or not (view._gl_failed or view._gpu_stats.get("frames")):
            after(LOOK_MS, look)
            return
        gc.collect()
        settle()

    after(LOOK_MS, look)


def _searched(phase, _info):
    """After a search that was long although a view is open: what it left is in use, so
    the next one need not walk it again."""
    global _search_began
    if phase == "start":
        _search_began = time.perf_counter()
    elif _views and time.perf_counter() - _search_began > LONG_SEARCH:
        settle()
