"""What the card says of a part on uneven ground."""
import sys
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import part_ground


def model(shares, info=None):
    """Two parts of one triangle each, far from each other, of the materials 0 and 1."""
    corners = [((x, 0.0, 0.0), (x + 1.0, 0.0, 0.0), (x, 0.0, 1.0)) for x in (0.0, 9.0)]
    return SimpleNamespace(
        triangles=[(corners[0], None, 0), (corners[1], None, 1)],
        part_runs=[(0, 1, 5), (1, 1, 6)], material_info={0: info or {}},
        corner_grounds=array("f", [*shares, 1.0, 1.0, 1.0]))


class PartGroundTests(unittest.TestCase):
    def said(self, shares, info=None):
        return [line.text for line in part_ground.lines(model(shares, info), 0, {5})]

    def test_each_rule_has_its_words(self):
        self.assertEqual(self.said((0, 0, 0)), [part_ground.KEEPS])
        self.assertEqual(self.said((1, 1, 1)), [part_ground.STANDS])
        self.assertEqual(self.said((1, 1, 1), {"terrain_adapt": "object"}), [part_ground.BENDS])
        self.assertEqual(self.said((0, 0.5, 1), {"terrain_adapt": "object weighted"}),
                         [part_ground.PARTLY])
        self.assertEqual(self.said((0, 0, 0), {"terrain_decal": True}), [part_ground.DECAL])

    def test_nothing_is_said_where_nothing_is_known(self):
        alone = model((0, 0, 0))
        alone.corner_grounds = array("f")
        self.assertEqual(part_ground.lines(alone, 0, {5}), ())


if __name__ == "__main__":
    unittest.main()
