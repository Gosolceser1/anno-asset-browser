"""All triangles of a model one after the other, without the model keeping them."""
import random
import sys
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import figure_steps  # noqa: E402
import front_side  # noqa: E402
import model_triangles  # noqa: E402
import open_middle  # noqa: E402
import passing_triangles  # noqa: E402
from exploded_layout import Box  # noqa: E402


class PassingTests(unittest.TestCase):
    def test_they_are_those_of_the_list_and_are_not_kept(self):
        rng, surface = random.Random(1), model_triangles.Surface()
        place = [array("f", (rng.uniform(-9, 9) for _vertex in range(60))) for _axis in range(3)]
        vertices = model_triangles.Vertices(place)
        for number, count in enumerate((5000, 3)):
            surface.add(model_triangles.Primitive(vertices, array(
                "I", (rng.randrange(60) for _corner in range(3 * count)))), number)
        single = ((0, 0, 0), (1, 0, 0), (0, 1, 0)), None, 7
        surface.append("triangles", single)
        surface.append("normals", None)
        model = SimpleNamespace(surface=surface, triangles=surface.view("triangles"))
        passing = passing_triangles.Passing(model)
        found = list(passing)
        self.assertEqual(len(passing), 5004)
        self.assertFalse(any(block.lists for block in surface._blocks[:2]))
        self.assertEqual(found, list(model.triangles))

    def test_the_compiled_library_finds_the_same_in_them(self):
        """The heights of open_middle and the steps of front_side, with and without it."""
        rng, surface = random.Random(4), model_triangles.Surface()
        for number, size in enumerate((0.4, 5.0, 1.0)):
            count = 3 * 400
            corners = [[rng.uniform(-20.0, 20.0) for _axis in range(3)] for _ in range(count // 3)]
            place = [array("f", (corners[k // 3][axis] + rng.uniform(-size, size)
                                 for k in range(count))) for axis in range(3)]
            surface.add(model_triangles.Primitive(
                model_triangles.Vertices(place), array("IH"[number % 2], range(count))), number)
        surface.append("triangles", (((0, 0, 0), (30, 25, 0), (0, 1, 30)), None, 7))
        surface.append("normals", None)
        passing = passing_triangles.Passing(
            SimpleNamespace(surface=surface, triangles=surface.view("triangles")))
        box = Box((-26.0,) * 3, (31.0,) * 3)

        def found():
            return open_middle._Map(passing, box).heights, front_side.sides_of(passing, box, 9.0)

        with mock.patch.object(open_middle, "LOOKS", 300), mock.patch.object(front_side, "FEW", 0):
            heights, sides = found()
            with mock.patch.object(figure_steps, "library_calls", lambda: None):
                wanted, wanted_sides = found()
        self.assertEqual(heights, wanted)
        self.assertGreater(min(sides.steps), 0.0)
        for own, other in zip(sides.steps, wanted_sides.steps):
            self.assertAlmostEqual(own, other, delta=1e-9 * other)

    def test_a_model_that_is_a_plain_list(self):
        model = SimpleNamespace(triangles=[1, 2])
        self.assertEqual(list(passing_triangles.Passing(model)), [1, 2])


if __name__ == "__main__":
    unittest.main()
