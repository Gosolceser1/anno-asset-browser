"""The engines' transform steps (transform_steps, state_clock), once per game.

The shield is data/base/graphics/roman/units/inhabitants/feedback_military/
auxilia/auxilia_lean_m_01.cfg (Anno 117): its second turn waits for bit 4096,
which only the shield-wall sequences raise; it was applied all the time.
"""
import json
import math
import os
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import anno_asset_browser as browser_module  # noqa: E402
import cfg_text  # noqa: E402
import package_glb  # noqa: E402
import particle_playback  # noqa: E402
import rdm_skin  # noqa: E402
import shader_sources  # noqa: E402
import state_clock  # noqa: E402
import transform_steps  # noqa: E402

HALF = math.sqrt(0.5)
IDENTITY = list(rdm_skin.IDENTITY)
WALL_TURN = (0.720726, -0.215457, -0.199891, 0.627833)


def step(kind, conditions=0, **fields):
    body = "".join(f"<{name.replace('_', '.')}>{value}</{name.replace('_', '.')}>"
                   for name, value in fields.items())
    return (f"<Config><ConfigType>{kind}_TRANSFORM</ConfigType>"
            f"<Conditions>{conditions}</Conditions>{body}</Config>")


def orient(position=(0, 0, 0), turn=(0, 0, 0, 1), conditions=0, **more):
    fields = {f"Position_{axis}": value for axis, value in zip("xyz", position)}
    fields.update({f"Rotation_{axis}": value for axis, value in zip("xyzw", turn)})
    return step("ORIENTATION", conditions, **fields, **more)


def entry(*steps, kind="FILE", name="a.cfg"):
    return (f"<Config><ConfigType>{kind}</ConfigType><FileName>{name}</FileName>"
            f"<Transformer>{''.join(steps)}</Transformer></Config>")


def sequence(windows, number=1, length=10.0, speed=1.0, looped=True):
    """*windows*: ``(bits, start, end)``."""
    union = 0
    for bits, _start, _end in windows:
        union |= bits
    return {"id": number, "speed": speed, "looped": looped, "length": length, "clips": [],
            "particles": [], "disable_effects": False, "conditions": union,
            "condition_windows": [{"bits": bits, "start": start, "end": end}
                                  for bits, start, end in windows]}


SHIELD = entry(step("VISIBILITY", 64, AnimationTime=1, AnimationMode=0),
               step("BONELINK", 64, ModelID=0, SkeletonID=0, BoneHash=734730020),
               orient((0.03, 0, 0)), orient(turn=WALL_TURN, conditions=4096))


class EachGame(unittest.TestCase):
    """Runs ``check`` under both games' rules."""

    def both_games(self):
        for game in ("1800", "117"):
            with self.subTest(game=game), patch.object(
                    shader_sources, "current_game", lambda game=game: game):
                yield game


class GateTests(EachGame):
    def test_the_shield_turns_for_the_wall_only(self):
        for _game in self.both_games():
            carried = package_glb.orient_components(SHIELD, 96)
            self.assertEqual(carried["position"], (0.03, 0.0, 0.0))
            self.assertEqual(carried["rotation"], (0.0, 0.0, 0.0, 1.0))
            wall = package_glb.orient_components(SHIELD, 4192)
            self.assertAlmostEqual(wall["position"][0], 0.03, places=6)
            for got, want in zip(wall["rotation"], WALL_TURN):
                self.assertAlmostEqual(got, want, places=5)

    def test_any_shared_bit_passes(self):
        for _game in self.both_games():
            block = entry(orient((1, 0, 0), conditions=96))
            self.assertEqual([package_glb.orient_matrix(block, up)[12]
                              for up in (0, 32, 64, 96, 128)], [0.0, 1.0, 1.0, 1.0, 0.0])

    def test_without_a_sequence_it_stands_as_the_state_that_shows_it(self):
        for _game in self.both_games():
            block = entry(step("VISIBILITY", 64), orient((1, 0, 0), conditions=64),
                          orient((0, 5, 0), conditions=128))
            self.assertEqual(package_glb.orient_matrix(block)[12:15], [1.0, 0.0, 0.0])

    def test_a_bone_link_follows_its_conditions(self):
        for _game in self.both_games():
            block = entry(orient((1, 0, 0), Scale=2),
                          step("BONELINK", 64, ModelID=0, BoneHash=7), orient((0, 1, 0)))
            self.assertIsNone(package_glb.entry_rig(block, 32)[0])
            self.assertEqual(package_glb.orient_matrix(block, 32)[12:15], [1.0, 2.0, 0.0])
            self.assertEqual(package_glb.entry_rig(block, 64)[0],
                             package_glb.BoneLink(model=0, hash=7))
            # The link overwrites the offset before it and keeps its scale.
            self.assertEqual(package_glb.orient_matrix(block, 64)[12:15], [0.0, 2.0, 0.0])


