import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import package_glb  # noqa: E402
import scene_layout  # noqa: E402


class SceneLayoutTest(unittest.TestCase):
    """Scene assets stand edge to edge by their IFO footprints."""

    def test_extent_uses_every_outline(self):
        # 1800 coastal_01 (mirrored): BuildBlocker -9..2, its pier inside the
        # WaterBlocker -9..-2.
        markers = {"outlines": [
            {"kind": "BuildBlocker", "points": [(-9.0, -2.5), (2.0, 2.5)]},
            {"kind": "WaterBlocker", "points": [(-9.0, -2.5), (-2.0, 2.5)]}]}
        self.assertEqual(scene_layout.footprint_extent(markers), (-9.0, 2.0))
        self.assertEqual(scene_layout.footprint_extent(None),
                         (-scene_layout.DEFAULT_WIDTH / 2, scene_layout.DEFAULT_WIDTH / 2))

    def test_row_is_edge_to_edge_with_a_gap(self):
        entries = scene_layout.row_layout(["a.cfg", "b.cfg"], [(-9.0, 2.0), (-7.0, 3.0)])
        first_right = entries[0].x + 2.0
        second_left = entries[1].x - 7.0
        self.assertAlmostEqual(second_left - first_right, scene_layout.GAP)
        # Centred: the row's two outer edges are symmetric about x = 0.
        self.assertAlmostEqual(entries[0].x - 9.0, -(entries[1].x + 3.0))

    def test_cfg_text_places_files_the_package_builder_reads(self):
        text = scene_layout.scene_cfg_text([scene_layout.SceneEntry("data/x/a.cfg", 4.5, -1.0, 90.0)])
        self.assertIn("<FileName>data/x/a.cfg</FileName>", text)
        block = text[text.index("<Config><ConfigType>FILE"):]
        matrix = package_glb.orient_matrix(block)
        self.assertAlmostEqual(matrix[12], 4.5)
        self.assertAlmostEqual(matrix[14], -1.0)
        self.assertAlmostEqual(matrix[0], 0.0, places=5)  # turned 90 degrees


