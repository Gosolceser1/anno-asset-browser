"""Textures whose alpha never fails the test are drawn like solid walls."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_least_alpha  # noqa: E402


class Card:
    """Textures as lists of sizes, each (width, height, its smallest alpha)."""

    def __init__(self, textures, compiles=True):
        self.textures, self.compiles = textures, compiles
        self.now, self.uniforms, self.least, self.asked = 0, {}, None, []

    def __getattr__(self, name):
        if name.startswith("gl"):
            return lambda *_args: 1
        raise AttributeError(name)

    def glGetShaderiv(self, _shader, _what, into):
        into._obj.value = int(self.compiles)

    def glGetProgramiv(self, _program, _what, into):
        into._obj.value = 1

    def glGetUniformLocation(self, _program, name):
        return name

    def glUniform1i(self, name, value):
        self.uniforms[name] = value

    def glBindTexture(self, _target, texture):
        self.now = texture

    def glGetTexLevelParameteriv(self, _target, level, what, into):
        levels = self.textures[self.now]
        into._obj.value = (levels[level][what - gl_least_alpha.GL_TEXTURE_WIDTH]
                           if level < len(levels) else 0)

    def glBufferData(self, _target, _size, data, _usage):
        self.least = list(data)

    def glDispatchCompute(self, across, down, _deep):
        level = self.uniforms[b"u_level"]
        self.asked.append((self.now, level, across, down))
        slot = self.uniforms[b"u_slot"]
        self.least[slot] = min(self.least[slot], int(
            self.textures[self.now][level][2] * 65535))

    def glGetBufferSubData(self, _target, _start, _size, into):
        into[:] = self.least


class LeastAlphaTests(unittest.TestCase):
    def test_every_size_counts(self):
        card = Card({3: [(128, 65, 1.0), (64, 32, 1.0)], 4: [(64, 64, 1.0), (32, 32, 0.1)]})
        floors = gl_least_alpha.LeastAlpha(card)
        self.assertTrue(floors.measure([3, 4]))
        self.assertFalse(floors.cuts(3, 1.0, 0.3))
        self.assertTrue(floors.cuts(4, 1.0, 0.3))
        self.assertEqual(card.asked[0], (3, 0, 2, 2))

    def test_the_materials_own_factor_counts(self):
        floors = gl_least_alpha.LeastAlpha(Card({3: [(8, 8, 1.0)]}))
        floors.measure([3])
        self.assertTrue(floors.cuts(3, 0.2, 0.3))

    def test_a_limit_close_by_still_cuts(self):
        floors = gl_least_alpha.LeastAlpha(Card({3: [(8, 8, 0.302)]}))
        floors.measure([3])
        self.assertTrue(floors.cuts(3, 1.0, 0.3))

    def test_each_is_measured_once_until_the_textures_go(self):
        card = Card({3: [(8, 8, 1.0)]})
        floors = gl_least_alpha.LeastAlpha(card)
        floors.measure([3])
        self.assertFalse(floors.measure([3]))
        floors.forget()
        self.assertTrue(floors.cuts(3, 1.0, 0.3))
        self.assertTrue(floors.measure([3]))

    def test_what_could_not_be_measured_may_have_holes(self):
        floors = gl_least_alpha.LeastAlpha(Card({3: [(8, 8, 1.0)]}, compiles=False))
        self.assertFalse(floors.measure([3]))
        self.assertTrue(floors.cuts(3, 1.0, 0.3))
        empty = gl_least_alpha.LeastAlpha(Card({5: []}))
        empty.measure([5])
        self.assertTrue(empty.cuts(5, 1.0, 0.3))


if __name__ == "__main__":
    unittest.main()
