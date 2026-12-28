"""What is thrown up, and how lamps flicker, around the big moment of a Show effect."""
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import assembly  # noqa: E402
import small_feedback as small  # noqa: E402
from exploded_layout import Box, box_around  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split, Spot  # noqa: E402
from exploded_layout import Box  # noqa: E402
from falling import Landing  # noqa: E402
from floor_dust import Body  # noqa: E402


class SmallFeedbackTests(unittest.TestCase):
    LOW = Body((0,), Box((0.0, 0.0, 0.0), (4.0, 6.0, 4.0)), None)

    def test_a_lamp_on_a_piece_is_dark_until_the_building_stands(self):
        boxes = [Box((0.0, 0.0, 0.0), (4.0, 2.0, 4.0)), Box((0.0, 2.0, 0.0), (4.0, 4.0, 4.0))]
        house = Explosion(Split([0, 1], [[0, 1]], boxes, [
            Spot(box, piece, None) for piece, box in enumerate(boxes)]), "Layers")
        house.assemble(assembly.Assembly(boxes, box_around(boxes), [[0], [1]], frozenset()))
        lamp = {"type": 0, "pos": [2.0, 1.0, 2.0]}
        house.step(100.0); house.step(100.05)
        self.assertTrue(house.carried([lamp])[0].get("off"))
        smoke = {"pos": lamp["pos"]}
        house.carry_effect(smoke, lamp["pos"])
        self.assertEqual(house.thins(smoke), 0.0)

    def test_the_lamps_of_a_building_that_is_put_together_go_on_one_by_one(self):
        for game in ("117", "1800"):
            lit = [sum(small.goes_on(at, 6.0, lamp, game) == 1.0 for lamp in range(20))
                   for at in (3.0, 5.0, 5.5, 6.0)]
            self.assertEqual((lit[0], lit[-1]), (0, 20))
            self.assertTrue(0 < lit[1] < lit[2] < 20, lit)

    def test_lamps_flicker_only_round_the_moment_it_breaks_each_by_itself_and_seldom(self):
        for lamp in range(8):
            seen = [small.flicker(0.01 * at, 2.0, lamp) for at in range(600)]
            self.assertTrue(all(1.0 - small.DIPS["1800"][1] <= one <= 1.0 for one in seen))
            self.assertEqual(set(seen[:88] + seen[252:]), {1.0})
            dips = sum(a == 1.0 > b for a, b in zip(seen, seen[1:]))
            self.assertLessEqual(dips, 5)       # in 1.6 seconds: less than three a second
        self.assertNotEqual(*([small.flicker(0.01 * at, 2.0, lamp) for at in range(300)]
                              for lamp in (0, 1)))
        self.assertEqual(small.flicker(0.0, 0.5, 3), 1.0)

    def test_flames_duck_longer_than_electric_lamps_drop_out(self):
        dark = {game: sum(small.flicker(0.005 * at, 2.0, lamp, game) < 1.0 for lamp in range(20)
                          for at in range(600)) for game in small.DIPS}
        self.assertGreater(dark["117"], 1.5 * dark["1800"])

    def test_only_a_few_hard_hits_throw_something_up(self):
        smalls, chance = [], random.Random(1)
        for moment in range(40):
            hit = Landing(0.0, (0.05, 0.4, 1.0)[moment // 14], (7.0 * moment, 0.0, 0.0), (3.0, 2.0))
            smalls += small.thrown(smalls, self.LOW, hit, 1.0, 100.0, 0.1 * moment, chance)
        self.assertGreaterEqual(smalls[0].starts, 1.4)
        for own in small.HITS:
            starts = [one.starts for one in smalls if one.kind == own.kind]
            self.assertTrue(1 < len(starts) <= own.many, own)
            self.assertEqual({at < 2.8 for at in starts}, {own.below < 1.0})
            for one, other in zip(starts, starts[1:]):
                self.assertGreaterEqual(other - one, own.apart - 1e-9)
            places = [one.place for one in smalls if one.kind == own.kind]
            self.assertTrue(all(b[0] - a[0] >= 100.0 * own.near - 1e-9
                                for a, b in zip(places, places[1:])))

    def test_the_hardest_hit_of_a_show_raises_a_cloud_but_a_light_thing_nothing(self):
        def kinds(hard, strongest):
            hit = Landing(0.0, hard, (0.0, 0.0, 0.0), (3.0, 2.0))
            return {one.kind for one in small.thrown(
                [], self.LOW, hit, strongest, 100.0, 0.0, random.Random(1))}
        self.assertEqual(kinds(0.4, 0.4), {small.THROWN})
        self.assertEqual(kinds(0.4, 1.0), set())
        self.assertEqual(kinds(0.02, 0.02), set())

    def test_it_is_never_larger_than_in_the_game(self):
        one = small.Small(small.CLOUD, (0.0, 0.0, 0.0), 2.0, 0.0, 0.0, (0,))
        self.assertEqual(small.size(one, (8.0, 3.0, 4.0), 1.0), 0.25)
        self.assertEqual(small.size(one, (4.0, 9.0, 8.0), 0.5), 0.5)
        self.assertEqual(small.size(one._replace(room=99.0), (8.0, 3.0, 4.0), 1.0), 1.0)


if __name__ == "__main__":
    unittest.main()