class StretchedParentTests(EachGame):
    PARENT = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 1.0]
    CHILD = entry(orient((0, 0, 2), turn=(0, HALF, 0, HALF)))

    def test_117_scales_a_turned_child_along_its_own_axes(self):
        for game in self.both_games():
            world = package_glb.place(self.PARENT, self.CHILD)
            self.assertAlmostEqual(world[14], 6.0)
            lengths = [math.hypot(*world[c * 4:c * 4 + 3]) for c in range(3)]
            wanted = (1.0, 1.0, 3.0) if game == "117" else (3.0, 1.0, 1.0)
            for got, want in zip(lengths, wanted):
                self.assertAlmostEqual(got, want)

    def test_an_even_parent_gives_the_plain_product(self):
        parent = package_glb.orient_matrix(entry(orient((1, 2, 3), (0, HALF, 0, HALF), Scale=2)))
        for _game in self.both_games():
            self.assertEqual(package_glb.place(parent, self.CHILD), package_glb.mul_mat4(
                parent, package_glb.orient_matrix(self.CHILD)))


class StateClockTests(unittest.TestCase):
    def test_a_clock_runs_at_the_sequence_speed(self):
        clock = state_clock.record(sequence([(64, 0, 5), (128, 5, 10)], speed=0.5))
        self.assertEqual([state_clock.state_at(clock, at) for at in (0, 9, 11, 21)],
                         [64, 64, 128, 64])
        self.assertEqual(state_clock.period(clock), 20.0)

    def script(self):
        played = {1: sequence([(96, 0, 10)]), 2: sequence([(4192, 0, 10)], 2)}
        return state_clock.scripted(played[1], [(0.0, 3.0, 1, 0.0), (3.0, 5.0, 2, 3.0)],
                                    played, 5.0)

    def test_an_actors_state_follows_its_script(self):
        script = self.script()
        self.assertEqual(script["conditions"], 96 | 4192)
        self.assertEqual(state_clock.toggled_bits(script), 4096)
        clock = json.loads(json.dumps(state_clock.record(script)))
        self.assertEqual([state_clock.state_at(clock, at) for at in (1, 4, 6, 9)],
                         [96, 4192, 96, 4192])

    def test_one_sequence_needs_no_script(self):
        only = sequence([(96, 0, 10)])
        self.assertIs(state_clock.scripted(only, [(0.0, 5.0, 1, 0.0)], {1: only}, 5.0), only)

    def test_one_sequence_started_later_keeps_its_own_clock(self):
        only = sequence([(64, 0, 2), (128, 2, 5)], length=5.0)
        script = state_clock.scripted(only, [(0.0, 3.0, 1, 0.0), (3.0, 10.0, 1, 3.0)],
                                      {1: only}, 10.0)
        self.assertEqual(state_clock.state_at(state_clock.record(script), 3.5), 64)

    def test_a_script_repeats_after_its_lead(self):
        played = {1: sequence([(1, 0, 10)]), 2: sequence([(2, 0, 10)], 2)}
        script = state_clock.scripted(played[1], [(0.0, 2.0, 1, 0.0), (2.0, 5.0, 2, 2.0)],
                                      played, 5.0, 2.0)
        self.assertEqual([state_clock.state_at(state_clock.record(script), at)
                          for at in (1, 4, 6, 9)], [1, 2, 2, 2])

    def test_a_child_file_sees_its_parents_bits(self):
        child = state_clock.under(sequence([(64, 0, 10)]), sequence([(2048, 0, 5), (1, 0, 10)]))
        self.assertEqual(child["conditions"], 64 | 2048 | 1)
        self.assertEqual(state_clock.toggled_bits(child), 2048)
        clock = state_clock.record(child)
        self.assertEqual([state_clock.state_at(clock, at) for at in (1, 6)],
                         [64 | 2048 | 1, 64 | 1])
        silent = state_clock.under(None, sequence([(1, 0, 10)]))    # plays nothing itself
        self.assertEqual((silent["conditions"], list(silent["clips"])), (1, []))
        self.assertIsNone(state_clock.under(None, None))
        own = sequence([(64, 0, 10)])
        self.assertIs(state_clock.under(own, state_clock.steady(64)), own)

    def test_effects_of_a_child_file_see_them_too(self):
        text = ("<Sequences><Config><ConfigType>SEQUENCE</ConfigType><SequenceID>0</SequenceID>"
                "<Track><TrackElement><Type>2</Type><StartTime>0</StartTime><EndTime>1000</EndTime>"
                "<Condition>64</Condition></TrackElement></Track></Config></Sequences>")
        for above, mode in ((None, "off"), (state_clock.summary(state_clock.steady(32)), "own")):
            record = {"index": 0, "cfg": "a.cfg", "shownIf": 32, "tint": [1.0] * 4}
            if above:
                record["stateAbove"] = above
            particle_playback.plan_runs([record], lambda _path: text, 0)
            self.assertEqual(record["run"]["mode"], mode)
            self.assertNotIn("stateAbove", record)


