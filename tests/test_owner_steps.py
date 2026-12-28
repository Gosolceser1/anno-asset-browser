"""The compiled library sees the owners of effects and lamps where actor_effects.seen_at does."""
import math
import os
import random
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path[:0] = [os.path.join(os.path.dirname(__file__), "..", "app"), os.path.dirname(__file__)]

import actor_effects  # noqa: E402
import figure_steps  # noqa: E402
import night_people  # noqa: E402
import owner_steps  # noqa: E402
import unit_scale  # noqa: E402
from test_figure_steps import link, placed, way  # noqa: E402

OWNERS = 60


def record(dice, game):
    """An effect or a lamp with some of what can move its owner."""
    made = {"matrix": placed(dice), "mirrored": dice.random() < 0.5}
    if dice.random() < 0.7:
        made["actor"] = {"timeline": way(dice), "owner": placed(dice), "lead": 0.0,
                         "length": 4.0, "windows": [[0.0, 1.5, 0.0], [2.0, 4.0, 2.0]]}
        if dice.random() < 0.3:
            made["actor"][night_people.EXTRA] = list(night_people.Night(0.5, False, 0.0))
    if dice.random() < 0.5:
        made["unitScale"] = {
            "game": game, "rule": (3.0, 1.0, 900.0, 25.0), "world": placed(dice),
            "center": [0.0, 1.0, 0.0], "extent": [0.5, 1.0, 0.5]}
    if dice.random() < 0.5:
        made["moves"] = [link(dice) for _ in range(dice.randint(1, 3))]
        if dice.random() < 0.4:
            made["follow"] = {"slot": 0}
    return made


def holders(records):
    return [SimpleNamespace(record=one) for one in records]


@unittest.skipIf(figure_steps.library_calls() is None, "the library is not there")
class SameAsPythonTests(unittest.TestCase):
    def same(self, game):
        dice = random.Random(5)
        records = [record(dice, game) for _ in range(OWNERS)]
        ours, theirs = holders(records), holders(records)
        shown = 0
        with mock.patch.object(unit_scale, "camera_factor", lambda _game, fov: 1.0 + fov):
            for step in range(120):
                now = step * 0.13
                eye = unit_scale.Eye((step * 0.5, 4.0, 3.0), math.radians(40.0))
                context = {"day": 1.0 if step < 60 else 0.2}
                found = owner_steps.seen(ours, now, eye, context)
                for one, seen in zip(theirs, found):
                    wanted = actor_effects.seen_at(one, now, eye, context)
                    self.assertEqual(wanted is None, seen is None)
                    if wanted is not None:
                        shown += 1
                        self.near(wanted, seen)
        self.assertGreater(shown, OWNERS)
        self.assertTrue(all(one._owner_steps[1] != owner_steps._PYTHON for one in ours))

    def near(self, wanted, seen):
        self.assertAlmostEqual(wanted.local, seen.local, places=9)
        self.assertAlmostEqual(wanted.opacity, seen.opacity, places=9)
        for one, other in ((wanted.move, seen.move), (wanted.turn, seen.turn)):
            self.assertEqual(one is None, other is None)
            for value, own in zip(one or (), other or ()):
                self.assertAlmostEqual(value, own, places=7)

    def test_anno_117(self):
        self.same("117")

    def test_anno_1800(self):
        self.same("1800")

    def test_who_swings_on_a_spring_stays_with_python(self):
        dice = random.Random(1)
        springy = {"moves": [link(dice)]}
        springy["moves"][0]["motion"]["alignment"] = 1
        plain, other = holders([{"matrix": placed(dice)}, springy])
        with mock.patch.object(actor_effects, "seen_at", lambda *_: "python"):
            found = owner_steps.seen([plain, other], 1.0)
        self.assertEqual((found[0].local, found[1]), (1.0, "python"))


class WithoutTheLibraryTests(unittest.TestCase):
    def test_python_answers_for_everybody(self):
        with mock.patch.object(figure_steps, "library_calls", lambda: None):
            found, = owner_steps.seen(holders([{}]), 2.0)
        self.assertEqual(found, actor_effects.Seen(2.0, None, 1.0))


if __name__ == "__main__":
    unittest.main()
