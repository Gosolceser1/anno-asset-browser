"""The rows of the parts tree (part_rows.py)."""
import os
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from part_rows import PartRows  # noqa: E402
from small_things import Things  # noqa: E402

# Two floors, the lower one of two pieces; a basket (3) hangs on the upper one.
BOXES = [Box((0, 0, 0), (5, 3, 10)), Box((5, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10))]
BASKET = Box((1, 4, 10), (2, 5, 11))


class Labels:
    def title(self, key):
        return "house" if key[1] is None else f"floor {key[1] + 1}"

    def title_of_piece(self, _piece, _pieces):
        return "wall"

    def title_of_small(self, _thing, material):
        return f"basket of {material}"

    def triangles_of(self, pieces):
        return 10 * len(pieces)

    def land_of(self, _explosion, _part):
        return None

    def materials_in(self, _pieces):
        return ["stone"]


class PartRowsTests(unittest.TestCase):
    def setUp(self):
        things = Things(array("H", (0, 1, 2, 3, 3, 3)), 3, [2], [BASKET])
        self.house = Explosion(Split(array("H", (0, 1, 2, 2, 2, 2)), [[0, 1, 2]], BOXES, [],
                                     things=things), "Layers")
        self.rows = PartRows(self.house, Labels(), [
            (None, None, material) for material in ("stone",) * 3 + ("wood", "straw", "straw")])

    def test_floors_from_the_top_then_pieces_then_what_is_on_them(self):
        house, = self.rows.roots()
        self.assertEqual((house.text, house.opens), ("house", True))
        floors = self.rows.inside(house.key)
        self.assertEqual([row.text for row in floors], ["floor 2", "floor 1"])
        self.assertEqual([row.text for row in self.rows.inside(floors[1].key)],
                         ["wall · 1", "wall · 2"])
        basket, = self.rows.inside(floors[0].key)
        self.assertEqual((basket.text, basket.triangles, basket.opens),
                         ("basket of straw", 3, False))
        self.assertEqual(self.rows.materials(basket.key), ["straw", "wood"])

    def test_each_number_is_found_again_through_the_rows_it_is_in(self):
        for number in range(4):
            key = self.rows.key_of(number)
            self.assertEqual(self.rows.pieces(key) - {number}, set())
            chain = self.rows.chain(key)
            self.assertEqual(chain[-1], key)
            for outer, inner in zip(chain, chain[1:]):
                self.assertIn(inner, [row.key for row in self.rows.inside(outer)])

    def test_every_row_can_be_opened_alone(self):
        for number in range(4):
            key = self.rows.key_of(number)
            self.house.open_alone(*key)
            self.house.step(1.0)
            self.assertEqual((self.house.part, self.house.unit, self.house.piece), key[:3])

    def test_showing_a_thing_again_shows_what_it_is_on(self):
        self.house.hide((2, 3, 0))
        self.house.unhide((3,))
        self.assertEqual(self.house.hidden, {0})

    def test_showing_a_floor_again_that_was_taken_off(self):
        self.house.peel(1)
        self.assertTrue(self.house.is_hidden([2]))
        self.house.unhide((2,))
        self.assertFalse(self.house.is_hidden([2]))
        self.assertEqual(self.house.peeled.number, 0)


if __name__ == "__main__":
    unittest.main()