class SwitchTests(EachGame):
    def test_a_part_moves_to_where_each_state_puts_it(self):
        parent = package_glb.orient_matrix(entry(orient((1, 2, 3), (0, HALF, 0, HALF), Scale=2)))
        script = sequence([(96, 0, 5), (4192, 5, 10)])
        for _game in self.both_games():
            still = package_glb.place(parent, SHIELD, 96)
            link = package_glb.placement_switch(parent, SHIELD, still, script)
            link = json.loads(json.dumps(link))
            for at, up in ((1.0, 96), (6.0, 4192)):
                moved = rdm_skin.mat_mul(rdm_skin.motion_delta([link], at), still)
                for got, want in zip(moved, package_glb.place(parent, SHIELD, up)):
                    self.assertAlmostEqual(got, want, places=5)

    def test_a_steady_part_has_no_switch(self):
        for up in (96, 4192):
            self.assertIsNone(package_glb.placement_switch(
                IDENTITY, SHIELD, IDENTITY, sequence([(up, 0, 10)])))


def spin(speed, conditions=0, offset=(0, 0, 0)):
    return step("ANIMATION", conditions, Rotation_x=0, Rotation_y=90, Rotation_z=0,
                RotationSpeed=speed, PositionSpeed=1,
                **{f"PositionOffset_{axis}": value for axis, value in zip("xyz", offset)})


