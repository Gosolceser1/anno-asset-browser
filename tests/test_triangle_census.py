"""What the triangles of a model lack, each mesh looked at once."""
import random
import sys
import types
import unittest
from array import array
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import figure_steps  # noqa: E402
import model_triangles  # noqa: E402
import triangle_census  # noqa: E402
import viewer_cloth  # noqa: E402


def people():
    """A mesh of two triangles, one of them flat, that is there three times, and a single
    triangle without normals or texture corners."""
    place = [array("f", axis) for axis in ((0, 1, 0, 2), (0, 0, 1, 0), (0, 0, 0, 0))]
    texture = [array("f", (0, 1, 0, 1))] * 2
    vertices = model_triangles.Vertices(place, texture, place)
    primitive = model_triangles.Primitive(vertices, array("I", (0, 1, 2, 0, 1, 3)))
    surface = model_triangles.Surface()
    surface.add(primitive, 5)
    surface.repeat(0, 10)
    surface.append("triangles", (((0, 0, 0), (1, 0, 0), (0, 1, 0)), None, 7))
    surface.append("normals", None)
    surface.repeat(0, 20)
    return types.SimpleNamespace(surface=surface, triangles=surface.view("triangles"),
                                 triangle_normals=surface.view("normals"))


def in_python():
    return mock.patch.object(figure_steps, "library_calls", lambda: None)


class CompiledTests(unittest.TestCase):
    def test_it_counts_the_same(self):
        dice = random.Random(5)
        for case in range(60):
            many = dice.randint(3, 40)
            place = [array("f", [dice.choice((0.0, 1.0, 1e-4, dice.uniform(-9.0, 9.0)))
                                 for _ in range(many)]) for _ in range(3)]
            texture, facing = ([array("f", bytes(4 * count))] * width if count else ()
                               for count, width in ((dice.choice((0, many // 2, many)), 2),
                                                    (dice.choice((0, many // 2, many)), 3)))
            primitive = model_triangles.Primitive(
                model_triangles.Vertices(place, texture, facing),
                array(dice.choice("IH"), [dice.randrange(many) for _ in range(300)]))
            surface = model_triangles.Surface()
            surface.add(primitive, 1)
            model = types.SimpleNamespace(surface=surface)
            with self.subTest(case=case):
                found = triangle_census.of_model(model)
                with in_python():
                    self.assertEqual(found, triangle_census.of_model(model))


class CensusTests(unittest.TestCase):
    def test_a_repeated_mesh_counts_as_often_as_it_is_there(self):
        model = people()
        with in_python(), mock.patch.object(triangle_census, "_looked_at",
                                            wraps=triangle_census._looked_at) as looked:
            found = triangle_census.of_model(model)
        self.assertEqual(looked.call_count, 2)
        self.assertEqual((found.triangles, found.with_normals, found.without_uvs), (7, 6, 1))
        self.assertEqual((found.flat, found.materials), ({5: 3}, {5: 6, 7: 1}))
        self.assertFalse(model.surface._whole)          # no list of all was made

    def test_it_is_the_same_as_going_through_the_whole_list(self):
        model = people()
        plain = types.SimpleNamespace(triangles=list(model.triangles),
                                      triangle_normals=list(model.triangle_normals))
        self.assertEqual(triangle_census.of_model(model), triangle_census.of_model(plain))

    def test_the_materials_of_some_triangles_need_no_triangle(self):
        model = people()
        plain = list(people().triangles)
        for numbers in ([], [0], [1, 3, 4], list(range(7)), [6, 4, 0]):
            with self.subTest(numbers=numbers):
                found = model_triangles.materials_of(model.triangles, numbers)
                self.assertEqual(found, model_triangles.materials_of(plain, numbers))
        self.assertFalse(model.surface._blocks[0].lists)

    def test_a_large_mesh_is_never_written_out_in_one_go(self):
        model, rests = people(), []
        with in_python(), mock.patch.object(triangle_census, "AT_ONCE", 1):
            whole = triangle_census.of_model(model, lambda: rests.append(1))
        self.assertEqual(whole, triangle_census.of_model(people()))
        self.assertEqual(len(rests), 3)         # two of the mesh and the single one

    def test_one_triangle_does_not_write_out_its_mesh(self):
        model, plain = people(), people()
        for kind in ("triangles", "normals"):
            with self.subTest(kind=kind):
                want = plain.surface.whole(kind)
                self.assertEqual([model.surface.one(kind, number) for number in range(7)], want)
                self.assertNotIn(kind, model.surface._blocks[0].lists)

    def test_it_rests_the_greater_part_of_the_time(self):
        rests = triangle_census.Rests(share=0.25)
        with mock.patch.object(triangle_census, "time") as clock:
            rests._since, clock.perf_counter.return_value = 1.0, 1.001
            rests()
            clock.sleep.assert_not_called()
            clock.perf_counter.return_value = 1.01
            rests()
        self.assertAlmostEqual(clock.sleep.call_args.args[0], 0.03)


class CornerTests(unittest.TestCase):
    def test_a_single_triangle_is_read_without_its_block(self):
        model = people()
        one_by_one = [model.surface.corners_of(number) for number in range(7)]
        self.assertFalse(model.surface._whole)
        self.assertEqual(one_by_one, [triangle[0] for triangle in model.triangles])

    def test_those_of_a_material_are_found_among_some(self):
        model, some = people(), [0, 2, 3, 4, 6]
        self.assertEqual(model_triangles.of_material(model, some, 5), [0, 2, 3, 6])
        self.assertEqual(model_triangles.of_material(model, some, 7), [4])
        self.assertEqual(model_triangles.of_material(model, [], 7), [])
        self.assertFalse(model.surface._whole)

    def test_cloth_finds_its_corners_without_the_list_of_all(self):
        model, placed = people(), []
        run = types.SimpleNamespace(slots=[1, 3, 4, 6], place=placed.append)
        player = types.SimpleNamespace(runs=[run])
        with mock.patch.object(viewer_cloth.cloth_worker, "worth_it", return_value=False):
            viewer_cloth.ClothPlayer.place(player, model, [
                {"material": 5, "start": 0}, {"material": 7, "start": 18}])
        self.assertEqual(placed, [{1: 3, 3: 9, 4: 18, 6: 15}])
        self.assertFalse(model.surface._whole)


if __name__ == "__main__":
    unittest.main()
