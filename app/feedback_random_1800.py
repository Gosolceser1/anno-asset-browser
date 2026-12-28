"""How Anno 1800 uses the numbers of its feedback generator.

Whole numbers 0x140cdaa00: the remainder of a draw, drawn again when it falls
in the last, incomplete round. Parts 0x141e20bb0. Both PROVEN in Anno1800.exe.
"""
from __future__ import annotations

import math

import feedback_random


class Dice(feedback_random.Dice):
    def _below(self, limit):
        if limit <= 1:
            return 0                # 0x140cdaa00 draws nothing here
        rounds, over = divmod(1 << feedback_random.WORD_BITS, limit)
        while True:
            drawn = self._next()
            if not over or drawn // limit < rounds:
                return drawn % limit

    def _share(self):
        """As many draws as fill *share_bits*; may round up to exactly 1."""
        reach = self.constants.share_range
        total, scale = 0.0, 1.0
        for _draw in range(max(1, math.ceil(self.constants.share_bits / math.log2(reach)))):
            total += feedback_random.single(self._next()) * scale
            scale *= reach
        return feedback_random.single(total / scale)
