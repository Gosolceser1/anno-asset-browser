"""The random numbers behind feedback people, shared by both games' own dice.

Each game's feedback manager owns one Mersenne Twister. Its constructor seeds
it from the clock (Anno 1800 0x14402ae41, Anno 117 0x144567be6 of the analysed
exe: ``time(NULL)``) and every object draws from it in turn. So the game has no
fixed value for an object: its people differ each time a session starts.

What a game does with a drawn number is its own: feedback_random_1800 and
feedback_random_117. The numbers of the seeding loop are read from each exe.
"""
from __future__ import annotations

import random
import struct
import threading
import time
from contextlib import contextmanager

WORD_BITS = 32                      # the generator returns 32-bit numbers
_WORD = (1 << WORD_BITS) - 1
_PYTHON_STATE = 3                   # version number of random.getstate()


def twister(seed, constants):
    """The game's generator just after its seeding loop. Python's own core is
    the same Mersenne Twister, so only the seeding has to be done here;
    ``getrandbits(32)`` is the game's next number."""
    words = [seed & _WORD]
    while len(words) < constants.seed_words:
        last = words[-1]
        words.append(((last >> constants.seed_shift ^ last) * constants.seed_factor
                      + len(words)) & _WORD)
    source = random.Random()
    source.setstate((_PYTHON_STATE, (*words, len(words)), None))
    return source


def single(value):
    """*value* as the 32-bit float the game keeps it in."""
    return struct.unpack("<f", struct.pack("<f", value))[0]


class Dice:
    """Draws from *source*. ``count`` tells whether chance decided anything:
    a draw with one possible outcome is not counted."""

    def __init__(self, source, constants):
        self.source, self.constants, self.count = source, constants, 0

    def _next(self):
        return self.source.getrandbits(WORD_BITS)

    def below(self, limit):
        """Whole number in [0, limit)."""
        self.count += limit > 1
        return self._below(limit)

    def between(self, low, high):
        """Whole number in [low, high]; *low* without a draw when high <= low."""
        return low + self.below(high - low + 1) if high > low else low

    def share(self):
        """Part of one."""
        self.count += 1
        return self._share()


class Session:
    """One game's generator, for as long as the app runs.

    An object draws when it is first shown and keeps its people from then on,
    as a building standing in the game does: asked again (another state, the
    ground moved, the animation report), it gets the same numbers. A change of
    state keeps the people in both games: a person is chosen only while the
    place is empty (1800 0x144033e10, 117 0x144572540 of the analysed exe).
    """

    def __init__(self, constants, seed=None):
        self.seed = int(time.time()) if seed is None else seed
        self._source = twister(self.seed, constants)
        self._starts, self._lock = {}, threading.Lock()

    @contextmanager
    def source(self, key):
        """The generator for the object *key*, while its people are planned.
        Nobody else draws meanwhile; planning one object never plans another."""
        with self._lock:
            start = self._starts.get(key)
            if start is None:
                self._starts[key] = self._packed(self._source)
                yield self._source
                return
        yield self._unpacked(start)

    @staticmethod
    def _packed(source):
        numbers = source.getstate()[1]
        return struct.pack(f"<{len(numbers)}I", *numbers)

    @staticmethod
    def _unpacked(start):
        source = random.Random()
        numbers = struct.unpack(f"<{len(start) // 4}I", start)
        source.setstate((_PYTHON_STATE, numbers, None))
        return source


def session(browser, game, constants):
    """The Session of the open *game*, begun when it is first needed."""
    sessions = browser.__dict__.setdefault("_feedback_sessions", {})
    # setdefault keeps the first one when two builds ask at the same time.
    return sessions.get(game) or sessions.setdefault(game, Session(constants))
