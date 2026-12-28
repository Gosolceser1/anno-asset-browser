"""A feedback actor's sequence without a skeletal clip still has a length.

heavy_10_module_01's fountain actor (102675, heavy_colony01_module_fountain_01.cfg)
idles on sequence 1000, a 1 s condition-only sequence of a rigid model. The
browser measured sequences by their skeletal clip only, so it called 1000
missing: count-based steps on it lasted 0 and the debugger flagged it.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser  # noqa: E402

FOUNTAIN = """<Sequences>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>1000</SequenceID><Looped>1</Looped>
<Speed>1.000000</Speed><Track><TrackID>0</TrackID><TrackElement><Type>2</Type>
<StartTime>0</StartTime><EndTime>1000</EndTime><Condition>0</Condition></TrackElement></Track></Config>
<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>3001</SequenceID><Looped>1</Looped>
<Speed>0.500000</Speed><Track><TrackID>0</TrackID><TrackElement><Type>2</Type>
<StartTime>0</StartTime><EndTime>6000</EndTime><Condition>128</Condition></TrackElement></Track></Config>
</Sequences>"""


class CfgSequenceSecondsTests(unittest.TestCase):
    def test_a_clipless_sequence_lasts_its_length(self):
        self.assertAlmostEqual(anno_asset_browser._cfg_sequence_seconds(FOUNTAIN, 1000), 1.0)

    def test_speed_stretches_the_pass(self):
        self.assertAlmostEqual(anno_asset_browser._cfg_sequence_seconds(FOUNTAIN, 3001), 12.0)

    def test_an_absent_sequence_stays_missing(self):
        self.assertIsNone(anno_asset_browser._cfg_sequence_seconds(FOUNTAIN, 3000))
        self.assertIsNone(anno_asset_browser._cfg_sequence_seconds("", 1000))


if __name__ == "__main__":
    unittest.main()
