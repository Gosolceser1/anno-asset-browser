"""Sequence conditions over time (type-2 track elements) and COLOR_TRANSFORM runs.

heavy_04's work sequence 3000 raises 256 (sparks on) and 128 (sparks off) in
turn; OR-ing every bit of the loop into one mask picked the alpha-0 state and
the sparks never showed. anno-editor (src/model/playback.rs, formats
ColorStates/ColorRun) raises a bit only while its element runs and blends
each COLOR_TRANSFORM toward the picked state over the state's Time.
"""
import json
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import particle_playback  # noqa: E402
import rdm_skin  # noqa: E402

# Shipped data/graphics/buildings/production/heavy_04/heavy_04.cfg, sequence
# 3000, tracks 1, 2 and the first three elements of track 4 (ms).
HEAVY_04_WORK = """<Sequences><Config><ConfigType>SEQUENCE</ConfigType>
<SequenceID>3000</SequenceID><Looped>1</Looped><Speed>1.000000</Speed>
<DisableEffects>0</DisableEffects><RestartEffects>0</RestartEffects>
<Track><TrackID>1</TrackID><TrackElement><Type>0</Type><StartTime>0</StartTime>
<EndTime>5332</EndTime><ModelID>4</ModelID><AnimationID>0</AnimationID></TrackElement></Track>
<Track><TrackID>2</TrackID><TrackElement><Type>2</Type><StartTime>0</StartTime>
<EndTime>21328</EndTime><Condition>64</Condition></TrackElement></Track>
<Track><TrackID>4</TrackID>
<TrackElement><Type>2</Type><StartTime>0</StartTime><EndTime>3030</EndTime><Condition>256</Condition></TrackElement>
<TrackElement><Type>2</Type><StartTime>3030</StartTime><EndTime>4515</EndTime><Condition>128</Condition></TrackElement>
<TrackElement><Type>2</Type><StartTime>4515</StartTime><EndTime>8414</EndTime><Condition>256</Condition></TrackElement>
</Track></Config></Sequences>"""

# The same CFG's second PARTICLE (sparks_fire_large_01_loop.rdp).
SPARKS = """<ConfigType>COLOR_TRANSFORM</ConfigType><Conditions>384</Conditions>
<ApplyAlways>0</ApplyAlways><StartInvisible>1</StartInvisible>
<State><Color.r>1.000000</Color.r><Color.g>0.501961</Color.g><Color.b>0.250980</Color.b>
<Color.a>0.000000</Color.a><Time>1.000000</Time><Condition>128</Condition><Multiply>0</Multiply></State>
<State><Color.r>1.000000</Color.r><Color.g>0.501961</Color.g><Color.b>0.000000</Color.b>
<Color.a>1.000000</Color.a><Time>1.000000</Time><Condition>256</Condition><Multiply>0</Multiply></State>"""


class RaisedAtTests(unittest.TestCase):
    def setUp(self):
        self.sequence = cfg_text.cfg_sequences(HEAVY_04_WORK)[0]

    def test_bits_follow_the_timeline(self):
        self.assertEqual(cfg_text.raised_at(self.sequence, 1.0), 64 | 256)
        self.assertEqual(cfg_text.raised_at(self.sequence, 3.5), 64 | 128)
        self.assertEqual(cfg_text.raised_at(self.sequence, 5.0), 64 | 256)

    def test_the_loop_wraps(self):
        length = self.sequence["length"]
        self.assertEqual(cfg_text.raised_at(self.sequence, length + 3.5), 64 | 128)

    def test_the_union_is_kept_for_static_users(self):
        self.assertEqual(self.sequence["conditions"], 64 | 128 | 256)
        self.assertTrue(cfg_text.condition_changes(self.sequence))


class ColorRunTests(unittest.TestCase):
    def setUp(self):
        self.states = cfg_text.color_states(SPARKS)

    def test_the_union_mask_hid_the_sparks(self):
        self.assertEqual(cfg_text.color_state(SPARKS, 64 | 128 | 256)[3], 0.0)

    def test_sparks_fade_in_while_256_is_up(self):
        run = cfg_text.ColorRun(self.states, 64 | 256)
        self.assertEqual(run.color[3], 0.0)          # StartInvisible
        run.step(self.states, 64 | 256, 0.5)
        self.assertAlmostEqual(run.color[3], 0.5)    # half of the 1 s blend
        run.step(self.states, 64 | 256, 0.5)
        self.assertAlmostEqual(run.color[3], 1.0)

    def test_128_fades_them_out_again(self):
        run = cfg_text.ColorRun(self.states, 256)
        run.step(self.states, 256, 2.0)
        run.step(self.states, 128, 0.25)
        self.assertAlmostEqual(run.color[3], 0.75)

    def test_snap_jumps_to_the_state(self):
        run = cfg_text.ColorRun(self.states, 256)
        run.step(self.states, 256, 0.0, snap=True)
        self.assertEqual(run.color[3], 1.0)



