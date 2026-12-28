"""How the pieces that burst off a floor turn on their way (tumbling.py)."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import adrift  # noqa: E402
import gl_exploded  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import STILL, Explosion  # noqa: E402
from model_parts import Split, Spot  # noqa: E402

BOXES = [Box((0, 0, 0), (10, 3, 10)), Box((0, 3, 0), (10, 6, 10)), Box((-1, 6, -1), (11, 9, 11)),
         Box((4, 3.5, 10), (5, 5.5, 13))]


def by_shader(quaternion, arm):
    """live_ground.turned_apart."""
    *q, w = quaternion

    def cross(a, b):
        return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    inner = [a + w * b for a, b in zip(cross(q, arm), arm)]
    return [a + 2.0 * b for a, b in zip(arm, cross(q, inner))]


class TumblingTests(unittest.TestCase):
    def setUp(self):
        self.house = Explosion(Split([0], [[0, 1, 2, 3]], BOXES, []), "Layers")

    def play(self, seconds, start=1.0):
        for step in range(round(seconds * 50)):
            self.house.step(start + 0.02 * step)
            yield self.house

    def test_a_piece_tips_over_and_is_nearly_upright_where_it_ends(self):
        self.assertEqual((tumbling.lean(0.0), tumbling.lean(1.0)), (0.0, tumbling.ENDS))
        self.assertAlmostEqual(max(tumbling.lean(k / 1000) for k in range(1001)), 1.0, 5)

    def test_only_what_flies_off_turns(self):
        self.house.open_to(1.0)
        seen = {number for house in self.play(8.0) for number in house.turns}
        self.assertEqual(seen, {3})

    def test_what_has_burst_off_never_stands_still_while_the_picture_plays(self):
        self.house.open_to(1.0, at_once=True)
        still, goal = list(self.house.offsets), list(self.house.goal())
        seen = []
        for step in range(400):
            self.assertFalse(self.house.step(1.0 + 0.05 * step, plays=True))
            seen.append((self.house.offsets[3], self.house.turns[3][1]))
        self.assertEqual(len(set(seen[1:])), 399)
        self.assertEqual(self.house.offsets[:3], still[:3])         # the floors do
        self.assertEqual(self.house.goal(), goal)                   # and so the names
        whole = Box((-1, 0, -1), (11, 9, 13)).diagonal
        self.assertLess(max(math.dist(way, still[3]) for way, _angle in seen), 0.03 * whole)

    def test_it_hangs_still_while_the_picture_is_paused_and_is_home_once_closed(self):
        self.house.open_to(1.0, at_once=True)
        before = self.house.version
        for step in range(10):
            self.house.step(1.0 + 0.05 * step, plays=False)
        self.assertEqual(self.house.version, before)
        for step in range(100):
            self.house.step(2.0 + 0.05 * step, plays=True)
        self.house.open_to(0.0)
        for step in range(400):
            self.house.step(8.0 + 0.02 * step, plays=True)
        self.assertEqual((self.house.offsets, self.house.turns), ([STILL] * 4, {}))
        self.assertFalse(self.house.hangs)

    def test_the_wave_never_makes_a_light_piece_jump(self):
        spin = tumbling.Spin((0.0, 1.0, 0.0), (1.0, 2.0, 3.0), 1.0, 0.9, 20.0)
        moments = [adrift.now(spin, 0.05 * step) for step in range(4000)]
        for (way, angle), (then, later) in zip(moments, moments[1:]):
            self.assertLess(math.dist(way, then), 0.04)
            turned = (later - angle + math.pi) % math.tau - math.pi
            self.assertLess(abs(turned), 0.04)

    def test_the_card_turns_as_the_lights_on_a_piece_do(self):
        spin = tumbling.of(self.house.split, self.house.way.fronts)[3]
        self.assertAlmostEqual(math.hypot(*spin.axis), 1.0)
        point = 5.0, 5.0, 12.0
        arm = [a - b for a, b in zip(point, spin.pivot)]
        there = by_shader(tumbling.quaternion(spin, 0.7), arm)
        for a, b, c in zip(there, arm, tumbling.shift(spin, 0.7, point)):
            self.assertAlmostEqual(a - b, c)

    def test_its_top_tips_the_way_it_flies(self):
        spin = tumbling.of(self.house.split, self.house.way.fronts)[3]
        x, y, z = spin.pivot
        way = self.house.way.fronts.ways[3]
        gone = tumbling.shift(spin, 0.3, (x, y + 1.0, z))
        self.assertGreater(gone[0] * way[0] + gone[2] * way[2], 0.0)

    def test_the_turns_are_the_last_rows_of_the_texture(self):
        self.house.open_to(1.0)
        turning = next(house for house in self.play(5.0) if house.turns)
        texels = gl_exploded._texels(turning, 0)
        self.assertEqual([texels[(piece + 1) * 8 + 7] for piece in range(4)], [0, 0, 0, 5])
        spin, angle = turning.turns[3]
        for a, b in zip(texels[40:47], (*tumbling.quaternion(spin, angle), *spin.pivot)):
            self.assertAlmostEqual(a, b, 5)

    def test_only_the_rows_of_what_hangs_are_written_anew_and_they_are_right(self):
        self.house.open_to(1.0, at_once=True)
        self.house.step(1.0, plays=True)
        rows, kept = None, 0
        for step in range(1, 60):
            self.house.step(1.0 + 0.05 * step, plays=True)
            if rows is not None and rows.follow(self.house):
                kept += 1
            else:
                rows = gl_exploded._Rows(self.house, 0)
            self.assertEqual(rows.texels, gl_exploded._texels(self.house, 0))
        self.assertGreater(kept, 50)
        self.house._hand_on([0], (1.0, 0.0, 0.0))   # a floor moves: all is made anew
        self.house.step(5.0, plays=True)
        self.assertFalse(rows.follow(self.house))

    def test_names_and_edges_rest_while_only_what_hangs_moves(self):
        self.house.open_to(1.0, at_once=True)
        self.house.step(1.0, plays=True)
        self.house.step(1.05, plays=True)
        stands, version = self.house.stands, self.house.version
        for step in range(2, 20):
            self.house.step(1.0 + 0.05 * step, plays=True)
        self.assertEqual(self.house.stands, stands)
        self.assertGreater(self.house.version, version)
        self.house.open_to(0.5)
        self.house.step(2.0, plays=True)
        self.house.step(2.1, plays=True)
        self.assertNotEqual(self.house.stands, stands)

    def test_what_stands_still_is_not_moved(self):
        self.assertEqual(self.house.turned(3, (1.0, 2.0, 3.0)), STILL)


class SmokeTests(unittest.TestCase):
    def test_smoke_goes_with_the_story_below_it_not_with_the_top_at_the_other_end(self):
        boxes = [Box((0, 0, 0), (10, 2, 2)), Box((6, 2, 0), (10, 3, 2))]
        works = Split([0], [[0, 1]], boxes, [Spot(Box((0, 0, 0), (10, 3, 2)), 0, None)],
                      {0: ((2.0,), [0, 1])})
        self.assertEqual(works.piece_at((1, 3.5, 1), rises=True), 0)
        self.assertEqual(works.piece_at((8, 3.5, 1), rises=True), 1)
        self.assertEqual(works.piece_at((8, 1.0, 1)), 0)


if __name__ == "__main__":
    unittest.main()
