"""The room inside an arena or a courtyard (open_middle)."""
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import open_middle  # noqa: E402
from exploded_layout import Box  # noqa: E402


def block(low, high):
    """The top and the four sides of a box."""
    (a, b, c), (d, e, f) = low, high
    faces = [((a, e, c), (d, e, c), (d, e, f), (a, e, f)),
             ((a, b, c), (d, b, c), (d, e, c), (a, e, c)),
             ((a, b, f), (d, b, f), (d, e, f), (a, e, f)),
             ((a, b, c), (a, b, f), (a, e, f), (a, e, c)),
             ((d, b, c), (d, b, f), (d, e, f), (d, e, c))]
    return [((p, q, r), None, 0) for p, q, s, t in faces for p, q, r in ((p, q, s), (p, s, t))]


def arena(gate=0.0):
    """Walls 6 high around a floor of 40 by 16, on ground that reaches further."""
    return [*block((-30, -1, -20), (30, 0, 20)),
            *block((-22, 0, -10), (22, 6, -8)), *block((-22, 0, 8), (22, 6, 10)),
            *block((-22, 0, -10), (-20, 6, 10)), *block((20, 0, -10), (22, 6 - gate, 10))]


def found(triangles):
    box = Box.of([corner for corners, _places, _material in triangles for corner in corners])
    return open_middle.find(triangles, box or Box((0.0,) * 3, (0.0,) * 3), 0.0)


class RoomTests(unittest.TestCase):
    def test_an_arena_has_a_room_with_its_long_way(self):
        room = found(arena())
        for own, wanted in zip((*room.middle, room.floor), (0.0, 0.0, 0.0)):
            self.assertAlmostEqual(own, wanted, delta=1.0)
        self.assertGreater(abs(room.axis[0]), 0.99)
        self.assertAlmostEqual(room.floor_long, 19.0, delta=2.5)
        self.assertAlmostEqual(room.floor_wide, 7.0, delta=1.5)
        self.assertAlmostEqual(room.rim, 6.0, delta=0.1)

    def test_a_lower_gate_is_the_rim(self):
        self.assertAlmostEqual(found(arena(2.0)).rim, 4.0, delta=0.1)

    def test_a_house_a_hall_with_a_parapet_and_nothing_have_none(self):
        house = [*block((-30, -1, -20), (30, 0, 20)), *block((-10, 0, -8), (10, 9, 8))]
        parapet = [*house, *block((-10, 9, -8), (10, 9.8, -7)), *block((-10, 9, 7), (10, 9.8, 8)),
                   *block((-10, 9, -8), (-9, 9.8, 8)), *block((9, 9, -8), (10, 9.8, 8))]
        for triangles in (house, parapet, []):
            self.assertIsNone(found(triangles))

    def test_the_way_through_goes_beside_what_stands_in_the_middle(self):
        room = found([*arena(), *block((-14, 0, -1.5), (14, 4, 1.5))])
        self.assertGreater(abs(room.lane), 1.5)
        self.assertGreater(room.top(0.0, 0.0), 3.9)
        side = room.middle[1] + room.lane * room.axis[0]
        self.assertLess(room.top(0.0, side), 0.5)
        self.assertEqual(room.top(900.0, 0.0), -math.inf)

    def test_it_finds_the_same_room_turned(self):
        cos, sin = math.cos(0.6), math.sin(0.6)
        turned = [(tuple((x * cos - z * sin, y, x * sin + z * cos) for x, y, z in corners), None, 0)
                  for corners, _places, _material in arena()]
        room = found(turned)
        self.assertGreater(abs(room.axis[0] * cos + room.axis[1] * sin), 0.98)


if __name__ == "__main__":
    unittest.main()