class MotionTests(EachGame):
    def links(self, block, played):
        return json.loads(json.dumps(package_glb.motion_links(block, IDENTITY, played)))

    def test_a_motion_runs_only_while_its_bit_is_up_and_keeps_its_angle(self):
        played = sequence([(32, 0, 5), (64, 5, 10)])
        for _game in self.both_games():
            links, states = self.links(entry(spin(1, 64)), played), [{}]
            free = self.links(entry(spin(1)), played)
            at = {}
            for tenth in range(131):
                at[tenth] = rdm_skin.motion_delta(links, tenth / 10, states=states)
            self.assertEqual(at[40], IDENTITY)
            for tenth, turned in ((70, 2.0), (130, 5.0)):   # 13 s: shut again since 10 s
                for got, want in zip(at[tenth], rdm_skin.motion_delta(free, turned)):
                    self.assertAlmostEqual(got, want, delta=0.2)

    def test_every_motion_that_runs_moves_the_part(self):
        for _game in self.both_games():
            both = self.links(entry(spin(1, 64), spin(2, 128), spin(3, 256)),
                              sequence([(64 | 128, 0, 10)]))
            self.assertEqual([link["motion"]["rotation_speed"] for link in both], [1.0, 2.0])

    def moved(self, block, seconds, context=None):
        """Where the block's own (1, 0, 0) and origin stand *seconds* in."""
        world = package_glb.place(IDENTITY, block)
        links = package_glb.motion_links(block, world, None)
        matrix = package_glb.mul_mat4(rdm_skin.motion_delta(links, seconds, context), world)
        return ([matrix[row] + matrix[12 + row] for row in range(3)], matrix[12:15])

    def assert_at(self, found, wanted):
        for got, want in zip(found, wanted):
            self.assertAlmostEqual(got, want, places=4)

    def test_a_shift_behind_the_turn_circles_and_one_before_it_spins(self):
        shift = step("ORIENTATION", Position_x=5, Rotation_w=1, Scale=2)
        for _game in self.both_games():
            around, there = self.moved(entry(spin(1), shift), 1.0)
            again, here = self.moved(entry(shift, spin(1)), 1.0)
            self.assertGreater(math.dist(there, (5, 0, 0)), 1.0)
            self.assertAlmostEqual(math.hypot(*there), 5.0, places=4)
            self.assertAlmostEqual(math.dist(around, there), 2.0, places=4)
            self.assert_at(here, (5, 0, 0))
            self.assertAlmostEqual(math.dist(again, here), 2.0, places=4)

    def test_the_wind_keeps_only_the_turn_behind_it(self):
        # wind_pole.cfg turns its hose by 90 degrees behind the wind's step.
        turn = step("ORIENTATION", Rotation_y=HALF, Rotation_w=HALF, Scale=1)
        wind = step("ANIMATION", Alignment=2)
        for _game in self.both_games():
            for angle in (0.0, 1.0, 4.0):
                along = (math.cos(angle), 0.0, math.sin(angle))
                context = {"wind_dir": (along[0], along[2])}
                self.assert_at(self.moved(entry(turn, wind), 0.0, context)[0], along)
                self.assert_at(self.moved(entry(wind, turn), 0.0, context)[0],
                               (along[2], 0.0, -along[0]))

    def test_a_bob_that_never_runs_stands_where_it_starts(self):
        for _game in self.both_games():
            links = self.links(entry(spin(0, 128, offset=(1, 2, 3))), sequence([(64, 0, 10)]))
            self.assertEqual(rdm_skin.motion_delta(links, 3.0)[12:15], [0.0, 2.0, 0.0])


