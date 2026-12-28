"""Walls that break into chunks."""
import dataclasses
import math
import os
import sys
import unittest
from array import array

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import exploded_shows  # noqa: E402
import falling  # noqa: E402
import gl_exploded  # noqa: E402
import shards  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split  # noqa: E402
from small_things import Things  # noqa: E402

BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-4, 0.2, -4), (4, 8, 4)),
         Box((5, 0.2, 0), (9, 6, 0.4)), Box((-4, 8, -4), (4, 12, 4))]
LAMP = Box((8.4, 5, 0.4), (8.7, 5.5, 0.7))


def explosion():
    things = Things(array("H", [0, 1, 2, 3, 4]), 4, [2], [LAMP])
    return Explosion(Split(array("H", [0, 1, 2, 3, 2]), [[0], [1, 2, 3]], BOXES, [],
                           things=things))


def flight(own, name):
    return exploded_shows.flight_of(own.split, name, frozenset(), 30.0, (0.0, 1.0))


class CellsTests(unittest.TestCase):
    def test_a_wall_breaks_across_its_long_sides_only(self):
        cells = shards.cells_of(BOXES[2], 7, 2)
        self.assertEqual(cells.count[2], 1)
        self.assertGreaterEqual(len(cells), 4)
        self.assertLessEqual(len(cells), 7)
        for chunk in range(len(cells)):
            self.assertEqual(cells.nearest([low + step * at for low, step, at in zip(
                cells.low, cells.step, cells.place(chunk))]), chunk)

    def test_chance_is_even(self):
        found = [shards.by_chance(seed, chunk, axis) for seed in range(20) for chunk in range(7)
                 for axis in range(3)]
        self.assertAlmostEqual(sum(found) / len(found), 0.5, 1)
        self.assertGreater(len(set(found)), 400)


class PlayedTests(unittest.TestCase):
    def poses(self, name):
        own = explosion()
        own.assemble(flight(own, name))
        found = []
        for step in range(int(60 * own.flight.seconds) + 5):
            own.step(step / 60)
            if own.flight is None:
                break
            found.append((own.flown, dict(own.shards.poses), own.offsets, own.turns))
        return own, found

    def test_chunks_lie_on_the_ground_in_the_end_and_never_jump(self):
        for name in ("Blown up", "Collapsing into a heap", "Felled like a tree"):
            own = explosion()
            show = flight(own, name)
            own.assemble(show)
            broken, before, at = own.shards, {}, 0.0
            self.assertTrue(broken.cells, name)
            while at < show.calm:
                offsets, _faded, turns = show.at(at)
                broken.place(at, offsets, turns)
                for number, poses in broken.poses.items():
                    for chunk, (way, _turned, _pivot) in enumerate(poses):
                        if (number, chunk) in before:
                            self.assertLess(math.dist(before[number, chunk], way), 1.6,
                                            (name, number, chunk, at))
                        before[number, chunk] = way
                at += 1 / 60
            self.assertTrue(broken.poses, name)
            for number, poses in broken.poses.items():
                own_break = broken._breaks[number]
                if own_break.lands is None:
                    continue
                for chunk, (way, turned, home) in enumerate(poses):
                    part = broken.cells[number].box(chunk)
                    low = home[1] + way[1] - falling.halves(part, turned)[1]
                    self.assertAlmostEqual(low, own_break.height, 1, (name, number, chunk))

    def test_they_close_up_as_the_wall_arrives(self):
        own = explosion()
        show = flight(own, assembly.MIDDLE_OUT)
        own.assemble(show)
        number = 2
        hits = show.hits(number)
        far = []
        for at in (hits - 0.7, hits - 0.3, hits - 0.02, hits + 0.05):
            offsets, _faded, turns = show.at(at)
            own.shards.place(at, offsets, turns)
            poses = own.shards.poses.get(number, ())
            far.append(max((math.dist(way, offsets[number]) for way, *_rest in poses),
                           default=0.0))
        self.assertGreater(far[0], far[1])
        self.assertGreater(far[1], far[2])
        self.assertLess(far[2], 0.1)
        self.assertEqual(far[3], 0.0)

    def test_the_rows_for_the_card_have_each_chunk_once(self):
        own = explosion()
        show = flight(own, "Collapsing into a heap")
        own.assemble(show)
        own._flown = show.calm - 0.1
        own._place()
        draws = gl_exploded._most(own.split, own.shards)
        self.assertEqual(draws, max(len(cells) for cells in own.shards.cells.values()))
        seen = set()
        for story in range(draws):
            texels = gl_exploded._texels(own, story)
            at = (2 + 1) * 8
            if texels[at + 4] > texels[at + 5]:
                continue                                # nothing of it in this drawing
            row = int(texels[at + 7])
            code = int(texels[row * 8 + 7])
            grid = code // shards.CELLS
            seen.add(code % shards.CELLS)
            self.assertEqual(tuple(round(value, 4) for value in texels[grid * 8:grid * 8 + 3]),
                             tuple(round(value, 4) for value in BOXES[2].low))
            self.assertEqual(texels[grid * 8 + 3], 2.0)
        self.assertEqual(seen, set(range(len(own.shards.cells[2]))))
        lamp = gl_exploded._texels(own, 0)[(4 + 1) * 8:(4 + 2) * 8]
        self.assertGreater(lamp[7], 0.0)                # with its chunk, uncut
        self.assertEqual(gl_exploded._texels(own, 0)[int(lamp[7]) * 8 + 7], 0.0)

    def test_a_flame_goes_with_its_chunk(self):
        own = explosion()
        show = flight(own, "Blown up")
        own.assemble(show)
        own._flown = show.calm - 0.1
        own._place()
        point = LAMP.middle
        own._carriers["flame"], own._stands_on["flame"] = 2, None
        way = own.carry("flame", point)
        lies = [a + b for a, b in zip(point, way)]
        chunk = own.shards.cells[2].nearest(point)
        offset, _turned, home = own.shards.poses[2][chunk]
        middle = [a + b for a, b in zip(home, offset)]
        self.assertAlmostEqual(math.dist(lies, middle), math.dist(point, home), 5)

    def test_nothing_breaks_when_it_would_be_too_much_to_draw(self):
        own = explosion()
        own.split = dataclasses.replace(own.split, piece_of=array("H", [1]) * 3_000_000)
        show = flight(own, "Blown up")
        self.assertFalse(shards.Shards(own.split, show).cells)

    def test_it_is_whole_again_when_the_show_is_over(self):
        own, found = self.poses("Blown up")
        self.assertTrue(any(poses for _at, poses, *_rest in found))
        self.assertIsNone(own.shards)
        self.assertEqual(gl_exploded._most(own.split, own.shards), 1)


if __name__ == "__main__":
    unittest.main()
