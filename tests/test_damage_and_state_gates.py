"""What an undamaged object in a sequence's state shows and moves.

User reports (1800): "why animations that ships are damaged on the default"
(big_colony01_01 drew its dark damage smoke), "why flags are staying on
destructions" (the Clipper's flags need condition 64, its death sequence 1005
raises 69632) and "whats that sticking out animated" (the airship's player
logo wobbles only under condition 128).
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text  # noqa: E402
import package_glb  # noqa: E402
import particle_playback as pp  # noqa: E402
import scene_markers  # noqa: E402


def damage(start, end, low, high):
    return ("<Config><ConfigType>DAMAGE_TRANSFORM</ConfigType><Conditions>0</Conditions>"
            f"<StartDamage>{start}</StartDamage><EndDamage>{end}</EndDamage>"
            f"<StartScale>{low}</StartScale><EndScale>{high}</EndScale></Config>")


def entry(kind, *transforms, extra=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><Transformer>"
            "<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
            "<Position.x>1</Position.x><Position.y>2</Position.y><Position.z>3</Position.z>"
            "</Config>" + "".join(transforms) + f"</Transformer>{extra}</Config>")


def motion(conditions):
    return ("<Config><ConfigType>ANIMATION_TRANSFORM</ConfigType>"
            f"<Conditions>{conditions}</Conditions><Rotation.x>0.26</Rotation.x>"
            "<RotationSpeed>3</RotationSpeed><Oscillation>30</Oscillation></Config>")


class DamageScaleTest(unittest.TestCase):
    def test_hull_smoke_starts_at_zero(self):
        # big_colony01_01's smoke_ship_damage: 120..200 damage, 0 -> 1.7.
        block = entry("PARTICLE", damage(120, 200, 0.0, 1.7))
        self.assertEqual(cfg_text.damage_scale(block), 0.0)
        self.assertAlmostEqual(cfg_text.damage_scale(block, 160), 0.85)
        self.assertAlmostEqual(cfg_text.damage_scale(block, 255), 1.7)
        self.assertTrue(cfg_text.damage_hidden_reason(block))

    def test_below_its_start_damage_an_entry_is_off_in_both_games(self):
        # The start scale does not matter: Anno1800.exe 0x141c9bfe0,
        # Anno117.exe 0x1423272a0 (installed).
        for game, kind, numbers in (
                ("1800 battle_cruiser fire", "PARTICLE", (60, 200, 0.2, 1.5)),
                ("117 caeso_kontor_main_01 fire", "FILE", (20, 255, 0.3, 1.0))):
            with self.subTest(game):
                block = entry(kind, damage(*numbers))
                start, _end, low, high = numbers
                self.assertTrue(cfg_text.damage_hidden_reason(block))
                self.assertEqual(cfg_text.damage_scale(block, start - 1), 0.0)
                self.assertAlmostEqual(cfg_text.damage_scale(block, start), low)
                self.assertAlmostEqual(cfg_text.damage_scale(block, 255), high)

    def test_a_scale_that_starts_at_no_damage_shows(self):
        block = entry("PARTICLE", damage(0, 200, 0.5, 1.0))  # 117 fire_window_damage_01
        self.assertAlmostEqual(cfg_text.damage_scale(block), 0.5)
        self.assertEqual(cfg_text.damage_hidden_reason(block), "")

    def test_a_reversed_range_steps_at_its_start(self):
        block = entry("PARTICLE", damage(185, 150, 0.0, 1.0))
        self.assertEqual(cfg_text.damage_scale(block, 184), 0.0)
        self.assertEqual(cfg_text.damage_scale(block, 185), 1.0)

    def test_without_one_there_is_no_scale(self):
        self.assertIsNone(cfg_text.damage_scale(entry("PARTICLE")))
        self.assertEqual(cfg_text.damage_hidden_reason(entry("PARTICLE")), "")


class DamageEntriesTest(unittest.TestCase):
    def collect(self, section, block):
        text = f"<Config><{section}>{block}</{section}></Config>"
        return scene_markers.collect_scene_markers(
            "a.cfg", read_entry=lambda _p: text, engine_cfg_path=lambda p: p, effects=True)

    def test_damage_smoke_is_off_on_an_undamaged_ship(self):
        block = entry("PARTICLE", damage(120, 200, 0.0, 1.7),
                      extra="<FileName>smoke_ship_damage.rdp</FileName>")
        record = self.collect("Particles", block)["particles"][0]
        run, _tint = pp.plan_run(record, None, set())
        self.assertEqual(run["mode"], pp.RUN_OFF)
        self.assertIn("DAMAGE_TRANSFORM", run["reason"])

    def test_a_partly_scaled_effect_shrinks_about_its_origin(self):
        block = entry("PARTICLE", damage(0, 200, 0.2, 1.5),
                      extra="<FileName>fire.rdp</FileName>")
        record = self.collect("Particles", block)["particles"][0]
        self.assertAlmostEqual(record["matrix"][0], 0.2)
        self.assertEqual(record["matrix"][12:15], [1.0, 2.0, 3.0])
        self.assertEqual(pp.plan_run(record, None, set())[0]["mode"], pp.RUN_OWN)

    def test_damage_lights_are_off(self):
        block = entry("LIGHT", damage(150, 180, 0.0, 1.2), extra="<Name>fire</Name>")
        self.assertEqual(self.collect("Lights", block)["lights"], [])


class MotionConditionsTest(unittest.TestCase):
    def test_motion_runs_only_in_its_state(self):
        logo = entry("MODEL", motion(128))
        self.assertIsNone(package_glb.entry_rig(logo, 96)[1])
        self.assertIsNotNone(package_glb.entry_rig(logo, 128)[1])

    def test_unconditional_motion_always_runs(self):
        self.assertIsNotNone(package_glb.entry_rig(entry("MODEL", motion(0)), 96)[1])

    def test_without_a_sequence_every_motion_runs(self):
        # A child wheel its parent drives has no sequence of its own.
        self.assertIsNotNone(package_glb.entry_rig(entry("MODEL", motion(32)))[1])


class FileVisibilityTest(unittest.TestCase):
    def test_flags_hide_in_a_state_without_their_bit(self):
        flag = entry("FILE", "<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
                     "<Conditions>64</Conditions></Config>")
        self.assertTrue(cfg_text.model_hidden_reason(flag, 1005, 69632))
        self.assertEqual(cfg_text.model_hidden_reason(flag, 1000, 64), "")


if __name__ == "__main__":
    unittest.main()
