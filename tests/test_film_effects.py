"""The effects of the exploded view that are taken from films: folded up on hinges, screwed out of
the ground, a blast that runs backwards or slowly, an earthquake, gravity as a hammer."""
import math
import os
import sys
import unittest
import unittest.mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import effect_pace  # noqa: E402
import disassembly  # noqa: E402
import exploded_shows  # noqa: E402
import shaken_ways  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402
from model_parts import Split  # noqa: E402

GROUND, HOUSE, SHED, ROOF, LAMP = range(5)
BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-2, 0, -2), (2, 5, 2)), Box((5, 0, 0), (7, 4, 2)),
         Box((-2, 5, -2), (2, 8, 2)), Box((1.2, 8, -0.2), (1.6, 8.6, 0.2))]
SIZE = box_around(BOXES).diagonal
FOLDS, CLOCKWORK, BACKWARDS = tuple(assembly.STYLES)[-3:]
SLOWLY, QUAKE, SLAMS = tuple(disassembly.STYLES)[1:4]


def flight(name, boxes=BOXES):
    """Of a model of *boxes*, the first of which is the ground."""
    return exploded_shows.flight_of(
        Split([0], [[0], list(range(1, len(boxes)))], boxes, []), name)


def corner(answer, piece, x, y, z, boxes=BOXES):
    """Where that corner of *piece*, 0 or 1 on each axis, is in the *answer* of a flight."""
    own = boxes[piece]
    point = tuple((own.low, own.high)[side][axis] for axis, side in enumerate((x, y, z)))
    turn = tumbling.shift(*answer[2][piece], point) if piece in answer[2] else (0.0, 0.0, 0.0)
    return tuple(a + b + c for a, b, c in zip(point, turn, answer[0][piece]))


def reach(answer, piece, axis, boxes=BOXES):
    """(the least, the most) of all corners of *piece* on that *axis*."""
    found = [corner(answer, piece, x, y, z, boxes)[axis]
             for x in (0, 1) for y in (0, 1) for z in (0, 1)]
    return min(found), max(found)


def between(first, last, count=40):
    return [first + (last - first) * number / count for number in range(count)]


def setUpModule():
    """The seconds here are those of a house, for this model too (its size: test_slow_motion)."""
    longest = unittest.mock.patch.object(effect_pace, "LONGEST", 1.0)
    longest.start()
    unittest.addModuleCleanup(longest.stop)



class FoldTests(unittest.TestCase):
    def test_each_piece_turns_about_an_edge_of_its_foot_and_does_not_bend(self):
        shown = flight(FOLDS)
        for piece in (HOUSE, SHED, ROOF, LAMP):
            stays = {(x, z) for x in (0, 1) for z in (0, 1)}
            for at in between(shown.starts(piece), shown.hits(piece)):
                answer = shown.at(at)
                stays = {(x, z) for x, z in stays if math.dist(
                    corner(answer, piece, x, 0, z), corner(shown.at(99.0), piece, x, 0, z)) < 1e-6}
            self.assertEqual(len(stays), 2, piece)

    def test_it_begins_a_quarter_turn_open_and_shuts_faster_and_faster(self):
        shown = flight(FOLDS)
        for piece in (HOUSE, SHED, ROOF, LAMP):
            opened = [abs(shown.at(at)[2][piece][1])
                      for at in between(shown.starts(piece), shown.hits(piece))]
            self.assertAlmostEqual(opened[0], 0.5 * math.pi)
            steps = [a - b for a, b in zip(opened, opened[1:])]
            self.assertEqual(steps, sorted(steps))
            self.assertGreater(steps[-1], 0.0)


class FoundationTests(unittest.TestCase):
    """A stone foundation deep in the ground belongs to that, not to the house."""
    DEEP = [*BOXES, Box((-2, -3, -2), (2, 0.1, 2))]

    def test_it_comes_and_moves_with_the_ground(self):
        deep = len(self.DEEP) - 1
        for name in assembly.STYLES:
            shown = flight(name, self.DEEP)
            for at in between(0.0, shown.seconds):
                offsets, faded, turns = shown.at(at)
                self.assertEqual((offsets[deep], faded[deep]), (offsets[GROUND], faded[GROUND]))
                self.assertEqual(turns.get(deep), turns.get(GROUND))
        for name in disassembly.STYLES:
            shown = flight(name, self.DEEP)
            for at in between(0.0, shown.seconds):
                offsets, faded, turns = shown.at(at)
                self.assertEqual((offsets[deep], faded[deep], turns.get(deep)),
                                 (offsets[GROUND], faded[GROUND], turns.get(GROUND)), name)

    def test_the_house_weighs_the_same_with_it(self):
        def hard(boxes):
            return [hit.hard for hit in flight(QUAKE, boxes).landings(HOUSE, 0.0, 99.0)]
        self.assertEqual(hard(self.DEEP), hard(BOXES))


