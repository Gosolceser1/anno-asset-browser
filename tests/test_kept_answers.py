"""What the walk through a building remembers: every caller gets an answer of its own."""
import copy
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import cfg_entry
import cfg_text
import package_glb
import shader_sources
import state_clock

STEP = """<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType><Conditions>0</Conditions>
<Position.x>1.5</Position.x><Position.y>2</Position.y><Position.z>-3</Position.z>
<Rotation.x>0</Rotation.x><Rotation.y>0.6</Rotation.y><Rotation.z>0</Rotation.z>
<Rotation.w>0.8</Rotation.w><Scale>1</Scale></Config>"""
ENTRY = f"<Config><Name>door</Name><Transformer>{STEP}</Transformer></Config>"
SHOWN_BY_A_BIT = """<Config><Name>smith</Name><Transformer>
<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType><Conditions>4</Conditions>
<AnimationMode>1</AnimationMode><AnimationTime>500</AnimationTime></Config>
</Transformer></Config>"""


def sequence(*windows, length=4.0):
    """One that raises bits at ``(bits, start, end)``."""
    made = [{"bits": bits, "start": start, "end": end} for bits, start, end in windows]
    union = 0
    for bits, *_when in windows:
        union |= bits
    return {"id": 1, "length": length, "looped": True, "speed": 1.0, "conditions": union,
            "condition_windows": made}


class KeptAnswerTests(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.object(shader_sources, "current_game", return_value="117")
        patch.start()
        self.addCleanup(patch.stop)

    def _own_answer(self, ask, change):
        """The next caller of *ask* gets what the first one got, though that was changed."""
        first = ask()
        wanted = copy.deepcopy(first)
        self.assertTrue(first)
        change(first)
        self.assertNotEqual(first, wanted)
        self.assertEqual(ask(), wanted)

    def test_an_entry(self):
        self._own_answer(lambda: cfg_entry.of(ENTRY), dict.clear)
        self.assertEqual(cfg_entry.of(ENTRY)["position"], ["1.5", "2", "-3"])

    def test_a_placement(self):
        self._own_answer(lambda: package_glb.orient_matrix(ENTRY), list.clear)
        self._own_answer(lambda: package_glb.orientation_configs(ENTRY), list.clear)
        self._own_answer(lambda: package_glb.orient_components(ENTRY), dict.clear)
        self.assertEqual(package_glb.orient_matrix(ENTRY)[12:15], [1.5, 2.0, -3.0])

    def test_a_gate(self):
        played = sequence((4, 1.0, 2.0))

        def change(gate):
            gate["fade"].clear()
            gate["clock"].clear()
            gate["need"] = 0
        self._own_answer(lambda: cfg_text.condition_gate(SHOWN_BY_A_BIT, played), change)

    def test_the_states_of_a_sequence(self):
        played = sequence((4, 1.0, 2.0))
        self._own_answer(lambda: state_clock.states(played), list.clear)
        self.assertEqual(state_clock.states(played), [0, 4, 0])


class SequenceKeyTests(unittest.TestCase):
    """The masks of a sequence are kept by what it raises, not by the object."""

    def test_equal_ones_share_an_answer(self):
        state_clock._masks.cache_clear()
        for _copy in range(5):
            self.assertEqual(state_clock.changes(sequence((4, 1.0, 2.0))), (0, 4, 0))
        self.assertEqual(state_clock._masks.cache_info().misses, 1)

    def test_a_changed_one_gets_a_new_answer(self):
        played = sequence((4, 1.0, 2.0))
        self.assertEqual(state_clock.toggled_bits(played), 4)
        played["condition_windows"][0].update(start=0.0, end=4.0)
        self.assertEqual(state_clock.toggled_bits(played), 0)
        self.assertEqual(state_clock.changes(played), ())
        self.assertEqual(state_clock.always_bits(played), 4)
        for key, value in (("length", 0.0), ("looped", False), ("conditions", 12)):
            changed = dict(sequence((4, 1.0, 2.0)), **{key: value})
            self.assertNotEqual(state_clock._Raising(changed),
                                state_clock._Raising(sequence((4, 1.0, 2.0))), key)

    def test_a_script_and_a_child_file_too(self):
        first, second = sequence((4, 1.0, 2.0)), sequence((8, 0.0, 4.0))
        runs = [(0.0, 4.0, 1, 0.0), (4.0, 8.0, 2, 4.0)]
        script = state_clock.scripted(first, runs, {1: first, 2: second}, 8.0)
        self.assertEqual(state_clock.changes(script), (0, 4, 0, 8))
        other = state_clock.scripted(first, runs, {1: first, 2: first}, 8.0)
        self.assertNotEqual(state_clock._Raising(script), state_clock._Raising(other))
        child = state_clock.under(first, state_clock.summary(second))
        self.assertEqual(state_clock.changes(child), (8, 12))
        self.assertNotEqual(state_clock._Raising(child), state_clock._Raising(first))


if __name__ == "__main__":
    unittest.main()
