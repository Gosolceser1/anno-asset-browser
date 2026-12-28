"""scene_markers.collect_scene_markers on plain CFG text, without a browser."""
import os
import sys
import unittest
from collections import Counter
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import particle_assets  # noqa: E402
import particle_playback  # noqa: E402
import scene_markers  # noqa: E402

LIGHT = ("<Config><ConfigType>LIGHT</ConfigType><Name>{name}</Name>"
         "<Position.x>{x}</Position.x><Diffuse.r>2</Diffuse.r><Diffuse.g>1</Diffuse.g>"
         "<Diffuse.b>0</Diffuse.b><Range>4</Range></Config>")
CHILD = "<Config><ConfigType>FILE</ConfigType><FileName>data/b/child.cfg</FileName></Config>"


def collect(texts, root, engine=lambda path: path, **caps):
    return scene_markers.collect_scene_markers(
        root, read_entry=lambda path: texts.get(path.lower(), ""),
        engine_cfg_path=engine, **caps)


class SceneMarkerWalkTests(unittest.TestCase):
    def test_lights_from_root_and_child(self):
        texts = {
            "data/b/root.cfg": "<Lights>" + LIGHT.format(name="lamp", x=1) + "</Lights>"
                               "<Files>" + CHILD + "</Files>",
            "data/b/child.cfg": "<Lights>" + LIGHT.format(name="torch", x=2) + "</Lights>",
        }
        markers = collect(texts, "data/b/root.cfg")
        self.assertEqual([light["name"] for light in markers["lights"]], ["lamp", "torch"])
        # Diffuse above 1 is normalised by its peak.
        self.assertEqual(markers["lights"][0]["color"], [1.0, 0.5, 0.0])
        self.assertEqual(markers["lights"][0]["range"], 4.0)

    def test_missing_engine_copy_falls_back_to_the_root_sibling(self):
        texts = {"shared/b/root.cfg": "<Lights>" + LIGHT.format(name="lamp", x=0) + "</Lights>"}
        markers = collect(texts, "data/b/root.cfg")
        self.assertEqual(len(markers["lights"]), 1)

    def test_cycles_stop_and_caps_hold(self):
        lights = "".join(LIGHT.format(name=f"l{i}", x=i) for i in range(5))
        texts = {"data/b/child.cfg": "<Lights>" + lights + "</Lights><Files>" + CHILD + "</Files>"}
        markers = collect(texts, "data/b/child.cfg", light_cap=3)
        self.assertEqual(len(markers["lights"]), 3)

    def test_number_field_and_color_graph(self):
        self.assertEqual(scene_markers.number_field("<Range>x</Range>", "Range", 1.5), 1.5)
        block = ("<ColorGraph><c.r>0.2</c.r><c.g>0.4</c.g><c.b>2</c.b></ColorGraph>")
        self.assertEqual(scene_markers.marker_color(block), [0.2, 0.4, 1.0])


def visible(bits):
    return ("<Config><ConfigType>VISIBILITY_TRANSFORM</ConfigType>"
            f"<Conditions>{bits}</Conditions></Config>")


def time_slice(number):
    return ("<Config><ConfigType>DAYNIGHT_TRANSFORM</ConfigType>"
            f"<TimeSlice>{number}</TimeSlice></Config>")


def entry(kind, transforms="", fields=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><Transformer>{transforms}</Transformer>"
            f"{fields}</Config>")


def raising(bits, number=1000):
    """A sequence that raises *bits* all the time."""
    return ("<Sequences><Config><ConfigType>SEQUENCE</ConfigType>"
            f"<SequenceID>{number}</SequenceID><Looped>1</Looped><Track><TrackElement>"
            f"<Type>2</Type><Condition>{bits}</Condition><StartTime>0</StartTime>"
            "<EndTime>1000</EndTime></TrackElement></Track></Config></Sequences>")


FIRE = "<FileName>data/fire.rdp</FileName>"
CHILD_FILE = "<FileName>data/b/child.cfg</FileName>"
LAMP_CHILD = ("<Lights>" + entry("LIGHT") + "</Lights><Particles>" + entry("PARTICLE", "", FIRE)
              + "</Particles>")
GAMES = {"1800": {"game": "1800", "hand_down": True}, "117": {"game": "117"}}