class LiveTintTests(unittest.TestCase):
    def _planned(self):
        record = {"index": 1, "cfg": "heavy_04.cfg", "tint": [1.0, 1.0, 1.0, 1.0],
                  "colorTransform": SPARKS}
        particle_playback.plan_runs([record], lambda _path: HEAVY_04_WORK, 3000)
        return record

    def test_sparks_run_instead_of_being_planned_off(self):
        record = self._planned()
        self.assertEqual(record["run"]["mode"], particle_playback.RUN_OWN)
        json.dumps(record)  # records travel in the package as JSON

    def test_sparks_follow_the_press(self):
        emitter = types.SimpleNamespace(record=self._planned())
        alphas = {}
        for step in range(0, 6000, 8):
            tint = particle_playback.live_tint(emitter, step / 1000.0)
            alphas[step] = 0.0 if tint is None else tint[3]
        self.assertEqual(alphas[0], 0.0)
        self.assertGreater(alphas[2000], 0.99)   # 256 up: faded in
        self.assertLess(alphas[4200], 0.01)      # 128 from 3.03 s: faded out
        self.assertGreater(alphas[5800], 0.99)   # 256 again from 4.515 s

    def test_scrubbing_back_restarts_the_blend(self):
        emitter = types.SimpleNamespace(record=self._planned())
        particle_playback.live_tint(emitter, 2.0)
        self.assertEqual(particle_playback.live_tint(emitter, 0.0)[3], 0.0)


# A part shown by bit 256 and faded out by 128 (as heavy_01's hot beams).
GATED_PART = ("<Transformer><Config><ConfigType>COLOR_TRANSFORM</ConfigType>"
              "<Conditions>384</Conditions><StartInvisible>0</StartInvisible>"
              "<State><Color.a>1.0</Color.a><Time>0.0</Time><Condition>256</Condition></State>"
              "<State><Color.a>0.0</Color.a><Time>0.0</Time><Condition>128</Condition></State>"
              "</Config></Transformer>")
SHOWN_BY_256 = ("<Transformer><Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
               "<Conditions>256</Conditions></Config></Transformer>")


class GateTests(unittest.TestCase):
    def setUp(self):
        self.sequence = cfg_text.cfg_sequences(HEAVY_04_WORK)[0]

    def test_gate_only_for_toggled_bits(self):
        self.assertIsNotNone(cfg_text.condition_gate(GATED_PART, self.sequence))
        steady = GATED_PART.replace("<Conditions>384<", "<Conditions>64<")
        self.assertIsNone(cfg_text.condition_gate(steady, self.sequence))

    def test_gate_is_plain_data(self):
        json.dumps(cfg_text.condition_gate(GATED_PART, self.sequence))

    def test_visibility_gate_follows_the_timeline(self):
        run = cfg_text.GateRun(cfg_text.condition_gate(SHOWN_BY_256, self.sequence))
        self.assertTrue(run.shown(1.0))
        self.assertFalse(run.shown(3.5))
        self.assertTrue(run.shown(5.0))

    def test_rig_slot_collapses_while_closed(self):
        gate = cfg_text.condition_gate(GATED_PART, self.sequence)
        rig = rdm_skin.CompositeRig([], [([], False, [gate])])
        package = rdm_skin.PackageAnimation({}, extra_lengths=(self.sequence["length"],))
        self.assertEqual(rig.sample(package, 1.0)[0], rdm_skin.IDENTITY)
        self.assertEqual(rig.sample(package, 3.5)[0], [0.0] * 16)

    def test_motion_only_slots_keep_their_old_shape(self):
        rig = rdm_skin.CompositeRig([], [([], False)])
        self.assertEqual(rig.rigid[0][2], ())

    @staticmethod
    def shining(renderer, clock, lights):
        return sum(not light.get("off") for light in renderer._faded_lights(clock, lights))

    def test_lights_switch_with_the_timeline(self):
        gate = cfg_text.condition_gate(SHOWN_BY_256, self.sequence)
        lights = [{"pos": (0, 0, 0)}, {"pos": (1, 0, 0), "gates": [gate]}]
        renderer = object.__new__(gl_viewer.GLMeshRenderer)
        renderer.model = object()
        clock = types.SimpleNamespace(effect_seconds=lambda: 3.5)
        self.assertEqual(self.shining(renderer, clock, lights), 1)
        clock.effect_seconds = lambda: 5.0
        self.assertEqual(self.shining(renderer, clock, lights), 2)

    def test_effects_inside_a_gated_file_follow_it(self):
        gate = cfg_text.condition_gate(SHOWN_BY_256, self.sequence)
        record = {"tint": [1.0, 1.0, 1.0, 1.0], "fileGates": [gate]}
        emitter = types.SimpleNamespace(record=record)
        self.assertIsNone(particle_playback.live_tint(emitter, 3.5))
        self.assertEqual(particle_playback.live_tint(emitter, 5.0)[3], 1.0)


if __name__ == "__main__":
    unittest.main()
