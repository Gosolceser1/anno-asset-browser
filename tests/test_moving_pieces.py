"""The pieces that rust/crowd moves go the same ways as those that Python moves."""
import os
import pickle
import random
import sys
import unittest
from array import array

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import exploded_shows  # noqa: E402
import gl_exploded  # noqa: E402
import piece_rows  # noqa: E402
from exploded_layout import LAYERS, OUTWARD, Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from moving_pieces import MovingPieces  # noqa: E402
from small_things import Things  # noqa: E402

FLOORS = 3


def house():
    """Floors one over the other, each with two signs on its walls and a lamp at one of them."""
    boxes, lamps, hosts = [], [], []
    for floor in range(FLOORS):
        low = 4.0 * floor
        boxes += [Box((-5, low, -5), (5, low + 4, 5)), Box((5, low + 1, -1), (5.3, low + 3, 1.5)),
                  Box((-2, low + 1, -5.4), (0, low + 2.5, -5))]
        lamps.append(Box((5.3, low + 2, 0), (5.7, low + 2.4, 0.4)))
        hosts.append(3 * floor)
    pieces = [*range(len(boxes)), *hosts]
    things = Things(array("H", [*range(len(boxes) + len(lamps))]), len(boxes), hosts, lamps)
    return Split(array("H", pieces), [[*range(len(boxes))]], boxes, [], things=things)


@unittest.skipIf(piece_rows.compiled() is None, "rust/crowd is not built")
class MovingPiecesTests(unittest.TestCase):
    def setUp(self):
        self.split, self.now = house(), 10.0
        self.both = Explosion(self.split, LAYERS), MovingPieces(self.split, LAYERS)
        self.assertTrue(self.both[0].way.fronts.clouds)     # something bursts off the floors

    def do(self, name, *given):
        for one in self.both:
            getattr(one, name)(*given)

    def play(self, seconds, each=None):
        python, rust = self.both
        for _picture in range(round(seconds * 60)):
            self.now += 1 / 60
            self.assertEqual(python.step(self.now, True), rust.step(self.now, True))
            self.assertEqual((python.version, python.stands, python.hangs, bool(python.rise)),
                             (rust.version, rust.stands, rust.hangs, bool(rust.rise)))
            if each is not None:
                each()

    def same(self):
        python, rust = self.both
        for name in ("offsets", "things_moved", "_arranged", "faded", "turns", "things_faded",
                     "_by_hand"):
            ours, theirs = getattr(python, name), getattr(rust, name)
            if isinstance(ours, dict):
                self.assertEqual(ours.keys(), theirs.keys(), name)
                ours, theirs = ([own[key] for key in sorted(own)] for own in (ours, theirs))
            self.near(ours, theirs, name)
        if python.shards is not None:
            self.assertEqual(python.shards.parts, rust.shards.parts)
            self.near([*python.shards.poses.values()], [*rust.shards.poses.values()], "chunks")

    def near(self, ours, theirs, name):
        if isinstance(ours, (int, float)):
            self.assertAlmostEqual(ours, theirs, 9, name)
        elif hasattr(ours, "axis"):
            self.near((ours.axis, ours.pivot), (theirs.axis, theirs.pivot), name)
        else:
            self.assertEqual(len(ours), len(theirs), name)
            for one, other in zip(ours, theirs):
                self.near(one, other, name)

    def test_it_opens_hangs_and_falls_shut(self):
        self.do("open_to", 1.0)
        self.play(8.0, self.same)
        self.assertTrue(self.both[1].turns)
        self.do("open_to", 0.0)
        self.play(3.0, self.same)
        self.assertFalse(any(map(any, self.both[1].offsets)))

    def test_what_the_user_does_while_it_moves(self):
        chance = random.Random(3)
        self.do("open_to", 1.0)
        self.play(7.0)
        flying = sorted(self.both[0].turns)
        for name, *given in (
                ("lift", flying[0], (0.0, 0.6, 0.8)), ("pull", [flying[1]], (1.0, 0.5, 0.0)),
                ("push", [flying[1]], (3.0, 0.0, 1.0)), ("lift", None, (0.0, 0.0, 1.0)),
                ("hide", [2, len(self.split.boxes)]), ("open_alone", 0, 1), ("show_hidden",),
                ("open_alone", None), ("put_back",), ("turn_to", OUTWARD, 0.3),
                ("open_to", 0.5), ("turn_to", LAYERS, 0.3), ("peel", 2), ("peel", 0)):
            with self.subTest(name, given=given):
                self.do(name, *given)
                self.play(chance.uniform(0.1, 0.9), self.same)

    def fly(self, style):
        """Each with a flight of its own, as what the pieces hit is written into that."""
        for one in self.both:
            one.assemble(exploded_shows.flight_of(self.split, style))
        if getattr(self.both[1].flight, "_rust", None) is None:
            self.skipTest("rust/effects is not built")

    def test_every_effect_goes_the_same_way_and_then_it_goes_on(self):
        for style in (*assembly.STYLES, *disassembly.STYLES):
            with self.subTest(style):
                self.play(0.1)
                self.fly(style)
                self.play(1.0, self.same)
                self.assertIsNotNone(self.both[1].in_rust)
                self.play(self.both[0].flight.seconds, None)
                self.same()
                self.assertIsNone(self.both[1].flight)
                self.assertIsNone(self.both[1].shards)
        self.do("open_to", 1.0)
        self.play(2.0, self.same)

    def test_what_the_user_does_during_an_effect(self):
        self.fly(next(iter(disassembly.STYLES)))
        self.play(0.5)
        for name, *given in (("hide", [2]), ("show_hidden",), ("open_to", 0.0)):
            with self.subTest(name):
                self.do(name, *given)
                self.play(0.3, self.same)

    def test_the_rows_for_the_card_come_straight_from_there(self):
        rust, moves = self.both[1], gl_exploded.PieceMoves(None)
        self.do("open_to", 1.0)

        def rows():
            texels = moves._texels = moves._from_rust(rust, 1, moves._texels)
            self.assertEqual(texels, [gl_exploded._texels(rust, 0)])
        self.play(6.5, rows)

    def test_it_comes_from_the_other_process_before_it_moves(self):
        self.both = Explosion(self.split, LAYERS), pickle.loads(pickle.dumps(self.both[1]))
        self.do("open_to", 1.0)
        self.play(1.0, self.same)


if __name__ == "__main__":
    unittest.main()