class ClockworkTests(unittest.TestCase):
    def test_the_highest_storey_comes_first_and_the_next_one_lifts_it(self):
        shown, ground = flight(CLOCKWORK), BOXES[GROUND].high[1]
        out = {piece: next(at for at in between(0.0, shown.seconds, 600)
                           if shown.at(at)[0][piece][1] + BOXES[piece].high[1] > ground + 1e-6)
               for piece in (ROOF, HOUSE)}
        self.assertLess(out[ROOF], out[HOUSE])
        for at in between(out[HOUSE], shown.hits(HOUSE) - 0.01):
            offsets = shown.at(at)[0]
            self.assertAlmostEqual(offsets[ROOF][1], offsets[HOUSE][1])     # it stands on it

    def test_a_storey_turns_while_it_comes_out_the_next_one_the_other_way(self):
        shown, ways = flight(CLOCKWORK), {}
        for piece in (ROOF, HOUSE):
            for at in between(0.0, shown.seconds, 600):
                offsets, faded, turns = shown.at(at)
                if not faded[piece] and piece in turns and at < shown.hits(piece):
                    self.assertLess(BOXES[piece].low[1] + offsets[piece][1],
                                    BOXES[GROUND].high[1] + 1e-6)       # not all of it is out
                    ways.setdefault(piece, set()).add(math.copysign(1.0, turns[piece][1]))
        self.assertEqual({len(own) for own in ways.values()}, {1})
        self.assertNotEqual(ways[ROOF], ways[HOUSE])

    def test_it_rests_after_each_notch_and_is_cut_at_the_ground(self):
        shown = flight(CLOCKWORK)
        hits = shown.landings(HOUSE, 0.0, 99.0)
        self.assertGreater(len(hits), 2)
        self.assertEqual(max(hits, key=lambda hit: hit.hard), hits[-1])
        for hit in hits[:-1]:
            still, later = (shown.at(hit.at + gone)[0][HOUSE][1] for gone in (0.01, 0.06))
            self.assertAlmostEqual(still, later)
        self.assertEqual(shown.cut_at(3.0), BOXES[GROUND].high[1])


class BackwardsTests(unittest.TestCase):
    def far(self, shown, at):
        return [math.hypot(*way) / SIZE for way in shown.at(at)[0][1:]]

    def test_all_hang_in_the_air_and_then_slam_together_at_once(self):
        shown = flight(BACKWARDS)
        hits = [shown.hits(piece) for piece in (HOUSE, SHED, ROOF, LAMP)]
        self.assertLess(max(hits) - min(hits), 0.8)
        first, half = self.far(shown, 0.3), self.far(shown, 0.5 * min(hits))
        self.assertGreater(min(first), 0.02)
        for a, b in zip(first, half):
            self.assertAlmostEqual(a, b, delta=0.1 * a + 0.02)      # it hardly moves

    def test_a_blast_throws_what_is_light_further(self):
        first = self.far(flight(BACKWARDS), 0.3)
        self.assertGreater(first[LAMP - 1], first[HOUSE - 1])


class SlowBlastTests(unittest.TestCase):
    def test_it_is_the_same_blast_but_hangs_in_the_air(self):
        blast, slow = flight("Blown up"), flight(SLOWLY)
        self.assertGreater(slow.seconds, blast.seconds + 1.5)
        moved, times = [], between(0.0, slow.seconds, 400)
        for piece in (HOUSE, SHED, ROOF, LAMP):
            hits, slower = (one.landings(piece, 0.0, one.calm) for one in (blast, slow))
            self.assertEqual(hits, slower)
            last = next(at for at in times if slow.landings(piece, at, slow.calm) == [])
            self.assertGreater(last, hits[-1].at + 1.0)
        for at in times[1:]:
            moved.append((slow.runs(at), math.dist(slow.at(at)[0][LAMP],
                                                   slow.at(at - 0.01)[0][LAMP])))
        self.assertLess(min(moved)[0], 0.2)
        self.assertLess(min(moved)[1], 0.2 * max(far for runs, far in moved if runs == 1.0))


