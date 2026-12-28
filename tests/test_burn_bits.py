"""What breaks off the burning hole: pieces of the model that fall and land."""
import math
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import burn_bits  # noqa: E402
import gl_burn_bits  # noqa: E402
from slice_hole import HoleCut  # noqa: E402

CORNERS = (0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (0.0, 4.0, 0.0)
UVS = (0.0, 1.0), (1.0, 1.0), (0.0, 0.0)
HOLE = HoleCut((1.0, 3.0, 0.0), 0.4, burns=True).shape((-4.0, 0.0, -4.0), (4.0, 6.0, 4.0))
EVERYWHERE = -math.inf, math.inf


def bit(place=(1.0, 3.0, 0.0), seed=1):
    return burn_bits.broken(place, (0.0, 0.0, 1.0), CORNERS, (CORNERS, UVS, 7), 1.0, 2.0,
                            random.Random(seed))


def floor(height, number=0):
    return (((-9.0, height, -9.0), (9.0, height, -9.0), (0.0, height, 20.0)), *EVERYWHERE, number)


def landed(bits, triangles, ground=0.0):
    return [step for step in burn_bits.landed(bits, triangles, HOLE, ground) if step][-1]


class BitTests(unittest.TestCase):
    def test_it_shows_what_was_at_its_place(self):
        found = bit((1.0, 1.0, 0.0))
        self.assertEqual(found.material, 7)
        for way, uv in zip(((0.0, 0.0, 0.0), *found.outline), found.uvs):
            self.assertAlmostEqual(uv[0], (1.0 + way[0]) / 4.0)
            self.assertAlmostEqual(uv[1], 1.0 - (1.0 + way[1]) / 4.0)
            self.assertAlmostEqual(way[2], 0.0)         # flat in its wall

    def test_no_bit_without_a_texture(self):
        for triangle in ((CORNERS, None, 0), ((CORNERS[0],) * 3, UVS, 0)):
            self.assertIsNone(burn_bits.broken(
                (0.0, 0.0, 0.0), (0.0, 0.0, 1.0), triangle[0], triangle, 1.0, 0.0,
                random.Random(1)))

    def test_it_lands_on_the_highest_floor_below_it(self):
        triangles = [floor(0.2), None, floor(0.6), floor(0.4), floor(5.5)]
        self.assertEqual(landed([bit()], triangles)[0].floor, 0.6)
        self.assertEqual(landed([bit()], [])[0].floor, 0.0)

    def test_it_falls_through_what_has_burned_away(self):
        self.assertGreater(-HOLE.burnt_away((1.0, 2.6, 0.0)), 0.0)
        self.assertEqual(landed([bit()], [floor(2.6), floor(0.5)])[0].floor, 0.5)

    def test_it_falls_as_long_as_the_way_takes(self):
        found, = landed([bit()], [floor(0.5)])
        gravity = burn_bits.GRAVITY * HOLE.radius
        height = 3.0 + found.push[1] * found.falls - 0.5 * gravity * found.falls ** 2
        self.assertAlmostEqual(height, 0.5)

    def test_its_corners_fit_what_the_card_is_told(self):
        found = burn_bits.vertices(bit())
        self.assertEqual(sum(gl_burn_bits.ATTRIBUTES), burn_bits.FLOATS)
        self.assertEqual(len(found) % (3 * burn_bits.FLOATS), 0)


class DrawingTests(unittest.TestCase):
    def test_the_scene_gets_its_layout_back_also_without_bits(self):
        gl = mock.Mock(**{"glGetUniformLocation.return_value": 1})
        renderer = SimpleNamespace(gl=gl, program=5, vao="the scene's", vbo="its corners",
                                   model=None, _build_program=lambda *_a, **_k: 9)
        hdr = mock.Mock()
        draw = gl_burn_bits.BitsPass(renderer).draw
        still = (0.0,) * 16
        for bits in ([], landed([bit()], [])):
            renderer._texture_for = lambda _material: 3
            draw(still, still, bits, 0.0, 1.0, hdr, 1.0)
            self.assertEqual(gl.glBindVertexArray.call_args.args, ("the scene's",))
            self.assertEqual(gl.glUseProgram.call_args.args, (5,))
        self.assertEqual(gl.glDrawArrays.call_count, 1)


if __name__ == "__main__":
    unittest.main()