class GateTests(unittest.TestCase):
    """Lights and effects are shown by the rules their package's models are."""

    def found(self, root, game, child="", **options):
        texts = {"data/b/root.cfg": root, "data/b/child.cfg": child}
        with mock.patch("shader_sources.current_game", lambda: game):
            markers = collect(texts, "data/b/root.cfg", effects=True, **GAMES[game], **options)
            particle_playback.plan_runs(markers["particles"], lambda path: texts[path], None)
        running = [record for record in markers["particles"]
                   if record["run"]["mode"] != particle_playback.RUN_OFF]
        return len(markers["lights"]), len(running)

    def test_a_lamp_whose_bit_the_sequence_never_raises_is_off(self):
        # 1800 airship_transport_big: the lights of its explosions need 512, 1024...
        root = ("<Lights>" + entry("LIGHT", visible(512)) + entry("LIGHT", visible(64))
                + "</Lights>" + raising(64))
        for game in GAMES:
            self.assertEqual(self.found(root, game), (1, 0), game)

    def test_a_hidden_child_file_takes_its_lamp_and_fire_along(self):
        # 1800 multifactory_02_03: its electric_lamp_01 files need 536870912.
        for game in GAMES:
            for bits, shown in ((512, (0, 0)), (64, (1, 1))):
                root = ("<Files>" + entry("FILE", visible(bits), CHILD_FILE) + "</Files>"
                        + raising(64))
                self.assertEqual(self.found(root, game, LAMP_CHILD), shown, (game, bits))

    def test_what_is_left_out_can_be_counted_instead_of_logged_each_time(self):
        root = "<Files>" + entry("FILE", visible(512), CHILD_FILE) + "</Files>" + raising(64)
        skipped = Counter()
        with mock.patch.object(scene_markers, "_dbg") as log:
            for _person in range(3):
                self.found(root, "117", LAMP_CHILD, skipped=skipped)
            log.assert_not_called()
            scene_markers.log_skipped(skipped)
        log.assert_called_once()
        (_tag, message), told = log.call_args
        self.assertEqual((message, told["file"], told["times"]),
                         ("file skipped", "data/b/child.cfg", 3))

    def test_the_fallback_state_of_the_package_lights_its_torches(self):
        # 117 roman_tower_02: nothing plays its bits, the package raises 32.
        root = "<Files>" + entry("FILE", visible(96), CHILD_FILE) + "</Files>" + raising(1)
        for game in GAMES:
            self.assertEqual(self.found(root, game, LAMP_CHILD), (0, 0), game)
            self.assertEqual(self.found(root, game, LAMP_CHILD,
                                        fallback=scene_markers.Fallback(32)), (1, 1), game)

    def test_a_villa_whose_sequence_raises_nothing_lights_its_lamps_in_117_only(self):
        # 117 governors_villa_02: every model waits on 32, 64, 128 or 256.
        root = ("<Models>" + entry("MODEL", visible(32)) + entry("MODEL", visible(64))
                + "</Models><Files>" + entry("FILE", visible(96), CHILD_FILE) + "</Files>"
                + "<Particles>" + entry("PARTICLE", visible(128), FIRE) + "</Particles>"
                + "<Sequences><Config><ConfigType>SEQUENCE</ConfigType>"
                "<SequenceID>100691457</SequenceID><Looped>1</Looped></Config></Sequences>")
        self.assertEqual(self.found(root, "117", LAMP_CHILD), (1, 1))
        self.assertEqual(self.found(root, "1800", LAMP_CHILD), (0, 0))

    def test_a_package_shown_without_visibility_keeps_its_lamps_and_fires(self):
        root = ("<Lights>" + entry("LIGHT", visible(512)) + "</Lights><Particles>"
                + entry("PARTICLE", visible(512), FIRE) + "</Particles>" + raising(1))
        for game in GAMES:
            self.assertEqual(self.found(root, game), (0, 0), game)
            self.assertEqual(self.found(root, game, fallback=scene_markers.Fallback(
                0, visibility=False)), (1, 1), game)

    def test_an_object_without_a_sequence_stands_in_its_intact_state_in_117_only(self):
        # 117 skin_10_egypt_02: the smoke of its wreck stages needs 128, 192, 256.
        root = ("<Models>" + entry("MODEL", visible(32)) + "</Models><Particles>"
                + entry("PARTICLE", visible(128), FIRE) + entry("PARTICLE", visible(32), FIRE)
                + "</Particles><Lights>" + entry("LIGHT", visible(256)) + "</Lights>")
        self.assertEqual(self.found(root, "117"), (0, 1))
        self.assertEqual(self.found(root, "1800"), (1, 2))


