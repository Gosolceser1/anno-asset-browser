"""The camera's room for a moving model: the shortcuts change no number."""
import os
import random
import sys
import types
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import columns
import framing
import model_triangles
import posed_extent
import shared_geometry

YAW, PITCH = 0.7, 0.4
STILL = ((0, 0, 0, 0), (1.0, 0.0, 0.0, 0.0))


def single(value):
    """*value* as a shipped file could have it."""
    return array("f", [value])[0]


def _at(x, y, z):
    return [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, x, y, z, 1.0]


def crowd_model(places, building=True):
    """A building on joint 0 and one person, repeated, on a joint each."""
    chance = random.Random(3)
    skins = shared_geometry.CornerSkins()
    model = types.SimpleNamespace(triangles=[], vertex_skin=skins, shared_runs=[],
                                  skin=types.SimpleNamespace(
                                      actor_slots=frozenset(range(1, len(places) + 1))))

    def add(count, size, record):
        for _ in range(count):
            model.triangles.append((tuple(tuple(
                single(chance.uniform(-size, size)) for _axis in range(3)) for _corner in range(3)),
                None, "m"))
        skins.extend([record] * (count * 3))
    if building:
        add(600, 10.0, STILL)
    start = len(model.triangles)
    add(8, 0.5, ((1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)))
    model.shared_runs.append(shared_geometry.Run(start, 8, start, 0))
    for shift in range(1, len(places)):
        model.shared_runs.append(shared_geometry.Run(len(model.triangles), 8, start, shift))
        model.triangles.extend(model.triangles[start:start + 8])
        skins.repeat(start * 3, 24, shift)
    poses = [[_at(0, 0, 0), *(_at(x + step, y, z) for x, y, z in places)] for step in (0.0, 0.3)]
    return model, poses


def in_full(model, poses):
    """The same without a shortcut: every point, posed and measured."""
    walking = []
    posed = posed_extent.moved_points(model, shared_geometry.own_ranges(model), poses, walking)
    posed += shared_geometry.copies_bounds(model, poses, model.skin.actor_slots, walking)
    return (framing.extent(posed + walking, YAW, PITCH),
            framing.Outline(posed or walking, YAW, PITCH))


class PosedExtentTests(unittest.TestCase):
    def _same(self, model, poses):
        found, outline = posed_extent.of(model, poses, YAW, PITCH)
        want, want_outline = in_full(model, poses)
        self.assertEqual(found, want)
        self.assertEqual(outline.middle, want_outline.middle)
        self.assertEqual(outline.view(0.5, 0.4), want_outline.view(0.5, 0.4))

    def test_who_stays_inside_is_not_posed(self):
        model, poses = crowd_model([(0, 0, 0), (2, 0, 1), (-3, 1, 0)])
        self._same(model, poses)
        with mock.patch.object(posed_extent, "moved_points",
                               wraps=posed_extent.moved_points) as moved:
            posed_extent.of(model, poses, YAW, PITCH)
        self.assertEqual(moved.call_count, 1)

    def test_who_sticks_out_counts(self):
        model, poses = crowd_model([(14, 0, 0), (2, 0, 1), (-3, 1, 0)])
        self._same(model, poses)
        found, _outline = posed_extent.of(model, poses, YAW, PITCH)
        self.assertGreater(found[1][0], 13.0)

    def test_at_the_very_edge(self):
        for step in range(30):
            model, poses = crowd_model([(8.5 + step * 0.05, 0, 0), (0, 9.4, 0)])
            self._same(model, poses)

    def test_people_alone(self):
        self._same(*crowd_model([(0, 0, 0), (4, 0, 1)], building=False))

    def test_a_building_of_primitives(self):
        """What stands still is asked for its outer points once, whoever joins it."""
        model, poses = crowd_model([(14, 0, 0), (2, 0, 1)])
        want = posed_extent.of(model, poses, YAW, PITCH)
        points = [corner for triangle in model.triangles[:600] for corner in triangle[0]]
        still = model_triangles.Primitive(
            model_triangles.Vertices(columns.of_rows(points)), array("I", range(1800)))
        model.surface = model_triangles.Surface()
        model.surface.add(still, "m", STILL)
        for record in model.triangles[600:]:
            model.surface.append("triangles", record)
            model.surface.append("normals", None)
        model.triangles = model.surface.view("triangles")
        with mock.patch.object(posed_extent, "_moved", wraps=posed_extent._moved) as moved:
            found, outline = posed_extent.of(model, poses, YAW, PITCH)
        self.assertEqual(found, want[0])
        self.assertEqual((outline.middle, outline.edges), (want[1].middle, want[1].edges))
        self.assertLess(max(len(call.args[0]) for call in moved.mock_calls), 100)
        self.assertIs(still.outer(YAW, PITCH), still.outer(YAW, PITCH))

    def test_ranges_around_those_left_out(self):
        self.assertEqual(list(posed_extent._without([(0, 10), (20, 30)], {0: 3, 5: 6, 25: 30})),
                         [(3, 5), (6, 10), (20, 25)])


