"""Lamps and effects that steps of a CFG turn, shift or size, by themselves or with
the FILE they are in: they go where a MODEL at their place goes. Each rule is run
with both games' own readers of the steps."""
import math
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path[:0] = [os.path.join(os.path.dirname(__file__), "..", "app"), os.path.dirname(__file__)]

import actor_effects  # noqa: E402
import actor_lamps  # noqa: E402
import package_glb  # noqa: E402
import particle_playback  # noqa: E402
import scene_markers  # noqa: E402
from rdm_skin import IDENTITY, JointSeat, mat_mul, motion_delta  # noqa: E402

GAMES = {"1800": {"game": "1800", "hand_down": True}, "117": {"game": "117"}}
FIRE = "<FileName>data/fire.rdp</FileName>"
CHILD = "<FileName>data/b/child.cfg</FileName>"
QUARTER = math.pi / 2


def at(x, y, z):
    return ("<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType><Conditions>0</Conditions>"
            f"<Position.x>{x}</Position.x><Position.y>{y}</Position.y>"
            f"<Position.z>{z}</Position.z></Config>")


def turning(speed, axis="y", oscillation=0.0, offset=0.0):
    return ("<Config><ConfigType>ANIMATION_TRANSFORM</ConfigType><Conditions>0</Conditions>"
            f"<PositionOffset.x>{offset}</PositionOffset.x><PositionSpeed>1</PositionSpeed>"
            f"<Rotation.{axis}>{speed}</Rotation.{axis}><RotationSpeed>1</RotationSpeed>"
            f"<Oscillation>{oscillation}</Oscillation></Config>")


def entry(kind, transforms, fields=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><Transformer>{transforms}</Transformer>"
            f"{fields}</Config>")


def on_joint(model=0):
    return ("<Config><ConfigType>BONELINK_TRANSFORM</ConfigType><Conditions>0</Conditions>"
            f"<ModelID>{model}</ModelID><SkeletonID>0</SkeletonID><BoneHash>7</BoneHash></Config>")


SPOT = "<Type>2</Type><Range>4</Range>"


