"""CUT_OUT_TERRAIN / CUT_OUT_WATER flags of cutout volume materials."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import cfg_text  # noqa: E402


class CutoutWaterFlagTest(unittest.TestCase):
    def test_material_records_read_cut_out_water(self):
        cfg = ("<Models><Config><ConfigType>MODEL</ConfigType>"
               "<FileName>data/x/rdm/hull_cutout.rdm</FileName><Materials>"
               "<Config><ConfigType>MATERIAL</ConfigType><ShaderID>5</ShaderID>"
               "<CUT_OUT_TERRAIN>1</CUT_OUT_TERRAIN><CUT_OUT_WATER>1</CUT_OUT_WATER>"
               "</Config></Materials></Config></Models>")
        records = cfg_text.material_records(cfg, "data/x/rdm/hull_cutout.rdm")
        self.assertTrue(records)
        self.assertTrue(records[0]["cutout_water"])
        self.assertTrue(records[0]["cutout_terrain"])


if __name__ == "__main__":
    unittest.main()
