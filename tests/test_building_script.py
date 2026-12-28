"""The .fc script of a building itself (MainObject) chooses the sequence the building plays."""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser  # noqa: E402
import feedback_actors as fc  # noqa: E402
import sequence_models  # noqa: E402

CFG = "<Sequences>" + "".join(
    f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{ident}</SequenceID></Config>"
    for ident in (0, 1000, 3000)) + "</Sequences>"


def loop(*sequences, start=-1):
    elements = [fc.Element(fc.ELEMENT_IDLE, {"m_IdleSequenceID": str(ident)})
                for ident in sequences]
    return fc.Loop("", "", start, True, elements)


def document(*loops, state=fc.WORK, main_object=True):
    return fc.Document({}, {}, [fc.Config(
        actors=[], loops={state: 0}, definitions=[(list(loops) + [None] * 3)[:3]],
        actor_count=1, multiply_by="", main_object=main_object)])


class BuildingScriptTest(unittest.TestCase):
    def ordered(self, script, state=fc.WORK):
        return sequence_models.scripted_sequence(script, state, CFG)

    def test_the_repeating_loop_decides(self):
        self.assertEqual(self.ordered(document(None, loop(3000))), 3000)
        self.assertEqual(self.ordered(document(loop(1000), loop(3000))), 3000)
        self.assertEqual(self.ordered(document(None, loop(0))), 0)

    def test_the_first_loops_order_stays_when_the_second_has_none(self):
        self.assertEqual(self.ordered(document(loop(1000), loop(-1))), 1000)
        self.assertEqual(self.ordered(document(loop(start=1000), None)), 1000)

    def test_the_loop_that_ends_a_state_does_not_count(self):
        self.assertEqual(self.ordered(document(None, loop(3000), loop(1000))), 3000)

    def test_a_sequence_its_cfg_does_not_have_is_not_taken(self):
        self.assertIsNone(self.ordered(document(None, loop(1050))))
        self.assertIsNone(self.ordered(document(None, loop(-1))))

    def test_only_a_script_of_the_building_in_the_state_shown_counts(self):
        self.assertIsNone(self.ordered(document(None, loop(3000), main_object=False)))
        self.assertIsNone(self.ordered(document(None, loop(3000)), state=fc.DEFAULT))
        self.assertIsNone(self.ordered(None))


class BuildingScriptInTheBrowserTest(unittest.TestCase):
    CFG_PATH = "data/x/harbor.cfg"

    def browser(self, script, default=None):
        b = object.__new__(anno_asset_browser.AssetBrowser)
        b.current_cfg_path = self.CFG_PATH
        b._sequence_choice = None
        b._feedback_document = lambda *_a: script
        b._feedback_state_type = lambda *_a: fc.WORK
        b._read_entry = lambda _path: CFG
        b._asset_default_sequence = lambda *_a: default
        return b

    def test_the_script_comes_before_the_assets_own_default(self):
        b = self.browser(document(None, loop(3000)), default=1000)
        self.assertEqual(b._package_sequence(self.CFG_PATH), 3000)

    def test_the_viewers_pick_comes_first(self):
        b = self.browser(document(None, loop(3000)))
        b._sequence_choice = (self.CFG_PATH, 1000)
        self.assertEqual(b._package_sequence(self.CFG_PATH), 1000)

    def test_without_a_script_the_assets_default_stays(self):
        for script in (None, document(None, loop(3000), main_object=False)):
            self.assertEqual(self.browser(script, 1000)._package_sequence(self.CFG_PATH), 1000)


if __name__ == "__main__":
    unittest.main()
