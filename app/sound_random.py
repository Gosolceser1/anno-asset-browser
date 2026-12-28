"""How the sound engine of a game picks what it plays: the parts both do alike.

Anno 1800 and Anno 117 each carry their own Wwise engine. Both were read on
their own (sound_random_1800, sound_random_117 name the addresses and read
the numbers) and both draw from one generator that is started from the
clock, remember in each container what was played, and draw every range and
every chance from the same generator. What is here is that common part; it
holds no number of either game.
"""
from __future__ import annotations

import copy
import struct
import threading
import time
from dataclasses import dataclass

_MASK = (1 << 64) - 1

SHUFFLE = 1                 # a container's random mode; 0 is the plain one


@dataclass(frozen=True)
class Numbers:
    """What a game's program holds for its random picks."""
    factor: int             # state = state * factor + step
    step: int
    shift: int              # number = state >> shift
    scale: float            # number -> 0..1
    percent_scale: float    # number -> 0..100
    half: float             # added before a whole number is cut
    plain_weight: int       # a playlist of these weights ignores weights
    trigger_minimum: float  # seconds between two starts of a trigger rate
    skips_missing: bool     # a continuous container goes on past a child
                            # that cannot play (else it ends there)
    picks_ahead: bool       # it picks the next child as one starts, and keeps
                            # the place one step before that pick


# ------------------------------------------------------ reading the program
def wide_immediate(reader, at, opcode_hex):
    """The 64-bit number a ``mov reg, imm64`` at *at* loads, or None."""
    if reader.executable is None:
        return None
    opcode = bytes.fromhex(opcode_hex)
    code, _where = reader.executable.read(at, len(opcode) + 8)
    if code is None or code[:len(opcode)] != opcode:
        return None
    return struct.unpack("<Q", code[len(opcode):])[0]


def rip_double(reader, at, form_hex):
    """The double an instruction reads through its RIP-relative address."""
    if reader.executable is None:
        return None
    form = bytes.fromhex(form_hex)
    code, _where = reader.executable.read(at, len(form) + 4)
    if code is None or code[:len(form)] != form:
        return None
    target = at + len(code) + struct.unpack("<i", code[len(form):])[0]
    data, _where = reader.executable.read(target, 8)
    return None if data is None else struct.unpack("<d", data)[0]


def counts_up(reader, at, form_hex):
    """1 when the ``inc`` *form_hex* stands at *at*, else None."""
    if reader.executable is None:
        return None
    form = bytes.fromhex(form_hex)
    code, _where = reader.executable.read(at, len(form))
    return 1 if code == form else None


# ------------------------------------------------------------ the generator
class Dice:
    """The engine's generator. It starts from the clock, as in the game."""

    def __init__(self, numbers, seed=None):
        self.numbers = numbers
        self.state = int(time.time() if seed is None else seed) & _MASK
        self._lock = threading.Lock()

    def number(self):
        with self._lock:
            self.state = (self.state * self.numbers.factor + self.numbers.step) & _MASK
            return self.state >> self.numbers.shift

    def between(self, low, high):
        """A value of the range; an empty range draws nothing."""
        if low == high:
            return low
        return low + self.number() * self.numbers.scale * (high - low)

    def whole(self, low, high):
        """A whole value of the range of two whole numbers."""
        if low == high:
            return low
        return low + int(self.number() * self.numbers.scale * (high - low)
                         + self.numbers.half)

    def happens(self, percent):
        """True on *percent* of the calls."""
        return percent != 0.0 and self.number() * self.numbers.percent_scale <= percent


# ------------------------------------------------------ what containers keep
class _RandomMemory:
    """What a random container knows about the items it played."""

    __slots__ = ("total", "remaining", "items", "left", "avoid", "played", "blocked")

    def __init__(self, count, total):
        self.total = total          # weight of all items
        self.remaining = total      # weight of the items that may be picked
        self.items = count          # how many may be picked
        self.left = count           # not played yet in this pass
        self.avoid = []             # the last picks, oldest first
        self.played = set()
        self.blocked = set()


class _OrderMemory:
    """Where a sequence container stands."""

    __slots__ = ("forward", "index")

    def __init__(self):
        self.forward = True
        self.index = -1


class _Passes:
    """The passes a continuous container has left; None: without end."""

    def __init__(self, count):
        self.left = count

    def another(self):
        if self.left is None:
            return True
        self.left -= 1
        return self.left > 0

    def last(self):
        return self.left is not None and self.left <= 1


class Session:
    """One running sound engine: its generator and the containers' memories.

    The audio threads and the loader share it: a container's pick is made
    under *lock*.
    """

    def __init__(self, numbers, seed=None):
        self.numbers = numbers
        self.dice = Dice(numbers, seed)
        self.lock = threading.RLock()
        self._memories = {}

    def _weights(self, sequence):
        return [weight for weight, _item in sequence.choices]

    def fresh(self, sequence):
        if not sequence.random:
            return _OrderMemory()
        return _RandomMemory(len(sequence.choices), sum(self._weights(sequence)))

    def memory(self, sequence, owner):
        """What *sequence* remembers between plays: one memory for the whole
        game when it is global, else one for each object (*owner*)."""
        key = (sequence.node_id, None if sequence.is_global else owner)
        kept = self._memories.get(key)
        if kept is None:
            kept = self._memories[key] = self.fresh(sequence)
        return kept

    def play(self, sequence, owner=None):
        """A new play of the container *sequence* on the object *owner*."""
        with self.lock:
            return ContainerPlay(self, sequence, owner)