class SamePlaceTests(unittest.TestCase):
    """Entries that share a place and differ in anything else are all kept."""

    def markers(self, root, game, child=""):
        return collect({"data/b/root.cfg": root, "data/b/child.cfg": child},
                       "data/b/root.cfg", effects=True, **GAMES[game])

    def test_the_day_and_the_night_copy(self):
        for game in GAMES:
            found = self.markers(
                "<Particles>" + "".join(entry("PARTICLE", time_slice(k), FIRE) for k in (3, 1))
                + "</Particles><Lights>"
                + "".join(entry("LIGHT", time_slice(k)) for k in (3, 1)) + "</Lights>", game)
            self.assertEqual([r["daySlice"] for r in found["particles"]], [3, 1], game)
            self.assertEqual([r["day_night"]["slice"] for r in found["lights"]], [3, 1], game)

    def test_the_day_and_the_night_file(self):
        for game in GAMES:
            found = self.markers("<Files>" + "".join(
                entry("FILE", time_slice(k), CHILD_FILE) for k in (3, 1)) + "</Files>",
                game, LAMP_CHILD)
            self.assertEqual((len(found["lights"]), len(found["particles"])), (2, 2), game)

    def test_jets_that_point_different_ways(self):
        turned = [("<Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
                   f"<Rotation.y>{y}</Rotation.y><Rotation.w>{w}</Rotation.w></Config>")
                  for y, w in ((0, 1), (1, 0))]
        for game in GAMES:
            found = self.markers("<Particles>" + "".join(
                entry("PARTICLE", turn, FIRE) for turn in turned) + "</Particles>", game)
            self.assertEqual(len(found["particles"]), 2, game)

    def test_the_same_file_twice_is_one(self):
        for game in GAMES:
            found = self.markers("<Files>" + 2 * entry("FILE", "", CHILD_FILE) + "</Files>",
                                 game, LAMP_CHILD)
            self.assertEqual((len(found["lights"]), len(found["particles"])), (1, 1), game)


class PlacedTests(unittest.TestCase):
    def test_a_mounted_turret_brings_its_lamp_and_effect(self):
        texts = {"data/b/root.cfg": "<Models></Models>", "data/b/turret.cfg": LAMP_CHILD}
        place = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 2.0, 5.0, 3.0, 1.0]
        found = collect(texts, "data/b/root.cfg", effects=True, **GAMES["1800"],
                        mounted=[("data/b/turret.cfg", place, None)])
        self.assertEqual([r["pos"] for kind in found.values() for r in kind],
                         [[2.0, 5.0, 3.0]] * 2)

    def test_what_a_joint_carries_brings_a_lamp_and_effect_that_follow_it(self):
        # 117 ships: the fire baskets of a hull piece go down with its half.
        texts = {"data/b/root.cfg": "<Models></Models>", "data/b/turret.cfg": LAMP_CHILD,
                 "data/b/loose.cfg": LAMP_CHILD}
        place = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 2.0, 5.0, 3.0, 1.0]
        joint = {"placement": 1, "name": "half", "carrier": True}
        found = collect(texts, "data/b/root.cfg", effects=True, **GAMES["117"], mounted=[
            ("data/b/turret.cfg", place, joint), ("data/b/loose.cfg", place, None)])
        for kind, records in found.items():
            self.assertEqual([record.get("joint") for record in records], [joint, None], kind)
            self.assertEqual(records[0]["local"][12:15], [2.0, 5.0, 3.0], kind)

    def test_a_carried_effect_stays_when_the_carrier_has_no_moving_joints(self):
        def kept(joint):
            emitter = SimpleNamespace(record={"joint": joint, "matrix": [0.0] * 16})
            effects = particle_assets.follow_joints(
                SimpleNamespace(emitters=[emitter]), SimpleNamespace(rigs=[]), [])
            return len(effects.emitters)

        joint = {"placement": 1, "name": "half"}
        self.assertEqual((kept({**joint, "carrier": True}), kept(joint)), (1, 0))

    def test_a_child_plays_its_own_sequence_in_117_and_its_parents_in_1800(self):
        # 117 mercators_group_01: the people play 251733505, the group 100691457.
        def texts(own, handed):
            track = ("<Track><TrackElement><Type>1</Type><ParticleID>0</ParticleID>"
                     "<StartTime>0</StartTime><EndTime>1000</EndTime></TrackElement></Track>")
            sequences = "".join(
                "<Config><ConfigType>SEQUENCE</ConfigType>"
                f"<SequenceID>{number}</SequenceID><Looped>1</Looped>{body}</Config>"
                for number, body in ((own, ""), (handed, track)))
            return {"data/b/root.cfg": "<Files>" + CHILD + "</Files>" + raising(1, handed),
                    "data/b/child.cfg": "<Particles>" + entry("PARTICLE", "", FIRE)
                                        + "</Particles><Sequences>" + sequences + "</Sequences>"}

        for game, handed in (("117", False), ("1800", True)):
            files = texts(3000, 1000)       # its own default is the work sequence
            with mock.patch("shader_sources.current_game", lambda game=game: game):
                record, = collect(files, "data/b/root.cfg", effects=True,
                                  **GAMES[game])["particles"]
                particle_playback.plan_runs([record], lambda path: files[path], 1000)
            self.assertNotIn("plays", record)
            self.assertIn("sequence 1000 starts" if handed else "sequence 3000 does not",
                          record["run"]["reason"], game)


if __name__ == "__main__":
    unittest.main()
