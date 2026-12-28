"""The simpler meshes of an audience: which one, and how it is drawn."""
import math
import random
import sys
import types
import unittest
from array import array
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import crowd_levels_117 as levels  # noqa: E402
import gl_bundles  # noqa: E402
import gl_place_levels  # noqa: E402
import gl_viewer  # noqa: E402
import rdm_mesh  # noqa: E402
import rdm_skin  # noqa: E402

RULES = levels.Rules((0.25, 0.05, 0.01, 0.005, 0.0), (0.0, 5.0, 10.0, 15.0, 20.0), 2.0)
ALL = {1: {}, 2: {}, 3: {}, 4: {}}
IDENTITY = (1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0)


def choose(area, distance, there=ALL):
    return levels.choose(RULES, RULES.areas, area, distance, there)


class RuleTests(unittest.TestCase):
    """The selector 0x1424b4f70."""

    def test_a_small_person_far_away_gets_the_simplest_mesh(self):
        self.assertEqual(choose(0.001, 100.0), 4)
        self.assertEqual(choose(1.0, 100.0), 0)

    def test_the_bias_makes_a_person_count_as_larger(self):
        self.assertEqual(choose(0.13, 100.0), 0)        # 0.26 is above 0.25
        self.assertEqual(choose(0.12, 100.0), 1)

    def test_near_people_keep_a_finer_mesh_however_small(self):
        self.assertEqual([choose(0.001, away) for away in (9.0, 11.0, 21.0, 31.0)], [1, 2, 3, 4])

    def test_a_missing_mesh_gives_way_to_the_next_simpler_one(self):
        self.assertEqual(choose(0.12, 100.0, {2: {}, 3: {}}), 2)
        self.assertEqual(choose(0.001, 100.0, {1: {}, 3: {}}), 3)

    def test_the_picture_area_of_a_ball(self):
        proj = gl_viewer._perspective(math.radians(60.0), 1.0, 0.1, 100.0)
        # In the middle its outline is a circle of the slope r / sqrt(d^2 - r^2).
        side = 2 * proj[5] * 1.0 / math.sqrt(10.0 ** 2 - 1.0)
        self.assertAlmostEqual(levels.picture_area((0, 0, -10.0), 1.0, proj), side * side)
        self.assertEqual(levels.picture_area((0, 0, -0.5), 1.0, proj), math.inf)

    def test_the_settings_file_gives_the_numbers_of_the_best_quality(self):
        text = "<S><ViewDistance>" + "".join(
            f"<{name}>" + "".join(f"<LOD{k}>{k}</LOD{k}>" for k in range(5)) + f"</{name}>"
            for name in ("LODAreas", "LODMinDistances")) + (
            "<QualityLevel0><LODBias>0.5</LODBias></QualityLevel0>"
            "<QualityLevel1><LODBias>3</LODBias></QualityLevel1></ViewDistance></S>")
        with mock.patch.object(levels.shader_sources, "source_text", return_value=text):
            self.assertEqual(levels.rules().bias, 3.0)
        with mock.patch.object(levels.shader_sources, "source_text", return_value=None):
            self.assertIsNone(levels.rules())


class MeshTests(unittest.TestCase):
    def rdm(self, names):
        mesh = rdm_mesh.RdmMesh(
            "m", array("f", range(9)), normals=array("f", [0, 1, 0] * 3), uvs=array("f", [0.5] * 6),
            joints=bytes([0, 1, 0, 0] * 3), weights=bytes([51, 204, 0, 0] * 3),
            indices=array("I", [0, 1, 2]), groups=[(4, 0, 3)])
        return rdm_mesh.Rdm([mesh], ["x"], rdm_mesh.Skeleton(names=list(names)), True)

    def test_bones_are_found_by_their_names(self):
        found = levels.corners(self.rdm(("hip", "root")), ["root", "hip"])
        self.assertEqual(list(found), [4])
        self.assertEqual(list(found[4][8:12]), [1.0, 0.0, 0.0, 0.0])
        self.assertAlmostEqual(found[4][13], 0.8)

    def test_a_mesh_with_other_bones_is_not_used(self):
        self.assertIsNone(levels.corners(self.rdm(("hip", "tail")), ["root", "hip"]))