class ContainerPlay:
    """One play of a random/sequence container: which child comes next."""

    def __init__(self, session, sequence, owner):
        self.session = session
        self.sequence = sequence
        self.count = len(sequence.choices)
        self.weights = session._weights(sequence)
        self.weighted = any(weight != session.numbers.plain_weight
                            for weight in self.weights)
        self.done = self.count == 0
        self.passes = _Passes(None)
        self.kept = None
        if not sequence.continuous:
            self.memory = session.memory(sequence, owner)
            return
        if sequence.loop:
            low, high = sequence.loop_mod
            self.passes = _Passes(max(sequence.loop + session.dice.whole(low, high), 1))
        self.memory = session.fresh(sequence)
        if not sequence.random and not sequence.resets:
            self.kept = session.memory(sequence, owner)
            self.memory = copy.copy(self.kept)

    @property
    def endless(self):
        return not self.done and self.passes.left is None and self.sequence.continuous

    def next(self):
        """The item that plays now, or None when the container is over."""
        with self.session.lock:
            return None if self.done else self._next()

    def _next(self):
        index = self._next_playable()
        if index is None or not self.sequence.continuous:
            self.done = True
            if self.session.numbers.skips_missing:      # it went on past the end
                self._keep()
        elif self.count == 1:
            self.done = not self.passes.another()
        else:
            self._keep()
            self.done = self._pass_is_over() and self.passes.last()
        return None if index is None else self.sequence.choices[index][1]

    def _playable(self, index):
        return self.sequence.choices[index][1] is not None

    def _next_playable(self):
        if self.count == 1:
            return 0 if self._playable(0) else None
        index = self._pick()
        if index is None or self._playable(index):
            return index
        if self.sequence.continuous and not self.session.numbers.skips_missing:
            return None
        walks = (self.sequence.random and not self.sequence.continuous
                 and self.sequence.random_mode != SHUFFLE)
        for _attempt in range(self.count - 1):
            if walks:                       # the next one in the list
                index = (index + 1) % self.count
                if self.sequence.avoid_repeat and index in self.memory.blocked:
                    continue
                self._block(index)
            else:
                index = self._pick()
                if index is None:
                    return None
            if self._playable(index):
                return index
        return None

    def _pick(self):
        return self._pick_random() if self.sequence.random else self._pick_in_order()

    # -- a sequence container
    def _pick_in_order(self):
        memory = self.memory
        if memory.forward:
            if memory.index + 1 != self.count:
                memory.index += 1
            elif self.sequence.turns_back:
                memory.forward = False
                memory.index -= 1
            else:
                memory.index = 0
                return 0 if self.passes.another() else None
        elif memory.index:
            memory.index -= 1
        else:
            memory.forward = True
            memory.index = 1
            return 1 if self.passes.another() else None
        return memory.index

    def _keep(self):
        """A continuous sequence that is not reset goes on here next time."""
        if self.kept is None:
            return
        self.kept.forward, self.kept.index = self.memory.forward, self.memory.index
        if not self.sequence.turns_back:
            if self.kept.index >= self.count - 1:
                self.kept.index = -1
        elif not self.kept.forward and not self.kept.index:
            # The step after the first child on the way back is to the second.
            self.kept.forward = True
            self.kept.index = 0 if self.session.numbers.picks_ahead else -1

    def _pass_is_over(self):
        if self.sequence.random:
            return self.memory.left == 0
        if self.sequence.turns_back:
            return not self.memory.forward and self.memory.index == 0
        return self.memory.index + 1 >= self.count

    # -- a random container
    def _pick_random(self):
        memory, dice = self.memory, self.session.dice
        shuffle = self.sequence.random_mode == SHUFFLE
        if memory.left == 0:
            if not self.passes.another():
                return None
            memory.left = self.count
            memory.played.clear()
            memory.items = self.count - len(memory.avoid)
            if shuffle:
                memory.remaining = memory.total - sum(self.weights[i] for i in memory.avoid)
        size = memory.remaining if self.weighted else memory.items
        if size <= 0:
            return None
        ticket = dice.number() % size
        for index in range(self.count):
            if self._eligible(index, shuffle):
                ticket -= self.weights[index] if self.weighted else 1
                if ticket < 0:
                    break
        else:
            return None
        if shuffle:
            memory.left -= 1
            memory.played.add(index)
            self._block(index, at_least=1)
        else:
            if index not in memory.played:
                memory.played.add(index)
                memory.left -= 1
            self._block(index)
        return index

    def _eligible(self, index, shuffle):
        memory = self.memory
        if shuffle and index in memory.played:
            return False
        return index not in memory.blocked

    def _block(self, index, at_least=0):
        """Keep *index* from being picked again too soon."""
        avoid = max(self.sequence.avoid_repeat, at_least)
        if not avoid:
            return
        memory = self.memory
        memory.items -= 1
        memory.remaining -= self.weights[index]
        memory.avoid.append(index)
        memory.blocked.add(index)
        if len(memory.avoid) > min(avoid, self.count - 1):
            oldest = memory.avoid.pop(0)
            memory.blocked.discard(oldest)
            if at_least and oldest in memory.played:
                return                      # a shuffle plays it in the next pass
            memory.items += 1
            memory.remaining += self.weights[oldest]
