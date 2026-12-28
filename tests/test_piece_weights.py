"""What the pieces of a building weigh and stand on, and how that gives way (piece_weights.py)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import piece_weights  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

WALL, OTHER = Box((0, 0, 0), (0.5, 3, 6)), Box((5.5, 0, 0), (6, 3, 6))
FLOOR, CHIMNEY = Box((0, 3, 0), (6, 5, 6)), Box((1, 5, 1), (2, 7, 2))
SIGN = Box((6, 3.5, 2), (6.4, 4.5, 3))          # hangs on the floor, over nothing
HOUSE = [CHIMNEY, FLOOR, WALL, OTHER, SIGN]


class CarriersTests(unittest.TestCase):
    def test_each_stands_on_what_is_under_it_or_hangs_on_what_is_heavier(self):
        held = [set(own) for own in piece_weights.carriers(HOUSE)]
        self.assertEqual(held, [{1}, {2, 3}, set(), set(), {1}])
        self.assertEqual([set(own) for own in piece_weights.turned_over(held)],
                         [set(), {0, 4}, {1}, {1}, set()])
        self.assertEqual(piece_weights.all_under(held)[0], {1, 2, 3})

    def test_two_that_begin_at_the_same_height_do_not_carry_each_other(self):
        self.assertEqual(piece_weights.carriers([FLOOR, FLOOR, FLOOR]), [(), (), ()])
        self.assertEqual(piece_weights.carriers([]), [])

    def test_the_order_keeps_to_the_keys_but_for_what_must_wait(self):
        held = piece_weights.carriers(HOUSE)
        self.assertEqual(piece_weights.in_order(held, [0, 1, 3, 2, 4]), [3, 2, 1, 0, 4])
        self.assertEqual(piece_weights.in_order(piece_weights.turned_over(held), [0] * 5),
                         [0, 4, 1, 2, 3])

    def test_a_stack_is_all_that_stands_on_each_other(self):
        shed = Box((20, 0, 20), (22, 2, 22))
        held = piece_weights.carriers([shed, *HOUSE])
        self.assertEqual([set(own) for own in piece_weights.stacks(held)], [{1, 2, 3, 4, 5}, {0}])


class WeightTests(unittest.TestCase):
    def test_the_larger_the_heavier_and_the_whole_building_is_one(self):
        whole = box_around(HOUSE)
        weights = [piece_weights.weight(box, whole) for box in (SIGN, CHIMNEY, WALL, FLOOR, whole)]
        self.assertEqual(weights, sorted(weights))
        self.assertGreater(weights[0], 0.0)
        self.assertEqual(weights[-1], 1.0)


class StoreysTests(unittest.TestCase):
    ROOF = Box((0, 5, 0), (6, 8, 6))

    def storeys(self, *boxes, ground=0.0):
        return [(foot, {boxes[number] for number in own})
                for foot, own in piece_weights.storeys(boxes, ground)]

    def test_a_house_is_cut_where_nothing_large_goes_through(self):
        self.assertEqual(self.storeys(*HOUSE, self.ROOF), [
            (0.0, {WALL, OTHER}), (3, {FLOOR, SIGN}), (5, {CHIMNEY, self.ROOF})])
        self.assertEqual(piece_weights.storeys([], 0.0), [])

    def test_a_thin_column_as_high_as_the_house_does_not_make_it_one_storey(self):
        column = Box((-0.4, 0, 0), (-0.2, 8, 0.2))
        feet = [foot for foot, _own in self.storeys(column, *HOUSE, self.ROOF)]
        self.assertEqual(feet, [0.0, 3, 5])

    def test_two_floors_in_one_piece_are_one_storey(self):
        both = Box((0, 0, 0), (6, 5, 6))
        self.assertEqual([foot for foot, _own in self.storeys(both, *HOUSE, self.ROOF)], [0.0, 5])

    def test_what_is_deep_in_the_ground_is_no_storey_of_its_own(self):
        deep = Box((0, -4, 0), (6, 0.5, 6))
        self.assertEqual(self.storeys(deep, *HOUSE)[0], (0.0, {deep, WALL, OTHER}))


class GivesWayTests(unittest.TestCase):
    def blow(self, hard=0.6, pieces=(9,), under=(1, 2)):
        return piece_weights.Blow(1.0, hard, (0.0, -1.0, 0.0), 5.0, frozenset(pieces),
                                  frozenset(under))

    def moved(self, piece, high, seconds, *blows):
        gives = piece_weights.GivesWay(blows or [self.blow()], 0.0, 10.0)
        return gives.moved(piece, high, gives.now(seconds))[1]

    def test_it_goes_down_at_once_comes_back_slowly_and_is_as_before(self):
        self.assertEqual(self.moved(1, 5.0, 1.0), 0.0)
        ways = [self.moved(1, 5.0, 1.0 + step / 1000) for step in range(1, 500)]
        lowest = ways.index(min(ways))
        self.assertLess(ways[lowest], 0.0)
        self.assertLess(lowest, 0.25 * len(ways))
        self.assertEqual(ways[-1], 0.0)
        self.assertLessEqual(max(ways), 0.0)

    def test_most_right_under_the_blow_and_nothing_at_the_ground(self):
        at = 1.0 + piece_weights.SINKS
        self.assertLess(self.moved(1, 5.0, at), self.moved(1, 2.0, at))
        self.assertLess(self.moved(1, 5.0, at), self.moved(3, 5.0, at))     # beside it
        self.assertEqual(self.moved(1, 0.0, at), 0.0)
        self.assertLess(self.moved(9, 0.0, at), 0.0)            # what hit goes down with it

    def test_a_harder_blow_moves_it_further(self):
        at = 1.0 + piece_weights.SINKS
        self.assertLess(self.moved(1, 5.0, at, self.blow(0.6)),
                        2.0 * self.moved(1, 5.0, at, self.blow(0.2)))

    def test_what_is_light_rattles_and_what_is_heavy_does_not(self):
        gives = piece_weights.GivesWay([self.blow()], 0.0, 10.0, {1: 1.0, 2: 0.0})
        times = [1.0 + step / 200 for step in range(1, 90)]
        aside = {piece: [gives.moved(piece, 5.0, gives.now(at))[0] for at in times]
                 for piece in (1, 2)}
        self.assertEqual(set(aside[2]), {0.0})
        turns = sum(a * b < 0.0 for a, b in zip(aside[1], aside[1][1:]))
        self.assertGreater(turns, 6)
        self.assertGreater(max(map(abs, aside[1][:30])), 3.0 * max(map(abs, aside[1][-30:])))


if __name__ == "__main__":
    unittest.main()