class SceneArrangeTest(unittest.TestCase):
    """Step 2: moving, turning, snapping and grouping scene assets."""

    def test_mirrored_cfg_flips_x_and_turn(self):
        # Viewer space is X-mirrored for both games: the CFG gets -x and -yaw,
        # so the asset shows where the panel says (checked by render: 1800
        # coastal_01 at x=20 reaches x 22.3 in the viewer, footprint 11..22).
        entry = scene_layout.SceneEntry("a.cfg", 20.0, 5.0, 90.0)
        block = scene_layout.scene_cfg_text([entry], mirrored=True)
        block = block[block.index("<Config><ConfigType>FILE"):]
        matrix = package_glb.orient_matrix(block)
        self.assertAlmostEqual(matrix[12], -20.0)
        self.assertAlmostEqual(matrix[14], 5.0)
        plain = scene_layout.scene_cfg_text([entry])
        self.assertIn("<Rotation.y>0.707107</Rotation.y>", plain)
        self.assertIn("<Rotation.y>-0.707107</Rotation.y>", block)

    def test_turned_footprint(self):
        markers = {"outlines": [{"points": [(-9.0, -2.5), (2.0, 2.5)]}]}
        low, high = scene_layout.footprint_extent(markers, 180)
        self.assertAlmostEqual(low, -2.0)
        self.assertAlmostEqual(high, 9.0)
        low, high = scene_layout.footprint_extent(markers, 90)
        self.assertAlmostEqual(low, -2.5)
        self.assertAlmostEqual(high, 2.5)

    def test_append_keeps_earlier_places(self):
        first = scene_layout.append_entry([], [], "a.cfg", (-9.0, 2.0))
        self.assertAlmostEqual(first[0].x, 3.5)   # footprint centred: -5.5..5.5
        moved = [scene_layout.SceneEntry("a.cfg", 30.0, 4.0, 0.0)]
        both = scene_layout.append_entry(moved, [(-9.0, 2.0)], "b.cfg", (-5.0, 5.0))
        self.assertEqual(both[0], moved[0])
        self.assertAlmostEqual(both[1].x - 5.0, 32.0 + scene_layout.GAP)

    def test_snap_rounds_to_tiles_and_quarter_turns(self):
        entry = scene_layout.snapped(scene_layout.SceneEntry("a.cfg", 3.4, -1.6, 100.0))
        self.assertEqual((entry.x, entry.z, entry.yaw_degrees), (3.0, -2.0, 90.0))
        self.assertEqual(scene_layout.snapped(
            scene_layout.SceneEntry("a.cfg", 0, 0, 350.0)).yaw_degrees, 0.0)

    def test_line_up_keeps_turns(self):
        entries = [scene_layout.SceneEntry("a.cfg", 50.0, 9.0, 90.0),
                   scene_layout.SceneEntry("b.cfg", -3.0, 1.0, 0.0)]
        lined = scene_layout.lined_up(entries, [(-2.5, 2.5), (-5.0, 5.0)])
        self.assertEqual([e.yaw_degrees for e in lined], [90.0, 0.0])
        self.assertEqual([e.z for e in lined], [0.0, 0.0])
        self.assertAlmostEqual((lined[1].x - 5.0) - (lined[0].x + 2.5), scene_layout.GAP)

    def test_placements_belong_to_the_last_mark(self):
        # Walk order: a's parts 0-2, b's 3-4, then a's feedback actor 5.
        marks = [(0, "a"), (3, "b"), (5, "a")]
        self.assertEqual(scene_layout.asset_of_placements(marks, 6),
                         ["a", "a", "a", "b", "b", "a"])
        self.assertEqual(scene_layout.asset_of_placements([(1, "a")], 2), [None, "a"])


class SceneOutlinerTest(unittest.TestCase):

    def test_parts_group_under_their_asset(self):
        import outliner_panel

        class Model:
            materials = [0, 1, 2]
            material_info = {0: {"model_path": "data/A/house.rdm"},
                             1: {"model_path": "data/b/pier.rdm"},
                             2: {"model_path": ""}}
            scene_assets = {"data/a/house.rdm": "a.cfg", "data/b/pier.rdm": "b.cfg"}
        groups = outliner_panel.scene_groups(Model())
        self.assertEqual([asset for asset, _parts in groups], ["a.cfg", "b.cfg", ""])
        Model.scene_assets = None
        self.assertEqual(outliner_panel.scene_groups(Model()), [])


class SceneFileTest(unittest.TestCase):

    def test_round_trip(self):
        entries = [scene_layout.SceneEntry("data/a.cfg", 3.5, -2.0, 90.0),
                   scene_layout.SceneEntry("data/b.cfg", 14.0, 0.0, 0.0)]
        game, loaded = scene_layout.read_scene_file(scene_layout.scene_file_text("1800", entries))
        self.assertEqual(game, "1800")
        self.assertEqual(loaded, entries)

    def test_rejects_other_files(self):
        for text in ("not json", "[]", '{"format": "x"}',
                     '{"format": "anno-asset-browser-scene", "version": 99}'):
            with self.assertRaises(ValueError):
                scene_layout.read_scene_file(text)


