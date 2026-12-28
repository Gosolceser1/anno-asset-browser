"""Time in the effects of the exploded view (slow_motion.py) and when it changes (effect_pace.py)."""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import assembly  # noqa: E402
import disassembly  # noqa: E402
import effect_pace  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402
from slow_motion import AS_ALWAYS, HOLDS, Clock, Knot, slow, stop  # noqa: E402

SLOW = Clock(slow(1.3, 0.1, 2.0, brakes=0.5, starts=1.0))
FAST = Clock([Knot(1.0, 1.0), Knot(2.0, 2.5), Knot(6.0, 2.5), Knot(7.0, 0.4), Knot(8.0, 1.0)])
ALL = Clock([*slow(1.3, 0.1, 2.0), *stop(2.0, 0.08), Knot(3.0, 1.0), Knot(4.0, 2.0)])
TIMES = [number * 0.01 for number in range(900)]
BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-3, 0.2, -3), (3, 4, 3)), Box((-3, 4, -3), (3, 8, 3)),
         Box((-3, 8, -3), (3, 10, 3)), Box((1, 10, 1), (1.5, 11, 1.5)),
         Box((3, 0.2, 0), (4, 2, 1)), Box((-4, 0.2, 0), (-3, 2, 1)), Box((0, 0.2, 3), (1, 2, 4))]


def flight(name):
    kind = disassembly.Disassembly if name in disassembly.STYLES else assembly.Assembly
    return kind(BOXES, box_around(BOXES), [[piece] for piece in range(len(BOXES))],
                frozenset({0}), name)


class ClockTests(unittest.TestCase):
    def test_time_runs_as_always_before_and_after_and_hardly_between(self):
        begins = SLOW.shown(1.3) - 0.5
        ends = begins + 0.5 + 2.0 + 1.0
        for at in (0.0, begins - 0.01, ends + 0.01, ends + 9.0):
            self.assertAlmostEqual(SLOW.runs(at), 1.0)
        for at in (begins + 0.51, begins + 1.5, begins + 2.49):
            self.assertAlmostEqual(SLOW.runs(at), 0.1, places=2)
        # The braking and the starting lose half of what they last.
        self.assertAlmostEqual(ends - SLOW.played(ends), 0.9 * (0.25 + 2.0 + 0.5))

    def test_it_never_jumps_and_never_runs_backwards(self):
        for clock in (SLOW, FAST):
            played = [clock.played(at) for at in TIMES]
            for at, before, now in zip(TIMES, played, played[1:]):
                self.assertAlmostEqual((now - before) / 0.01, clock.runs(at + 0.005), delta=0.02)
        played = [ALL.played(at) for at in TIMES]
        self.assertEqual(played, sorted(played))

    def test_when_something_is_shown_is_the_other_way_round(self):
        for clock in (SLOW, FAST, ALL):
            for at in TIMES:
                self.assertAlmostEqual(clock.shown(clock.played(at)), at, places=5)

    def test_after_a_blow_all_is_slower_for_a_blink_and_nothing_snaps(self):
        clock = Clock(stop(2.0, 0.08))
        self.assertEqual((clock.runs(1.99), clock.runs(2.6)), (1.0, 1.0))
        self.assertAlmostEqual(clock.runs(2.12), HOLDS)
        paces = [clock.runs(step / 160) for step in range(300, 420)]
        self.assertLess(max(abs(a - b) for a, b in zip(paces, paces[1:])), 0.08)
        self.assertGreaterEqual(min(paces), HOLDS - 1e-9)

    def test_without_a_change_all_is_as_always(self):
        for at in (0.0, 0.4, 7.0):
            self.assertEqual((AS_ALWAYS.played(at), AS_ALWAYS.shown(at), AS_ALWAYS.runs(at)),
                             (at, at, 1.0))


class EffectTests(unittest.TestCase):
    def test_every_name_is_one_of_an_effect(self):
        self.assertLessEqual(set(effect_pace.PACES), {*assembly.STYLES, *disassembly.STYLES})

    def test_each_effect_begins_and_ends_as_always_and_never_stands_still_for_long(self):
        for name in (*assembly.STYLES, *disassembly.STYLES):
            shown, still = flight(name), 0.0
            self.assertAlmostEqual(shown.runs(shown.seconds), 1.0, 5, name)
            for number in range(int(shown.calm / 0.01)):
                still = still + 0.01 if shown.runs(0.01 * number) < 0.05 else 0.0
                self.assertLess(still, 0.21 if "bullet" not in name else 40.0, name)
            self.assertLess(shown.told(shown.calm, ), 1.3, name)

    def test_the_large_blow_comes_at_full_speed(self):
        for name in ("Lifted and slammed by gravity", "Losing its weight, then crashing down",
                     "Floor by floor from the sky", "Explosion running backwards"):
            shown = flight(name)
            slowest = min(shown.runs(0.01 * at) for at in range(int(100 * shown.calm)))
            self.assertLess(slowest, 0.36, name)
            hit = max((hit for way in shown._ways.values() for hit in way.strikes),
                      key=lambda hit: (hit.hard, hit.at))
            self.assertAlmostEqual(shown.runs(shown._clock.shown(hit.at) - 0.01), 1.0, 5, name)

    def test_what_is_heavy_never_falls_faster_than_as_always(self):
        for name in ("Blown up", "Shaken down by an earthquake", "Lifted and slammed by gravity",
                     "Collapsing into a heap", "Felled like a tree", "Raining down, tumbling",
                     "Losing its weight, then crashing down", "Floor by floor from the sky"):
            shown = flight(name)
            self.assertLessEqual(max(shown.runs(0.01 * at) for at in range(900)), 1.0 + 1e-9, name)

    def test_a_large_building_takes_longer_by_the_root_of_its_size(self):
        self.assertEqual([effect_pace.longer(size) for size in (1.0, 6.0)], [1.0, 1.0])
        self.assertAlmostEqual(effect_pace.longer(6.0 * 1.44), 1.2)
        self.assertEqual(effect_pace.longer(1000.0), effect_pace.LONGEST)

    def test_and_so_does_each_fall_in_it(self):
        falls = {}
        for times in (6.0 / box_around(BOXES).diagonal, 12.0 / box_around(BOXES).diagonal):
            boxes = [Box(*(tuple(times * value for value in end) for end in (box.low, box.high)))
                     for box in BOXES]
            shown = disassembly.Disassembly(
                boxes, box_around(boxes), [[piece] for piece in range(len(boxes))],
                frozenset({0}), "Collapsing into a heap")
            way = max((shown._ways[piece] for piece in range(1, len(boxes))),
                      key=lambda one: one.weight)
            falls[times] = shown._clock.shown(way.strikes[0].at) - shown._clock.shown(way.starts)
        small, large = falls.values()
        self.assertAlmostEqual(large / small, math.sqrt(2.0), 3)


if __name__ == "__main__":
    unittest.main()
