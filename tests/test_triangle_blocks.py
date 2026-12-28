"""Blocks of triangles: leaving out what is far away changes nothing that is near."""
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import burn_points  # noqa: E402
import triangle_blocks  # noqa: E402

STILL = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
AWAY = (*STILL[:12], 50.0, 0.0, 0.0, 1.0)
TURNED = (0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.0, -2.0, 1.0, 1.0)


def many(count=4000):
    """A long row of small triangles, block after block along x."""
    chance = random.Random(4)
    row = []
    for number in range(count):
        x = number * 0.02
        row.append((tuple((x + chance.random(), chance.random(), chance.random())
                          for _corner in range(3)), None, 0))
    return row


class BlockTests(unittest.TestCase):
    def near(self, model, bones, centre, moving):
        return {found[3] for found in burn_points.triangles_near(
            model, bones, (0,), centre, 2.0, moving=moving) if found}

    def test_nothing_near_is_left_out(self):
        chance = random.Random(5)
        triangles = many()
        skins = [((chance.randrange(3) if number > 6000 else 0,
                   chance.randrange(3) if number > 6000 else 0), (0.4, 0.6))
                 for number in range(3 * len(triangles))]
        bones = [STILL, AWAY, TURNED]
        for skin, joints in ((None, None), (skins, bones)):
            model = SimpleNamespace(triangles=triangles, vertex_skin=skin)
            for centre in ((10.0, 0.5, 0.5), (3.0, 40.0, 1.0), (90.0, 0.5, 0.5)):
                for moving in (False, True):
                    found = self.near(model, joints, centre, moving)
                    asked, triangle_blocks.Block.is_near = (
                        triangle_blocks.Block.is_near, lambda *_: True)
                    try:
                        self.assertEqual(found, self.near(model, joints, centre, moving))
                    finally:
                        triangle_blocks.Block.is_near = asked
        self.assertTrue(self.near(model, bones, (3.0, 40.0, 1.0), True))

    def test_they_are_made_once_for_a_model(self):
        model = SimpleNamespace(triangles=many(1000), vertex_skin=None)
        first = list(triangle_blocks.blocks(model))
        self.assertEqual(sum(block.stop - block.start for block in first), 1000)
        self.assertTrue(all(a is b for a, b in zip(first, triangle_blocks.blocks(model))))
        model.triangles = many(400)
        self.assertEqual(list(triangle_blocks.blocks(model))[-1].stop, 400)


if __name__ == "__main__":
    unittest.main()
