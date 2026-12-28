"""AnimationID indexes a model's ANIMATION list, empty entries included."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import cfg_text  # noqa: E402

CFG = """<Config><Models><Config><ConfigType>MODEL</ConfigType><Animations>
<Config><ConfigType>ANIMATION</ConfigType><FileName>anim/walk.rdm</FileName></Config>
<Config><ConfigType>ANIMATION</ConfigType><FileName></FileName></Config>
<Config><ConfigType>ANIMATION</ConfigType><FileName>anim/sit_down.rdm</FileName></Config>
</Animations></Config></Models></Config>"""


class AnimationSlotTest(unittest.TestCase):
    def test_an_empty_file_name_keeps_its_index(self):
        # 117 tiger.cfg: slot 6 is empty; dropping it shifted ids 7-9.
        raws = [raw for _leaf, raw, _scale, _loops
                in cfg_text.cfg_model_animation_entries(CFG, 0)]
        self.assertEqual(raws, ["anim/walk.rdm", "", "anim/sit_down.rdm"])


if __name__ == "__main__":
    unittest.main()
