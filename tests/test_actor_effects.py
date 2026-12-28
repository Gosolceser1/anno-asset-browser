"""Effects of feedback actors (app/actor_effects.py): on while the script
plays their sequence, and carried along by the actor."""
import os
import sys
import unittest
from unittest import mock
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import particle_playback  # noqa: E402
import scene_markers  # noqa: E402
import actor_effects
import feedback_actors
import particle_playback as pp
from feedback_motion import MOVE, TURN, Piece
from feedback_timeline import EngineTimeline

IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
HOSE, RUN = 3000, 2100


def walker():
    """Runs from x 0 to x 2 in two seconds, then sprays on the spot for three;
    seen from second 1 on, the spraying repeats."""
    still = Piece(TURN, 3000, (2.0, 0.0, 0.0), (2.0, 0.0, 0.0), 0.0, 0.0, 0.0, 0.0)
    run = Piece(MOVE, 2000, (0.0, 0.0, 0.0), (2.0, 0.0, 0.0), 0.0, 0.0, 1.0, 1.0)
    return EngineTimeline([(0, 0, run), (2000, 2000, still)],
                          [(0, RUN, 0), (2000, HOSE, 2000)],
                          [(0, 0.0), (1000, 0.0), (1001, 1.0)], [(0, 1.0)], 2000, 5000)


def placed(timeline=None, sequence=None):
    return actor_effects.PlacedActor("a.cfg", IDENTITY, IDENTITY,
                                     feedback_actors.ActorPlayback(sequence, timeline), {})


def spray(sequence):
    """An entry only the hose sequence shows."""
    if sequence != HOSE:
        return []
    return [{"index": 1, "matrix": list(IDENTITY), "run": {"mode": "own", "reason": "3000"}}]


def smoke(sequence):
    """An entry every sequence shows."""
    return [{"index": 0, "matrix": list(IDENTITY),
             "run": {"mode": "own", "reason": f"under {sequence}"}}]


class ActorEffectTests(unittest.TestCase):
    def seen(self, record, *times):
        emitter = SimpleNamespace(record=record)
        return [actor_effects.seen_at(emitter, at) for at in times]

    def test_an_effect_is_on_while_its_sequence_plays(self):
        record, = actor_effects.collect(placed(walker()), spray)
        running, spraying, again = self.seen(record, 1.5, 2.5, 5.5)
        self.assertIsNone(running)
        self.assertAlmostEqual(spraying.local, 0.5)
        self.assertAlmostEqual(again.local, 0.5)

    def test_an_effect_of_every_sequence_is_one_record_that_walks_along(self):
        records = actor_effects.collect(placed(walker()), smoke)
        self.assertEqual(len(records), 1)
        hidden, halfway, there = self.seen(records[0], 0.5, 1.5, 3.0)
        self.assertIsNone(hidden)
        self.assertTrue(0.0 < halfway.move[12] < 2.0)
        self.assertAlmostEqual(there.move[12], 2.0)

    def test_a_mirrored_package_mirrors_the_walk(self):
        record, = actor_effects.collect(placed(walker()), smoke)
        there, = self.seen({**record, "mirrored": True}, 3.0)
        self.assertAlmostEqual(there.move[12], -2.0)

    def test_an_actor_without_a_script_plays_its_one_sequence(self):
        record, = actor_effects.collect(placed(sequence=HOSE), spray)
        self.assertNotIn("actor", record)
        self.assertEqual(self.seen(record, 7.0)[0], actor_effects.Seen(7.0, None, 1.0))

    def test_effects_of_the_package_itself_keep_the_package_clock(self):
        self.assertEqual(self.seen({"matrix": IDENTITY}, 4.0)[0],
                         actor_effects.Seen(4.0, None, 1.0))

    def test_the_drawn_effect_stands_where_the_actor_is(self):
        record, = actor_effects.collect(placed(walker()), smoke)
        effect = SimpleNamespace(looped=False, duration=9.0, materials=(), frame_position=float)
        emitter = SimpleNamespace(record=record, effect=effect, textures={})
        drawn = []
        original = pp.material_batches
        pp.material_batches = lambda _effect, item, *_rest: drawn.append(item) or []
        try:
            for at in (0.5, 3.0):
                pp.frame_draws([emitter], at, {"right": (1, 0, 0), "up": (0, 1, 0),
                                               "view": IDENTITY}, {})
        finally:
            pp.material_batches = original
        self.assertEqual(len(drawn), 1)
        self.assertAlmostEqual(drawn[0]["matrix"][12], 2.0)
        self.assertAlmostEqual(drawn[0]["time"], 3.0)  # its own clock runs on


