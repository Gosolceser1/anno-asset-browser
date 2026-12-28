"""Strips stay with the roof or wall they lie against (strips.py)."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import model_parts  # noqa: E402
import strips  # noqa: E402


def plate(low, high):
    """Two triangles from *low* to *high*, level or upright."""
    (a, b, c), (d, e, f) = low, high
    corners = ((a, b, c), (d, b, c), (d, e, f), (a, e, f))
    return [(tuple(corners[i] for i in three), None, 0) for three in ((0, 1, 2), (0, 2, 3))]


def model(*plates):
    return SimpleNamespace(triangles=[one for own in plates for one in own])


WALL = plate((0, 0, 0), (10, 6, 0))
ROOF = plate((-1, 6.5, -1), (11, 8, 6))
BOARD = plate((-1, 6.4, -1), (11, 6.45, -1))        # along the eaves
RAIL = plate((0, 0, 40), (10, 0.05, 40))            # of a fence far away


def pieces(*plates):
    split = model_parts.split(model(*plates))
    return [split.piece_with(split.piece_of[2 * number]) for number in range(len(plates))]


class StripTests(unittest.TestCase):
    def test_a_board_goes_with_the_roof_it_lies_against(self):
        wall, roof, board = pieces(WALL, ROOF, BOARD)
        self.assertNotEqual(wall, roof)
        self.assertEqual(board, roof)

    def test_a_rail_against_nothing_goes_alone(self):
        self.assertEqual(len({*pieces(WALL, ROOF, RAIL)}), 3)

    def test_a_rail_goes_with_the_wall_that_its_posts_stand_on(self):
        post = plate((10.05, 0, 0), (10.05, 5, 0.1))
        rail = plate((10.1, 4.9, 0), (18, 5, 0.05))
        far = plate((18.05, 0, 0), (18.05, 5, 0.1))
        wall, _roof, *others = pieces(WALL, ROOF, post, rail, far)
        self.assertEqual(others, [wall] * 3)

    def test_what_is_made_of_beams_still_opens(self):
        beams = [plate((0, at, 0), (10, at + 0.05, 0)) for at in range(80)]
        bits = [(model_parts.Box.of([p for t in own for p in t[0]]), [2 * n, 2 * n + 1])
                for n, own in enumerate(beams)]
        self.assertEqual(strips.find(model(*beams), bits, 1.0), {})

    def test_a_strip_comes_off_as_a_small_thing(self):
        split = model_parts.split(model(WALL, ROOF, BOARD))
        self.assertTrue(split.things.is_one(split.things.numbers[4]))


if __name__ == "__main__":
    unittest.main()
