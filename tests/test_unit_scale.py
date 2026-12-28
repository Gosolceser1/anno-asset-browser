"""How large the games draw people and animals (app/unit_scale.py)."""
import math
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import actor_effects
import anno_asset_browser as browser_module
import package_glb
import rdm_skin
import scene_markers
import shader_sources
import unit_scale
from rdm_skin import mat_mul

TABLE = """<UnitScales>
<UnitScale><Name>A</Name><ScaleStart>2.0</ScaleStart><ScaleEnd>1.0</ScaleEnd>
<DistanceStart>60</DistanceStart><DistanceEnd>20</DistanceEnd><Path>data/units</Path></UnitScale>
<UnitScale><Name>B</Name><ScaleStart>3.0</ScaleStart><ScaleEnd>1.5</ScaleEnd>
<DistanceStart>60</DistanceStart><DistanceEnd>20</DistanceEnd>
<Path>data/units/animals</Path><Path>data/units</Path></UnitScale>
<UnitScale><Name>C</Name><ScaleStart>1.0</ScaleStart><ScaleEnd>1.0</ScaleEnd>
<DistanceStart>60</DistanceStart><DistanceEnd>20</DistanceEnd><Path>data/ships</Path></UnitScale>
</UnitScales>"""
CFG = ("<Config><ConfigType>MAIN</ConfigType>"
       "<Center.x>1</Center.x><Center.y>0</Center.y><Center.z>0</Center.z>"
       "<Extent.x>3</Extent.x><Extent.y>0</Extent.y><Extent.z>4</Extent.z>"
       "<Models><Config><Center.x>9</Center.x></Config></Models></Config>")
PLACED = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 5.0, 0.0, 0.0, 1.0]


def eye(x, y, z):
    return unit_scale.Eye((x, y, z), 0.75)


def sized(game="1800"):
    """The UnitScale of a data/units object at x = 5, camera factor 1."""
    return unit_scale.UnitScale(
        unit_scale.Table(game, TABLE).record("data/units/animals/a.cfg", CFG, PLACED))


class TableTests(unittest.TestCase):
    def test_the_longest_path_wins_and_ties_differ_by_game(self):
        for game, plain in (("1800", 2.0), ("117", 3.0)):
            table = unit_scale.Table(game, TABLE)
            self.assertEqual(table.rule("DATA\\Units\\animals\\x.cfg").start, 3.0)
            self.assertEqual(table.rule("data/units/man.cfg").start, plain)
            self.assertIsNone(table.rule("data/buildings/x.cfg"))

    def test_objects_that_never_change_have_no_record(self):
        table = unit_scale.Table("1800", TABLE)
        self.assertIsNone(table.record("data/ships/a.cfg", CFG, PLACED))
        self.assertIsNone(table.record("data/buildings/a.cfg", CFG, PLACED))

    def test_the_box_is_the_main_entrys_own(self):
        record = unit_scale.Table("1800", TABLE).record("data/units/a.cfg", CFG, PLACED)
        self.assertEqual((record["center"], record["extent"]), ([1.0, 0.0, 0.0], [3.0, 0.0, 4.0]))

    def test_the_scale_runs_over_the_squared_distance(self):
        rule = unit_scale.Rule(2.0, 1.0, 3600.0, 400.0)
        self.assertEqual([rule.scale(d) for d in (0.0, 400.0, 2000.0, 3600.0, 9000.0)],
                         [1.0, 1.0, 1.5, 2.0, 2.0])


