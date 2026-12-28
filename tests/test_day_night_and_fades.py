"""Parts of the day and of the night, and visibility that fades."""
import json
import os
import sys
import types
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import cfg_text  # noqa: E402
import day_fade  # noqa: E402
import gl_viewer  # noqa: E402
import particle_playback  # noqa: E402
import rdm_skin  # noqa: E402
import scene_markers  # noqa: E402

HIDDEN = [0.0] * 16


def transformer(kind, **fields):
    body = "".join(f"<{name}>{value}</{name}>" for name, value in fields.items())
    return f"<Transformer><Config><ConfigType>{kind}</ConfigType>{body}</Config></Transformer>"


def day_night(time_slice):
    return transformer("DAYNIGHT_TRANSFORM", TimeSlice=time_slice, FadeTime=0.25)


def fading(mode, seconds):
    """Shown by bit 256, which the sequence raises from 2 s to 4 s of 10."""
    sequence = {"length": 10.0, "looped": True, "conditions": 256, "condition_windows": [
        {"bits": 256, "start": 2.0, "end": 4.0}]}
    return cfg_text.condition_gate(transformer(
        "VISIBILITY_TRANSFORM", Conditions=256, AnimationTime=seconds,
        AnimationMode=mode), sequence)


class DayNightTest(unittest.TestCase):
    def test_slices_hold_the_night_then_the_day(self):
        shown = {value: [cfg_text.day_slice_shown(value, night) for night in (False, True)]
                 for value in (0, 2, 3, 5, 6, None)}
        self.assertEqual(shown, {0: [False, True], 2: [False, True], 3: [True, False],
                                 5: [True, False], 6: [True, True], None: [True, True]})

    def test_a_package_shows_one_of_two_twin_models(self):
        gates = [json.loads(json.dumps(cfg_text.gate_record(
            cfg_text.day_night_gate(day_night(value))))) for value in (1, 4)]
        rig = rdm_skin.CompositeRig([], [([], False, [gate]) for gate in gates])
        package = rdm_skin.PackageAnimation({})
        night, day = rig.sample(package, 1.0, context={"night": False})[:2]
        self.assertEqual((night, day), (HIDDEN, rdm_skin.IDENTITY))
        rig = rdm_skin.CompositeRig([], [([], False, [gate]) for gate in gates])
        night, day = rig.sample(package, 1.0, context={"night": True})[:2]
        self.assertEqual((night, day), (rdm_skin.IDENTITY, HIDDEN))

    def test_an_effect_of_the_night_is_off_by_day(self):
        record = particle_playback.particle_entry_fields(day_night(2))
        emitter = lambda: types.SimpleNamespace(record=record)
        self.assertIsNone(particle_playback.live_tint(emitter(), 0.0, night=False))
        self.assertIsNotNone(particle_playback.live_tint(emitter(), 0.0, night=True))

    def test_an_entry_without_the_transform_has_no_gate(self):
        self.assertIsNone(cfg_text.day_night_gate("<FileName>a.rdm</FileName>"))


