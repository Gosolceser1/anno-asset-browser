import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anim_debug  # noqa: E402
import feedback_actors as fa  # noqa: E402


def step(kind, duration=1.0, sequence=fa.NO_SEQUENCE):
    return fa.Step(0.0, duration, kind, sequence)


class StepSourceTests(unittest.TestCase):
    """Each step says where its duration comes from and flags guesses."""

    def test_play_without_a_clip_is_flagged(self):
        row = anim_debug._step_row(step("play", 4.0, 3002), lambda seq: None, 1.0)
        self.assertIn("has no sequence 3002", row["flag"])

    def test_play_with_a_clip_is_data(self):
        row = anim_debug._step_row(step("play", 4.0, 3002), lambda seq: 2.0, 1.0)
        self.assertEqual((row["source"], row["flag"]), ("DATA", ""))

    def test_walk_without_asset_speed_is_a_stand_in(self):
        row = anim_debug._step_row(step("walk", 1.0, 2000), lambda seq: 1.0, None)
        self.assertEqual(row["source"], "STAND-IN")

    def test_very_short_walk_is_flagged_as_a_jump(self):
        row = anim_debug._step_row(step("walk", 0.2, 2000), lambda seq: 1.0, 1.0)
        self.assertIn("looks like a jump", row["flag"])

    def test_fade_is_an_engine_constant(self):
        self.assertEqual(anim_debug._step_row(step("show"), lambda s: None, 1.0)["source"],
                         "ENGINE")

    def test_missing_actor_cfg_does_not_emit_cascading_sequence_problems(self):
        from types import SimpleNamespace
        from unittest.mock import patch

        actor = SimpleNamespace(
            guid=28573, config=5, index=0, variation=0,
            dummy="crane_navigator_01_0", sequence_id=33588481,
            timeline=SimpleNamespace(total_length=5.35, steps=[step("idle", 3.76, 33588481)]),
        )
        plan = SimpleNamespace(actors=[actor], skipped=[])
        browser = SimpleNamespace(
            _feedback_document=lambda _cfg, _trace="": object(),
            _asset_guid_index_for_game=lambda _trace="": ({}, "ok", "", ""),
            _feedback_variations=lambda _idx: {},
            _actor_forward_speeds=lambda: {},
            _actor_accelerations=lambda: {},
            _actor_walk_motion=lambda: None,
            _movement_numbers=lambda _kind: {},
            _feedback_state_type=lambda *_a: 0,
            _feedback_plan=lambda *_a: plan,
            _feedback_sequence_seconds=lambda *a: None,
        )
        state = fa.SEQUENCE_TYPES[0]
        with patch.object(anim_debug, "_state_names", return_value=[state]):
            report = anim_debug.build(browser, "data/example/test.cfg")
        self.assertEqual(
            report["problems"],
            [f"{state}: actor 28573 (config 5 #0): GUID has no model CFG, not drawn"],
        )


if __name__ == "__main__":
    unittest.main()
