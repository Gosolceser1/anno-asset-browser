"""How Anno 117 uses the numbers of its feedback generator.

Whole numbers 0x142262150: the upper half of draw * limit, drawn again when
the lower half falls short; a single possible outcome costs a draw too. Parts
0x144568370. A sequence event takes a generator of its own for one choice
(0x14456e510), with a seed from the feedback generator. PROVEN in the analysed
Anno117.exe; the numbers are read from the installed one.
"""
from __future__ import annotations

import feedback_random

_WORD = (1 << feedback_random.WORD_BITS) - 1


class Dice(feedback_random.Dice):
    def _below(self, limit):
        short = (1 << feedback_random.WORD_BITS) % limit
        while True:
            product = self._next() * limit
            if product & _WORD >= short:
                return product >> feedback_random.WORD_BITS

    def _share(self):
        return (self._next() >> self.constants.share_shift) * self.constants.share_step

    def weighted(self, weights):
        """Position of one of *weights* (0x143d6a8b0): the first at which their
        running sum reaches the draw; None when they add up to nothing."""
        c = self.constants
        chooser = Chooser(self.below(c.event_seeds), c)
        total = sum(weights)
        if total <= 0.0:
            return None
        share = (chooser.next() * c.weight_steps >> feedback_random.WORD_BITS) / c.weight_top
        reached, wanted = 0.0, feedback_random.single(share * total)
        for position, weight in enumerate(weights):
            reached += weight
            if reached >= wanted:
                return position
        return None


class Chooser:
    """The small generator behind a choice (seeding 0x1482d9ed0, step
    0x1482e3ef0): two rotated entries of a ring are added at each step."""

    def __init__(self, seed, constants):
        self.constants = constants
        size = constants.ring_last + 1
        self.ring = []
        for _entry in range(size):
            seed = (constants.ring_add - seed * constants.ring_factor) & _WORD
            self.ring.append(seed)
        self.at, self.other = constants.ring_at, constants.ring_other
        for _step in range(constants.ring_warmup):
            self.next()

    def next(self):
        c = self.constants
        self.at = self.at - 1 if self.at else c.ring_last
        self.other = self.other - 1 if self.other else c.ring_last
        value = (_turned(self.ring[self.other], c.ring_turn_other)
                 + _turned(self.ring[self.at], c.ring_turn)) & _WORD
        self.ring[self.at] = value
        return value


def _turned(value, bits):
    return (value << bits | value >> feedback_random.WORD_BITS - bits) & _WORD