class SizeTests(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.object(unit_scale, "camera_factor", return_value=1.0)
        self.factor = patch.start()
        self.addCleanup(patch.stop)

    def test_each_game_measures_the_distance_its_own_way(self):
        # Centre at x = 6; 1800 takes 3² + 4² off, 117 goes to the box side.
        far = eye(6.0, 0.0, 30.0)
        share = lambda squared: 1.5 + 1.5 * (squared - 400.0) / 3200.0
        self.assertAlmostEqual(sized("1800").scale(far), share(900.0 - 25.0))
        self.assertAlmostEqual(sized("117").scale(far), share(26.0 ** 2))

    def test_the_camera_factor_counts_twice(self):
        self.factor.return_value = 1.2
        self.assertAlmostEqual(sized().scale(eye(6.0, 0.0, 30.0)),
                               1.5 + 1.5 * (875.0 * 1.44 - 400.0) / 3200.0)

    def test_a_missing_camera_number_leaves_the_modelled_size(self):
        self.factor.return_value = None
        self.assertEqual(sized().scale(eye(6.0, 0.0, 30.0)), 1.0)

    def test_it_grows_about_its_own_origin_wherever_it_walked(self):
        move = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0.0, 0.0, 10.0, 1.0]
        placed = mat_mul(sized().sized(eye(6.0, 0.0, 500.0), move), PLACED)
        self.assertEqual([round(v, 6) for v in placed[12:15]], [5.0, 0.0, 10.0])
        self.assertAlmostEqual(placed[0], 3.0)

    def test_hidden_and_cameraless_objects_keep_their_move(self):
        hidden = [0.0] * 16
        self.assertIs(sized().sized(eye(0.0, 0.0, 50.0), hidden), hidden)
        self.assertIsNone(sized().sized(None, None))

    def test_the_mirrored_object_has_the_same_size_in_the_mirrored_view(self):
        record = unit_scale.Table("1800", TABLE).record("data/units/a.cfg", CFG, PLACED)
        there = unit_scale.UnitScale(unit_scale.mirrored(record))
        here = unit_scale.UnitScale(record)
        self.assertEqual(there.world, package_glb.mirror_1800_world_matrix(PLACED))
        self.assertAlmostEqual(there.scale(eye(-12.0, 3.0, 30.0)),
                               here.scale(eye(12.0, 3.0, 30.0)))

    def test_an_effect_grows_with_its_actor(self):
        record = unit_scale.Table("1800", TABLE).record("data/units/animals/a.cfg", CFG, PLACED)
        emitter = SimpleNamespace(record={"unitScale": record})
        self.assertIsNone(actor_effects.seen_at(emitter, 1.0).move)
        seen = actor_effects.seen_at(emitter, 1.0, eye(6.0, 0.0, 500.0))
        self.assertAlmostEqual(seen.move[0], 3.0)


def step(kind, **fields):
    body = "".join(f"<{name.replace('_', '.')}>{value}</{name.replace('_', '.')}>"
                   for name, value in fields.items())
    return f"<Config><ConfigType>{kind}_TRANSFORM</ConfigType>{body}</Config>"


def at(x, scale=1.0):
    return step("ORIENTATION", Position_x=x, Rotation_w=1, Scale=scale)


# 1.3 up to 15 away, 1 from 60 on: 1800's carriages. 117 writes the same tags.
GROWS = step("DISTANCESCALE", Conditions=0, ScaleStart=1, ScaleEnd=1.3, DistanceStart=60,
             DistanceEnd=15)
TURNS = step("ANIMATION", Rotation_y=1, RotationSpeed=1)
HANGS = step("BONELINK", ModelID=0, SkeletonID=0, BoneHash=7)


def entry(kind, *steps, name="mesh.rdm"):
    return (f"<Config><ConfigType>{kind}</ConfigType><FileName>{name}</FileName>"
            f"<Transformer>{''.join(steps)}</Transformer></Config>")


