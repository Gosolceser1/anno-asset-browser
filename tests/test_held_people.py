"""Who is off the ground in an effect stands still (held_people)."""
import math
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import held_people  # noqa: E402
from exploded_layout import Box  # noqa: E402

STILL = (0.0, 0.0, 0.0)
FLOOR, UPSTAIRS, OUTSIDE = 0, 1, 2      # two people: one on the floor, one beside the house
IN_CROWD = 3


def model():
    """One triangle for each piece and one of a crowd, each on a bone of its own."""
    return SimpleNamespace(vertex_skin=[((number, 9), (1.0, 0.0))
                                        for number in range(4) for _corner in range(3)])


def split():
    boxes = [Box((0.0, 2.0, 0.0), (10.0, 3.0, 10.0)), Box((4.0, 3.0, 4.0), (5.0, 5.0, 5.0)),
             Box((20.0, 0.0, 4.0), (21.0, 2.0, 5.0))]
    things = SimpleNamespace(box_of=lambda _number: Box((1.0, 3.0, 1.0), (2.0, 5.0, 2.0)),
                             triangles_of=lambda number: [number])
    return SimpleNamespace(boxes=boxes, crowd=frozenset({IN_CROWD}), things=things,
                           piece_with=lambda _number: FLOOR,
                           triangles_by_piece={number: [number] for number in range(3)})


class WhoIsOff(unittest.TestCase):
    def setUp(self):
        self.people = held_people.HeldPeople(split(), model(), {UPSTAIRS, OUTSIDE})

    def off(self, offsets=(STILL, STILL, STILL), things=None, turns=None):
        return self.people.off(list(offsets), things or {}, turns or {})

    def test_nobody_while_all_stands(self):
        self.assertEqual(self.off(), set())

    def test_all_on_a_floor_that_flies(self):
        self.assertEqual(self.off([(0.0, 1.0, 0.0), STILL, STILL]), {UPSTAIRS, IN_CROWD})

    def test_all_on_a_floor_that_leans(self):
        self.assertEqual(self.off(turns={FLOOR: ("spin", -0.3)}), {UPSTAIRS, IN_CROWD})

    def test_who_is_thrown_alone(self):
        self.assertEqual(self.off([STILL, STILL, (1.0, 1.0, 0.0)]), {OUTSIDE})
        self.assertEqual(self.off(things={IN_CROWD: (0.0, 1.0, 0.0)}), {IN_CROWD})

    def test_a_ground_that_only_trembles_stops_nobody(self):
        self.assertEqual(self.off([(0.0, 0.05, 0.0), STILL, STILL],
                                  turns={FLOOR: ("spin", 0.01)}), set())

    def test_the_units_of_their_bones(self):
        units = {0: "floor", 1: "upstairs", 2: None, 3: "crowd"}
        self.assertEqual(self.people.units({UPSTAIRS, OUTSIDE, IN_CROWD}, units.get),
                         {"upstairs", "crowd"})


class Steps:
    """Notes what it is told."""

    def __init__(self):
        self.held, self.caught = None, 0

    def hold(self, wanted):
        self.held = set(wanted)

    def catch_up(self):
        self.caught += 1

    @staticmethod
    def unit_of(bone):
        return bone


class HoldingTests(unittest.TestCase):
    def setUp(self):
        self.steps, self.holding = Steps(), held_people.Holding()
        self.open = SimpleNamespace(
            split=split(), flight=object(), things_moved={}, turns={},
            offsets=[STILL, STILL, (0.0, math.pi, 0.0)])

    def step(self, explosion, plays=True):
        self.holding.step(explosion, self.steps, model(), plays,
                          lambda _pieces: frozenset({UPSTAIRS, OUTSIDE}))

    def test_held_in_the_air_and_let_go_on_the_ground(self):
        self.step(self.open)
        self.assertEqual(self.steps.held, {OUTSIDE})
        self.open.offsets[OUTSIDE] = STILL
        self.step(self.open)
        self.assertEqual(self.steps.held, set())

    def test_let_go_when_the_flight_is_stopped(self):
        self.step(self.open)
        self.open.flight = None
        self.step(self.open)
        self.assertEqual((self.steps.held, self.steps.caught), (set(), 0))

    def test_a_model_that_is_only_open_holds_nobody(self):
        self.open.flight = None
        self.step(self.open)
        self.assertIsNone(self.steps.held)

    def test_nobody_is_behind_once_it_is_closed_or_paused(self):
        for explosion, plays in ((None, True), (self.open, False)):
            self.step(self.open)
            self.step(explosion, plays)
            self.step(explosion, plays)
        self.assertEqual(self.steps.caught, 2)

    def test_without_people_that_play(self):
        self.holding.step(self.open, None, model(), True, None)


if __name__ == "__main__":
    unittest.main()