class SceneStep4Test(unittest.TestCase):
    """One IFO for the whole scene, scene sounds and the budget line."""

    def test_markers_move_and_turn_with_the_asset(self):
        markers = {"outlines": [{"kind": "QuayArea", "points": [(-7.0, -3.0), (3.0, 7.0)]}],
                   "boxes": [{"kind": "Dummy", "pos": (1.0, 0.5, 0.0),
                              "rot": (0.0, 0.0, 0.0, 1.0), "extents": (1, 1, 1)}]}
        entry = scene_layout.SceneEntry("h.cfg", 30.0, 10.0, 90.0)
        moved = scene_layout.placed_markers(markers, entry)
        points = moved["outlines"][0]["points"]
        self.assertAlmostEqual(points[0][0], 27.0)   # z -3 -> x -3, + 30
        self.assertAlmostEqual(points[0][1], 17.0)   # x -7 -> z 7, + 10
        box = moved["boxes"][0]
        self.assertAlmostEqual(box["pos"][0], 30.0)
        self.assertAlmostEqual(box["pos"][1], 0.5)
        self.assertAlmostEqual(box["pos"][2], 9.0)
        self.assertAlmostEqual(box["rot"][1], 0.707107, places=5)
        self.assertIsNone(scene_layout.merged_markers([(None, entry)]))

    def test_budget_warns_near_a_limit(self):
        quiet = scene_layout.budget_text(2, 27481, 141, 3000, 284, 16384)
        self.assertEqual(quiet, "2 assets · 27,481 triangles")
        self.assertIn("near the limit: parts", scene_layout.budget_text(9, 1, 2500, 3000, 0, 16384))
        self.assertNotIn("limit", scene_layout.budget_text(9, 1, 5000, float("inf"), 0, 16384))


class SceneSoundTest(unittest.TestCase):

    def test_assets_past_the_limit_stay_silent(self):
        import sequence_sounds
        import sound_common
        one = sound_common.SoundSet(ambient=["loop"], rows=[{"name": "a"}])
        merged = sequence_sounds.scene_sound_set(
            [("a.cfg", one), ("b.cfg", one), ("c.cfg", one)], limit=2)
        self.assertEqual(merged.ambient, ["loop", "loop"])
        self.assertEqual(len(merged.rows), 2)
        self.assertIn("c.cfg: silent", merged.notes[0])

    def test_scene_groups_follow_the_asset_of_each_part(self):
        import sequence_sounds

        class Browser:
            def _scene_cfgs(self):
                return ["a.cfg", "b.cfg"]

        class Model:
            scene_assets = {"data/worker.cfg": "b.cfg"}
            skin_parts = [{"cfg": "data/worker.cfg"}, {"cfg": "data/stray.cfg"}]

        class Viewer:
            model = Model()
        self.assertEqual(sequence_sounds.scene_groups(Browser(), Viewer()),
                         [("a.cfg", ["a.cfg"]), ("b.cfg", ["b.cfg", "data/worker.cfg"])])

    def test_a_117_asset_and_its_own_animated_copy_are_one_file(self):
        import sequence_sounds
        from types import SimpleNamespace
        browser = SimpleNamespace(app=SimpleNamespace(game="117"),
                                  _scene_cfgs=lambda: ["data/crane.cfg"])
        viewer = SimpleNamespace(model=SimpleNamespace(
            scene_assets={"shared/crane.cfg": "data/crane.cfg"},
            skin_parts=[{"cfg": "shared/crane.cfg"}]))
        self.assertEqual(sequence_sounds.scene_groups(browser, viewer),
                         [("data/crane.cfg", ["data/crane.cfg"])])
        # A feedback actor of the same file plays its own steps by its own name.
        viewer.model.skin_parts[0]["steps"] = [{"at": 0.0, "duration": 1.0}]
        self.assertEqual(sequence_sounds.scene_groups(browser, viewer),
                         [("data/crane.cfg", ["data/crane.cfg", "shared/crane.cfg"])])


