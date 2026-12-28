"""rust/crowd finds the same groups of triangles as Python does (joined_triangles)."""
import os
import random
import sys
import unittest
from array import array
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import joined_triangles  # noqa: E402
import model_parts  # noqa: E402
import model_triangles  # noqa: E402
import rust_library  # noqa: E402
import shared_geometry  # noqa: E402
import small_things  # noqa: E402
import standing_on  # noqa: E402

LIBRARY = rust_library.load("crowd", joined_triangles.VERSION)
BONES = [[1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 3 * number, number, 0, 1] for number in range(4)]


def mesh(rng, vertices, triangles, code="I"):
    """Triangles on corners of a coarse grid, so that many share a place."""
    place = [array("f", (rng.choice((-0.0, 0.0, 0.1, 0.7, 5.0, 9.3)) for _number in
                         range(vertices))) for _axis in range(3)]
    return model_triangles.Primitive(model_triangles.Vertices(place), array(
        code, (rng.randrange(vertices) for _corner in range(3 * triangles))))


def model(seed, skinned=0):
    """Some meshes, one of them twice; *skinned*: how many records move their corners."""
    rng = random.Random(seed)
    surface, skins = model_triangles.Surface(), shared_geometry.CornerSkins()
    records = [((rng.randrange(3), 3), (0.25, 0.75)) for _record in range(skinned)]
    for number, code in enumerate("IHI"):
        surface.add(mesh(rng, 40, 12, code), number)
    surface.repeat(0, 0)
    skins.extend(rng.choice(records) for _corner in range(3 * len(surface)) if records)
    return SimpleNamespace(surface=surface, triangles=surface.view("triangles"),
                           vertex_skin=skins)


@unittest.skipIf(LIBRARY is None, "rust/crowd is not built")
class SameAsPythonTests(unittest.TestCase):
    RUNS = [(0, 9, "a"), (20, 25, "b")]     # parts of meshes, and over their ends

    def same(self, own, bones=None):
        with mock.patch.object(model_parts, "_joined_here",
                               side_effect=AssertionError("the library was not used")):
            found = model_parts._connected(own, self.RUNS, bones)
        with mock.patch.object(joined_triangles.rust_library, "load", return_value=None):
            wanted = model_parts._connected(own, self.RUNS, bones)
        self.assertEqual(found, wanted)
        return found

    def test_what_stands_still(self):
        groups = {len(self.same(model(seed))) for seed in range(40)}
        self.assertGreater(max(groups), 1)

    def test_a_triangle_that_was_replaced(self):
        own = model(1)
        own.triangles[3] = (((0, 0, 0), (5, 0, 0), (0, 0.5, 0)), None, 0)
        self.same(own)

    def test_what_one_joint_moves(self):
        for seed in range(20):
            self.same(model(seed, 1), BONES)

    def test_what_several_joints_move(self):
        for seed in range(40):
            self.same(model(seed, 5), BONES)


@unittest.skipIf(LIBRARY is None, "rust/crowd is not built")
class SameBoxesTests(unittest.TestCase):
    def test_of_what_moves_together(self):
        for seed in range(30):
            for skinned in (0, 1, 5):
                own, bones = model(seed, skinned), BONES if skinned else None
                run = 3 * seed % 20, 25, None
                with mock.patch.object(model_parts, "_record_boxes",
                                       side_effect=AssertionError("done in Python")):
                    found = model_parts._Posed(own, bones).box(run)
                with mock.patch.object(joined_triangles.rust_library, "load", return_value=None):
                    wanted = model_parts._Posed(own, bones).box(run)
                self.assertEqual(found, wanted)
                self.assertIsNotNone(found)

    def test_corners_without_a_record_are_left_out(self):
        own = model(3, 5)
        records = own.vertex_skin.corners(0, 20)
        found = joined_triangles.boxes(own, 0, 12, records)
        points = [point for triangle in own.triangles[0:12] for point in triangle[0]]
        self.assertEqual({record: model_parts.Box(*ends) for record, ends in found.items()},
                         model_parts._record_boxes(records, points))


@unittest.skipIf(LIBRARY is None, "rust/crowd is not built")
class SameThingsTests(unittest.TestCase):
    def test_what_is_woven_together(self):
        most = 0
        for seed in range(60):
            rng = random.Random(seed)
            boxes = []
            for _box in range(80):
                low = [rng.choice((0.0, 0.5, 1.0, rng.uniform(0, 3))) for _axis in range(3)]
                boxes.append(model_parts.Box(tuple(low), tuple(
                    value + rng.choice((0.0, 0.5, 1.0, rng.random())) for value in low)))
            boxes.sort(key=lambda box: box.low[0])
            found = list(small_things._groups_compiled(boxes))
            wanted = small_things._groups(boxes)
            firsts = [groups.index(group) for groups in (found, wanted) for group in groups]
            self.assertEqual(firsts[:80], firsts[80:])      # the same are one
            most = max(most, 80 - len(set(found)))
        self.assertGreater(most, 5)

    def test_what_people_stand_on(self):
        hits = 0
        for seed in range(40):
            own, rng = model(seed), random.Random(seed)
            places = [tuple(rng.choice((0.0, 0.1, 5.0, rng.uniform(-1, 10))) for _axis in range(3))
                      for _place in range(50)]
            runs = [(0, 20, "a"), (25, 20, "b")]
            found = standing_on._compiled(own, runs, places)
            self.assertEqual(found, standing_on.below(own.triangles, runs, places))
            hits += sum(hit is not None for hit in found)
        self.assertGreater(hits, 100)
        self.assertEqual(standing_on._compiled(own, runs, []), [])


class LeftToPythonTests(unittest.TestCase):
    RUNS = [(0, 48, None)]

    def test_a_triangle_with_more_digits_than_a_mesh_has(self):
        own = model(1)
        own.triangles[3] = (((0.1, 0, 0), (1, 0, 0), (0, 1, 0)), None, 0)
        self.assertIsNone(joined_triangles.of(own, self.RUNS))
        self.assertTrue(model_parts._connected(own, self.RUNS, None))

    def test_without_the_library(self):
        with mock.patch.object(joined_triangles.rust_library, "load", return_value=None):
            self.assertIsNone(joined_triangles.of(model(1), self.RUNS))

    def test_a_place_that_is_no_number(self):
        own = model(1)
        next(own.surface.between(0, 1))[0].primitive.vertices.place[0][:] = array(
            "f", [float("nan")] * 40)
        self.assertIsNone(joined_triangles.of(own, self.RUNS))


if __name__ == "__main__":
    unittest.main()