class QuakeTests(unittest.TestCase):
    def test_the_house_sways_more_and_more_and_most_at_its_top(self):
        shown = flight(QUAKE)

        def sways(piece, first, last):
            return max(math.hypot(*shown.at(at)[0][piece]) for at in between(first, last))
        self.assertLess(sways(ROOF, 0.0, 0.8), 0.5 * sways(ROOF, 1.8, shaken_ways.FAILS))
        self.assertLess(sways(HOUSE, 1.8, shaken_ways.FAILS), sways(ROOF, 1.8, shaken_ways.FAILS))

    def test_the_ground_floor_gives_in_and_what_is_above_drops_in_one(self):
        shown, ground = flight(QUAKE), BOXES[GROUND].high[1]
        drops = [at for at in between(shaken_ways.FAILS, shown.seconds, 300)
                 if shown.at(at)[0][HOUSE][1] < -0.3]
        down = shown.landings(ROOF, 0.0, 99.0)[0].at
        for at in between(drops[0], down, 8):
            offsets, _faded, turns = shown.at(at)
            self.assertAlmostEqual(offsets[ROOF][1], offsets[HOUSE][1], delta=0.15)
            self.assertLess(turns[ROOF][1], 2.0 * shaken_ways.TILTS)        # still upright
        lies = shown.at(shown.calm - 0.01)
        self.assertLess(reach(lies, ROOF, 1)[0], ground + 2.0)
        self.assertEqual(shown.cut_at(4.0), ground)     # what is pressed into it is not drawn

    def test_columns_fall_over_outwards_when_they_give_in(self):
        ends = (-2, -1.7), (1.7, 2)
        columns = [Box((x[0], 0, z[0]), (x[1], 5, z[1])) for x in ends for z in ends]
        boxes = [BOXES[GROUND], *columns, BOXES[ROOF]]
        shown = flight(QUAKE, boxes)
        lies = shown.at(shown.calm - 0.01)
        for column in range(1, 5):
            low, high = reach(lies, column, 1, boxes)
            self.assertLess(high - low, 0.5)            # it lies flat,
            wide = max(map(abs, (*reach(lies, column, 0, boxes), *reach(lies, column, 2, boxes))))
            self.assertGreater(wide, 3.0)               # and beside the house

    def test_a_loose_piece_falls_off_before_and_beside_the_house(self):
        shown = flight(QUAKE)
        stands = shown.at(shaken_ways.FAILS)
        self.assertLess(reach(stands, LAMP, 1)[1], reach(stands, ROOF, 1)[1] - 1.0)
        self.assertGreater(reach(stands, ROOF, 1)[0], 4.0)      # the house still stands
        lies = shown.at(shown.landings(LAMP, 0.0, shown.calm)[-1].at)
        self.assertAlmostEqual(reach(lies, LAMP, 1)[0], BOXES[GROUND].high[1], delta=0.3)
        self.assertGreater(reach(lies, LAMP, 0)[0], BOXES[HOUSE].high[0])

    def test_what_is_in_the_middle_of_a_wide_roof_does_not_get_that_far(self):
        boxes = [BOXES[GROUND], Box((-8, 0, -8), (8, 2, 8)), Box((-8, 2, -8), (8, 4, 8)),
                 Box((1.2, 4, -0.2), (1.6, 4.6, 0.2))]
        self.assertGreater(reach(flight(QUAKE, boxes).at(shaken_ways.FAILS), 3, 1, boxes)[0], 3.5)

    def test_the_ground_shakes_until_all_lies_there(self):
        shown = flight(QUAKE)
        self.assertEqual((shown.rumbles(0.0), shown.rumbles(2.0)), (0.0, 1.0))
        self.assertEqual(shown.rumbles(shown.seconds), 0.0)
        self.assertEqual(flight("Blown up").rumbles(2.0), 0.0)


class SlamTests(unittest.TestCase):
    def test_it_is_slammed_three_times_harder_each_time(self):
        shown = flight(SLAMS)
        for piece in (HOUSE, SHED, ROOF, LAMP):
            hits = shown.landings(piece, 0.0, shown.calm)
            self.assertEqual(len(hits), 3)
            self.assertEqual([hit.hard for hit in hits], sorted(hit.hard for hit in hits))
            before = [shown.at(shown._clock.shown(hit.at) - 0.3)[0][piece][1] for hit in hits]
            after = [shown.at(shown._clock.shown(hit.at))[0][piece][1] for hit in hits]
            for high, low in zip(before, after):
                self.assertGreater(high, low)

    def test_it_cracks_first_then_breaks_up_then_is_flat(self):
        shown = flight(SLAMS)
        cracked, broken, flat = (shown.at(shown._clock.shown(at + shaken_ways.RISES + 0.4))
                                 for at in shaken_ways.LIFTS)
        self.assertLess(math.hypot(*cracked[0][ROOF]), 0.03 * SIZE)
        self.assertGreater(math.hypot(*broken[0][ROOF]), 0.1 * SIZE)
        self.assertLess(flat[0][ROOF][1], broken[0][ROOF][1])


if __name__ == "__main__":
    unittest.main()
