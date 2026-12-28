"""What a collapse leaves on the ground (ground_marks)."""
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import ground_marks  # noqa: E402
from exploded_layout import Box  # noqa: E402
from ground_marks import CRACK, DENT  # noqa: E402

HOUSE = Box((0.0, 0.0, 0.0), (6.0, 8.0, 4.0))


def hit(hard, x=0.0):
    return SimpleNamespace(hard=hard, place=(x, 0.0, 0.0), half=(1.0, 1.0))


class MarkTests(unittest.TestCase):
    def setUp(self):
        self.marks, self.chance = ground_marks.Marks(), random.Random(1)

    def strike(self, one, clock=1.0, kinds=(CRACK, DENT)):
        self.marks.hit(one, 1.0, 10.0, clock, self.chance, kinds)

    def now(self, clock, gone=0.0):
        return self.marks.now(clock, gone, HOUSE, (1.0, 0.8, 0.6))

    def test_only_hard_hits_leave_one_and_only_the_hardest_a_dent(self):
        self.strike(hit(0.2))
        self.assertEqual(self.marks.marks, [])
        self.strike(hit(0.6))
        self.strike(hit(1.0, 5.0))
        self.assertEqual([mark.kind for mark in self.marks.marks], [CRACK, DENT, CRACK])

    def test_a_game_without_a_dent_has_none_and_there_are_never_too_many(self):
        for number in range(40):
            self.strike(hit(1.0, 3.0 * number), kinds=(CRACK,))
        self.assertEqual({mark.kind for mark in self.marks.marks}, {CRACK})
        self.assertLessEqual(len(self.marks.marks), ground_marks.MOST)

    def test_the_dust_lies_down_later_stays_and_goes_on_the_way_home(self):
        self.assertIsNone(self.now(1.0))
        self.strike(hit(1.0))
        shown = [self.now(clock).dust[-1] for clock in (1.5, 4.0, 9.0, 60.0)]
        self.assertEqual(shown[0], 0.0)
        self.assertLess(shown[1], shown[2])
        self.assertEqual(shown[2:], [ground_marks.COVERS] * 2)
        self.assertLess(self.now(9.0, 0.3).dust[-1], shown[2])
        self.assertIsNone(self.now(9.0, 1.0))

    def test_what_went_away_does_not_come_back_when_the_building_is_home(self):
        self.strike(hit(1.0))
        shown = [self.now(9.0 + gone, gone) for gone in (0.0, 0.3, 1.0)]
        self.assertGreater(shown[0].dust[-1], shown[1].dust[-1])
        self.assertIsNone(shown[2])
        self.assertIsNone(self.now(10.1))       # the effect is over: nothing tells how far it is
        self.strike(hit(1.0), clock=10.2)
        self.assertIsNone(self.now(20.0))

    def test_it_fades_when_something_else_begins(self):
        self.strike(hit(1.0))
        self.marks.end(9.0)
        self.assertIsNotNone(self.now(9.2))
        self.assertIsNone(self.now(10.0))

    def test_each_game_has_its_own_pictures(self):
        self.assertNotIn(DENT, ground_marks.SOURCES["117"])
        self.assertFalse(set(ground_marks.SOURCES["117"].values())
                         & set(ground_marks.SOURCES["1800"].values()))


if __name__ == "__main__":
    unittest.main()
