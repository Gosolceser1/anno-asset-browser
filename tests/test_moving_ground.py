"""The ground and the people on it take part in the effects of the exploded view."""
import math
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import disassembly  # noqa: E402
import assembly  # noqa: E402
import gl_exploded  # noqa: E402
import live_ground  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

GROUND, HOUSE, SHED = range(3)
BOXES = [Box((-9, -1, -9), (9, 0.2, 9)), Box((-2, 0, -2), (2, 5, 2)), Box((5, 0, 0), (7, 4, 2))]
SIZE = box_around(BOXES).diagonal
LEAVE = {"Carried off by a whirlwind", "Into a black hole", "Lifted off piece by piece"}
STANDS = (3.0, 0.2, -3.0), (-6.0, 0.2, 4.0)


def flight(name, ground=frozenset({GROUND})):
    kind = disassembly.Disassembly if name in disassembly.STYLES else assembly.Assembly
    return kind(BOXES, box_around(BOXES), [[piece] for piece in range(3)], ground, name)


def corner(answer, piece, point):
    """Where that *point* of *piece* is in the *answer* of a flight."""
    turn = tumbling.shift(*answer[2][piece], point) if piece in answer[2] else (0.0,) * 3
    return tuple(a + b + c for a, b, c in zip(point, turn, answer[0][piece]))


def times(shown, count=300):
    return [shown.seconds * number / count for number in range(count + 1)]


class GroundTests(unittest.TestCase):
    EDGE = (9.0, 0.2, 9.0)

    def test_it_takes_part_in_every_effect_and_is_back_at_the_end(self):
        for name in (*assembly.STYLES, *disassembly.STYLES):
            shown = flight(name)
            most = max(math.dist(corner(shown.at(at), GROUND, self.EDGE), self.EDGE)
                       for at in times(shown) if at > assembly.GROUND)
            self.assertGreater(most, 0.001 * SIZE, name)
            self.assertEqual(shown.at(shown.seconds), ([(0.0,) * 3] * 3, [0.0] * 3, {}), name)

    def test_it_does_not_jump(self):
        for name in (*assembly.STYLES, *disassembly.STYLES):
            shown, step, seen = flight(name), 0.005, None
            for number in range(int(shown.seconds / step) + 2):
                answer = shown.at(number * step)
                now = corner(answer, GROUND, self.EDGE), answer[1][GROUND]
                if seen and min(seen[1], now[1]) < 0.99:
                    self.assertLess(math.dist(seen[0], now[0]), 0.06 * SIZE, (name, number * step))
                seen = now

    def test_what_stands_on_it_goes_along(self):
        shown = flight("Shaken down by an earthquake")
        answer = shown.at(2.0)
        foot = 0.0, 0.2, 0.0
        self.assertGreater(math.dist(corner(answer, GROUND, self.EDGE), self.EDGE), 0.02)
        self.assertLess(math.dist(corner(answer, HOUSE, foot), corner(answer, GROUND, foot)), 0.25)

    def test_it_is_taken_last_of_all(self):
        for name in LEAVE:
            shown = flight(name)
            gone = next(at for at in times(shown) if min(shown.at(at)[1][1:]) == 1.0)
            self.assertEqual(shown.at(gone)[1][GROUND], 0.0, name)
            self.assertAlmostEqual(shown.at(shown.calm)[1][GROUND], 1.0, 6, name)

    def test_without_a_ground_nothing_else_is_changed(self):
        shown = flight("Shaken down by an earthquake", frozenset())
        self.assertEqual(shown.uncut, frozenset())
        self.assertLess(flight("Lifted off piece by piece", frozenset()).seconds,
                        flight("Lifted off piece by piece").seconds)


class PushTests(unittest.TestCase):
    def test_nobody_is_moved_before_it_begins_nor_at_the_end(self):
        for name in disassembly.STYLES:
            shown = flight(name)
            self.assertIsNone(shown.pushes(0.0), name)
            for place in STANDS:
                way, _spin, _angle, faded = shown.push(place, shown.seconds) or ((0, 0, 0), 0, 0, 0)
                self.assertEqual((*way, faded), (0.0, 0.0, 0.0, 0.0), name)

    def test_a_push_does_not_jump_while_somebody_is_seen(self):
        step = 0.005
        for name in disassembly.STYLES:
            shown = flight(name)
            for place in STANDS:
                before = (0.0, 0.0, 0.0), None, 0.0, 0.0
                for number in range(int(shown.seconds / step) + 1):
                    now = shown.push(place, number * step) or ((0.0,) * 3, None, 0.0, 0.0)
                    if min(before[3], now[3]) < 0.95 and number * step < shown.calm:
                        self.assertLess(math.dist(before[0], now[0]), 0.06 * SIZE,
                                        (name, number * step))
                    before = now

    def test_a_blast_throws_people_outwards_and_they_lie(self):
        shown = flight("Blown up")
        for x, y, z in STANDS:
            (a, up, b), _spin, angle, faded = shown.push((x, y, z), shown.calm - 0.01)
            self.assertGreater(a * x + b * z, 0.0)
            self.assertEqual((up, faded), (0.0, 0.0))
            self.assertAlmostEqual(angle, 0.5 * math.pi)

    def test_nobody_is_left_when_the_ground_goes(self):
        for name in LEAVE - {"Lifted off piece by piece"}:
            shown = flight(name)
            for place in STANDS:
                self.assertEqual(shown.push(place, shown.calm)[3], 1.0, name)


class CutTests(unittest.TestCase):
    def test_the_ground_has_a_mark_that_it_is_not_cut(self):
        shown = flight("Shaken down by an earthquake")
        for at in (0.0, 2.0):
            offsets, faded, turns = shown.at(at)
            explosion = SimpleNamespace(
                offsets=offsets, faded=faded, turns=turns, flight=shown,
                split=SimpleNamespace(stories={}, things=None))
            texels = gl_exploded._texels(explosion, 0)
            marks = [texels[piece * 8 + 15] for piece in range(3)]
            self.assertLess(marks[GROUND], 0.0)
            self.assertGreaterEqual(min(marks[HOUSE:]), 0.0)
            self.assertEqual(marks[GROUND] < -0.5, GROUND in turns)
        self.assertIn("!stays", live_ground.GLSL)


if __name__ == "__main__":
    unittest.main()
