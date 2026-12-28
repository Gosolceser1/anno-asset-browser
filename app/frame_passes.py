"""What a frame's drawing passes cost, for the frame debugger (frame_trace).

Each pass of the renderer is timed twice: in some frames how long Python needed to ask for it,
in others how long the graphics card was at it, by the card's own clock (time stamps, which wait
for nothing). In those the card first gets empty work (card_busy) that lasts until Python has
asked for the whole frame: so it is never idle in between, and the time is its work alone. The
draws of each pass are counted, and calls that can only wait for the card are timed. All of it
hangs on one renderer while the debugger is on and is taken off afterwards.
"""
from __future__ import annotations

import ctypes
import time
from collections import Counter
from typing import NamedTuple

import card_busy

GL_TIMESTAMP, GL_QUERY_RESULT, GL_QUERY_RESULT_AVAILABLE = 0x8E28, 0x8866, 0x8867
PASSES = {              # of the renderer: method -> what the report calls it
    "render": "the whole picture",
    "_move_pieces": "moves of the pieces",
    "_update_shadow_map": "sun shadow",
    "_update_water_depth": "depth for water and effects",
    "_update_occlusion": "ambient occlusion",
    "_update_lamp_shadows": "lamp shadows",
    "_draw_lamps": "lamps",
    "_draw_opaque_depth": "depth of the solid parts",
    "draw_surface_normals": "normals",
    "_draw_parts": "parts with their materials",
    "_update_contact_shadows": "contact shadows",
    "_draw_debris": "chips and dust",
    "_draw_ground_marks": "cracks and dust on the ground",
    "_draw_slice_edges": "edges of the cut",
    "_draw_name_tags": "names",
}
WITHIN = {              # of what the renderer holds under a name
    "_hdr": {"composite": "light to screen colours", "copy_scene": "copy behind the water"},
    "_hdr.bloom": {"run": "bloom"},
    "_particles": {"draw": "particles"},
}
DRAWS = ("glDrawArrays", "glDrawArraysInstanced", "glDrawArraysInstancedBaseInstance",
         "glMultiDrawArrays", "glMultiDrawArraysIndirect", "glDrawElements", "glDrawElementsInstanced",
         "glDrawElementsInstancedBaseInstance", "glMultiDrawElements",
         "glMultiDrawElementsIndirect")
WAITS = ("glReadPixels", "glGetTexImage", "glFinish", "glClientWaitSync", "glGetBufferSubData",
         "glGetQueryObjectui64v", "swap")
WAITED = 0.0002         # seconds: a shorter call did not wait
AT_FIRST = 0.03         # seconds of empty work for the card; longer when that was too short
SPARE = 1.3             # so much more than what would just have done


class Empty(NamedTuple):
    """One piece of empty work: the stamps around it, and when Python had asked for all that
    the card was to do after it, by the card's clock."""
    begun: int
    over: int
    told: int


class Pass:
    """The sums of one pass over all frames: seconds, seconds, numbers."""

    def __init__(self):
        self.python = self.card = 0.0
        self.times = self.draws = 0


