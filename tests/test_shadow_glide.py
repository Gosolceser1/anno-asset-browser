"""The ends of the sun shadow map's parts glide, for each game by its own rule."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import engine_runtime  # noqa: E402
import shadow_glide  # noqa: E402
import shadow_partitions_117  # noqa: E402
import shadow_partitions_1800  # noqa: E402

GLIDE = shadow_glide.Glide(jump=2.0, jump_slope=-0.5, turn=0.8, turn_range=0.2, most=0.9)
EYE, AHEAD = (0.0, 10.0, 0.0), (0.0, 0.0, 1.0)


class ShareTests(unittest.TestCase):
    def test_a_still_camera_keeps_most_and_a_jump_nothing(self):
        self.assertAlmostEqual(GLIDE.share(0.0, 1.0), 0.9)
        self.assertAlmostEqual(GLIDE.share(1.0, 1.0), 0.45)
        self.assertEqual(GLIDE.share(2.0, 1.0), 0.0)
        self.assertEqual(GLIDE.share(0.0, 0.8), 0.0)
        self.assertEqual(GLIDE.share(0.0, -1.0), 0.0)

    def test_the_installed_games(self):
        for module in (shadow_partitions_1800, shadow_partitions_117):
            if not engine_runtime.installed_root(module.GAME):
                continue
            with self.subTest(game=module.GAME):
                glide = module.glide()
                self.assertIsNotNone(glide)
                self.assertAlmostEqual(glide.share(0.0, 1.0), glide.most)
                self.assertEqual(glide.share(glide.jump, 1.0), 0.0)
                self.assertEqual(glide.share(0.0, glide.turn), 0.0)


class EndsTests(unittest.TestCase):
    def setUp(self):
        self.ends = shadow_glide.Ends(GLIDE, 1.1)

    def test_the_first_frame_and_another_scene_start_where_they_belong(self):
        self.assertEqual(self.ends.next(2, (40.0, 160.0), EYE, AHEAD), (40.0, 160.0))
        self.ends.forget()
        self.assertEqual(self.ends.next(2, (50.0, 160.0), EYE, AHEAD), (50.0, 160.0))
        self.assertFalse(self.ends.moving)

    def test_an_end_glides_but_the_last_one_does_not(self):
        self.ends.next(2, (40.0, 160.0), EYE, AHEAD)
        first, last = self.ends.next(2, (50.0, 200.0), EYE, AHEAD)
        self.assertAlmostEqual(first, 41.0)
        self.assertEqual(last, 200.0)
        self.assertTrue(self.ends.moving)

    def test_it_arrives_exactly_and_then_rests(self):
        self.ends.next(2, (40.0, 160.0), EYE, AHEAD)
        frames = 0
        while True:
            ends, frames = self.ends.next(2, (50.0, 160.0), EYE, AHEAD), frames + 1
            if not self.ends.moving:
                break
        self.assertEqual(ends, (50.0, 160.0))
        self.assertLess(frames, 100)

    def test_a_jump_and_another_number_of_parts_do_not_glide(self):
        self.ends.next(2, (40.0, 160.0), EYE, AHEAD)
        self.assertEqual(self.ends.next(2, (50.0, 160.0), (0.0, 13.0, 0.0), AHEAD), (50.0, 160.0))
        self.assertEqual(self.ends.next(3, (20.0, 60.0, 160.0), (0.0, 13.0, 0.0), AHEAD),
                         (20.0, 60.0, 160.0))

    def test_without_the_game_s_numbers_nothing_glides(self):
        ends = shadow_glide.Ends(None, 1.1)
        ends.next(2, (40.0, 160.0), EYE, AHEAD)
        self.assertEqual(ends.next(2, (50.0, 160.0), EYE, AHEAD), (50.0, 160.0))
        self.assertFalse(ends.moving)


if __name__ == "__main__":
    unittest.main()
