"""What the burning hole leaves hanging in the air burns away as well."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import burn_edge  # noqa: E402
import burn_loose  # noqa: E402
from slice_hole import HoleCut  # noqa: E402

HOLE = HoleCut((0.0, 5.0, 0.0), 0.5, burns=True).shape((-4.0, 0.0, -4.0), (4.0, 10.0, 4.0))
R = HOLE.radius
TOP = 5.0 + R


def post(low, high, x=0.0, parts=8, wide=0.05):
    """A thin upright strip of triangles, its corners shared."""
    levels = [low + (high - low) * part / parts for part in range(parts + 1)]
    for bottom, top in zip(levels, levels[1:]):
        a, b = (x - wide, bottom, 0.0), (x + wide, bottom, 0.0)
        c, d = (x - wide, top, 0.0), (x + wide, top, 0.0)
        yield a, b, c
        yield b, d, c


def plate(height, x=0.0, wide=0.4):
    yield (x - wide, height, -wide), (x + wide, height, -wide), (x, height, wide)


def found(*parts):
    triangles = [(corners, -math.inf, math.inf, 0) for part in parts for corners in part]
    return [step for step in burn_loose.left_hanging([*triangles, None], HOLE, 0.0)
            if step is not None][-1]


class LooseTests(unittest.TestCase):
    def test_what_lost_its_foot_is_loose(self):
        piece, = found(post(5.0, TOP + 0.4 * R, parts=30))
        self.assertGreater(piece.low[1], 5.0 + 0.7 * R)
        self.assertAlmostEqual(piece.high[1], TOP + 0.4 * R)

    def test_what_reaches_the_ground_stands(self):
        self.assertEqual(found(post(0.0, 5.0, parts=30)), [])

    def test_a_rope_holds_no_beam_up_and_falls_with_it(self):
        top = TOP + 0.4 * R
        beam = list(post(5.0, top, parts=30))
        far = (1.22 * R, top - 0.5 * R, 0.0)     # clear of the hole
        anchor = post(0.0, far[1], x=far[0], parts=30)
        thin = 0.004
        rope = [((0.0, top, thin), (0.0, top, -thin), (*far[:2], thin)),
                ((0.0, top, -thin), (*far[:2], -thin), (*far[:2], thin))]
        self.assertEqual(len(found(beam, anchor, rope)), 2)
        # A beam as long and as slanted does hold it.
        wide = 0.12 * R
        strut = [((0.0, top, wide), (0.0, top, -wide), far)]
        self.assertEqual(found(beam, post(0.0, far[1], x=far[0], parts=30), strut), [])

    def test_pieces_side_by_side_burn_as_one(self):
        piece = burn_loose.Loose((0.0, 0.0, 0.0), (0.0, 1.0, 0.0), 0.02)
        beside = burn_loose.Loose((0.05, 0.2, 0.0), (0.05, 0.6, 0.0), 0.02)
        away = burn_loose.Loose((1.0, 0.2, 0.0), (1.0, 0.6, 0.0), 0.02)
        joined = burn_loose._joined([piece, beside, away], 0.1)
        self.assertEqual([one.low for one in joined], [piece.low, away.low])
        self.assertAlmostEqual(joined[0].radius, 0.07)

    def test_what_never_touched_the_hole_stays(self):
        self.assertEqual(found(post(TOP + 0.3 * R, TOP + 0.6 * R)), [])

    def test_a_separate_piece_falls_with_what_it_stood_on(self):
        height = 5.0 + 0.6 * R
        spear = list(post(height, TOP + 0.4 * R, parts=30))
        self.assertEqual(len(found(plate(height), spear)), 1)

    def test_a_piece_on_something_that_stands_stays(self):
        wall = 1.2 * R
        shelf = TOP + 0.1 * R
        on_shelf = post(shelf, shelf + 0.3 * R, x=wall)
        self.assertEqual(found(post(0.0, shelf, x=wall, parts=30), on_shelf), [])

    def test_a_flag_burns_with_its_pole_and_stays_with_it(self):
        """It hangs by its side; its lowest corner touches nothing."""
        height = 5.0 + 0.5 * R

        def flag(x):
            return [((x, height, 0.0), (x, height + 0.2 * R, 0.0), (x + 0.4 * R, height, 0.0))]

        stands, burns = 1.2 * R, 0.75 * R
        self.assertEqual(found(post(0.0, TOP, x=stands, parts=30), flag(stands)), [])
        pieces = found(post(5.0, height + 0.1 * R, x=burns, parts=30, wide=0.01), flag(burns))
        self.assertTrue(any(max(piece.low[0], piece.high[0]) > 1.1 * R for piece in pieces))

    def test_a_spear_of_long_triangles_is_as_long_as_it_looks(self):
        """The town hall's: corners at both ends only, the lower ones burned away."""
        top = TOP + 0.3 * R
        piece, = found(post(5.0, top, parts=1))
        self.assertAlmostEqual(piece.high[1], top)
        self.assertLess(piece.low[1], TOP + 0.05 * R)

    def test_what_is_too_small_to_see_holds_nothing(self):
        height = TOP + 0.3 * R
        crumb = plate(height, wide=0.01 * R)
        arm = post(5.0, height, parts=30)
        self.assertEqual(len(found(arm, crumb)), 1)

    def test_no_more_pieces_than_the_shader_has_room_for(self):
        many = [post(5.0, TOP + 0.3 * R, x=x * R, parts=30)
                for x in (part * 0.09 for part in range(-7, 8))]
        self.assertEqual(len(found(*many)), burn_loose.MOST)


class BurningTests(unittest.TestCase):
    PIECE = burn_loose.Loose((0.0, 1.0, 0.0), (0.0, 3.0, 0.0), 0.5)
    STARTS = burn_loose.STARTS * burn_edge.SECONDS

    def test_it_burns_from_its_foot_up(self):
        self.assertEqual(burn_loose.now([self.PIECE], self.STARTS), ())
        half, = burn_loose.now([self.PIECE], self.STARTS + burn_loose.LASTS / 2.0)
        self.assertEqual(half.low, self.PIECE.low)
        self.assertAlmostEqual(half.high[1], 2.0)
        self.assertEqual(burn_loose.now([self.PIECE], self.STARTS + 99.0), (self.PIECE,))

    def test_a_piece_found_late_does_not_vanish_at_once(self):
        late = self.PIECE._replace(starts=5.0)
        self.assertEqual(burn_loose.now([late], 4.9), ())
        start, = burn_loose.now([late], 5.01)
        self.assertLess(start.high[1], 1.1)

    def test_a_flame_goes_out_with_what_it_burns(self):
        when = burn_loose.gone_at([self.PIECE], (0.1, 2.0, 0.0))
        self.assertAlmostEqual(when, self.STARTS + burn_loose.LASTS / 2.0)
        self.assertEqual(burn_loose.gone_at([self.PIECE], (2.0, 2.0, 0.0)), math.inf)


if __name__ == "__main__":
    unittest.main()