class RimTests(unittest.TestCase):
    def test_it_gives_the_extent_of_all(self):
        chance = random.Random(5)
        for _ in range(30):
            points = [tuple(chance.choice((-1.0, 1.0, chance.gauss(0, 1))) for _axis in range(3))
                      for _point in range(chance.choice((3, 40, 3000)))]
            others = [tuple(chance.gauss(0, 1.5) for _axis in range(3)) for _point in range(20)]
            outline = framing.Outline(points, YAW, PITCH)
            self.assertEqual(framing.extent(outline.rim, YAW, PITCH),
                             framing.extent(points, YAW, PITCH))
            self.assertEqual(framing.extent(outline.rim + others, YAW, PITCH),
                             framing.extent(points + others, YAW, PITCH))

    def test_the_outer_points_give_the_outline_of_all(self):
        chance = random.Random(8)
        for _ in range(20):
            groups = [[tuple(chance.gauss(middle, 1) for middle in (group, 0, -group))
                       for _point in range(chance.choice((3, 40, 3000)))] for group in range(3)]
            whole = framing.Outline([point for group in groups for point in group], YAW, PITCH)
            few = framing.Outline([point for group in groups for point
                                   in framing.Outline(group, YAW, PITCH).outer], YAW, PITCH)
            self.assertEqual((few.middle, few.edges), (whole.middle, whole.edges))
            self.assertEqual(framing.extent(few.rim, YAW, PITCH),
                             framing.extent(whole.rim, YAW, PITCH))

    def test_columns_give_the_outline_of_the_points(self):
        chance = random.Random(9)
        for count in (5, 2000, 20000):
            for flat in (False, True):
                points = [(single(chance.gauss(3, 8)), 0.0 if flat else single(chance.gauss(0, 2)),
                           single(chance.gauss(-5, 6))) for _point in range(count)]
                whole = framing.Outline(points, YAW, PITCH)
                outer = framing.outer(columns.of_rows(points), YAW, PITCH)
                few = framing.Outline(outer, YAW, PITCH)
                if not flat:        # on level ground whatever is further is higher up
                    self.assertLess(len(outer), max(count / 20, 6))
                self.assertEqual((few.middle, few.edges), (whole.middle, whole.edges))
                self.assertEqual(framing.extent(few.rim, YAW, PITCH),
                                 framing.extent(points, YAW, PITCH))

    def test_a_model_at_rest(self):
        model, _poses = crowd_model([(0, 0, 0), (2, 0, 1)])
        corners = [corner for triangle in model.triangles for corner in triangle[0]]
        self.assertEqual(posed_extent.at_rest(model, YAW, PITCH), corners)
        building = model_triangles.Primitive(
            model_triangles.Vertices(columns.of_rows(corners[:1800])), array("I", range(1800)))
        model.surface = model_triangles.Surface()
        model.surface.add(building, "m", STILL)
        for record in model.triangles[600:]:
            model.surface.append("triangles", record)
            model.surface.append("normals", None)
        model.triangles = model.surface.view("triangles")
        few = framing.Outline(posed_extent.at_rest(model, YAW, PITCH), YAW, PITCH)
        whole = framing.Outline(corners, YAW, PITCH)
        self.assertEqual((few.middle, few.edges), (whole.middle, whole.edges))

    def test_leaving_out_covered_points_keeps_the_edges(self):
        chance = random.Random(6)
        points = [tuple(chance.gauss(0, 1) for _axis in range(3)) for _point in range(5000)]
        outline = framing.Outline(points, YAW, PITCH)
        with mock.patch.object(framing, "_outermost", lambda *columns: list(zip(*columns))):
            self.assertEqual(framing.Outline(points, YAW, PITCH).edges, outline.edges)


if __name__ == "__main__":
    unittest.main()