class Passes:
    """Times the passes of one renderer from start() to stop()."""

    def __init__(self):
        self.found = {}             # (the passes around it ..., it) -> Pass
        self.waits = Counter()      # (call, the innermost pass) -> seconds
        self.frames = 0             # that were timed in Python
        self.card_frames = 0        # that were timed on the card
        self.behind = []            # seconds the card was done after Python, of each frame
        self.whole = Pass()         # all of a frame: only its time on the card
        self._gl = self._busy = None
        self._changed = []          # (object, name, what it had there of its own)
        self._on = self._clock = False      # in a frame that counts; the card has a clock
        self._card = False          # and that frame is timed on the card
        self._inside, self._empty, self._around = [], [], []
        self._fills = AT_FIRST
        self._stamps, self._free, self._waiting = [], [], []

    # -- on and off -------------------------------------------------------
    def start(self, renderer, light=False):
        """Hang on to *renderer*; False when its card has no clock. *light*: only whole
        frames and the waits, which costs next to nothing."""
        gl = self._gl = renderer.gl
        number, whole = ctypes.c_uint, ctypes.c_uint64
        for name, *kinds in (("glGenQueries", ctypes.c_int, ctypes.POINTER(number)),
                             ("glDeleteQueries", ctypes.c_int, ctypes.POINTER(number)),
                             ("glQueryCounter", number, number),
                             ("glGetQueryObjectui64v", number, number, ctypes.POINTER(whole)),
                             ("glGetInteger64v", number, ctypes.POINTER(ctypes.c_int64))):
            if getattr(gl, name, None) is None:
                gl._ext_optional(name, None, *kinds)
        self._clock = all(getattr(gl, name, None) is not None for name in (
            "glQueryCounter", "glGetQueryObjectui64v", "glGetInteger64v"))
        self._busy = card_busy.CardBusy(gl)
        for name, title in () if light else PASSES.items():
            if hasattr(renderer, name):
                self._put(renderer, name, self._timed(title, getattr(renderer, name)))
        for path, inner in () if light else WITHIN.items():
            held = renderer
            for step in path.split("."):
                held = getattr(held, step, None)
            for name, title in inner.items():
                if hasattr(held, name):
                    self._put(held, name, self._timed(title, getattr(held, name)))
        for name in () if light else DRAWS:
            if getattr(gl, name, None) is not None:
                self._put(gl, name, self._counted(getattr(gl, name)))
        # What asks for the card's clock here waits for nothing and is not timed.
        self._result = getattr(gl, "glGetQueryObjectui64v", None)
        for name in WAITS:
            if getattr(gl, name, None) is not None:
                self._put(gl, name, self._waited(name, getattr(gl, name)))
        return self._clock

    def _put(self, owner, name, call):
        self._changed.append((owner, name, owner.__dict__.get(name)))
        setattr(owner, name, call)

    def stop(self):
        """Take everything off again, after the last frames' stamps."""
        gl = self._gl
        if gl is None:
            return
        self._collect(at_last=True)
        for owner, name, own in reversed(self._changed):
            if own is None:
                delattr(owner, name)                # the class's own method shows again
            else:
                setattr(owner, name, own)
        self._changed = []
        self._busy.destroy()
        if self._free:
            gl.glDeleteQueries(len(self._free), (ctypes.c_uint * len(self._free))(*self._free))
        self._gl = None
        self._free = []

    # -- one frame --------------------------------------------------------
    @property
    def exact(self):
        """Whether the card's time is its work alone."""
        return self._busy is not None and self._busy.works

    def begin(self, card=False):
        """A frame begins that is timed in Python, or on the *card*."""
        self._on, self._card = True, card and self._clock
        self._inside, self._stamps, self._empty, self._around = [], [], [], []
        if self._card:
            self._fill()
            self._around.append([])
            self._first = self._stamp()

    def end(self):
        """The frame is drawn: note when the card was told all, and read older frames."""
        self._on = False
        if self._card:
            self._told()
            self._stamps.append((self.whole, self._first, self._stamp(), self._around.pop()))
            self._waiting.append((self._stamps, self._empty, None))
        else:
            self.frames += 1
            if self._clock:
                last = self._stamp()
                self._waiting.append(([(None, last, last, ())], [], self._now()))
        self._collect()

    def _fill(self):
        """Keep the card busy while Python asks for what comes now."""
        first = self._stamp()
        if self._busy.fill(self._fills):
            one = Empty(first, self._stamp(), 0)
            self._empty.append(one)
            for around in self._around:         # it is no part of the passes it is within
                around.append(one)
        else:
            self._free.append(first)

    def _told(self):
        """Python has asked for all that the card can do before it is waited for."""
        if self._empty and not self._empty[-1].told:
            self._empty[-1] = self._empty[-1]._replace(told=self._now())

    def _now(self):
        now = ctypes.c_int64()
        self._gl.glGetInteger64v(GL_TIMESTAMP, ctypes.byref(now))
        return now.value

    def _timed(self, title, draw):
        def timed(*args, **more):
            if not self._on:
                return draw(*args, **more)
            self._inside.append(title)
            one = self.found.setdefault(tuple(self._inside), Pass())
            if self._card:
                return self._on_the_card(one, draw, args, more)
            started = time.perf_counter()
            try:
                return draw(*args, **more)
            finally:
                one.python += time.perf_counter() - started
                one.times += 1
                self._inside.pop()
        return timed

    def _on_the_card(self, one, draw, args, more):
        first, empty = self._stamp(), []
        self._around.append(empty)
        try:
            return draw(*args, **more)
        finally:
            self._around.pop()
            self._inside.pop()
            self._stamps.append((one, first, self._stamp(), empty))

    def _counted(self, draw):
        def counted(*args):
            if self._on and not self._card:
                for depth in range(1, len(self._inside) + 1):
                    self.found[tuple(self._inside[:depth])].draws += 1
            return draw(*args)
        return counted

    def _waited(self, name, call):
        def waited(*args):
            if self._on and self._card:
                self._told()
            started = time.perf_counter()
            try:
                return call(*args)
            finally:
                took = time.perf_counter() - started
                if self._on and took > WAITED:
                    if not self._card:
                        inside = self._inside[-1] if self._inside else "outside"
                        self.waits[name, inside] += took
                    elif name != "swap":        # the card has nothing left to do now
                        self._fill()
        return waited

    # -- the card's clock --------------------------------------------------
    def _stamp(self):
        if not self._clock:
            return None
        if not self._free:
            made = (ctypes.c_uint * 64)()
            self._gl.glGenQueries(64, made)
            self._free = list(made)
        query = self._free.pop()
        self._gl.glQueryCounter(query, GL_TIMESTAMP)
        return query

    def _value(self, query, what=GL_QUERY_RESULT):
        found = ctypes.c_uint64()
        self._result(query, what, ctypes.byref(found))
        return found.value

    def _collect(self, at_last=False):
        """Take over the frames that the card is done with."""
        while self._waiting:
            stamps, empty, told = self._waiting[0]
            asked = [query for _one, first, last, _empty in stamps for query in (first, last)]
            asked += [query for one in empty for query in one[:2]]
            if asked and not at_last and not self._value(asked[-1], GL_QUERY_RESULT_AVAILABLE):
                return
            del self._waiting[0]
            at = {query: self._value(query) for query in asked}
            self._free += at
            if told is not None:
                self.behind.append(max(0.0, (at[asked[-1]] - told) * 1e-9))
            elif self._was_busy(empty, at):
                self.card_frames += 1
                for one, first, last, within in stamps:
                    idle = sum(at[gap.over] - at[gap.begun] for gap in within)
                    one.card += (at[last] - at[first] - idle) * 1e-9

    def _was_busy(self, empty, at):
        """Whether the card always had something to do in a frame: its *empty* work lasted
        until Python had asked for the rest. Else the next one gets more."""
        lacked = 0.0
        for one in empty:
            self._busy.took((at[one.over] - at[one.begun]) * 1e-9)
            lacked = max(lacked, (one.told - at[one.over]) * 1e-9)
        if lacked > 0.0:
            self._fills = min(card_busy.MOST, (self._fills + lacked) * SPARE)
        return lacked <= 0.0

    def take(self):
        """``(seconds a frame on the card or None, seconds a frame Python waited)`` since the
        last time, from now on counted anew."""
        self._collect(at_last=True)
        card = self.whole.card / self.card_frames if self.card_frames else None
        waited = sum(self.waits.values()) / max(1, self.frames)
        self.whole, self.waits = Pass(), Counter()
        self.frames = self.card_frames = 0
        return card, waited

    # -- the report --------------------------------------------------------
    def lines(self):
        """The passes, each under the one it belongs to."""
        frames, card_frames = max(1, self.frames), max(1, self.card_frames)
        yield ("  python ms  card ms  draws  times  pass"
               + ("" if self.exact else " (card ms: at most, it may wait for Python)"))
        for key, one in sorted(self.found.items(), key=lambda item: self._order(item[0])):
            yield (f"{1000 * one.python / frames:11.2f}{1000 * one.card / card_frames:9.2f}"
                   f"{one.draws / frames:7.0f}{one.times / frames:7.1f}  "
                   f"{'  ' * (len(key) - 1)}{key[-1]}")
        for (name, inside), seconds in self.waits.most_common():
            yield f"  waited {1000 * seconds / frames:.2f} ms a frame in {name}, in: {inside}"

    def _order(self, key):
        return [(-self.found[key[:depth]].python, key[depth - 1])
                for depth in range(1, len(key) + 1) if key[:depth] in self.found]

    def dearest(self):
        """The pass within the picture that Python was longest at; None without one."""
        inner = {key: one for key, one in self.found.items() if len(key) == 2}
        return max(inner.items(), key=lambda item: item[1].python, default=None)
