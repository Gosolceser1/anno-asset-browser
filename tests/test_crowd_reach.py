"""Nobody gets further than crowd_reach says, however they move."""
import math
import os
import random
import sys
import types
import unittest
from array import array
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))
import columns
import crowd_reach
import first_picture
import framing
import mesh_viewer
import model_triangles
import pose_tables
import posed_extent
import rdm_skin
import shared_geometry
from rdm_animation import AnimationTrack, RdmAnimation

YAW, PITCH = 0.7, 0.4
NAMES = ("hip", "leg", "foot", "arm", "hand")
PARENTS = (-1, 0, 1, 0, 3)
LATE_PARENTS = (2, 0, -1, 1, 3)         # parents that come after their children
BUILDING = 8                            # half the size of the block they walk in


def _turn(chance):
    return tuple(chance.uniform(-1.0, 1.0) for _axis in range(4))


def _clip(names, seed):
    chance = random.Random(seed)
    return RdmAnimation(1.0, 30, [AnimationTrack(
        name, [0.0, 0.5, 1.0], [_turn(chance) for _key in range(3)],
        [tuple(chance.uniform(-0.4, 0.4) for _axis in range(3)) for _key in range(3)])
        for name in names])


def _looped(clip, live):
    """What a part of a rdm_skin.PackageAnimation plays: the clip and when."""
    return clip, {
        "length": clip.duration, "looped": True, "live_pose": live,
        "clips": [{"clip": clip, "start": 0.0, "end": 0.0, "scale": 1.0, "loops": 0}]}


def _faded(old, new, live):
    """*new* takes over from *old* after a second."""
    return old, {
        "length": 9.0, "live_pose": live, "starts": [0.0, 1.0], "blend": 0.5,
        "blend_floor": 1.0 / 1024.0,
        "clips": [{"clip": clip, "since": since, "sequence": number,
                   "timing": _looped(clip, live)[1]}
                  for number, (clip, since) in enumerate(((old, 0.0), (new, 1.0)))]}


LOOPED = _looped(_clip(NAMES, 1), True)


class Crowd:
    """A block with people of one kind around it, each on a skeleton of their own."""

    def __init__(self, places, played, parents=PARENTS, once=False, block=True):
        """*once*: each has a mesh of their own, else all share the first one's."""
        self.chance = random.Random(4)
        bind = [rdm_skin.trs_matrix([self.chance.uniform(-0.5, 0.5) for _axis in range(3)],
                                    _turn(self.chance)) for _joint in NAMES]
        rigs = []
        for x, y, z in places:
            rigs.append(rdm_skin.SkinRig(list(NAMES), list(parents), bind, bind))
            for root in set(rigs[-1]._roots):
                rigs[-1].root_prefix[root] = rdm_skin.trs_matrix([x, y, z], (0, 0.6, 0, 0.8))
        self.skin = rdm_skin.CompositeRig(rigs, [([], False)])
        self.block = self.skin.rigid_base
        self.skin.actor_slots = frozenset(range(self.block))
        self.animation = rdm_skin.PackageAnimation(dict.fromkeys(range(len(rigs)), played))
        self.surface, self.records = model_triangles.Surface(), shared_geometry.CornerSkins()
        self.model = types.SimpleNamespace(
            surface=self.surface, triangles=self.surface.view("triangles"),
            vertex_skin=self.records, shared_runs=[], skin=self.skin)
        if block:
            self._add(600, BUILDING, ((self.block, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)))
        start = len(self.surface)
        for person in range(len(places)):
            shift = person * len(NAMES)
            if once:
                self._add(90, 0.3, [self._record(shift) for _corner in range(90)])
                continue
            self.model.shared_runs.append(
                shared_geometry.Run(len(self.surface), 30, start, shift))
            if person:
                self.surface.repeat(start, shift)
                self.records.repeat(start * 3, 90, shift)
            else:
                self._add(90, 0.3, [self._record(0) for _corner in range(90)])

    def _add(self, corners, size, skin):
        """A primitive; *skin*: the record of all its corners, or a list of theirs."""
        points = [tuple(self.chance.uniform(-size, size) for _axis in range(3))
                  for _corner in range(corners)]
        whole = isinstance(skin, tuple)
        self.surface.add(
            model_triangles.Primitive(model_triangles.Vertices(columns.of_rows(points)),
                                      array("I", range(corners))),
            "m", skin if whole else dict(enumerate(skin)))
        self.records.extend([skin] * corners if whole else skin)

    def _record(self, shift):
        joints = [joint + shift for joint in self.chance.sample(range(len(NAMES)), 2)]
        share = self.chance.random()
        return (*joints, 0, 0), (share, 1.0 - share, 0.0, 0.0)

    def lists(self, moments):
        return [self.skin.sample(self.animation, moment) for moment in moments]

    def palettes(self, moments):
        tables = pose_tables.PoseTables(self.skin, self.animation)
        return [tables.palette(moment) for moment in moments]


