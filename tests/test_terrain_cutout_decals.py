"""Terrain decals do not paint inside CUT_OUT_TERRAIN volumes, and a CFG whose
sequences only raise conditions still gates its VISIBILITY_TRANSFORMs.

Aqua farm module (1800): the ground decal (alpha 255 over the pool) hid the
pool the terrain cutout opens. Pearls Coast Building: burned rubble decals
gated on the ruin condition 0x2000000 were drawn over the intact building.
"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import cfg_text
from gl_viewer import terrain_cutout_mask


class TerrainCutoutMaskTests(unittest.TestCase):
    def test_mask_covers_the_footprint_only(self):
        square = [((0.0, 0.0), (2.0, 0.0), (2.0, 1.0)), ((0.0, 0.0), (2.0, 1.0), (0.0, 1.0))]
        notch = [((4.0, 0.0), (4.0, 1.0), (4.0, 0.5))]  # edge-on wall: a line
        image, rect = terrain_cutout_mask(square + notch, size=64)
        self.assertEqual(rect[:2], (0.0, 0.0))
        self.assertAlmostEqual(rect[2], 0.25)
        self.assertAlmostEqual(rect[3], 1.0)

        def at(x, z):
            return image.getpixel((int((x - rect[0]) * rect[2] * 63),
                                   int((z - rect[1]) * rect[3] * 63)))
        self.assertEqual(at(1.0, 0.5), 255)
        self.assertEqual(at(3.0, 0.5), 0)

    def test_no_cutout_no_mask(self):
        self.assertIsNone(terrain_cutout_mask([]))


def _cfg(models, sequences):
    return (f"<Config><ConfigType>MAIN</ConfigType><Models>{models}</Models>"
            f"<Sequences>{sequences}</Sequences></Config>")


RUBBLE = ("<Config><ConfigType>MODEL</ConfigType><Transformer>"
          "<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
          "<Conditions>33554432</Conditions></Config></Transformer>"
          "<FileName>plane.rdm</FileName></Config>")


def _sequence(ident, condition, looped=1):
    return (f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{ident}</SequenceID>"
            f"<Looped>{looped}</Looped><Speed>1</Speed><Track><TrackID>1</TrackID>"
            f"<TrackElement><Type>2</Type><StartTime>0</StartTime><EndTime>1000</EndTime>"
            f"<Condition>{condition}</Condition></TrackElement></Track></Config>")


class ConditionOnlySequenceTests(unittest.TestCase):
    def test_default_conditions_hide_the_ruin_decal(self):
        # A building works by default even when no model of it moves (1800
        # factory_01, heavy_08: their idle keeps the chimney smoke clear).
        text = _cfg(RUBBLE, _sequence(1000, 32) + _sequence(3000, 64))
        self.assertEqual(cfg_text.playing_conditions(text), (3000, 64 | cfg_text.PLACED_CONDITIONS))
        self.assertEqual(cfg_text.playing_conditions(text, 1000), (1000, 32 | cfg_text.PLACED_CONDITIONS))
        self.assertTrue(cfg_text.model_hidden_reason(RUBBLE, 1000, 32))

    def test_a_non_idle_state_sequence_is_not_taken_as_the_default(self):
        # 117 ship modules: only state sequences, which fade the hull out.
        # The rubble's ruin gate gives it the still placed state instead.
        text = _cfg(RUBBLE, _sequence(16804353, 32768))
        self.assertEqual(cfg_text.playing_conditions(text), (-1, cfg_text.PLACED_CONDITIONS))

    def test_work_plays_when_no_idle_raises_anything(self):
        # 1800 oil well heavy_10_module_01: idle 1000 raises nothing, work
        # 3000 raises 65536 (drill turn, dust, sparks).
        text = _cfg(RUBBLE, _sequence(1000, 0) + _sequence(3000, 65536))
        self.assertEqual(cfg_text.playing_conditions(text), (3000, 65536 | cfg_text.PLACED_CONDITIONS))

    def test_a_default_sequence_raising_nothing_still_hides_ruin_parts(self):
        # 1800 Harbor main 01: sequence 0 raises nothing; its burned rubble
        # decals need 0x2000000 and were drawn over the intact harbor.
        text = _cfg(RUBBLE, _sequence(0, 0))
        sequence_id, raised = cfg_text.playing_conditions(text)
        self.assertEqual((sequence_id, raised), (0, cfg_text.PLACED_CONDITIONS))
        self.assertTrue(cfg_text.model_hidden_reason(RUBBLE, sequence_id, raised))

    def test_no_sequence_but_ruin_gates_takes_the_placed_state(self):
        # 233 1800 CFGs (bonfire: smoke and decal need 0x8000000, decal
        # 0x10000000) drew intact and ruined parts at once.
        sequence_id, raised = cfg_text.playing_conditions(_cfg(RUBBLE, ""))
        self.assertEqual((sequence_id, raised), (-1, cfg_text.PLACED_CONDITIONS))
        self.assertTrue(cfg_text.model_hidden_reason(RUBBLE, sequence_id, raised))
        intact = RUBBLE.replace("33554432", str(cfg_text.PLACED_CONDITIONS))
        self.assertEqual(cfg_text.model_hidden_reason(intact, sequence_id, raised), "")

    def test_a_cfg_without_sequences_or_state_gates_stays_a_still(self):
        plain = RUBBLE.replace("33554432", "64")
        self.assertEqual(cfg_text.playing_conditions(_cfg(plain, "")), (None, None))

    def test_sequence_zero_plays_when_it_is_the_only_one(self):
        # 1800 gas pump production_colony03_06_module_01: 0 raises 32, which
        # fades the flame's COLOR_TRANSFORM in.
        text = _cfg(RUBBLE, _sequence(0, 32))
        self.assertEqual(cfg_text.playing_conditions(text), (0, 32 | cfg_text.PLACED_CONDITIONS))


if __name__ == "__main__":
    unittest.main()
