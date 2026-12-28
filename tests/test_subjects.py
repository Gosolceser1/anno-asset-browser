"""What the film camera may look at on a building (subjects)."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import subjects  # noqa: E402
from exploded_layout import Box  # noqa: E402

HALL, PERSON = 0, 1


def roof(low, high, top, step=0.5):
    """Flat triangles at the height *top* from *low* to *high*, each along x and z."""
    found, x = [], low[0]
    while x < high[0]:
        z = low[1]
        while z < high[1]:
            found.append((((x, top, z), (x + step, top, z), (x, top, z + step)), None, 0))
            z += step
        x += step
    return found


def building(*roofs, people=()):
    triangles = [triangle for own in roofs for triangle in own]
    boxes = [Box((0.0, 0.0, 0.0), (20.0, 10.0, 20.0)), *(
        Box((x, 0.0, z), (x + 0.5, 1.8, z + 0.5)) for x, z in people)]
    split = SimpleNamespace(boxes=boxes, crowd=frozenset(), things=None,
                            piece_of=[HALL] * len(triangles))
    return split, SimpleNamespace(triangles=triangles)


HOUSE = roof((0, 0), (20, 20), 5.0)
TOWER = roof((15, 15), (18, 18), 10.0)


class SubjectsTests(unittest.TestCase):
    def test_the_tower_comes_first(self):
        found = subjects.find(*building(HOUSE, TOWER), lamps=[(2.0, 2.0, 2.0)])
        self.assertEqual([one.name for one in found], [subjects.TOWER, subjects.LAMPS])
        x, y, z = found[0].point
        self.assertAlmostEqual(x, 16.5, delta=1.0)
        self.assertAlmostEqual(z, 16.5, delta=1.0)
        self.assertTrue(7.0 < y < 10.0)

    def test_a_flat_roof_is_no_tower(self):
        self.assertEqual(subjects.find(*building(roof((0, 0), (20, 20), 10.0))), [])

    def test_a_person_on_a_pole_is_no_tower(self):
        split, model = building(HOUSE, TOWER, people=[(1.0, 1.0)])
        split.piece_of[len(HOUSE):] = [PERSON] * len(TOWER)
        found = subjects.find(split, model, frozenset({PERSON}))
        self.assertNotIn(subjects.TOWER, [one.name for one in found])

    def test_a_group_counts_more_than_somebody_alone(self):
        split, model = building(HOUSE, people=[(1, 1), (2, 1), (1, 2), (18, 18)])
        found = subjects.find(split, model, frozenset({1, 2, 3, 4}))
        self.assertEqual([one.name for one in found], [subjects.PEOPLE] * 2)
        self.assertLess(found[0].point[0], 4.0)
        self.assertGreater(found[0].weight, 2 * found[1].weight)

    def test_lamps_at_a_fire_are_not_told_twice(self):
        found = subjects.find(*building(HOUSE), lamps=[(5.1, 3.0, 5.0)], fires=[(5.0, 3.0, 5.0)])
        self.assertEqual([one.name for one in found], [subjects.FIRE])

    def test_no_more_than_a_few_and_always_the_same(self):
        lamps = [(x * 5.0, 2.0, z * 5.0) for x in range(4) for z in range(4)]
        found = subjects.find(*building(HOUSE), lamps=lamps)
        self.assertEqual(len(found), subjects.MOST)
        self.assertEqual(found, subjects.find(*building(HOUSE), lamps=lamps))

    def test_nothing_there(self):
        split = SimpleNamespace(boxes=[], crowd=frozenset(), things=None, piece_of=[])
        self.assertEqual(subjects.find(split, SimpleNamespace(triangles=[])), [])


if __name__ == "__main__":
    unittest.main()
