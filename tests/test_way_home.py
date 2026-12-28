"""A building that was taken apart goes home softly (way_home)."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import disassembly  # noqa: E402
import tumbling  # noqa: E402
import way_home  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

BOXES = [Box((-9.0, 0.0, -9.0), (9.0, 0.1, 9.0)), Box((-5.0, 0.1, -5.0), (5.0, 4.0, 5.0)),
         Box((-5.0, 4.0, -5.0), (5.0, 8.0, 5.0)), Box((-4.0, 8.0, -4.0), (4.0, 10.0, 4.0))]
DT = 1.0 / 160.0


def flight_of(name):
    return disassembly.Disassembly(BOXES, box_around(BOXES), [(n,) for n in range(len(BOXES))],
                                   frozenset({0}), name)


def corners(flight, seconds):
    offsets, _faded, turns = flight.at(seconds)
    found = []
    for piece, box in enumerate(BOXES):
        way = offsets[piece]
        if piece in turns:
            way = tuple(a + b for a, b in zip(way, tumbling.shift(*turns[piece], box.high)))
        found.append(tuple(a + b for a, b in zip(box.high, way)))
    return found


class WayHomeTests(unittest.TestCase):
    def test_no_piece_ever_jerks_on_the_way_back(self):
        size = box_around(BOXES).diagonal
        for name in disassembly.STYLES:
            flight = flight_of(name)
            begins = flight.seconds - flight._back
            before = [corners(flight, begins + step * DT) for step in range(2)]
            for step in range(2, int(flight._back / DT) + 3):
                now = corners(flight, begins + step * DT)
                for a, b, c in zip(*before, now):
                    kick = math.hypot(*(x - 2.0 * y + z for x, y, z in zip(a, b, c))) / DT / size
                    self.assertLess(kick, 0.35, (name, step * DT))
                before = [before[1], now]

    def test_it_begins_where_all_lay_and_ends_at_home(self):
        for name in disassembly.STYLES:
            flight = flight_of(name)
            lies = flight.seconds - flight._back
            for a, b in zip(corners(flight, lies), corners(flight, lies + 1e-4)):
                self.assertLess(math.dist(a, b), 1e-3, name)
            for a, box in zip(corners(flight, flight.seconds - 1e-4), BOXES):
                self.assertLess(math.dist(a, box.high), 1e-3, name)

    def test_the_lowest_goes_first(self):
        flight = flight_of("Blown up")
        half = flight.seconds - 0.5 * flight._back
        shares = [flight.home(piece, half) for piece in (1, 2, 3)]
        self.assertEqual(shares, sorted(shares, reverse=True))
        self.assertGreater(shares[0], shares[2])

    def test_it_does_not_all_come_home_at_the_end(self):
        class Way:
            weight = 1.0
        ways = {piece: Way() for piece in range(100)}
        home = way_home.WayHome(ways, [Box((0.0, n, 0.0), (1.0, n + 1.0, 1.0)) for n in ways])
        there = [sum(home.share(piece, gone) > 0.98 for piece in ways) for gone in (0.6, 0.8)]
        self.assertGreater(there[0], 25)
        self.assertGreater(there[1], 65)

    def test_a_chunk_goes_the_shorter_way_round(self):
        pose = (2.0, 0.0, 0.0), tumbling.quaternion(tumbling.Spin((0.0, 1.0, 0.0), (0, 0, 0), 1.0),
                                                    5.0), (0.0, 0.0, 0.0)
        way, turn, _pivot = way_home.pose_of(pose, 0.5)
        self.assertAlmostEqual(way[0], 1.0)
        self.assertGreater(way[1], 0.0)
        self.assertAlmostEqual(2.0 * math.acos(abs(turn[3])), 0.5 * (math.tau - 5.0), 5)
        self.assertEqual(way_home.pose_of(pose, 1.0)[0], (0.0, 0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
