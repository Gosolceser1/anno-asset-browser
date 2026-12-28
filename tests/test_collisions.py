"""The pieces of a building that comes down hit each other (collisions)."""
import math
import os
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import collisions  # noqa: E402
import disassembly  # noqa: E402
import rigid_bodies  # noqa: E402
import shards  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402

BOXES = [Box((-9.0, 0.0, -9.0), (9.0, 0.1, 9.0)), Box((-5.0, 0.1, -5.0), (5.0, 4.0, 5.0)),
         Box((-5.0, 4.0, -5.0), (5.0, 8.0, 5.0)), Box((-4.0, 8.0, -4.0), (4.0, 10.0, 4.0))]


def flight_of(name):
    return disassembly.Disassembly(BOXES, box_around(BOXES), [(n,) for n in range(len(BOXES))],
                                   frozenset({0}), name)


def film_of(hits, moved=0.0, struck=()):
    """A Film in which every body stays at home but is *moved* up; *struck*: {(frame, body)}."""
    count, frames = len(hits.bodies), math.ceil(hits.seconds * rigid_bodies.FRAMES) + 1
    data = array("f")
    for frame in range(frames):
        for body in range(count):
            at = 8 * body
            x, y, z = hits.keys[at:at + 3]
            data.extend((x, y + moved, z, 0.8 if (frame, body) in struck else 0.0,
                         *hits.keys[at + 4:at + 8]))
    return rigid_bodies.Film(data, count)


class CollisionTests(unittest.TestCase):
    def make(self, name="Blown up"):
        flight = flight_of(name)
        split = SimpleNamespace(boxes=BOXES, stories={}, piece_of=range(1000), things=None)
        broken = shards.Shards(split, flight)
        return flight, broken, collisions.Collisions(split, flight, broken.cells)

    def test_all_that_falls_has_bodies_and_the_ground_has_none(self):
        _flight, broken, hits = self.make()
        self.assertEqual(set(hits.falls), {1, 2, 3})
        self.assertEqual(len(hits.bodies), sum(len(broken.cells[n]) if n in broken.cells else 1
                                               for n in hits.falls))
        self.assertLessEqual(len(hits.bodies), rigid_bodies.MOST)

    def test_the_keys_are_where_the_effect_has_each_chunk(self):
        """Also of what stands at home, which is worked out only once."""
        for name in ("Blown up", "Shelled from far away"):
            flight, _broken, hits = self.make(name)
            row = 8 * len(hits.bodies)
            self.assertEqual(len(hits.keys) % row, 0)
            for key in range(len(hits.keys) // row):
                expected = array("f")
                for number in hits._parts:
                    for place, turn in hits._stands(
                            number, flight.pose(number, key / rigid_bodies.KEYS)):
                        expected.extend((*place, 0.0, *turn))
                self.assertEqual(hits.keys[key * row:(key + 1) * row], expected, (name, key))

    def test_there_is_time_to_come_to_rest(self):
        flight, _broken, hits = self.make("Collapsing into a heap")
        self.assertGreaterEqual(flight.lasts, max(hits.falls.values()) + collisions.SETTLES - 1e-6)
        self.assertGreater(flight.seconds, flight.lasts)

    def test_a_foundation_stays_in_the_ground(self):
        boxes = [*BOXES, Box((-6.0, -5.0, -6.0), (6.0, 0.1, 6.0))]
        for name in ("Blown up", "Felled like a tree"):
            flight = disassembly.Disassembly(boxes, box_around(boxes), [(n,) for n in range(5)],
                                             frozenset({0}), name)
            self.assertFalse(flight.moves(4))
            self.assertIn(4, flight.uncut)

    def test_bonds_go_both_ways(self):
        _flight, _broken, hits = self.make("Collapsing into a heap")
        self.assertTrue(any(body.bonds for body in hits.bodies))
        for number, body in enumerate(hits.bodies):
            for side, other in enumerate(body.beside):
                if other >= 0:
                    self.assertEqual(hits.bodies[other].beside[(side + 3) % 6], number)
                if body.bonds & 1 << side:
                    self.assertTrue(hits.bodies[other].bonds & 1 << (side + 3) % 6)

    def test_it_takes_over_without_a_jump(self):
        _flight, _broken, hits = self.make()
        hits.ready(film_of(hits, moved=1.0))
        at, here = hits.falls[1], (0.0, 0.0, 0.0)
        self.assertIsNone(hits.poses(1, at - 0.01, here, None))
        (_x, y, _z), _turn, _pivot = hits.poses(1, at + 0.001, here, None)[0]
        self.assertLess(abs(y), 0.01)
        (_x, y, _z), _turn, _pivot = hits.poses(1, at + 1.0, here, None)[0]
        self.assertAlmostEqual(y, box_around(BOXES).diagonal, 0)

    def test_hits_become_landings_where_the_chunk_is(self):
        flight, _broken, hits = self.make()
        first, _parts = hits._parts[1]
        frame = math.ceil((hits.falls[1] + 0.5) * rigid_bodies.FRAMES)
        hits.ready(film_of(hits, struck={(frame, first)}))
        found = [hit for hit in flight._ways[1].strikes if hit.at > hits.falls[1]]
        self.assertEqual(len(found), 1)
        self.assertAlmostEqual(found[0].at, frame / rigid_bodies.FRAMES)
        self.assertGreaterEqual(found[0].place[1], flight.scene.ground)


if __name__ == "__main__":
    unittest.main()