def chooser(level):
    """One that asks *level(world)* alone."""
    def rows(names):
        worlds = [None] * len(names)
        return types.SimpleNamespace(
            place=worlds.__setitem__,
            levels=lambda _view, _proj, _distance: [
                0 if world is None else level(world) for world in worlds])
    return types.SimpleNamespace(rows=rows)


class ManyTests(unittest.TestCase):
    """The compiled library takes the same mesh for each as Chooser.level."""

    def setUp(self):
        dice = random.Random(3)
        figures = {str(k): levels.Figure(
            {level: {} for level in dice.sample(range(1, 5), dice.randint(1, 4))},
            [dice.uniform(0.2, 1.0) for _ in range(3)], RULES.areas) for k in range(6)}
        self.chooser = levels.Chooser(RULES, figures)
        self.names = [dice.choice(list(figures)) for _ in range(300)]
        self.worlds = [rdm_skin.trs_matrix([dice.uniform(-60.0, 60.0) for _ in range(3)],
                                           [dice.uniform(-1.0, 1.0) for _ in range(4)],
                                           [dice.uniform(0.5, 2.0)] * 3) for _ in self.names]
        self.view = rdm_skin.trs_matrix([0.0, -3.0, -30.0], [0.1, 0.3, 0.0, 0.9])
        self.proj = gl_viewer._perspective(math.radians(40.0), 1.6, 0.1, 500.0)

    def same(self, distance):
        rows = self.chooser.rows(self.names)
        for number, world in enumerate(self.worlds):
            rows.place(number, world)
        wanted = [self.chooser.level(name, world, self.view, self.proj, distance)
                  for name, world in zip(self.names, self.worlds)]
        self.assertGreater(len(set(wanted)), 2)
        self.assertEqual(rows.levels(self.view, self.proj, distance), wanted)

    def test_with_perspective(self):
        self.same(None)

    def test_without_perspective(self):
        self.proj = [value * 0.08 for value in IDENTITY]
        self.same(35.0)

    def test_without_the_library(self):
        with mock.patch.object(levels.figure_steps, "library_calls", lambda: None):
            self.same(None)