class SceneDragTest(unittest.TestCase):

    def test_the_copy_under_the_mouse_is_the_one_moved(self):
        entries = [scene_layout.SceneEntry("a.cfg", 0.0, 0.0),
                   scene_layout.SceneEntry("b.cfg", 9.0, 0.0),
                   scene_layout.SceneEntry("a.cfg", 20.0, 0.0)]
        self.assertEqual(scene_layout.nearest_copy(entries, "a.cfg", 14.0, 3.0), 2)
        self.assertEqual(scene_layout.nearest_copy(entries, "A.cfg", 8.0, 3.0), 0)
        self.assertIsNone(scene_layout.nearest_copy(entries, "c.cfg", 0.0, 0.0))

    def test_a_picked_pixel_gives_its_world_point(self):
        import math
        import gl_viewer as g
        both = g._mat_mul(g._perspective(math.radians(45), 1.5, 0.5, 400.0),
                          g._mat_mul(g._translate(0, 0, -40), g._rot_x(0.6)))
        point = (3.0, 5.0, -2.0, 1.0)
        clip = [sum(both[k * 4 + r] * point[k] for k in range(4)) for r in range(4)]
        found = g._unprojected(both, *(value / clip[3] for value in clip[:3]))
        for got, want in zip(found, point):
            self.assertAlmostEqual(got, want, places=3)

    def test_ground_point_inverts_the_camera(self):
        import math
        import gl_viewer as g
        proj = g._perspective(math.radians(45), 1.5, 0.5, 400.0)
        view = g._mat_mul(g._translate(0, 0, -40), g._mat_mul(g._rot_x(0.6), g._rot_y(0.8)))
        pv = g._mat_mul(proj, view)
        for x, z in ((0.0, 0.0), (12.0, -3.0), (-15.0, 4.0)):
            clip = [sum(pv[k * 4 + r] * (x, 0.0, z, 1.0)[k] for k in range(4)) for r in range(4)]
            hit = g.ground_point(proj, view, clip[0] / clip[3], clip[1] / clip[3])
            self.assertAlmostEqual(hit[0], x, places=4)
            self.assertAlmostEqual(hit[1], z, places=4)
        # Looking straight along the ground: no hit.
        flat = g._mat_mul(g._translate(0, -0.0, -40), g._rot_y(0.3))
        self.assertIsNone(g.ground_point(proj, flat, 0.0, 0.0))

    def test_drag_moves_and_snaps(self):
        entry = scene_layout.SceneEntry("a.cfg", 3.0, 0.0, 90.0)
        moved = scene_layout.moved(entry, -7.524, -1.092)
        self.assertEqual((moved.x, moved.z, moved.yaw_degrees), (-5.0, -1.0, 90.0))


class SceneTwoNamesTest(unittest.TestCase):
    """A 117 CFG ships as data/ and shared/: a scene holds it under one name."""

    def browser(self, game):
        import anno_asset_browser as aab
        browser = aab.AssetBrowser.__new__(aab.AssetBrowser)
        browser._game_id = lambda: game
        browser.entries = {"data/a.cfg": 1, "shared/a.cfg": 1, "data/b.cfg": 1}
        browser._package_ifo_markers = lambda _cfg: None
        browser.status_var = types.SimpleNamespace(set=lambda _text: None)
        browser.current_cfg_path = ""
        browser.open_scene = lambda: None
        return browser

    def test_both_names_are_one_asset(self):
        browser = self.browser("117")
        browser.add_to_scene("data/A.cfg")
        browser.add_to_scene("shared/a.cfg")
        browser.add_to_scene("data/b.cfg")          # ships without a copy
        self.assertEqual(browser._scene_cfgs(), ["shared/a.cfg", "shared/a.cfg", "data/b.cfg"])
        browser.set_scene_entries([scene_layout.SceneEntry("data/a.cfg", 4.0)])
        self.assertEqual(browser._scene_entries(), [scene_layout.SceneEntry("shared/a.cfg", 4.0)])
        browser.move_scene_asset("data/a.cfg", 2.0, 0.0)
        self.assertEqual(browser._scene_entries()[0].x, 6.0)

    def test_1800_names_stay(self):
        browser = self.browser("1800")
        browser.add_to_scene("data/A.cfg")
        self.assertEqual(browser._scene_cfgs(), ["data/a.cfg"])


if __name__ == "__main__":
    unittest.main()
