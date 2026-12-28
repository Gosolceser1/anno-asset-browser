"""rust/crowd answers what story_cuts asks as Python does (triangle_faces)."""
import math
import os
import random
import sys
import unittest
from array import array
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import joined_triangles  # noqa: E402
import model_triangles  # noqa: E402
import rust_library  # noqa: E402
import surface_points  # noqa: E402
import texture_facts  # noqa: E402
from exploded_layout import Box  # noqa: E402
import triangle_faces  # noqa: E402

LIBRARY = rust_library.load("crowd", joined_triangles.VERSION)
PLACES = (-9.0, 1.0, 0.0), (9.0, 1.0, 0.0), (0.0, 1.0, -9.0), (0.0, 1.0, 9.0)
HEIGHTS = -1.0, 0.0, 0.1, 0.35, 2.0, 2.05, 7.5


def model(seed):
    """Two meshes of walls, floors and slopes at a few heights, in a random order."""
    rng = random.Random(seed)
    surface = model_triangles.Surface()
    for number in range(2):
        place = [array("f", (rng.uniform(-9, 9) if axis != 1 else rng.choice(HEIGHTS)
                             for _vertex in range(60))) for axis in range(3)]
        surface.add(model_triangles.Primitive(model_triangles.Vertices(place), array(
            "I", (rng.randrange(60) for _corner in range(300)))), number)
    numbers = rng.sample(range(200), 150)
    return SimpleNamespace(surface=surface, triangles=surface.view("triangles")), numbers


@unittest.skipIf(LIBRARY is None, "rust/crowd is not built")
class SameAsPythonTests(unittest.TestCase):
    def test_every_answer(self):
        for seed in range(30):
            own, numbers = model(seed)
            fast = triangle_faces.of(own, numbers)
            slow = triangle_faces.Listed([own.triangles[number][0] for number in numbers])
            self.assertIsInstance(fast, triangle_faces._Gathered)
            self.assertEqual(len(fast), len(slow))
            for name, *asked in (
                    ("ends",), ("between", 0.05, 2.0), ("between", 8.0, 9.0), ("above", 0.1),
                    ("above", 7.6), ("shapes", -1.0, 8.5, 200, 0.95, 0.1),
                    ("sizes", 1, 0.0, 0.1), ("sizes", 3, -0.5, 0.425),
                    ("level_edges", 1, 0.0, 0.2), ("level_edges", 4, -1.0, 0.0425),
                    ("areas", [0, 40, 41, 150]), ("crossings", [0.05, 0.1, 3.0, 50.0]),
                    ("nearest", [(0, 150, -math.inf, math.inf, PLACES), (9, 60, 0.1, 1.5, PLACES),
                                 (5, 5, 0.0, 9.0, PLACES), (0, 150, 90.0, 99.0, PLACES)])):
                with self.subTest(seed=seed, name=name, asked=asked):
                    self.assertEqual(getattr(fast, name)(*asked), getattr(slow, name)(*asked))

    def test_how_much_texture_they_cover(self):
        own, _numbers = model(3)
        corners = own.surface._blocks[0].primitive.vertices
        corners.texture = [array("f", axis) for axis in corners.place[:2]]
        plain = SimpleNamespace(triangles=list(own.triangles))
        found = texture_facts._covered(own, 0, 100)
        self.assertEqual(found, texture_facts._covered(plain, 0, 100))
        self.assertGreater(min(found), 0.0)
        # The second mesh has no texture.
        self.assertEqual(texture_facts._covered(own, 100, 100), (0.0, 0.0))

    def test_a_triangle_with_more_digits_is_left_to_python(self):
        own, numbers = model(0)
        own.triangles[numbers[0]] = (((0.1, 0, 0), (1, 0, 0), (0, 1, 0)), None, 0)
        self.assertIsInstance(triangle_faces.of(own, numbers), triangle_faces.Listed)


class SurfacePointsTests(unittest.TestCase):
    def test_a_story_and_what_is_on_it(self):
        """The points of a story are the nearest of the wall and of the things on it."""
        def flat(x, y):
            return ((x, y, 0.0), (x + 1.0, y, 0.0), (x, y, 1.0)), None, 0

        own = SimpleNamespace(triangles=[flat(0.0, 0.5), flat(4.0, 2.0), flat(8.0, 2.0)])
        # The wall is number 0, cut into 0 and 1; the last triangle is a thing on story 1.
        split = SimpleNamespace(piece_of=array("H", (0, 0, 1)), crowd=frozenset(),
                                stories={0: ([1.0], [0, 1])},
                                boxes=[Box((0, 0, 0), (9, 1, 1)), Box((0, 1, 0), (9, 3, 1))])
        lower, upper = surface_points.points_of(own, split)
        self.assertEqual({at[1] for at in lower}, {0.5})
        self.assertEqual((min(upper)[0], max(upper)[0]), (4.0, 8.5))


if __name__ == "__main__":
    unittest.main()