class DayFadeTest(unittest.TestCase):
    """FadeTime of a DAYNIGHT_TRANSFORM (0.25 s in these blocks)."""

    def setUp(self):
        self.now = 100.0
        for patch in (mock.patch.object(day_fade, "clock", lambda: self.now),
                      mock.patch.object(day_fade, "_drawn_until", 0.0)):
            patch.start()
            self.addCleanup(patch.stop)

    def shares(self, show, night=True, after=(0.0, 0.05, 0.2, 5.0)):
        """What show(night) gives the seconds *after* the time of day changed."""
        start, found = self.now, []
        for seconds in after:
            self.now = start + seconds
            found.append(round(show(night), 6))
        return found

    def test_an_opened_asset_does_not_fade(self):
        self.assertEqual(day_fade.DayRun(3.0).step(True), 1.0)
        self.assertEqual(day_fade.DayRun(3.0).step(False), 0.0)
        self.assertFalse(day_fade.busy())

    def test_a_part_comes_and_goes_over_its_time(self):
        gate = cfg_text.GateRun(cfg_text.gate_record(cfg_text.day_night_gate(day_night(2))))
        show = lambda night: gate.alpha(0.0, night)
        self.assertEqual(show(False), 0.0)
        self.now += 60.0            # nothing was drawn for a minute
        self.assertEqual(self.shares(show), [0.0, 0.2, 0.8, 1.0])
        self.assertEqual(self.shares(show, night=False), [1.0, 0.8, 0.2, 0.0])

    def test_no_time_switches_at_once(self):
        run = day_fade.DayRun(0.0)
        self.assertEqual([run.step(False), run.step(True)], [0.0, 1.0])
        block = transformer("DAYNIGHT_TRANSFORM", TimeSlice=1)
        self.assertEqual(cfg_text.day_fade_time(block), 0.0)

    def test_a_paused_viewer_draws_until_the_end(self):
        run = day_fade.DayRun(3.0)
        run.step(False)
        run.step(True)
        self.now += 3.1
        self.assertTrue(day_fade.busy())    # one more frame shows the whole part
        self.assertEqual(run.step(True), 1.0)
        self.now += 1.0
        self.assertFalse(day_fade.busy())

    def test_an_effect_fades_with_its_file(self):
        gate = cfg_text.gate_record(cfg_text.day_night_gate(day_night(2)))
        for record in (particle_playback.particle_entry_fields(day_night(2)),
                       {"tint": (1.0, 1.0, 1.0, 0.5), "fileGates": [gate]}):
            emitter = types.SimpleNamespace(record=record)
            most = (record.get("tint") or (1.0,) * 4)[3]
            self.assertIsNone(particle_playback.live_tint(emitter, 0.0, False))
            show = lambda night, emitter=emitter: (
                particle_playback.live_tint(emitter, 0.0, night) or (0.0,) * 4)[3]
            self.assertEqual(self.shares(show), [0.0, 0.2 * most, 0.8 * most, most])

    def test_a_lamp_fades_in_each_games_own_way(self):
        gate = cfg_text.gate_record(cfg_text.day_night_gate(day_night(2)))
        lamp = {"pos": (0, 0, 0), "diffuse": [1.0, 1.0, 1.0], "gain_117": 1.0, "gates": [gate],
                "day_night": {"slice": 2, "fade": 0.25}}
        renderer = object.__new__(gl_viewer.GLMeshRenderer)
        renderer.model = object()
        clock = types.SimpleNamespace(effect_seconds=lambda: 0.0)
        light = lambda night: renderer._faded_lights(clock, [lamp], night)[0]
        self.assertTrue(light(False)["off"])
        light(True)
        self.now += 0.125
        half = light(True)
        self.assertEqual((half.get("off"), half["opacity"]), (None, 0.5))
        self.assertAlmostEqual(scene_markers.light_color_at(half, "117")[0], 0.5)
        # Anno 1800 takes it into the colour, before the power curve.
        self.assertEqual(scene_markers.light_tone(half), [0.5, 0.5, 0.5])
        self.now += 0.2
        self.assertIs(light(True), lamp)
        light(False)
        self.now += 0.125
        self.assertEqual(light(False)["opacity"], 0.5)      # and goes out as slowly


class FadeTest(unittest.TestCase):
    def test_alpha_moves_over_the_animation_time(self):
        run = cfg_text.GateRun(fading(1, 1.0))
        alphas = [round(run.alpha(seconds), 6) for seconds in (0.0, 2.0, 2.25, 3.5, 4.0, 4.25)]
        self.assertEqual(alphas[0], 0.0)
        self.assertEqual(alphas[3:], [1.0, 0.5, 0.25])
        steps = cfg_text.GateRun(fading(1, 1.0))
        steps.alpha(1.9)
        self.assertAlmostEqual(steps.alpha(2.0), 0.1)
        self.assertAlmostEqual(steps.alpha(2.4), 0.5)

    def test_one_window_inside_a_sequence_toggles_its_bit(self):
        sequence = {"length": 10.0, "conditions": 256, "condition_windows": [
            {"bits": 256, "start": 0.0, "end": 7.0}]}
        self.assertEqual(cfg_text.toggled_bits(sequence), 256)
        for end in (9.99, 10.0):     # shorter than a frame, and none at all
            sequence["condition_windows"][0]["end"] = end
            self.assertEqual(cfg_text.toggled_bits(sequence), 0)

    def test_first_frame_does_not_fade(self):
        self.assertEqual(cfg_text.GateRun(fading(1, 5.0)).alpha(3.0), 1.0)

    def test_mode_two_scales_by_the_square(self):
        run = cfg_text.ShareRun({"mode": 2, "time": 1.0})
        run.step(False, 0.0)
        self.assertAlmostEqual(run.step(True, 0.5), 0.5)
        self.assertEqual((run.alpha, run.scale), (1.0, 0.25))
        run.step(False, 0.95)
        self.assertEqual(run.scale, 0.01)

    def test_mode_zero_switches_at_once(self):
        self.assertIsNone(fading(0, 1.0)["fade"])
        run = cfg_text.GateRun(fading(0, 1.0))
        self.assertEqual([run.alpha(1.9), run.alpha(2.0)], [0.0, 1.0])


if __name__ == "__main__":
    unittest.main()
