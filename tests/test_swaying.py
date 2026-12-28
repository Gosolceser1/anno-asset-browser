"""What hangs swings with rust/crowd as it does without."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import exploded_shows  # noqa: E402
import piece_rows  # noqa: E402
from exploded_layout import LAYERS  # noqa: E402
from moving_pieces import MovingPieces  # noqa: E402
from tests.test_moving_pieces import house  # noqa: E402


@unittest.skipIf(piece_rows.compiled() is None, "rust/crowd is not built")
class SwayingTests(unittest.TestCase):
    def flown(self, style):
        """Both through all of the effect; how often a lamp hung aslant."""
        split, swung = house(), 0
        lamps = {number: (5.5, split.things.box_of(number).high[1], 0.2)
                 for number in range(len(split.boxes), len(split.boxes) + 3)}
        both = [MovingPieces(split, LAYERS) for _each in range(2)]
        for one in both:
            one.loose = lamps, {}
            one.assemble(exploded_shows.flight_of(split, style))
        python, rust = both
        self.assertIsNotNone(rust._sways)
        python._sways, now = None, 3.0
        while python.flight is not None and now < 20.0:
            now += 0.04
            for one in both:
                one.step(now, True)
            self.assertEqual(python.offsets, rust.offsets)
            self.assertEqual(python.turns.keys(), rust.turns.keys())
            for lamp in lamps.keys() & rust.turns.keys():
                swung += 1
                (ours, angle), (theirs, other) = python.turns[lamp], rust.turns[lamp]
                self.assertEqual(ours.pivot, theirs.pivot)
                for one, two in zip((*ours.axis, angle), (*theirs.axis, other)):
                    self.assertAlmostEqual(one, two, 9)
                self.assertLess(math.dist(python.things_moved.get(lamp, (0.0,) * 3),
                                          rust.things_moved.get(lamp, (0.0,) * 3)), 1e-9)
        return swung

    def test_while_it_comes_together(self):
        self.assertGreater(self.flown(assembly.MIDDLE_OUT), 20)

    def test_while_it_is_blown_up(self):
        self.assertGreater(self.flown(next(iter(disassembly.STYLES))), 20)


if __name__ == "__main__":
    unittest.main()
