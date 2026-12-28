"""Reading corners by ranges gives what reading them one by one gave."""
import os
import random
import sys
import types
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import gl_viewer
import plant_wind_1800
import posed_extent
import shared_geometry

IDENTITY = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]


class CornerRangeTests(unittest.TestCase):
    def test_corners_are_those_asked_for_one_by_one(self):
        skins = shared_geometry.CornerSkins()
        skins.extend([((k, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)) for k in range(12)])
        skins.repeat(3, 6, 40)
        skins.extend([((99, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))] * 3)
        skins.repeat(12, 6, 5)      # a copy of a copy
        for start in range(len(skins) + 1):
            for stop in range(start, len(skins) + 4):
                self.assertEqual(skins.corners(start, stop), skins[start:stop])
        self.assertEqual(shared_geometry.corner_skins([1, 2, 3], 1, 9), [2, 3])


def shared_model(seed):
    """Loose triangles, a primitive, two copies of it, and more loose ones."""
    rng = random.Random(seed)

    def point():
        return tuple(rng.uniform(-5, 5) for _ in range(3))

    def record():
        weight = rng.choice((1.0, 0.75, 0.5))
        return (rng.randrange(6), rng.randrange(6, 9), 0, 0), (weight, 1.0 - weight, 0.0, 0.0)

    model = types.SimpleNamespace(triangles=[], triangle_normals=[], shared_runs=[],
                                  vertex_skin=shared_geometry.CornerSkins(), skin=object())

    def add(count, material):
        for _ in range(count):
            model.triangles.append(((point(), point(), point()),
                                    ((0.0, 0.5), (1.0, 0.5), (0.0, 1.0)), material))
            model.triangle_normals.append((point(), point(), point()))
            model.vertex_skin.extend([record() for _ in range(3)])

    add(11, "plant")
    first = len(model.triangles)
    add(17, "person")
    model.shared_runs.append(shared_geometry.Run(first, 17, first, 0))
    for shift in (9, 18):
        model.shared_runs.append(shared_geometry.Run(len(model.triangles), 17, first, shift))
        model.triangles += model.triangles[first:first + 17]
        model.triangle_normals += model.triangle_normals[first:first + 17]
        model.vertex_skin.repeat(first * 3, 17 * 3, shift)
    add(13, "plant")
    return model


class RangeUserTests(unittest.TestCase):
    def test_vertex_buffer_in_small_steps(self):
        for instanced in ((), ("person",)):
            model = shared_model(1)
            want = {}
            for start, stop in shared_geometry.drawn_ranges(model, instanced):
                for index in range(start, stop):
                    points, uvs, material = model.triangles[index]
                    for corner in range(3):
                        joints, weights = model.vertex_skin[index * 3 + corner]
                        want.setdefault(material, array("f")).extend(
                            (*points[corner], *uvs[corner],
                             *model.triangle_normals[index][corner], *joints, *weights))
            for step in (1, 7, 20000):
                with mock.patch.object(gl_viewer, "_INTERLEAVE_STEP", step):
                    found = gl_viewer.interleave_vertices(model, instanced)
                    self.assertEqual({material: b"".join(pieces) for material, pieces in found.items()},
                                     {material: rows.tobytes() for material, rows in want.items()})

    def test_bone_boxes(self):
        model = shared_model(2)
        run = model.shared_runs[1]
        want = {}
        for index in range(run.source, run.source + run.count):
            for corner, point in enumerate(model.triangles[index][0]):
                for joint, weight in zip(*model.vertex_skin[index * 3 + corner]):
                    if weight > 0.0:
                        want.setdefault(joint, []).append(point)
        want = {joint: ([min(p[k] for p in points) for k in range(3)],
                        [max(p[k] for p in points) for k in range(3)])
                for joint, points in want.items()}
        self.assertEqual(shared_geometry._bone_boxes(model, run), want)

    def test_posed_points(self):
        model = shared_model(3)
        pose = [[*IDENTITY[:12], float(joint), 0.0, 0.0, 1.0] for joint in range(40)]
        want = set()
        for start, stop in shared_geometry.own_ranges(model):
            for index in range(start, stop):
                for corner, (x, y, z) in enumerate(model.triangles[index][0]):
                    joints, weights = model.vertex_skin[index * 3 + corner]
                    moved = sum(joint * weight for joint, weight in zip(joints, weights))
                    want.add((round(x + moved, 9), round(y, 9), round(z, 9)))
        got = posed_extent.moved_points(model, shared_geometry.own_ranges(model), [pose] * 4)
        self.assertEqual({tuple(round(value, 9) for value in point)
                          for point in got}, want)

    def test_plant_wind_after_a_repeated_primitive(self):
        model = shared_model(4)
        size = plant_wind_1800.FLOATS_PER_CORNER * 3
        model.plant_wind = {index: tuple(float(index) for _ in range(size))
                            for index, triangle in enumerate(model.triangles)
                            if triangle[2] == "plant"}
        blocks = [{"material": "plant", "count": 24 * 3}, {"material": "person", "count": 51 * 3}]
        data = plant_wind_1800.vertex_data(model, blocks)
        self.assertEqual(list(data[:24 * size:size]), [float(k) for k in sorted(model.plant_wind)])
        self.assertFalse(any(data[24 * size:]))


if __name__ == "__main__":
    unittest.main()
