"""Boxes, brooms and tools feedback actors carry (1800 harbor_main_01)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402,F401

import anno_asset_browser  # noqa: E402
import feedback_actors  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import sequence_models  # noqa: E402

WALK_WITH_BOX, IDLE = 2004, 1000
BOX, WORKER, CFG = "data/x/box.rdm", "data/x/worker.rdm", "data/x/worker.cfg"


def sequence(number, *models):
    elements = "".join(
        "<Track><TrackID>1</TrackID><TrackElement><Type>0</Type><StartTime>0</StartTime>"
        f"<EndTime>1000</EndTime><ModelID>{model}</ModelID><AnimationID>0</AnimationID>"
        "</TrackElement></Track>" for model in models)
    return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{number}</SequenceID>"
            f"<Looped>1</Looped><Speed>1.0</Speed>{elements}</Config>")


def model(mesh):
    return f"<Config><ConfigType>MODEL</ConfigType><FileName>{mesh}</FileName></Config>"


WORKER_CFG = ("<Config><Models>" + model(WORKER) + model(BOX) + "</Models><Sequences>"
              + sequence(IDLE, 0) + sequence(WALK_WITH_BOX, 0, 1)
              + "</Sequences></Config>")


def browser():
    """A browser whose CFG moves the box (model 1) in the walk sequence only."""
    found = object.__new__(anno_asset_browser.AssetBrowser)
    found._read_entry = lambda _cfg: WORKER_CFG
    return found


class SkeletonChoiceTest(unittest.TestCase):
    def test_a_part_counts_every_sequence_its_actor_plays(self):
        found = browser()
        steps = [feedback_actors.Step(0.0, 1.0, "idle", IDLE),
                 feedback_actors.Step(1.0, 1.0, "walk", WALK_WITH_BOX)]
        found._package_actor_sequences = {
            2: feedback_actors.ActorPlayback(IDLE, feedback_actors.Timeline(steps, 2.0))}
        instances = [("wall.rdm", "wall.cfg", None, (), ()), (BOX, CFG, None, (), ())]
        self.assertEqual(found._actor_part_sequences(instances), {
            package_glb.instance_key(BOX, CFG, (), ()): {IDLE, WALK_WITH_BOX}})

    def test_a_broken_clip_leaves_the_part_static(self):
        found = browser()

        def broken(*_args, **_options):
            raise ValueError("bad clip")
        found._model_animation_clip = broken
        self.assertFalse(found._moves_in_sequence(BOX, CFG, WALK_WITH_BOX))


class PutAwayTest(unittest.TestCase):
    STEPS = [{"at": 0.0, "duration": 2.0, "sequence": IDLE},
             {"at": 2.0, "duration": 1.0, "sequence": -1},
             {"at": 3.0, "duration": 4.0, "sequence": WALK_WITH_BOX},
             {"at": 7.0, "duration": 1.0, "sequence": -1}]

    def test_the_box_is_away_until_its_sequence_plays(self):
        uses = browser()._prop_use(BOX, CFG)
        self.assertEqual(feedback_actors.unused_windows(self.STEPS, uses), [(0.0, 3.0)])

    def test_the_worker_is_always_there(self):
        uses = browser()._prop_use(WORKER, CFG)
        self.assertEqual(feedback_actors.unused_windows(self.STEPS, uses), [])

    def test_a_sequence_the_cfg_lacks_hides_nothing(self):
        self.assertTrue(browser()._prop_use(BOX, CFG)(9999))

    def test_a_model_no_sequence_names_is_never_put_away(self):
        """117 worker_lean_m_01: hammer_02 (model 1) has no clip in any
        sequence, only a VISIBILITY_TRANSFORM on the bit the work raises."""
        text = "<Config><Sequences>" + sequence(IDLE, 0) + "</Sequences></Config>"
        self.assertEqual(sequence_models.put_away_models(text, {IDLE}), set())
        found = browser()
        found._read_entry = lambda _cfg: text
        self.assertTrue(found._prop_use(BOX, CFG)(IDLE))

    def test_a_model_only_other_sequences_name_is_put_away(self):
        self.assertEqual(sequence_models.put_away_models(WORKER_CFG, {IDLE}), {1})
        self.assertEqual(sequence_models.put_away_models(WORKER_CFG, {IDLE, WALK_WITH_BOX}),
                         set())
        self.assertEqual(sequence_models.put_away_models(WORKER_CFG, {9999}), set())

    def test_the_viewer_follows_the_looping_clock(self):
        played = (object(), {"length": 8.0, "unused": [(0.0, 3.0)]})
        shown = [mesh_viewer._prop_unused(played, seconds) for seconds in (1.0, 4.0, 9.0, 12.0)]
        self.assertEqual(shown, [True, False, True, False])
        self.assertFalse(mesh_viewer._prop_unused(None, 1.0))


if __name__ == "__main__":
    unittest.main()
