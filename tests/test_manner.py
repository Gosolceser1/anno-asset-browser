"""How the buildings of each game break: what is read from its files, and what follows."""
import math
import pathlib
import struct
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "app"))

import assembly
import disassembly
import manner
import manner_117
import manner_1800
import manners
import shards
from assembly_ways import PULL
from exploded_layout import Box, box_around

FLAT = (0.0, 0.0, 0.0, 1.0)


def thrown(up, out, pull=10.0, spin=0.0):
    """A flight of a film, thrown so fast, until it is back on the ground."""
    lasts = 2.0 * up / pull
    moments = [lasts * number / 40.0 for number in range(41)]
    return [(at, (out * at, up * at - 0.5 * pull * at * at, 0.0),
             (0.0, math.sin(0.5 * spin * at), 0.0, math.cos(0.5 * spin * at))) for at in moments]


def picture(rows):
    """A movement picture of vertex_animation_117; *rows*: of texels."""
    head = bytearray(128)
    head[:4] = b"DDS "
    struct.pack_into("<II", head, 12, len(rows), len(rows[0]))
    struct.pack_into("<I", head, 84, 113)
    return bytes(head) + b"".join(struct.pack("<4e", *texel) for row in rows for texel in row)


class ThrowTests(unittest.TestCase):
    def test_the_throws_of_a_film_are_in_lengths_of_the_scene(self):
        weak, strong = manner.throws([thrown(9.0, 2.0, spin=1.5), thrown(6.0, 4.0)], PULL)
        length = 10.0 / PULL
        self.assertAlmostEqual(strong.up, 9.0 / length, 2)
        self.assertAlmostEqual(strong.out, 2.0 / length, 2)
        self.assertAlmostEqual(strong.spin, 1.5, 3)
        self.assertAlmostEqual(weak.up, 6.0 / length, 2)

    def test_the_light_are_thrown_the_hardest(self):
        own = manner.PLAIN._replace(throws=(manner.Throw(0.1, 0, 0), manner.Throw(0.9, 0, 0)))
        self.assertEqual([own.throw(light).up for light in (0.0, 0.4, 0.6, 1.0)],
                         [0.1, 0.1, 0.9, 0.9])
        self.assertIsNone(manner.PLAIN.throw(1.0))


class GameTests(unittest.TestCase):
    def test_a_game_without_its_files_has_no_numbers_of_the_other(self):
        def nothing(path):
            raise KeyError(path)
        for read in (manner_117.read, manner_1800.read):
            own = read(nothing)
            self.assertEqual((own.throws, own.floor_by_floor), ((), None))

    def test_1800_goes_floor_by_floor_as_its_file_says(self):
        def files(path):
            if path == manner_1800.DEFAULTS:
                return b"<DestructionDelayPerFloor>250</DestructionDelayPerFloor>"
            raise KeyError(path)
        self.assertEqual(manner_1800.read(files).floor_by_floor, 0.25)

    def test_117_reads_the_throws_from_its_film(self):
        names = ("ENABLED", "TYPE")
        cfg = "".join(f"<VTX_ANIMATION_TEXTURES_{name}>1</VTX_ANIMATION_TEXTURES_{name}>"
                      for name in names) + "".join(
            f"<{name}>{value}</{name}>" for name, value in (
                ("cVtxAnimPosMin", 0), ("cVtxAnimPosMax", 1), ("cVtxAnimPivMin", 0),
                ("cVtxAnimPivMax", 1), ("cVtxAnimNumFrames", 5), ("cVtxAnimSpeed", 1),
                ("VTX_ANIM_AXIS_MODE", 1), ("cVtxAnimPosTex", "p.dds"),
                ("cVtxAnimRotTex", "r.dds")))
        places = picture([[(0.0, high, 0.0, 1.0)] for high in (0.2, 0.5, 0.6, 0.5, 0.0)])
        turns = picture([[(0.5, 0.5, 0.5, 1.0)]] * 5)
        files = {manner_117.FILM: cfg.encode(), "p.dds": places, "r.dds": turns}
        throw, = manner_117.read(files.__getitem__).throws
        self.assertGreater(throw.up, 0.0)
        self.assertEqual(throw.spin, 0.0)

    def test_each_game_is_asked_for_its_own(self):
        manners._known.clear()
        self.addCleanup(manners._known.clear)

        def nothing(path):
            raise KeyError(path)
        self.assertEqual([manners.of((game, nothing)).name for game in ("117", "1800")],
                         ["117", "1800"])
        self.assertIs(manners.of(None), manner.PLAIN)


class EffectTests(unittest.TestCase):
    # three floors on each other, on the ground
    BOXES = [Box((0.0, low, 0.0), (4.0, low + 2.0, 4.0)) for low in (0.0, 2.0, 4.0)]

    def flight(self, kind, name, own):
        return kind(self.BOXES, box_around(self.BOXES), [[0], [1], [2]], frozenset(), name,
                    manner=own)

    def test_the_top_floor_goes_first_where_a_game_goes_floor_by_floor(self):
        flight = self.flight(disassembly.Disassembly, "Collapsing into a heap",
                             manner.PLAIN._replace(floor_by_floor=0.25))
        starts = [flight._ways[number].starts for number in range(3)]
        self.assertAlmostEqual(starts[0] - starts[1], 0.25)
        self.assertAlmostEqual(starts[1] - starts[2], 0.25)

    def test_a_harder_throw_goes_higher(self):
        def highest(up):
            flight = self.flight(disassembly.Disassembly, "Blown up", manner.PLAIN._replace(
                throws=(manner.Throw(up, 0.2, 0.0),)))
            return max(flight.pose(2, 0.05 * step).way[1] for step in range(80))
        self.assertGreater(highest(1.2), highest(0.4) + 0.5)

    def test_stone_does_not_hop_and_comes_slower(self):
        own = manner.PLAIN._replace(hops=0.0, unhurried=1.5)
        plain, stone = (self.flight(assembly.Assembly, assembly.MIDDLE_OUT, one)
                        for one in (manner.PLAIN, own))
        self.assertGreater(stone.seconds, plain.seconds)
        way = stone._ways[2]
        self.assertEqual(way.ends, way.hits)

    def test_what_swings_on_its_rope_hangs_still_when_it_is_let_go(self):
        flight = self.flight(assembly.Assembly, assembly.MIDDLE_OUT,
                             manner.PLAIN._replace(swings=0.2))
        plain = self.flight(assembly.Assembly, assembly.MIDDLE_OUT, manner.PLAIN)
        ways = flight._ways[2], plain._ways[2]

        def apart(at):
            a, b = (way.at(at).way for way in ways)
            return math.dist(a, b)
        middle = ways[0].starts + 0.5 * ways[0].lasts
        self.assertGreater(max(apart(middle + 0.1 * step) for step in range(-3, 4)), 1e-3)
        self.assertAlmostEqual(apart(ways[0].hits - 0.05), 0.0, 6)

    def test_slim_chunks_are_long(self):
        box = Box((0.0, 0.0, 0.0), (8.0, 6.0, 0.5))
        plain, slim = (shards.cells_of(box, 8, 1, long) for long in (1.0, 3.0))

        def shape(cells):
            return cells.step[0] / cells.step[1]
        self.assertGreater(shape(slim), 2.0 * shape(plain))
        self.assertLessEqual(len(slim), 8)


if __name__ == "__main__":
    unittest.main()