class DrawingTests(unittest.TestCase):
    def drawn(self):
        """Two kinds of places with the figure "man", and somebody else at one of them."""
        self.near, self.far = (types.SimpleNamespace(world=world) for world in (True, False))
        drawn = gl_place_levels.PlaceLevels(mock.Mock())
        drawn._parts = {3: ("man", {1: (0, 3), 4: (3, 3)})}
        drawn._chooser = chooser(lambda world: 0 if world else 4)
        self.block = {"material": 3, "first_shift": 2, "copies": 4,
                      "placed": [(self.far, 1), (self.near, 2), (self.far, 1)]}
        self.other = {"material": 8, "first_shift": 0, "copies": 1, "placed": [(self.near, 1)]}
        self.sent = []
        drawn._fill = lambda _buffer, data: self.sent.append(list(data))
        drawn.take_copies([self.other, self.block, {"material": 9}],
                          array("f", range(10)), 2)
        return drawn

    def test_every_level_is_drawn_once_with_all_its_stands(self):
        drawn = self.drawn()
        self.assertIsNone(drawn.runs(self.block))       # no camera yet: all as they are
        self.assertTrue(drawn.look(IDENTITY, IDENTITY))
        self.assertEqual(drawn.runs(self.block), [(0, 2, 2), (1, 6, 0), (4, 6, 2)])
        self.assertEqual(self.sent, [[0, 1, 4, 5, 6, 7, 2, 3, 8, 9]])

    def test_a_block_without_simpler_meshes_is_drawn_from_the_same_buffer(self):
        drawn = self.drawn()
        drawn.look(IDENTITY, IDENTITY)
        self.assertEqual(drawn.runs(self.other), [(0, 0, 1)])

    def test_only_another_level_counts_as_a_change(self):
        drawn = self.drawn()
        drawn.look(IDENTITY, IDENTITY)
        stands, version = drawn.stands, drawn.version
        self.assertFalse(drawn.look(IDENTITY, IDENTITY))
        self.assertFalse(drawn.look(IDENTITY, (2.0,) * 16))
        self.assertEqual(drawn.version, version)
        drawn._people[0][1].levels = lambda *_camera: [1, 1]
        self.assertTrue(drawn.look(IDENTITY, IDENTITY))
        self.assertEqual(drawn.runs(self.block), [(0, 2, 0), (1, 2, 4), (4, 10, 0)])
        self.assertIs(drawn.stands, stands)             # the draw lists stay
        self.assertGreater(drawn.version, version)

    def walking(self):
        """Three people of one kind; the skeletons have 10 bones each."""
        drawn = gl_place_levels.PlaceLevels(mock.Mock())
        drawn._parts = {3: ("man", {4: (0, 3)})}
        drawn._sources, drawn._offsets = {3: 10}, (0, 10, 20, 30)
        drawn._chooser = chooser(lambda world: int(world[0]))
        drawn._fill = mock.Mock()
        drawn.take_copies([{"material": 3, "first_shift": 0, "copies": 3}],
                          array("f", (0, 0.5, 10, 0.5, 20, 0.5)), 2)
        return drawn

    def test_who_walks_has_a_mesh_of_his_own(self):
        drawn, block = self.walking(), {"material": 3, "first_shift": 0}
        stands = {1: [4.0], 2: None, 3: [4.0]}
        self.assertTrue(drawn.look(IDENTITY, IDENTITY, stand=stands.get))
        self.assertEqual(drawn.runs(block), [(0, 0, 1), (4, 2, 2)])
        self.assertEqual(list(drawn._fill.call_args.args[1]), [10, 0.5, 0, 0.5, 20, 0.5])
        stands[2] = [4.0]                               # the camera stands still, he does not
        self.assertTrue(drawn.look(IDENTITY, IDENTITY, stand=stands.get))
        self.assertEqual(drawn.runs(block), [(0, 0, 0), (4, 0, 3)])
        stands[2] = [0.0]                               # hidden: whatever he has
        self.assertFalse(drawn.look(IDENTITY, IDENTITY, stand=stands.get))

    def test_while_it_plays_some_are_looked_at_in_each_picture(self):
        drawn, asked = self.walking(), []
        for _picture in range(3):
            drawn.look(IDENTITY, IDENTITY, stand=asked.append, everybody=False)
        self.assertEqual(asked, [1, 2, 3])

    def test_the_draw_commands_follow(self):
        drawn, gl = self.walking(), mock.Mock()
        drawn.look(IDENTITY, IDENTITY)
        following = gl_bundles.Following(gl, times=2)
        following.add(gl_bundles.Draw("main", (7, 2), 0, 3, (30, 9), (0, 0)))
        following.add(gl_bundles.Draw("levels", (7, 2), 6, 0, (0, 3), (0, 4)))
        following.add(gl_bundles.Draw("main", None, 0, 1, (90, 6)))
        self.assertEqual(list(following.commands),
                         [9, 6, 30, 0, 0, 3, 0, 0, 0, 3, 6, 2, 90, 0, 0])
        drawn.look(IDENTITY, IDENTITY, stand={1: [4.0]}.get)
        following.follow(drawn, 5)
        following.follow(drawn, 5)
        self.assertEqual(list(following.commands),
                         [9, 4, 30, 0, 0, 3, 2, 0, 0, 2, 6, 2, 90, 0, 0])
        gl.glBufferSubData.assert_called_once()

    def test_people_who_walk_are_found_by_their_skeletons(self):
        model = types.SimpleNamespace(
            skin=types.SimpleNamespace(offsets=[0, 10, 20]), _feedback_parts=[(1, None), (2, 0)],
            mesh_sources={5: (10, False), 6: (0, False), 7: (20, True)}, place_sources={},
            material_info={7: {"uv_matrix": (1, 0)}})
        self.assertEqual(gl_place_levels.sources(model), {5: (10, False)})

    def test_the_bones_of_the_placed_figure_are_used(self):
        corner = array("f", [0.0] * 8 + [2.0, 0, 0, 0] + [1.0, 0, 0, 0])
        figure = levels.Figure({2: {7: corner * 3}}, (1, 1, 1), RULES.areas)
        model = types.SimpleNamespace(
            place_levels=levels.Chooser(RULES, {"a/man_lod0.rdm": figure}),
            place_sources={5: (30, False), 6: (0, False)}, mesh_sources={},
            material_info={5: {"model_path": "a/Man_lod0.rdm", "rdm_material_index": 7},
                           6: {"model_path": "other.rdm", "rdm_material_index": 0}})
        data, found = gl_place_levels.vertices(model)
        self.assertEqual(found, {5: ("a/man_lod0.rdm", {2: (0, 3)})})
        self.assertEqual(data[8], 32.0)


if __name__ == "__main__":
    unittest.main()
