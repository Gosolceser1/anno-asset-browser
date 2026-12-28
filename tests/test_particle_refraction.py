"""Refractive particles (particle.fx psRefractive): the oil in an oil tank.

User report (Heavy colony 01 01): "the oil missing animations and effects".
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import particle_refraction as refraction  # noqa: E402
import shader_sources  # noqa: E402

SHADER = """
    static const float2 REFRACT_DIRECTION_TS = float2(0.7, 0.7);
    static const float REFRACTION_STRENGTH = 0.03;
    float alpha = AbsPow(refractionFactor, 0.2);
    clip(alpha - 0.001);
    const float minRefractionStrength = 0.3;
    const float maxRefractionDistVS = 400.0;
"""


def clear_sources():
    """The source caches are keyed by path, not by the text a test gives."""
    shader_sources._CACHE.clear()
    shader_sources._CONSTANT_CACHE.clear()


def rules(text=SHADER, game="1800"):
    clear_sources()
    return refraction.rules(game, read=lambda path: text.encode())


class RefractionTest(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear_sources)

    def test_numbers_come_from_the_shader(self):
        for game in ("1800", "117"):
            found = rules(game=game)
            self.assertEqual((found.alpha_power, found.alpha_clip, found.strength,
                              found.far_strength, found.far_distance, found.direction),
                             (0.2, 0.001, 0.03, 0.3, 400.0, (0.7, 0.7)))

    def test_a_missing_number_draws_nothing(self):
        self.assertIsNone(rules(SHADER.replace("REFRACTION_STRENGTH", "OTHER")))
        self.assertIsNone(refraction.rules("2205"))

    def test_bend_fades_with_distance_and_clips_clear_texels(self):
        found = rules()
        cover, shift = refraction.bend(found, 1.0, 0.0)
        self.assertAlmostEqual(cover, 1.0)
        self.assertAlmostEqual(shift[0], 0.021)
        self.assertAlmostEqual(refraction.bend(found, 1.0, 900.0)[1][0], 0.021 * 0.3)
        self.assertIsNone(refraction.bend(found, 0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