class _Rules:
    """The walk and the frame of one game."""
    game = None

    def markers(self, root, child="", inner=""):
        texts = {"data/b/root.cfg": root, "data/b/child.cfg": child, "data/b/inner.cfg": inner}
        with mock.patch("shader_sources.current_game", lambda: self.game):
            found = scene_markers.collect_scene_markers(
                "data/b/root.cfg", read_entry=lambda path: texts.get(path.lower(), ""),
                engine_cfg_path=lambda path: path, effects=True, **GAMES[self.game])
            particle_playback.plan_runs(found["particles"], lambda path: texts[path], None)
        return package_glb.mirror_scene_markers(found) if self.game == "1800" else found

    def path(self, transforms, seconds, parent=None):
        """Where a MODEL with *transforms* stands *seconds* in, as the rig has it."""
        block = entry("MODEL", transforms)
        with mock.patch("shader_sources.current_game", lambda: self.game):
            world = package_glb.place(parent or IDENTITY, block)
            links = package_glb.motion_links(block, world, None)
        moved = mat_mul(motion_delta(links, seconds), world)
        return mat_mul(package_glb.MIRROR_X, moved) if self.game == "1800" else moved

    def near(self, found, wanted):
        for one, other in zip(found, wanted, strict=True):
            self.assertAlmostEqual(one, other, places=4)

    def test_a_turning_file_takes_its_lamp_and_flame_along(self):
        # 1800 christmas_carousel, 117 vulcan_festive_cart_rear_animated.
        steps = at(1, 0, 0) + turning(QUARTER)
        found = self.markers(
            "<Files>" + entry("FILE", steps, CHILD) + "</Files>",
            "<Lights>" + entry("LIGHT", at(2, 1, 0), SPOT) + "</Lights><Particles>"
            + entry("PARTICLE", at(2, 1, 0), FIRE) + "</Particles>")
        turned = self.path(steps, 1.0)
        wanted = mat_mul(turned, [*IDENTITY[:12], 2.0, 1.0, 0.0, 1.0])
        lamp, = actor_lamps.ActorLamps().posed(found["lights"], 1.0)
        self.near(lamp["pos"], wanted[12:15])
        self.near(lamp["aim"], [-value for value in turned[4:7]])
        emitter = SimpleNamespace(record=found["particles"][0])
        moved = mat_mul(actor_effects.seen_at(emitter, 1.0).move, emitter.record["matrix"])
        self.near(moved, wanted)

    def test_a_lamp_turns_by_itself(self):
        # 1800 docks_lighthouse_02_2x2: its beam sweeps round.
        steps = at(0, 5, 0) + turning(0.5, "x")
        found = self.markers("<Lights>" + entry("LIGHT", steps, SPOT) + "</Lights>")
        lamp, = actor_lamps.ActorLamps().posed(found["lights"], 2.0)
        self.near(lamp["pos"], found["lights"][0]["pos"])
        self.near(lamp["aim"], [-value for value in self.path(steps, 2.0)[4:7]])
        self.assertGreater(math.dist(lamp["aim"], found["lights"][0]["aim"]), 0.5)

    def test_a_shaking_flame_lights_from_where_it_stands(self):
        # 117: 315 lamps by 1 to 10 mm; a lamp that wanders does move.
        for offset, moves in ((0.003, False), (0.5, True)):
            found = self.markers("<Lights>" + entry(
                "LIGHT", at(0, 1, 0) + turning(0, offset=offset), SPOT) + "</Lights>")
            self.assertEqual("moves" in found["lights"][0], moves, offset)

    def test_steps_above_a_joint_are_its_hosts(self):
        # The host turns with the FILE: its joint carries the lantern round already.
        host = "<Models>" + entry("MODEL", "") + "</Models>"
        lantern = ("<Lights>" + entry("LIGHT", at(0, 1, 0), SPOT) + "</Lights><Particles>"
                   + entry("PARTICLE", at(0, 1, 0), FIRE) + "</Particles>")
        for swing, links in (("", 0), (turning(0.3), 1)):
            found = self.markers(
                "<Files>" + entry("FILE", turning(QUARTER), CHILD) + "</Files>",
                host + "<Files>" + entry("FILE", on_joint() + swing,
                                         "<FileName>data/b/inner.cfg</FileName>") + "</Files>",
                lantern)
            for record in (*found["lights"], *found["particles"]):
                self.assertEqual(len(record.get("moves", ())), links)
                self.assertIn("heldLink", record)

    def test_a_swinging_lantern_follows_its_joint_and_its_own_steps(self):
        # 117 dromedary_caravan_01: dromedary_hanging_light.
        steps = at(0, 0, 0) + turning(0.4, "x")
        found = self.markers(
            "<Models>" + entry("MODEL", "") + "</Models><Files>"
            + entry("FILE", on_joint() + steps, CHILD) + "</Files>",
            "<Lights>" + entry("LIGHT", at(0, -1, 0), SPOT) + "</Lights><Particles>"
            + entry("PARTICLE", at(0, -1, 0), FIRE) + "</Particles>")
        walked = [*IDENTITY[:12], 3.0, 2.0, 1.0, 1.0]       # where the joint is now
        rest = package_glb.MIRROR_X if self.game == "1800" else IDENTITY
        # The joint stands in the mirrored package as M * H * J, the rest as written.
        joint = mat_mul(walked, rest)
        unmirrored = mat_mul(rest, self.path(steps, 1.5))
        wanted = mat_mul(joint, mat_mul(unmirrored, [*IDENTITY[:12], 0.0, -1.0, 0.0, 1.0]))

        def seat(record):
            return JointSeat(0, mat_mul(rest, record["local"]), rest)

        lantern = found["lights"][0]
        place = seat(lantern).now([walked])
        lamp, = actor_lamps.ActorLamps().posed([{
            **lantern, "follow": seat(lantern), actor_lamps.ON_JOINT: place,
            "pos": place[12:15]}], 1.5)
        self.near(lamp["pos"], wanted[12:15])
        flame = SimpleNamespace(record=found["particles"][0], follow=seat(found["particles"][0]))
        seen = actor_effects.seen_at(flame, 1.5)
        self.assertIsNone(seen.move)
        self.near(mat_mul(particle_playback.emitter_matrix(flame, [walked]), seen.turn), wanted)


class MovingMarkers1800(_Rules, unittest.TestCase):
    game = "1800"


class MovingMarkers117(_Rules, unittest.TestCase):
    game = "117"


if __name__ == "__main__":
    unittest.main()