class LinkedScaleTests(unittest.TestCase):
    TURN = (0, HALF, 0, HALF)

    def rig(self, chain, world, hosts, joints):
        """apply_package_rig on hosts ``world`` whose one joint is ``joints``."""
        instances = [(f"{i}.rdm", "o.cfg", host, None, ()) for i, host in enumerate(hosts)]
        roots = {package_glb.instance_key(f"{i}.rdm", "o.cfg", None, ()): (
            [dict(name="hand", **joint)], 0, [0], [{"joints": [0]}], 0)
            for i, joint in enumerate(joints)}
        return package_glb.apply_package_rig(chain, world, instances, roots, False)[0]

    def bone(self, host, parent):
        link = package_glb.BoneLink(model=0, hash=package_glb.bone_hash("hand"))
        return {"kind": "bone", "host": host, "link": link, "parent": parent}

    def test_a_hand_on_a_man_on_a_turned_ship_joint(self):
        man = package_glb.orient_matrix(entry(orient((5, 0, 0))))
        ship = {"translation": [1, 0, 0], "rotation": list(self.TURN)}
        chain = (self.bone(1, man),)
        stands = self.rig(chain, man, [IDENTITY, man], [ship, {"translation": [0, 2, 3]}])
        sword = self.rig(chain + (self.bone(2, man),), man, [IDENTITY, man],
                         [ship, {"translation": [0, 2, 3]}])
        hand = package_glb.orient_matrix(entry(orient((0, 2, 3))))
        for got, want in zip(sword, rdm_skin.mat_mul(stands, hand)):
            self.assertAlmostEqual(got, want)

    def test_117_runs_a_stretched_parts_steps_from_the_bone(self):
        with patch.object(shader_sources, "current_game", lambda: "117"):
            stretch = entry(orient(NonUniformScale_x=1, NonUniformScale_y=0.5,
                                   NonUniformScale_z=1))
            child = entry(orient((0, 0.1, 0)))
            parent = package_glb.place(IDENTITY, stretch)
            world = package_glb.place(parent, child)
            chain = (self.bone(1, IDENTITY),
                     {"kind": "steps", "world": parent,
                      "configs": package_glb.placing_configs(stretch)},
                     {"kind": "steps", "world": world,
                      "configs": package_glb.placing_configs(child)})
            got = self.rig(chain, world, [IDENTITY], [{"rotation": [HALF, 0, 0, HALF]}])
        for value, want in zip(got[12:15], (0.0, 0.0, 0.1)):
            self.assertAlmostEqual(value, want)

    def test_a_negative_scale_stays_negative(self):
        parent = package_glb.orient_matrix(entry(orient(Scale=-0.5)))
        got = self.rig((self.bone(1, parent),), parent, [IDENTITY], [{}])
        self.assertEqual([got[0], got[5], got[10]], [-0.5] * 3)

    def test_a_linked_part_keeps_its_own_scale_not_the_hosts(self):
        host_world = [2.0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 2.0, 0, 5.0, 0, 0, 1.0]
        host = ("host.rdm", "owner.cfg", host_world, None, ())
        nodes = [{"name": "hand", "translation": [1, 0, 0]}]
        roots = {package_glb.instance_key("host.rdm", "owner.cfg", None, ()): (
            nodes, 0, [0], [{"joints": [0]}], 0)}
        link = package_glb.BoneLink(model=0, hash=package_glb.bone_hash("hand"))
        world, _extras = package_glb.apply_package_rig(
            ({"kind": "bone", "host": 1, "link": link, "parent": IDENTITY},), IDENTITY, [host],
            roots, False)
        self.assertEqual(world[12:15], [7.0, 0.0, 0.0])     # the bone, where the host has it
        self.assertEqual([world[0], world[5], world[10]], [1.0, 1.0, 1.0])


def _sequences(*rows):
    return "<Sequences>" + "".join(
        f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{number}</SequenceID><Track>"
        f"<TrackElement><Type>2</Type><StartTime>0</StartTime><EndTime>1000</EndTime>"
        f"<Condition>{bits}</Condition></TrackElement></Track></Config>"
        for number, bits in rows) + "</Sequences>"


class SceneTests(EachGame):
    ROOT, CHILD, MESH = "data/base/a/soldier.cfg", "data/base/a/shield.cfg", "data/base/a/shield.rdm"

    def scene(self, game, rows, child_steps="", child_rows=()):
        held = entry(step("VISIBILITY", 64), orient((0.03, 0, 0)),
                     orient((0, 1, 0), conditions=4096), name=self.CHILD)
        texts = {self.ROOT: f"<Config><Files>{held}</Files>{_sequences(*rows)}</Config>",
                 self.CHILD: "<Config><Models>"
                             + entry(child_steps, kind="MODEL", name=self.MESH) + "</Models>"
                             + (_sequences(*child_rows) if child_rows else "") + "</Config>"}
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game=game)
        browser.entries = {path: ("a.rda", object()) for path in (*texts, self.MESH)}
        browser._read_entry = lambda path: texts.get(path.lower(), "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._engine_cfg_path = lambda path: path
        browser._dep_reports = {}
        with patch.object(browser_module, "_dbg"):
            return browser._collect_cfg_package_nodes(self.ROOT)

    def test_a_file_stands_as_the_playing_sequence_has_it(self):
        for game in self.both_games():
            self.assertEqual(self.scene(game, [(0, 96)])[0][2][12:15], [0.03, 0.0, 0.0])
            self.assertEqual(self.scene(game, [(0, 4192)])[0][2][12:15], [0.03, 1.0, 0.0])

    def test_a_child_part_can_wait_for_its_parents_bit(self):
        needs = step("VISIBILITY", 2048)
        for game in self.both_games():
            self.assertEqual(len(self.scene(game, [(0, 64 | 2048)], needs, [(0, 1)])), 1)


if __name__ == "__main__":
    unittest.main()
