"""The library lets the lamps shine as scene_markers and particle_lamps_117 do."""
import os
import random
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import figure_steps  # noqa: E402
import lamp_rules_1800  # noqa: E402
import lamp_steps  # noqa: E402
import particle_lamps_117  # noqa: E402

RULES = lamp_rules_1800.LampRules(2.0, 3.0, 5.0, 0.05, 4.0)


def made_up(chance, number):
    lamp = {"pos": [chance.uniform(-9.0, 9.0) for _ in range(3)], "type": number % 3,
            "diffuse": [chance.random() for _ in range(3)], "intensity": chance.random(),
            "gain_117": 2.0, "reach_117": chance.uniform(0.0, 12.0), "range": 3.0,
            "opacity": chance.choice((1.0, 0.5, 0.0)), "scale": 1.5, "theta": 0.3, "phi": 0.7,
            "aim": [0.0, -0.6, 0.8], "lights_surfaces": number % 7 != 0}
    if number % 2:
        lamp.update(graph=[(0.0, (0.1, 0.2, 0.3)), (0.4, (1.0, 0.5, 0.2)), (1.0, (0.1, 0.9, 0.3))],
                    graph_duration=2.5)
    if number % 5 == 0:
        lamp["animate"] = {"offset": (0.2, 0.0, -0.1), "speed": 1.7}
    return lamp


@unittest.skipIf(figure_steps.library_calls() is None, "the compiled library is not there")
class LampStepTests(unittest.TestCase):
    def setUp(self):
        lamp_steps._known.clear()
        rules = mock.patch.object(lamp_rules_1800, "read", lambda: self.rules)
        self.rules = RULES
        rules.start()
        self.addCleanup(rules.stop)
        self.addCleanup(lamp_steps._known.clear)
        chance = random.Random(4)
        self.lamps = [made_up(chance, number) for number in range(60)]

    def same(self, game):
        for seconds in (0.0, 0.7, 2.5, 31.3):
            ours = lamp_steps.rows_of(self.lamps, game, seconds).numbers
            theirs = lamp_steps._by_python(self.lamps, game, seconds)
            self.assertEqual(len(ours), len(theirs))
            for a, b in zip(ours, theirs):
                self.assertAlmostEqual(a, b, delta=1e-12 * max(1.0, abs(b)))

    def test_the_same_rows_for_anno_117(self):
        self.same("117")

    def test_the_same_rows_for_anno_1800(self):
        self.same("1800")

    def test_an_anno_1800_lamp_without_its_rules_is_dark(self):
        self.rules = None
        self.same("1800")
        self.assertFalse(any(lamp_steps.rows_of(self.lamps, "1800", 0.0).color(1)))

    def test_the_smoke_gets_the_same_lamps(self):
        chance = random.Random(5)
        places = [tuple(chance.uniform(-12.0, 12.0) for _ in range(3)) for _ in range(80)]
        points = particle_lamps_117.points(self.lamps, 1.3)
        found = particle_lamps_117.Shining(self.lamps, 1.3, 0.1).at(places)
        self.assertGreater(sum(map(len, found)), 80)
        for place, own in zip(places, found):
            theirs = particle_lamps_117.strongest(points, 0.1, place)
            self.assertEqual(len(own), len(theirs))
            for a, b in zip(own, theirs):
                self.assertEqual(a[0], b[0])
                for x, y in zip(a[2], b[2]):
                    self.assertAlmostEqual(x, y)

    def test_a_copy_of_a_lamp_is_the_same_lamp(self):
        lamp_steps.rows_of(self.lamps, "117", 0.0)
        copies = [{**lamp, "_gate_key": id(lamp), "opacity": 0.5} for lamp in self.lamps]
        lamp_steps.rows_of(copies, "117", 0.0)
        self.assertEqual(lamp_steps._known["117"].count, len(self.lamps))


if __name__ == "__main__":
    unittest.main()