def _ways():
    """``(name, live, what is played)``."""
    whole, part = _clip(NAMES, 1), _clip(("hip", "foot", "hand"), 2)
    for live in (True, False):
        yield "whole", live, _looped(whole, live)
        yield "part", live, _looped(part, live)
        yield "faded", live, _faded(part, whole, live)


class ReachTests(unittest.TestCase):
    MOMENTS = (0.0, 0.3, 0.75, 1.2, 1.4)

    def test_every_corner_stays_in_its_cube(self):
        for parents in (PARENTS, LATE_PARENTS):
            for name, live, played in _ways():
                with self.subTest(name, live=live, parents=parents):
                    self._check(Crowd([(1, 2, 3), (-4, 0, 1)], played, parents))

    def _check(self, crowd):
        reach = crowd_reach.of(crowd.palettes(self.MOMENTS))
        lists = crowd.lists(self.MOMENTS)
        first = crowd.model.shared_runs[0]
        boxes = shared_geometry.boxes(crowd.model, first)
        for run in crowd.model.shared_runs:
            cubes = reach.room(run.source, boxes, run.shift)
            self.assertEqual(len(cubes), len(lists))
            for (x, y, z, r), poses in zip(cubes, lists):
                points = posed_extent.moved_points(
                    crowd.model, [(run.start, run.start + run.count)], [poses])
                self.assertEqual(len(points), 90)
                furthest = max(math.dist(point, (x, y, z)) for point in points)
                self.assertLessEqual(furthest, r)
                self.assertLess(r, 12.0)

    def test_a_larger_person_gets_further(self):
        crowd = Crowd([(1, 2, 3)], LOOPED)
        root = crowd.skin.rigs[0].root_prefix
        small = crowd_reach.of(crowd.palettes((0.3,)))
        root[0] = rdm_skin.mat_mul(root[0], [2.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 1.0, 0,
                                             0, 0, 0, 1.0])
        large = crowd_reach.of(crowd.palettes((0.3,)))
        boxes = shared_geometry.boxes(crowd.model, crowd.model.shared_runs[0])
        self.assertAlmostEqual(large.room("one", boxes, 0)[0][3],
                               3.0 * small.room("one", boxes, 0)[0][3])
        self._check(crowd)

    def test_only_the_pose_tells(self):
        self.assertIsNone(crowd_reach.of([[rdm_skin.IDENTITY]]))    # not a package's
        self.assertIsNone(crowd_reach.of([]))
        crowd = Crowd([(1, 2, 3)], LOOPED)
        boxes = shared_geometry.boxes(crowd.model, crowd.model.shared_runs[0])
        reach = crowd_reach.of(crowd.palettes((0.3,)))
        self.assertIsNone(reach.room("block", [(crowd.block, *boxes[0][1:])], 0))
        for parts in ({}, {0: _looped(_clip(("nobody",), 1), True)}):
            crowd.animation = rdm_skin.PackageAnimation(parts)      # at rest
            reach = crowd_reach.of(crowd.palettes((0.3,)))
            self.assertIsNone(reach.room("one", boxes, 0))

    def test_a_hidden_person_is_a_point(self):
        crowd = Crowd([(9, 9, 9)], LOOPED)
        crowd.skin.rigs[0].root_prefix[0] = [0.0] * 16
        boxes = shared_geometry.boxes(crowd.model, crowd.model.shared_runs[0])
        self.assertEqual(crowd_reach.of(crowd.palettes((0.3,))).room("one", boxes, 0),
                         [(0.0, 0.0, 0.0, 0.0)])


class CameraTests(unittest.TestCase):
    """posed_extent leaves out only those who change nothing."""
    MOMENTS = (0.0, 0.25, 0.5, 0.75)

    def _seen(self, crowd, poses):
        found, outline = posed_extent.of(crowd.model, poses, YAW, PITCH)
        return (*found[0], *found[1], *found[2:], *outline.view(0.5, 0.4))

    def _same(self, crowd):
        palettes = crowd.palettes(self.MOMENTS)
        for ours, theirs in zip(self._seen(crowd, palettes),
                                self._seen(crowd, crowd.lists(self.MOMENTS)), strict=True):
            self.assertAlmostEqual(ours, theirs, places=9)
        return palettes

    def test_who_cannot_reach_the_edge_is_not_posed(self):
        for name, live, played in _ways():
            for once in (False, True):
                with self.subTest(name, live=live, once=once):
                    crowd = Crowd([(1, 0, 1), (-2, 1, 0)], played, once=once)
                    with mock.patch.object(pose_tables, "JointPose") as posed:
                        self._seen(crowd, crowd.palettes(self.MOMENTS))
                    posed.assert_not_called()
                    self._same(crowd)

    def test_the_picture_is_the_same_wherever_they_stand(self):
        chance = random.Random(7)
        for number in range(12):
            for name, live, played in _ways():
                places = [tuple(chance.uniform(-1.0, 1.0) * (BUILDING + 2) for _axis in range(3))
                          for _person in range(chance.choice((1, 4, 9)))]
                with self.subTest(number, name=name, live=live):
                    self._same(Crowd(places, played, once=number % 3 == 0))

    def test_only_who_may_reach_the_edge_is_posed(self):
        palettes = self._same(Crowd([(0, 0, 0), (BUILDING, 0, 0), (1, 1, 1)], LOOPED))
        done = {slot // len(NAMES) for palette in palettes for slot in palette._done
                if slot < 3 * len(NAMES)}
        self.assertEqual(done, {1})

    def test_people_without_a_building(self):
        for once in (False, True):
            self._same(Crowd([(0, 0, 0), (4, 0, 1)], LOOPED, once=once, block=False))


