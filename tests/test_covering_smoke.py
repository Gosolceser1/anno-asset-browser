"""Smoke hides the light added behind it (gl_hdr.HdrTarget.draw_covering)."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import gl_hdr  # noqa: E402
import gl_particles  # noqa: E402


class CoveringSmokeTests(unittest.TestCase):
    def setUp(self):
        self.calls = calls = []
        self.target = gl_hdr.HdrTarget.__new__(gl_hdr.HdrTarget)
        self.target.gl = SimpleNamespace(
            glColorMaski=lambda index, *mask: calls.append(("mask", index, mask)))
        self.target.frame = SimpleNamespace(
            draw_to=lambda *where: calls.append(("draw", where)))

    def test_smoke_covers_both_pictures_but_not_the_water_mark(self):
        self.target.draw_covering()
        self.assertIn(("draw", (gl_hdr.SCENE, gl_hdr.GLOW)), self.calls)
        self.assertIn(("mask", 1, (1, 1, 1, 0)), self.calls)

    def test_the_scene_gets_the_whole_mask_back(self):
        self.target.draw_covering()
        self.target.draw_to_scene()
        self.assertEqual([call for call in self.calls if call[0] == "mask"][-1],
                         ("mask", 1, (1, 1, 1, 1)))

    def test_both_games_smoke_writes_how_much_it_covers(self):
        for game in ("117", "1800"):
            text = gl_particles.game_source(gl_particles.FRAGMENT_SHADER, game)
            self.assertEqual(text.count("cover = vec4(0.0, 0.0, 0.0, c.a);"), 2)


if __name__ == "__main__":
    unittest.main()
