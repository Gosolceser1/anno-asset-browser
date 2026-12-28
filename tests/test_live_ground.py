"""The ground moves under an open view: each part by its own share."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import feedback_actors  # noqa: E402
import feedback_spawn_117  # noqa: E402
import feedback_spawn_1800  # noqa: E402
import ground_control  # noqa: E402
import ground_limits_117  # noqa: E402
import live_ground  # noqa: E402

STAND = {"1800": feedback_spawn_1800._stand, "117": feedback_spawn_117.stand}
MODES = {"1800": feedback_spawn_1800, "117": feedback_spawn_117}


class StandingTests(unittest.TestCase):
    """Which people go along when the ground sinks, in each game."""

    def _stands(self, game, mode, y, ground, floor=None):
        dummy = feedback_actors.Dummy("d", (1.0, y, 2.0), 0.0, height_mode=mode)
        return STAND[game](dummy, floor, ground)

    def test_at_the_rim_a_person_stays_when_the_ground_sinks(self):
        for game in STAND:
            with self.subTest(game=game):
                mode = MODES[game]._ABOVE_GROUND
                level = self._stands(game, mode, 0.0, 0.0)
                self.assertFalse(level.on_ground)
                self.assertEqual(self._stands(game, mode, 0.0, -0.3).position[1],
                                 level.position[1])

    def test_a_person_on_a_floor_keeps_its_height(self):
        for game in STAND:
            with self.subTest(game=game):
                floor = SimpleNamespace(height=lambda x, z: 0.5)
                stood = self._stands(game, MODES[game]._ON_FLOOR, 0.0, 0.0, floor)
                self.assertEqual((stood.position[1], stood.on_ground), (0.5, False))

    def test_a_person_on_open_ground_goes_along(self):
        for game in STAND:
            with self.subTest(game=game):
                mode = MODES[game]._ON_FLOOR
                self.assertTrue(self._stands(game, mode, 0.0, 0.0).on_ground)
                self.assertEqual(self._stands(game, mode, 0.1, -0.3).position[1], 0.1 - 0.3)


class SharesTests(unittest.TestCase):
    def test_a_part_on_a_joint_goes_where_its_host_goes(self):
        shares = live_ground.Shares(of={1: (1.0, 1.0), 2: (0.0, 1.0)})
        shares.hang(2, [{"kind": "bone", "host": 1}])
        self.assertEqual(shares.of[2], (1.0, 1.0))
        self.assertEqual(shares.extras(2), {live_ground.EXTRA: [1.0, 1.0]})
        self.assertEqual(shares.extras(99), {})

    def test_effects_move_with_their_share_and_the_rest_stays(self):
        still = {"pos": [0.0, 1.0, 0.0]}
        moving = {"pos": [0.0, 1.0, 0.0], live_ground.EXTRA: 1.0}
        moved = live_ground.moved([still, moving], -0.5)
        self.assertIs(moved[0], still)
        self.assertEqual(moved[1]["pos"], [0.0, 0.5, 0.0])
        self.assertEqual(moving["pos"], [0.0, 1.0, 0.0])

    def test_the_corners_follow_the_order_of_the_draw(self):
        model = SimpleNamespace(triangles=[(None, None, 5), (None, None, 2)],
                                corner_grounds=[1.0, 1.0, 1.0, 0.25, 0.25, 0.25])
        pairs = live_ground.corner_buffer(model, [2, 5], [(0, 2)])
        self.assertEqual(list(pairs[1::2]), [0.25] * 3 + [1.0] * 3)
        self.assertEqual(set(pairs[0::2]), {0.0})


class NightNoteTests(unittest.TestCase):
    def test_only_effects_dark_by_day_are_counted(self):
        import mesh_viewer
        self.assertEqual(mesh_viewer.night_note([{"daySlice": 4}, {}]), "")
        self.assertIn("2 more fires and lamps", mesh_viewer.night_note(
            [{"daySlice": 2}, {"fileGates": [{"slice": 2}]}, {"daySlice": None}]))


class LimitTests(unittest.TestCase):
    ASSETS = ("<Asset><Values><Standard><GUID>7</GUID></Standard><Building>"
              "<SteepnessMaxHeightDiff>5</SteepnessMaxHeightDiff></Building></Values></Asset>"
              "<Asset><Values><Standard><GUID>8</GUID></Standard><Building>"
              "<SteepnessMaxHeightDiff>0</SteepnessMaxHeightDiff></Building></Values></Asset>")

    def test_a_117_building_has_its_own_or_its_parents_limit(self):
        own = ground_limits_117.limits(self.ASSETS)
        self.assertEqual(own, {7: 5.0})         # 0: the game does not test
        self.assertEqual(ground_limits_117.deepest([9], own, {9: 7}), 5.0)
        self.assertIsNone(ground_limits_117.deepest([7, 8], own, {}))
        self.assertIsNone(ground_limits_117.deepest([], own, {}))

    def test_the_slider_keeps_to_the_games_limits(self):
        def limits(**known):
            return ground_control.limits_of(SimpleNamespace(
                ground={"height": 0.0, "depth": 0.4, "limits": known}, corner_grounds=None))
        self.assertEqual(limits(rise=0.0), (-0.4, 0.0))
        self.assertEqual(limits(rise=0.0, fall=5.0), (-5.0, 0.0))
        self.assertEqual(limits(), (-0.4, 0.4))         # Anno 1800: not known


class SliderTests(unittest.TestCase):
    def depth(self, share, mode):
        """The depth of one part reaching 0.5 down, its share and its rule."""
        import package_glb
        merged = {"meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
                  "accessors": [{"min": [0, -0.5, 0], "max": [1, 1, 1]}],
                  "materials": [{"extras": {"annoRda": {"terrainAdapt": mode}}}]}
        part = SimpleNamespace(nodes=[{"mesh": 0}], mesh_base=0)
        shares = live_ground.Shares(own={1}, of={1: (share, 1.0)})
        identity = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
        key = package_glb.instance_key("a.rdm", "a.cfg", None, None)
        return package_glb._ground_record(
            merged, [("a.rdm", "a.cfg", identity, None, None)], {key: part}, shares)["depth"]

    def test_only_what_keeps_its_height_is_a_foundation(self):
        # 117 pasture_wool: hut, fences and grass all go with the ground.
        self.assertEqual(self.depth(0.0, ""), 0.5)
        self.assertEqual(self.depth(0.0, "object weighted"), 0.5)
        self.assertEqual(self.depth(0.0, "object"), 0.0)
        self.assertEqual(self.depth(1.0, ""), 0.0)

    def test_no_slider_where_everything_stands_on_the_ground(self):
        ground = {"height": 0.0, "depth": 0.4, "exact": True}

        def triangle(lowest, material):
            return ((0.0, lowest, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 1.0)), None, material

        def reach(shares, triangles=(triangle(-0.4, 0), triangle(0.0, 1))):
            return ground_control.reach_of(SimpleNamespace(
                ground=ground, corner_grounds=shares, triangles=triangles))
        self.assertEqual(reach([1.0] * 6), 0.0)
        self.assertEqual(reach([0.0] * 6), 0.4)
        self.assertEqual(reach([1.0, 0.0, 0.0] + [1.0] * 3), 0.4)   # stretched foundation
        self.assertEqual(reach([1.0] * 3 + [0.0] * 3), 0.0)         # only a sheep stays
        self.assertEqual(reach(None), 0.4)


if __name__ == "__main__":
    unittest.main()