class HandedOverTests(unittest.TestCase):
    """The viewer poses with the tables that the loading thread made."""

    def _viewer(self, crowd, animation):
        viewer = object.__new__(mesh_viewer.MeshViewer)
        viewer.model, viewer.animation, viewer.animation_timing = crowd.model, animation, {}
        return viewer

    def test_the_tables_are_made_once(self):
        crowd = Crowd([(0, 0, 0), (BUILDING, 0, 0)], LOOPED)
        crowd.model.step_feedback_actors = lambda *_args: None
        crowd.model.effect_box = None
        parts = crowd.animation.parts
        # A building opened again has the same clips in a new PackageAnimation.
        for animation in (crowd.animation, rdm_skin.PackageAnimation(parts)):
            first_picture.prepare(crowd.model, animation)
            self.assertIsNotNone(crowd.model.known_extent)
            with mock.patch.object(pose_tables, "PoseTables", side_effect=AssertionError):
                tables = self._viewer(crowd, animation)._pose_tables()
            self.assertIs(tables.animation, animation)
        other = rdm_skin.PackageAnimation({0: parts[0]})
        self.assertIs(self._viewer(crowd, other)._pose_tables().animation, other)

    def test_a_clip_that_cannot_be_posed_leaves_the_building_at_rest(self):
        # The one at the edge is posed, and only inside posed_extent.
        crowd = Crowd([(0, 0, 0), (BUILDING, 0, 0)], LOOPED)
        crowd.model.step_feedback_actors = lambda *_args: None
        crowd.model.effect_box = None
        told = []
        with mock.patch.object(pose_tables, "JointPose", side_effect=ValueError):
            first_picture.prepare(crowd.model, crowd.animation,
                                  failed=lambda step, _exc: told.append(step))
            self.assertEqual(told, ["camera"])
            self.assertIsNone(crowd.model.known_extent)
            viewer = self._viewer(crowd, crowd.animation)
            viewer._gl, viewer._light_by_time, viewer.yaw, viewer.pitch = None, {}, YAW, PITCH
            viewer.game_lighting = viewer.unit_eye = None
            viewer.studio_world = types.SimpleNamespace(get=lambda: "")
            low, high, *_reach = viewer.whole_extent()
        self.assertGreater(min(high), BUILDING - 1)
        self.assertIsInstance(viewer.problem, ValueError)

    def test_a_card_that_refused_them_is_not_asked_again(self):
        crowd = Crowd([(0, 0, 0)], LOOPED)
        crowd.model.pose_tables_made = (
            crowd.skin, crowd.animation, pose_tables.PoseTables(crowd.skin, crowd.animation))
        viewer = self._viewer(crowd, crowd.animation)
        viewer._pose_tables_made = crowd.skin, crowd.animation, None    # _show_pose
        self.assertIsNone(viewer._pose_tables())


class WithinTests(unittest.TestCase):
    def test_what_is_within_changes_nothing(self):
        chance = random.Random(2)
        inside = 0
        for _try in range(400):
            points = [tuple(chance.gauss(0, 3) for _axis in range(3)) for _point in range(40)]
            seen = framing.extent(points, YAW, PITCH)
            cube = (*(chance.uniform(-7, 7) for _axis in range(3)), chance.uniform(0, 2))
            if framing.Within(seen, YAW, PITCH)([cube]):
                inside += 1
                x, y, z, r = cube
                corners = [(x + a, y + b, z + c) for a in (-r, r) for b in (-r, r) for c in (-r, r)]
                self.assertEqual(framing.extent(points + corners, YAW, PITCH), seen)
        self.assertGreater(inside, 40)

    def test_something_at_the_edge_is_not_within(self):
        points = [(x, y, z) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]
        within = framing.Within(framing.extent(points, YAW, PITCH), YAW, PITCH)
        self.assertTrue(within([(0.0, 0.0, 0.0, 0.5)]))
        self.assertTrue(within([]))
        self.assertFalse(within([(0.0, 0.0, 0.0, 0.5), (0.0, 0.0, 0.0, 1.0)]))
        self.assertFalse(within([(1.0, 0.0, 0.0, 0.0)]))


if __name__ == "__main__":
    unittest.main()
