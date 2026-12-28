"""GameArchive.read_entry must return a whole shipped CFG.

The cap was 4,000,000 bytes; the 4,084,953 B 117
poi_naukratis_03_heroncomplex.cfg lost its trailing <Lights> to it (34 -> 7
lights and 106 -> 21 particles in the scene-marker walk).
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import game_archive  # noqa: E402


class CfgTextCapTests(unittest.TestCase):
    def _archive(self, data):
        archive = game_archive.GameArchive({"data/big.cfg": ("a.rda", object())},
                                           game_source=lambda: "117")
        archive.read_bytes = lambda _archive, _entry: data
        return archive

    def test_largest_shipped_cfg_is_read_whole(self):
        tail = "<Lights><Config><ConfigType>LIGHT</ConfigType></Config></Lights></Config>"
        data = ("<Config>" + "x" * 4_084_953 + tail).encode()
        self.assertTrue(self._archive(data).read_entry("data/big.cfg").endswith(tail))

    def test_cap_stays_a_safety_limit(self):
        self.assertGreaterEqual(game_archive.CFG_TEXT_LIMIT, 16_000_000)
        data = b"a" * (game_archive.CFG_TEXT_LIMIT + 10)
        self.assertEqual(len(self._archive(data).read_entry("data/big.cfg")), game_archive.CFG_TEXT_LIMIT)


if __name__ == "__main__":
    unittest.main()
