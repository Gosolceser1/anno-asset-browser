"""What hangs on a joint goes with the part that the joint moves."""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import joint_carriers  # noqa: E402
import tumbling  # noqa: E402
from exploded_layout import Box  # noqa: E402
from exploded_motion import Explosion  # noqa: E402
from model_parts import Split, Spot  # noqa: E402
from small_things import Things  # noqa: E402

FLOOR, WALL, POT = 0, 1, 2
BOXES = [Box((-9, 0, -9), (9, 0.2, 9)), Box((-2, 0, -2), (2, 5, 2))]


def split():
    """A floor and a wall with a pot on it that is hung on joint 7."""
    things = Things([FLOOR, WALL, POT, POT], 2, [WALL], [Box((3, 0, 0), (4, 1, 1))])
    spots = [Spot(box, None, number) for number, box in enumerate(BOXES)]
    return Split([FLOOR, WALL, WALL, WALL], [[FLOOR, WALL]], BOXES, spots, things=things)


def model(joint=7):
    alone = ((1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))
    hung = ((joint, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))
    return SimpleNamespace(vertex_skin=[alone] * 6 + [hung] * 6, part_runs=[(0, 1, 0), (1, 3, 2)])


def flame(placement=2, slot=7):
    return {"joint": {"placement": placement, "name": "pot"}}, SimpleNamespace(slot=slot)


class JointTests(unittest.TestCase):
    def test_a_flame_goes_with_its_pot(self):
        self.assertEqual(joint_carriers.of(model(), split(), [("a", *flame())]),
                         {"a": (WALL, POT)})

    def test_without_a_part_on_its_joint_it_is_left_to_what_is_near(self):
        for hung in (flame(slot=9), flame(placement=0), ({}, None), (flame()[0], None)):
            self.assertEqual(joint_carriers.of(model(), split(), [("a", *hung)]), {})

    def test_it_tips_over_with_the_pot(self):
        house, (record, seat) = Explosion(split()), flame()
        near_the_floor = (-8.0, 0.5, -8.0)
        house.hang(model(), [(id(record), record, seat)])
        spin = tumbling.Spin((0.0, 0.0, 1.0), (3.0, 0.0, 0.0), 1.0)
        house.turns = {POT: (spin, 1.0)}
        self.assertEqual(house.carry_effect(record, near_the_floor),
                         tumbling.shift(spin, 1.0, near_the_floor))


if __name__ == "__main__":
    unittest.main()
