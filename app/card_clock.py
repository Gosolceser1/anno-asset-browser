"""Points in what the graphics card was asked to draw: whether it has come that far, and when.

The card's own clock says when. Reading it waits for nothing, but it counts from a moment of its
own, so it is laid beside Python's clock again and again.
"""
from __future__ import annotations

import ctypes
import time

GL_SYNC_GPU_COMMANDS_COMPLETE, GL_SYNC_FLUSH_COMMANDS_BIT = 0x9117, 1
GL_ALREADY_SIGNALED, GL_CONDITION_SATISFIED = 0x911A, 0x911C
GL_TIMESTAMP, GL_QUERY_RESULT = 0x8E28, 0x8866
STAYS_RIGHT = 1.0               # seconds: the two clocks run apart by millionths
LOOKS = 3                       # the quickest of so many looks at both clocks counts


class CardClock:
    """The clock of the card that draws for *gl* (gl_viewer._GL)."""

    def __init__(self, gl, clock=time.perf_counter):
        self._gl, self._clock = gl, clock
        self._free = []             # time stamps nobody waits for
        self._apart = None          # (when both clocks were read, seconds between them)

    def mark(self):
        """A point right behind all that the card was asked for until now."""
        gl, stamp = self._gl, None
        if getattr(gl, "glQueryCounter", None) is not None:
            stamp = self._free.pop() if self._free else self._new_stamp()
            gl.glQueryCounter(stamp, GL_TIMESTAMP)
        return gl.glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0), stamp

    def reached(self, mark, seconds):
        """Wait until the card is at *mark*, *seconds* at the longest: when it came there. A
        mark is asked for once."""
        fence, stamp = mark
        gl = self._gl
        came = gl.glClientWaitSync(fence, GL_SYNC_FLUSH_COMMANDS_BIT, int(seconds * 1e9))
        now = self._clock()
        if stamp is not None and came in (GL_ALREADY_SIGNALED, GL_CONDITION_SATISFIED):
            found = ctypes.c_uint64()
            gl.glGetQueryObjectui64v(stamp, GL_QUERY_RESULT, ctypes.byref(found))
            now = min(now, found.value * 1e-9 + self._between(now))
        self.forget(mark)
        return now

    def forget(self, mark):
        """Nobody asks for *mark* any more."""
        fence, stamp = mark
        self._gl.glDeleteSync(fence)
        if stamp is not None:
            self._free.append(stamp)

    def _new_stamp(self):
        made = ctypes.c_uint()
        self._gl.glGenQueries(1, ctypes.byref(made))
        return made.value

    def _between(self, now):
        """Seconds that Python's clock is ahead of the card's."""
        if self._apart is None or now - self._apart[0] > STAYS_RIGHT:
            looks = []
            for _look in range(LOOKS):
                card, before = ctypes.c_int64(), self._clock()
                self._gl.glGetInteger64v(GL_TIMESTAMP, ctypes.byref(card))
                after = self._clock()
                looks.append((after - before, (before + after) / 2.0 - card.value * 1e-9))
            self._apart = now, min(looks)[1]
        return self._apart[1]
