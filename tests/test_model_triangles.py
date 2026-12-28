"""What is made from the vertices of a primitive is what its triangles alone would give."""
import random
import sys
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import columns  # noqa: E402
import gl_viewer  # noqa: E402
import mesh_viewer  # noqa: E402
import model_triangles  # noqa: E402
import shared_geometry  # noqa: E402

STILL = (4, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)


def corners(model):
    """Material -> the bytes of its corners."""
    return {material: b"".join(pieces)
            for material, pieces in gl_viewer.interleave_vertices(model).items()}


class Chance:
    """Primitives with random numbers."""

    def __init__(self, seed):
        self._random = random.Random(seed)

    def rows(self, count, width):
        return [tuple(self._random.uniform(-3, 3) for _number in range(width))
                for _row in range(count)]

    def primitive(self, vertices=20, triangles=30, uvs=None, normals=None):
        """*uvs*, *normals*: how many vertices have them; None: all."""
        shared = model_triangles.Vertices(*map(columns.of_rows, (
            self.rows(vertices, 3), self.rows(vertices if uvs is None else uvs, 2),
            self.rows(vertices if normals is None else normals, 3))))
        return model_triangles.Primitive.of(shared, array("H", [
            self._random.randrange(vertices) for _corner in range(triangles * 3)]), False)

    def bones(self, primitive):
        """vertex -> joints and weights, a few of them the same record."""
        records = [((self._random.randrange(9), 3, 0, 0), (0.75, 0.25, 0.0, 0.0))
                   for _record in range(6)]
        return {vertex: self._random.choice(records) for vertex in primitive.used}


def models(blocks, skinned):
    """A model of *blocks* (primitive, material, skin) and one with plain lists."""
    surface, plain = model_triangles.Surface(), SimpleNamespace(
        triangles=[], triangle_normals=[], vertex_skin=[])
    for primitive, material, skin in blocks:
        surface.add(primitive, material, skin)
        plain.triangles += primitive.triangles(material)
        plain.triangle_normals += primitive.normals()
        if skinned:
            plain.vertex_skin += [skin[corner] if isinstance(skin, dict) else skin
                                  for corner in primitive.corners]
    plain.skin = object() if skinned else None
    made = SimpleNamespace(surface=surface, skin=plain.skin, vertex_skin=plain.vertex_skin,
                           triangles=surface.view("triangles"),
                           triangle_normals=surface.view("normals"))
    return made, plain


class SurfaceTests(unittest.TestCase):
    def setUp(self):
        self.chance = Chance(7)

    def blocks(self, skinned):
        shapes = [self.chance.primitive(), self.chance.primitive(uvs=0),
                  self.chance.primitive(normals=0), self.chance.primitive(uvs=15),
                  self.chance.primitive(normals=9)]
        return [(shape, number % 3,
                 (STILL if number % 2 else self.chance.bones(shape)) if skinned else None)
                for number, shape in enumerate(shapes)]

    def test_the_card_gets_the_same_corners(self):
        for skinned in (False, True):
            made, plain = models(self.blocks(skinned), skinned)
            self.assertEqual(corners(made), corners(plain))

    def test_what_uses_all_vertices_or_some(self):
        for shape in self.chance.primitive(triangles=300), self.chance.primitive(triangles=3):
            points = [shape.vertices.points[vertex] for vertex in shape.used]
            self.assertEqual(sorted(shape.places), sorted(points))
            self.assertEqual(shape.lowest, min(point[1] for point in points))

    def test_textures_have_the_same_bounds(self):
        made, plain = models(self.blocks(False), False)
        self.assertEqual(mesh_viewer.texture_bounds(made), mesh_viewer.uv_bounds(plain.triangles))

    def test_the_same_joints_move_the_same_points(self):
        made, plain = models(self.blocks(True), True)

        def by_value(model):
            found = {}
            for record, points in shared_geometry.moved_points(model, 0, len(model.triangles)):
                found.setdefault(record, set()).update(points)
            return found
        self.assertEqual(by_value(made), by_value(plain))

    def test_stretches_of_one_material(self):
        made, plain = models(self.blocks(False), False)
        self.assertEqual(list(model_triangles.between(made, 10, 130)),
                         list(model_triangles.between(plain, 10, 130)))
        self.assertEqual(model_triangles.material_at(made, 31), 1)
        for start, stop in ((0, 150), (10, 100)):
            self.assertEqual(list(model_triangles.lowest_between(made, start, stop)),
                             list(model_triangles.lowest_between(plain, start, stop)))

    def test_nothing_is_written_out_for_the_first_picture(self):
        shapes = [self.chance.primitive() for _shape in range(3)]
        made, _plain = models([(shape, 0, STILL) for shape in shapes], True)
        with mock.patch.object(model_triangles.Primitive, "triangles",
                               side_effect=AssertionError):
            gl_viewer.interleave_vertices(made)
            mesh_viewer.texture_bounds(made)
            list(shared_geometry.moved_points(made, 0, 90))
            list(model_triangles.lowest_between(made, 0, 90))
            self.assertEqual(len(made.triangles), 90)


class ViewTests(unittest.TestCase):
    """The triangles look like the list of them, before and after it is there."""

    def setUp(self):
        chance = Chance(3)
        first, second = chance.primitive(triangles=4), chance.primitive(triangles=3)
        self.surface = model_triangles.Surface()
        self.surface.add(first, "stone", STILL)
        self.surface.add(second, "cloth")
        self.surface.repeat(0, 9)
        self.triangles = (first.triangles("stone") + second.triangles("cloth")
                          + first.triangles("stone"))
        self.normals = first.normals() + second.normals() + first.normals()

    def view(self, kind="triangles"):
        return self.surface.view(kind)

    def test_reads_like_the_list(self):
        for _before_and_after in range(2):
            view = self.view()
            self.assertEqual(len(view), 11)
            self.assertEqual([view[number] for number in range(-11, 11)], self.triangles * 2)
            self.assertEqual(view[2:9], self.triangles[2:9])
            self.assertEqual(view[::4], self.triangles[::4])
            self.assertRaises(IndexError, lambda: self.view()[11])
            self.assertEqual(list(view), self.triangles)
            self.assertEqual(self.view("normals"), self.normals)

    def test_all_of_it_is_a_plain_list_from_then_on(self):
        self.assertNotIsInstance(self.view(), list)
        list(self.view())
        self.assertIsInstance(self.view(), list)
        self.assertIs(self.view(), self.view())

    def test_a_copy_has_its_joints_further_on(self):
        blocks = [block for block, *_ends in self.surface.between(0, 11)]
        near, far = (b"".join(blocks[number].stream(True)) for number in (0, 2))
        self.assertEqual(array("f", near)[8::16], array("f", [4.0] * 12))
        self.assertEqual(array("f", far)[8::16], array("f", [13.0] * 12))

    def test_single_triangles_take_places_and_follow(self):
        new, normal = (((0, 0, 0),) * 3, None, "cloth"), ((0, 1, 0),) * 3
        self.view()[5] = new
        self.view("normals")[5] = normal
        self.view().append(new)
        self.view("normals").append(normal)
        self.triangles[5] = new
        self.normals[5] = normal
        self.assertEqual(self.view(), [*self.triangles, new])
        self.assertEqual(self.view("normals"), [*self.normals, normal])
        self.assertEqual(self.surface.counts(), {"stone": 8, "cloth": 4})
        blocks = [block for block, *_ends in self.surface.between(0, 12)]
        self.assertEqual([block.stream(False) is None for block in blocks],
                         [False, True, False, True])


if __name__ == "__main__":
    unittest.main()
