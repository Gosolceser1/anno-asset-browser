"""Blocks that a depth pass draws together."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import depth_groups  # noqa: E402


def block(material, start, count, **more):
    return {"material": material, "start": start, "count": count, **more}


class DepthGroupsTests(unittest.TestCase):
    def grouped(self, blocks, stories=None):
        looks = {"stone": 1, "wood": 1, "leaves": "leaves", "glass": None}
        return depth_groups.grouped(blocks, lambda own: looks[own["material"]],
                                    lambda own: (stories or {}).get(own["material"], 1))

    def test_neighbours_with_the_same_settings_are_one_draw(self):
        solid, leaves = self.grouped([block("wood", 6, 3), block("leaves", 9, 3),
                                      block("stone", 0, 6), block("stone", 12, 3),
                                      block("glass", 15, 3)])
        self.assertEqual((solid.runs, solid.draws), ([(0, 9), (12, 3)], []))
        self.assertEqual((leaves.material, leaves.runs), ("leaves", [(9, 3)]))
        counts, places, number = solid.corners()
        self.assertEqual((list(counts), [place or 0 for place in places], number),
                         ([9, 3], [0, 4 * 12], 2))

    def test_copies_and_cut_walls_stay_alone(self):
        copies, cut = block("stone", 0, 6, first_shift=0, copies=4), block("wood", 6, 3)
        only, = self.grouped([copies, cut, block("stone", 9, 3)], {"wood": 2})
        self.assertEqual(only.runs, [(9, 3)])
        self.assertIs(only.draws[0], copies)
        self.assertIs(only.draws[1], cut)

    def test_they_are_made_anew_for_other_things(self):
        blocks = []
        self.assertTrue(depth_groups.same((blocks, None), (blocks, None)))
        self.assertFalse(depth_groups.same((blocks, None), ([], None)))
        self.assertFalse(depth_groups.same((blocks,), (blocks, None)))


if __name__ == "__main__":
    unittest.main()