class PartTests(unittest.TestCase):
    """The DISTANCESCALE_TRANSFORM of one part, in each game."""

    def setUp(self):
        for patch in (mock.patch.object(unit_scale, "camera_factor", return_value=1.0),
                      mock.patch.object(shader_sources, "current_game", lambda: self.game)):
            patch.start()
            self.addCleanup(patch.stop)
        self.game = "1800"

    def both_games(self):
        for self.game in ("1800", "117"):
            with self.subTest(game=self.game):
                yield unit_scale.Table(self.game, TABLE)

    def measure(self, table, path="data/buildings/cart.cfg", **more):
        return table.measure(path, CFG, package_glb.IDENTITY, **more)

    def test_a_step_with_a_missing_number_sizes_nothing(self):
        self.assertEqual(tuple(unit_scale.rule_of(GROWS)), (1.0, 1.3, 3600.0, 225.0))
        for name in ("ScaleStart", "ScaleEnd", "DistanceStart", "DistanceEnd"):
            self.assertIsNone(unit_scale.rule_of(GROWS.replace(name, "Other")), name)

    def test_objects_in_the_table_keep_their_parts(self):
        for table in self.both_games():
            for path in ("data/units/cart.cfg", "data/ships/a.cfg"):    # one is always 1.0
                self.assertIsNone(self.measure(table, path))
                self.assertIsNone(self.measure(table, path, carrier={"game": self.game}))
            found = self.measure(table)
            self.assertEqual((found["center"], found["extent"]), ([1.0, 0, 0], [3.0, 0, 4.0]))

    def test_a_mounted_object_goes_by_the_distance_of_its_carrier(self):
        for table in self.both_games():
            carrier = self.measure(table)
            self.assertIs(self.measure(table, "data/buildings/gun.cfg", carrier=carrier), carrier)

    def test_the_steps_count_in_the_order_of_the_file(self):
        for table in self.both_games():
            measure = self.measure(table)
            for steps, kinds in (((at(1), TURNS, at(2), GROWS), ["motion", "size"]),
                                 ((GROWS, at(2), TURNS), ["size", "motion"])):
                block = entry("MODEL", *steps)
                world = package_glb.place(package_glb.IDENTITY, block)
                links = package_glb.motion_links(block, world, None, None, measure)
                self.assertEqual([link["kind"] for link in links], kinds)
                self.assertEqual(package_glb.motion_links(block, world, None),
                                 [link for link in links if link["kind"] == "motion"])

    def link(self, table, *steps):
        block = entry("MODEL", *steps)
        world = package_glb.place(package_glb.IDENTITY, block)
        (link,) = package_glb.motion_links(block, world, None, None, self.measure(table))
        return link, world

    def drawn(self, link, world, distance, move=None):
        delta = rdm_skin.motion_delta([link], 0.0, {"eye": eye(1.0, 0.0, distance)}, [{}], move)
        return [round(value, 6) for value in mat_mul(delta or package_glb.IDENTITY, world)]

    def test_it_grows_about_the_place_where_the_step_stands(self):
        for table in self.both_games():
            link, world = self.link(table, at(5), GROWS, at(2))
            for distance, size in ((0.0, 1.3), (900.0, 1.0)):
                placed = self.drawn(link, world, distance)
                self.assertAlmostEqual(placed[0], size)
                self.assertAlmostEqual(placed[12], 5.0 + 2.0 * size)

    def test_only_the_size_of_what_stands_before_a_joint_counts(self):
        for table in self.both_games():
            for steps in ((GROWS, at(9, 0.5), HANGS, at(2)), (at(9, 0.5), GROWS, HANGS, at(2))):
                link, world = self.link(table, *steps)
                self.assertAlmostEqual(world[12], 1.0)
                self.assertAlmostEqual(self.drawn(link, world, 0.0)[12], 1.3)

    def test_the_distance_is_that_of_the_whole_object_where_it_walked(self):
        away = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0.0, 0.0, 900.0, 1.0]
        for table in self.both_games():
            link, world = self.link(table, at(5), GROWS)
            self.assertAlmostEqual(self.drawn(link, world, 0.0, away)[0], 1.0)
            self.assertAlmostEqual(self.drawn(link, world, 900.0, away)[0], 1.3)

    def test_without_a_camera_it_stands_as_modelled(self):
        for table in self.both_games():
            link, world = self.link(table, at(5), GROWS)
            self.assertEqual(rdm_skin.motion_delta([link], 0.0, {}, [{}]) or package_glb.IDENTITY,
                             package_glb.IDENTITY)

    def test_what_hangs_on_a_joint_keeps_its_own_size(self):
        """A BONELINK takes the joint's place and turn (transform_steps); a FILE
        above both sizes both."""
        hand = [*package_glb.IDENTITY[:12], 2.0, 0.0, 0.0, 1.0]
        rig = rdm_skin.SkinRig(["hand"], [-1], [hand], [rdm_skin.mat_inverse(hand)])
        for table in self.both_games():
            link, _world = self.link(table, at(0), GROWS)
            for above, size, place in ((0, 1.0, 2.6), (1, 1.3, 2.6)):
                parts = rdm_skin.CompositeRig(
                    [rig], rigid=[((link,), False)], followers=[(0, 0, above)],
                    moved_rigs=[(0, 0)])
                bones = parts.sample(rdm_skin.PackageAnimation({}), 0.0,
                                     {"eye": eye(1.0, 0.0, 0.0)})
                self.assertAlmostEqual(bones[0][0], 1.3)
                tool = mat_mul(bones[parts.follower_base], hand)
                self.assertAlmostEqual(tool[0], size)
                self.assertAlmostEqual(tool[12], place)
            # A lamp one metre from the hand stays one metre from it.
            lamp = rdm_skin.joint_seat(parts, 0, 0, [*package_glb.IDENTITY[:12], 1.0, 0, 0, 1.0])
            self.assertAlmostEqual(lamp.now(None)[12], 3.0)
            self.assertAlmostEqual(lamp.now(bones)[12], 2.6 + 1.0)
            self.assertAlmostEqual(lamp.now(bones)[0], 1.0)

    def test_an_effect_with_the_step_grows_where_it_stands(self):
        text = "<Config><Particles>" + entry("PARTICLE", at(5), GROWS, name="a.rdp") + (
            "</Particles></Config>")
        for table in self.both_games():
            (record,) = scene_markers.collect_scene_markers(
                "data/fx.cfg", read_entry=lambda _path: text, engine_cfg_path=lambda path: path,
                effects=True, game=self.game, measure=table.measure)["particles"]
            for mirrored, place in ((False, 5.0), (True, -5.0)):
                emitter = SimpleNamespace(record={**record, "mirrored": mirrored})
                for distance, size in ((0.0, 1.3), (900.0, 1.0)):
                    move = actor_effects.seen_at(emitter, 0.0, eye(0.0, 0.0, distance)).move
                    self.assertAlmostEqual(move[0], size)
                    self.assertAlmostEqual(place * move[0] + move[12], place)

    def test_the_parts_of_a_nested_file_go_by_the_whole_object(self):
        root, child, mesh = "data/buildings/a.cfg", "data/units/cart.cfg", "data/units/cart.rdm"
        texts = {root: CFG.replace("<Models>", "<Files>" + entry("FILE", at(5), name=child)
                                   + "</Files><Models>"),
                 child: "<Config><Center.x>70</Center.x><Models>"
                        + entry("MODEL", GROWS, name=mesh) + "</Models></Config>"}
        for table in self.both_games():
            browser = object.__new__(browser_module.AssetBrowser)
            browser.app = SimpleNamespace(game=self.game)
            browser.entries = {path: ("a.rda", object()) for path in (*texts, mesh)}
            browser._read_entry = lambda path: texts.get(path.lower(), "")
            browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
            browser._engine_cfg_path = lambda path: path
            browser._unit_scales = lambda table=table: table
            browser._dep_reports = {}
            with mock.patch.object(browser_module, "_dbg"):
                self.assertEqual(len(browser._collect_cfg_package_nodes(root)), 1)
                (rig,) = browser._package_rigs.values()
                ((link,), owner) = rig["chain"], self.measure(table, root)
                self.assertEqual({**owner, "rule": link["size"]["rule"]}, link["size"])
                browser._collect_cfg_package_nodes(child)       # the table names this object
                self.assertEqual(browser._package_rigs, {})


class CameraFactorTests(unittest.TestCase):
    def test_both_games_hold_the_numbers(self):
        for game in ("1800", "117"):
            if not unit_scale.engine_runtime.installed_root(game):
                self.skipTest(f"Anno {game} is not installed")
            # 1 at the angle both games compare with, larger for a wider one.
            half, reference = 0.5, 0.375
            self.assertAlmostEqual(unit_scale.camera_factor(game, reference / half), 1.0)
            self.assertGreater(unit_scale.camera_factor(game, math.radians(60)), 1.0)


if __name__ == "__main__":
    unittest.main()
