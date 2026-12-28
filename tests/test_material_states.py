"""gl_material_states: sending only differences leaves the card as sending all."""
import random
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_material_states  # noqa: E402

UNIT0, TEXTURE_2D, TEXTURE_ARRAY = 0x84C0, 0x0DE1, 0x8C1A


class Card:
    """What a graphics card holds: uniforms, bound textures, active unit."""

    def __init__(self):
        self.uniforms, self.textures, self.unit, self.calls = {}, {}, UNIT0, 0

    def _uniform(self, location, *values):
        self.calls += 1
        if location >= 0:
            self.uniforms[location] = values

    glUniform1i = glUniform1f = glUniform2f = glUniform3f = glUniform4f = _uniform

    def glActiveTexture(self, unit):
        self.calls += 1
        self.unit = unit

    def glBindTexture(self, target, texture):
        self.calls += 1
        self.textures[self.unit, target] = texture


def material(number):
    """A set_up function; some settings are made only by some materials."""
    pick = random.Random(number)
    values = [pick.randrange(3) for _setting in range(12)]

    def set_up(gl):
        for location, value in enumerate(values[:6]):
            gl.glUniform1i(location, value)
        gl.glUniform1f(-1, number)
        if values[6]:
            gl.glUniform4f(20, *values[7:11])
        for unit in range(3):
            gl.glActiveTexture(UNIT0 + unit)
            gl.glBindTexture(TEXTURE_2D, values[7 + unit])
        gl.glBindTexture(TEXTURE_ARRAY, values[11])
        gl.glActiveTexture(UNIT0)
        gl.glUniform1i(5, values[5] + 1)     # set twice: the last one counts
        return number * 2
    return set_up


class MaterialStatesTests(unittest.TestCase):
    def setUp(self):
        self.states = gl_material_states.MaterialStates(UNIT0)
        self.owner = types.SimpleNamespace(gl=Card())

    def apply(self, number, set_up=None):
        set_up = set_up or material(number)
        return self.states.apply(self.owner, number, lambda: set_up(self.owner.gl))

    def test_the_card_holds_every_setting_of_the_material(self):
        order = random.Random(5)
        for _run in range(60):
            card = self.owner.gl
            card.uniforms = {location: ("other",) for location in card.uniforms}
            card.textures = {place: "other" for place in card.textures}
            self.states.begin("same")
            for _block in range(25):
                number = order.randrange(14)
                self.assertEqual(self.apply(number), number * 2)
                wanted = Card()
                material(number)(wanted)
                self.assertLessEqual(wanted.uniforms.items(), card.uniforms.items())
                self.assertLessEqual(wanted.textures.items(), card.textures.items())
                self.assertEqual(card.unit, UNIT0)

    def test_the_same_material_again_sends_nothing(self):
        self.states.begin("same")
        self.apply(1)
        calls = self.owner.gl.calls
        self.apply(1)
        self.assertEqual(self.owner.gl.calls, calls)

    def test_a_texture_bound_in_between_is_replaced(self):
        self.states.begin("same")
        for number in (1, 2, 1):
            self.apply(number)
        self.owner.gl.glBindTexture(TEXTURE_2D, "upload")
        self.states.forget_current()
        self.apply(1)
        self.assertNotEqual(self.owner.gl.textures[UNIT0, TEXTURE_2D], "upload")

    def test_another_stamp_or_clear_asks_the_material_again(self):
        self.states.begin("one")
        self.apply(1)
        changed = material(2)
        self.states.begin("one")
        self.assertEqual(self.apply(1, changed), 2)
        self.states.begin("two")
        self.assertEqual(self.apply(1, changed), 4)
        self.states.clear()
        self.assertEqual(self.apply(1), 2)

    def test_a_failing_material_is_not_kept(self):
        card = self.owner.gl
        self.states.begin("same")
        self.apply(1)

        def fail(gl):
            gl.glUniform1i(0, 99)
            raise ValueError("no such map")
        with self.assertRaises(ValueError):
            self.apply(2, fail)
        self.assertIs(self.owner.gl, card)
        self.apply(1)
        self.assertNotEqual(card.uniforms[0], (99,))

    def test_the_kept_pairs_stay_few(self):
        order = random.Random(1)
        self.states.begin("same")
        for _block in range(3000):
            self.apply(order.randrange(30))
        self.assertLessEqual(len(self.states.changes),
                             gl_material_states.PAIRS_PER_MATERIAL * 30)


if __name__ == "__main__":
    unittest.main()
