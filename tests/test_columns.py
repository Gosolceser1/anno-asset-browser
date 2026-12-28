"""Arithmetic on columns gives what a loop over the rows would."""
import random
import struct
import sys
import unittest
from array import array
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import columns  # noqa: E402

MANY = 2 * columns.FEW


class ColumnTests(unittest.TestCase):
    def setUp(self):
        self.chance = random.Random(11)

    def axes(self, count, width=3):
        return [array("f", [self.chance.uniform(-30, 30) for _row in range(count)])
                for _column in range(width)]

    def assertClose(self, found, wanted, within=1e-5):
        self.assertEqual(len(found), len(wanted))
        for one, other in zip(found, wanted):
            self.assertEqual(one.typecode, "f")
            self.assertEqual(len(one), len(other))
            self.assertLess(max(map(abs, (a - b for a, b in zip(one, other)))), within)

    def both(self, call):
        """What *call* gives for many numbers, and with a loop."""
        found = call()
        with mock.patch.object(columns, "_evaluate", None):
            return found, call()

    def test_rows_and_columns(self):
        rows = [(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)]
        axes = columns.of_rows(rows)
        self.assertEqual(list(zip(*axes)), rows)
        flat = columns.joined(axes)
        self.assertEqual(list(flat), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        self.assertEqual(columns.split(flat, 2), axes)

    def test_sums(self):
        rows = [(0.5, -2.0, 0.25, 7.0), (0.0, 0.0, 0.0, 3.0), (0.0, 1.0, 0.0, 0.0),
                (0.0, 0.0, -1.0, 0.0), (1.0, 0.0, 0.0, -4.0)]
        for count in (3, MANY):
            axes = self.axes(count)
            found, looped = self.both(lambda axes=axes: columns.linear(axes, rows))
            self.assertClose(found, looped)
            self.assertClose(found, [[sum(map(float.__mul__, row, (*point, 1.0)))
                                      for point in zip(*axes)] for row in rows])

    def test_a_column_of_bytes(self):
        raw = [bytes(self.chance.randrange(256) for _row in range(MANY)) for _axis in range(3)]
        rows = [(2.0 / 255.0, 0.0, 0.0, -1.0), (0.0, 1.0, 0.0, 0.0)]
        found, looped = self.both(lambda: columns.linear(raw, rows))
        self.assertClose(found, looped)
        self.assertEqual(list(found[1]), list(map(float, raw[1])))

    def test_half_floats(self):
        usual = [bits for bits in range(1 << 16) if bits & 0x7C00 != 0x7C00]
        for bits in usual, usual[:9], list(range(1 << 16)):
            raw = struct.pack(f"<{len(bits)}H", *bits)
            self.assertEqual(columns.halves(raw).tobytes(), array(
                "f", struct.unpack(f"<{len(bits)}e", raw)).tobytes())

    def test_ends(self):
        for values in (array("f", [2.5, -1.0, 9.0]), *self.axes(MANY, 1),
                       array("H", [self.chance.randrange(65536) for _row in range(MANY)]),
                       array("I", [self.chance.randrange(10 ** 6) for _row in range(MANY)])):
            self.assertEqual(columns.ends(values), (min(values), max(values)))

    def test_where_the_ends_are(self):
        column, = self.axes(MANY, 1)
        for value in columns.ends(column):
            self.assertEqual(columns.find(column, value), column.index(value))
        # The bytes of a number can also lie across two others.
        shifted = array("f")
        shifted.frombytes(b"\0" + array("f", [1.5]).tobytes() * 2 + b"\0" * 3)
        self.assertEqual(columns.find(array("f", [*shifted, 1.5]), 1.5), len(shifted))

    def test_directions_get_one_long(self):
        for count in (4, MANY):
            axes = self.axes(count)
            for axis in axes:
                axis[1] = 0.0
            found, looped = self.both(lambda axes=axes: columns.unit(axes, 1e-6, (0.0, 1.0, 0.0)))
            self.assertClose(found, looped, 1e-6)
            self.assertEqual([axis[1] for axis in found], [0.0, 1.0, 0.0])
            self.assertAlmostEqual(sum(axis[2] ** 2 for axis in found), 1.0, places=5)
        axes = self.axes(MANY)
        self.assertClose(*self.both(lambda: columns.unit(axes, 1e-6)), 1e-6)

    def test_who_has_more_than_the_limit_of_its_step(self):
        axes = self.axes(MANY, 2)
        steps = array("f", [self.chance.uniform(-3, 259) for _row in range(MANY)])
        limits = [[self.chance.choice((-float("inf"), 0.0, 28.0)) for _step in range(256)]
                  for _axis in axes]
        self.assertEqual(columns.beyond(axes, steps, limits), [
            row for row, step in enumerate(steps)
            if any(axis[row] > limit[min(max(int(step), 0), 255)]
                   for axis, limit in zip(axes, limits))])


if __name__ == "__main__":
    unittest.main()