class PickerTests(unittest.TestCase):
    def test_a_scripted_actor_offers_no_sequences_to_pick(self):
        from anno_asset_browser import AssetBrowser
        asked = []
        browser = SimpleNamespace(current_cfg_path="story.cfg",
                                  _sequence_info=lambda cfgs, top: asked.append(cfgs))
        model = SimpleNamespace(skin_parts=[{"cfg": "firefighter.cfg", "steps": [{}]},
                                            {"cfg": "door.cfg", "steps": ()}])
        AssetBrowser._viewer_sequence_info(browser, model, object())
        self.assertEqual(asked, [["story.cfg", "door.cfg"]])


class HeldEffectTests(unittest.TestCase):
    """117 auxilia guards: the torch is a child file on the hand, shown by bit 1024."""

    TORCH = ("<Particles><Config><ConfigType>PARTICLE</ConfigType>"
             "<FileName>fire.rdp</FileName></Config></Particles>")

    @staticmethod
    def guard(raised):
        return (
            "<Files><Config><ConfigType>FILE</ConfigType><FileName>data/torch.cfg</FileName>"
            "<Transformer><Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
            "<Conditions>1024</Conditions></Config>"
            "<Config><ConfigType>BONELINK_TRANSFORM</ConfigType><ModelID>0</ModelID>"
            "<BoneHash>7</BoneHash></Config></Transformer></Config></Files>"
            "<Sequences><Config><ConfigType>SEQUENCE</ConfigType><SequenceID>5</SequenceID>"
            "<Looped>1</Looped><Track><TrackElement><Type>2</Type>"
            f"<Condition>{raised}</Condition><StartTime>0</StartTime><EndTime>1000</EndTime>"
            "</TrackElement></Track></Config></Sequences>")

    def particles(self, raised, **options):
        files = {"data/guard.cfg": self.guard(raised), "data/torch.cfg": self.TORCH}
        return scene_markers.collect_scene_markers(
            "data/guard.cfg", read_entry=lambda path: files.get(path, ""),
            engine_cfg_path=lambda path: path, effects=True, sequence_id=5,
            **options)["particles"]

    def test_the_flame_of_a_torch_the_actor_does_not_show_is_left_out(self):
        self.assertEqual(self.particles(64, actor=True), [])

    def test_the_flame_of_a_held_torch_names_the_hand_of_its_holder(self):
        record, = self.particles(1024, actor=True)
        self.assertEqual(record["heldLink"],
                         {"model": 0, "joint": "hash 7", "cfg": "data/guard.cfg"})
        with mock.patch("package_glb.bone_hash", {"hand": 7, "hip": 1}.get):
            particle_playback.hang_on_joints(
                [record], {("data/guard.cfg", 0): 3}, lambda placement: ["hip", "hand"])
        self.assertEqual(record["joint"], {"placement": 3, "name": "hand"})

    def test_a_held_effect_without_its_joint_keeps_running_where_it_was_placed(self):
        record, = self.particles(1024, actor=True)
        record["run"] = {"mode": "own"}
        particle_playback.hang_on_joints([record], {}, lambda placement: [])
        self.assertEqual((record["run"], record.get("joint")), ({"mode": "own"}, None))

    def test_other_objects_hide_the_file_the_same_way(self):
        self.assertEqual(self.particles(64), [])
        record, = self.particles(1024)
        self.assertEqual(record["heldLink"]["joint"], "hash 7")


if __name__ == "__main__":
    unittest.main()
