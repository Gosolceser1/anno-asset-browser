"""What comes down in the exploded view lies on what is under it, and on its own body."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import falling  # noqa: E402
import tumbling  # noqa: E402
from assembly_ways import body  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402
from heaps import Heap  # noqa: E402

GROUND, HOUSE, STOREY = range(3)
BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-2, 0, -2), (2, 5, 2)), Box((-2, 5, -2), (2, 7, 2))]
POLE = Box((1.8, 0, 1.8), (2, 7, 2))            # it goes with the storey, down to the ground


def flight(name, boxes=BOXES, reaches=None):
    kind = disassembly.Disassembly if name in disassembly.STYLES else assembly.Assembly
    return kind(boxes, box_around(boxes), [[piece] for piece in range(len(boxes))],
                frozenset({GROUND}), name, reaches=reaches)


def with_pole():
    return [BOXES[GROUND], BOXES[HOUSE], box_around((BOXES[STOREY], POLE))]


def lowest(answer, piece, boxes=BOXES):
    """How low the lowest corner of *piece* is in the *answer* of a flight."""
    box = boxes[piece]
    points = [(x, y, z) for x in (box.low[0], box.high[0]) for y in (box.low[1], box.high[1])
              for z in (box.low[2], box.high[2])]
    turn = answer[2].get(piece)
    return answer[0][piece][1] + min(
        point[1] + (tumbling.shift(*turn, point)[1] if turn else 0.0) for point in points)


class HeapTests(unittest.TestCase):
    def test_the_first_lies_on_the_ground_and_the_next_one_on_it(self):
        heap = Heap((0.0, 0.0), 20.0, 1.0)
        self.assertEqual(heap.holds((0.0, 0.0), (2.0, 2.0)), 1.0)
        heap.lies((0.0, 0.0), (2.0, 2.0), 4.0)
        self.assertEqual(heap.holds((0.0, 0.0), (2.0, 2.0)), 4.0)
        self.assertEqual(heap.holds((8.0, 0.0), (1.0, 1.0)), 1.0)

    def test_what_is_wide_is_not_held_up_by_something_thin(self):
        heap = Heap((0.0, 0.0), 20.0, 0.0)
        heap.lies((0.0, 0.0), (0.3, 0.3), 5.0)
        self.assertEqual(heap.holds((0.0, 0.0), (5.0, 5.0)), 0.0)

    def test_something_low_does_not_make_the_heap_lower(self):
        heap = Heap((0.0, 0.0), 20.0, 0.0)
        heap.lies((0.0, 0.0), (2.0, 2.0), 4.0)
        heap.lies((0.0, 0.0), (2.0, 2.0), 1.0)
        self.assertEqual(heap.holds((0.0, 0.0), (2.0, 2.0)), 4.0)

    def test_what_lies_outside_counts_as_at_the_edge(self):
        heap = Heap((0.0, 0.0), 2.0, 0.0)
        heap.lies((50.0, -50.0), (1.0, 1.0), 3.0)
        self.assertEqual(heap.holds((50.0, -50.0), (1.0, 1.0)), 3.0)


class BodyTests(unittest.TestCase):
    def mover(self, box, reach):
        return assembly.Mover((0,), 0, 0.5, box, reach)

    def test_a_pole_does_not_hold_up_a_storey_but_a_long_beam_lies_itself(self):
        storey = self.mover(BOXES[STOREY], with_pole()[STOREY])
        self.assertIs(body(storey), storey.box)
        beam = self.mover(Box((0, 0, 0), (1, 1, 1)), Box((0, 0, 0), (1, 9, 1)))
        self.assertIs(body(beam), beam.reach)

    def test_no_storey_stands_on_its_pole_in_a_ruin(self):
        ground = BOXES[GROUND].high[1]
        for name in ("Blown up", "Blown up in slow motion", "Felled like a tree",
                     "Losing its weight, then crashing down"):
            shown = flight(name, reaches=with_pole())
            plain = flight(name)
            self.assertAlmostEqual(lowest(shown.at(shown.calm), STOREY),
                                   lowest(plain.at(plain.calm), STOREY), 6, name)
        ruin = flight("Rebuilt from its ruin", reaches=with_pole())
        self.assertAlmostEqual(lowest(ruin.at(0.0), STOREY), ground, 6)


class FoundationTests(unittest.TestCase):
    def test_a_wide_wall_on_a_deep_foundation_does_not_tip_over(self):
        wall = Box((-7, -3.6, -3.5), (7, 5.3, 3.5))
        self.assertEqual(falling.over_ground(wall, 0.0).low, (-7, 0.0, -3.5))
        self.assertIs(falling.over_ground(wall, -4.0), wall)
        for tall, box in ((False, wall), (True, Box((-7, 0.0, -3.5), (7, 8.9, 3.5)))):
            shape = falling.over_ground(box, 0.0)
            turn, _half = falling.rest(shape, falling.UNTURNED, (0.0, 1.0), 0.0)
            self.assertEqual(turn != falling.UNTURNED, tall)


class LyingTests(unittest.TestCase):
    def test_the_heaviest_is_pressed_into_the_ground_by_a_collapse(self):
        ground = BOXES[GROUND].high[1]
        shown = flight("Collapsing into a heap")
        self.assertLess(lowest(shown.at(shown.calm), HOUSE), ground - 0.1)
        self.assertEqual(shown.cut_at(shown.calm), ground)

    def test_it_hits_something_once_and_not_again_for_the_heap(self):
        shown = flight("Collapsing into a heap")
        for piece in (HOUSE, STOREY):
            self.assertEqual(len(shown.landings(piece, 0.0, shown.calm)), 1)


class CutTests(unittest.TestCase):
    def test_what_stands_in_the_ground_is_drawn_until_something_goes(self):
        for name, style in disassembly.STYLES.items():
            shown = flight(name)
            if not style.cut:
                self.assertIsNone(shown.cut_at(1.0))
                continue
            self.assertLess(shown.cut_at(0.01), box_around(BOXES).low[1], name)
            self.assertEqual(shown.cut_at(shown.calm - 0.01), BOXES[GROUND].high[1], name)
            self.assertIsNone(shown.cut_at(shown.seconds), name)


if __name__ == "__main__":
    unittest.main()
