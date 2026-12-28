"""Which of an 1800 object's sound lists play with its sequence, and what the
game parameters do to them (emitter_sounds, wwise_curves, wwise_bank)."""
import os
import struct
import sys
import unittest
import xml.etree.ElementTree as ET
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))

import emitter_index  # noqa: E402
import emitter_sounds  # noqa: E402
import engine_runtime  # noqa: E402
import sequence_sounds  # noqa: E402
import sounds_117  # noqa: E402
import sounds_1800  # noqa: E402
import wwise_bank  # noqa: E402
import wwise_curves  # noqa: E402

NUMBERS = SimpleNamespace(death=2, work=3, productivity=11, speed=22, working=100.0)
IDS = {"default": 0, "idle01": 1000, "death01": 1005, "work01": 3000, "walk01": 2000}
SHIP = {"sequence": "walk01", "speed": 5.5}


class PlayingTest(unittest.TestCase):
    def test_a_ship_sails_idles_and_sinks(self):
        idle = emitter_sounds.playing(NUMBERS, IDS, 1000, SHIP)
        self.assertEqual((idle.loops, idle.once), (("ActiveSounds",), ()))
        self.assertEqual(idle.values, {11: 0.0, 22: 0.0})
        sailing = emitter_sounds.playing(NUMBERS, IDS, 2000, SHIP)
        self.assertEqual(sailing.loops, ("ActiveSounds", "VehicleSounds/MovementStart"))
        self.assertEqual(sailing.values[22], 5.5)
        sinking = emitter_sounds.playing(NUMBERS, IDS, 1005, SHIP)
        self.assertEqual((sinking.loops, sinking.once), ((), ("DestroySounds",)))

    def test_a_building_works_only_in_its_work_sequence(self):
        self.assertEqual(emitter_sounds.playing(NUMBERS, IDS, 3000).values, {11: 100.0})
        self.assertEqual(emitter_sounds.playing(NUMBERS, IDS, 1000).values, {11: 0.0})
        self.assertEqual(emitter_sounds.playing(NUMBERS, IDS, None).values, {11: 0.0})

    def test_without_the_engine_numbers_the_loop_still_plays(self):
        self.assertEqual(emitter_sounds.playing(None, IDS, 1005).loops, ("ActiveSounds",))

    @unittest.skipUnless(engine_runtime.installed_root("1800"), "Anno 1800 is not installed")
    def test_the_installed_exe_names_the_sequences_and_parameters(self):
        numbers = emitter_sounds.rules()
        self.assertEqual((numbers.death, numbers.work, numbers.working), (6, 55, 100.0))
        self.assertEqual((numbers.productivity, numbers.speed), (4245494245, 2607609335))


class CurveTest(unittest.TestCase):
    def test_a_layer_is_silent_until_its_value_is_reached(self):
        working = wwise_curves.Curve(11, wwise_curves.VOLUME, wwise_curves.SCALING_DB,
                                     ((0.0, -1.0, 4), (5.0, 0.0, 9), (200.0, 0.0, 4)))
        self.assertEqual(working.at(0.0), wwise_curves.SILENT_DB)
        self.assertEqual(working.at(100.0), 0.0)
        self.assertAlmostEqual(working.at(2.5), -6.0206, 3)

    def test_shapes_start_and_end_on_their_points(self):
        for shape in range(9):
            points = ((0.0, 2.0, shape), (4.0, 10.0, 4))
            self.assertAlmostEqual(wwise_curves.interpolate(points, 0.0), 2.0)
            self.assertAlmostEqual(wwise_curves.interpolate(points, 4.0 - 1e-9), 10.0, 5)
        self.assertEqual(wwise_curves.interpolate(((0.0, 2.0, 9), (4.0, 10.0, 4)), 3.9), 2.0)

    def test_values_outside_a_curve_take_its_end(self):
        points = ((1.0, 2.0, 4), (4.0, 10.0, 4))
        self.assertEqual([wwise_curves.interpolate(points, at) for at in (0, 9)], [2.0, 10.0])


def _curve(prop, points):
    return (struct.pack("<IBBBIBH", 11, 0, 2, prop, 1, 2, len(points))
            + b"".join(struct.pack("<ffI", *point) for point in points))


class BankCurveTest(unittest.TestCase):
    """A bank event with an idle and a working layer (an 1800 factory loop)."""

    IDLE = ((0.0, 0.0, 9), (5.0, -1.0, 9), (200.0, -1.0, 4))
    WORK = ((0.0, -1.0, 9), (5.0, 0.0, 9), (200.0, 0.0, 4))

    def _layer(self):
        body = struct.pack("<I", 2) + struct.pack("<II", 1, 2)
        body += struct.pack("<I", 2)
        for number, child, points in ((90, 1, self.IDLE), (91, 2, self.WORK)):
            body += struct.pack("<IH", number, 1) + _curve(0, points)
            body += struct.pack("<IBIII", 0, 0, 1, child, 0)
        return body + b"\0"

    def _objects(self):
        with mock.patch.object(wwise_bank, "_node_base",
                                        lambda _reader: {"props": {}, "ranged": {},
                                                         "parent": 0, "bus": 0, "curves": []}):
            node = wwise_bank._parse_layer(wwise_bank.Reader(self._layer()))
        sound = {"type": wwise_bank.HIRC_SOUND, "props": {}, "ranged": {}, "parent": 3,
                 "stream_type": 0, "plugin": 0}
        return {1: dict(sound, id=1, source_id=101), 2: dict(sound, id=2, source_id=102),
                3: dict(node, id=3, type=wwise_bank.HIRC_LAYER),
                4: {"id": 4, "type": wwise_bank.HIRC_ACTION, "props": {}, "target": 3,
                    "action_type": wwise_bank.ACTION_PLAY, "ranged": {}},
                5: {"id": 5, "type": wwise_bank.HIRC_EVENT, "actions": [4]}}

    def _sounds(self, values):
        bank = SimpleNamespace(objects=self._objects())
        (_delay, layer), = wwise_bank.event_playback([bank], 5, values=values)[0]
        return [voice.sound_id for voice in layer]

    def test_only_the_layer_that_is_heard_is_kept(self):
        self.assertEqual(self._sounds({11: 0.0}), [1])
        self.assertEqual(self._sounds({11: 100.0}), [2])
        self.assertEqual(self._sounds(None), [1, 2])


TEMPLATES = b"""<Templates><Group><Template><Name>Ship</Name><Properties>
<Walking><ForwardSpeed>3</ForwardSpeed></Walking>
<SoundEmitter><DestroySounds><Item><Sound>7</Sound></Item></DestroySounds></SoundEmitter>
</Properties></Template></Group></Templates>"""
PROPERTIES = b"""<Properties><DefaultValues><Walking><WalkSequence>walk01</WalkSequence>
<ForwardSpeed>1</ForwardSpeed></Walking></DefaultValues></Properties>"""


class InheritanceTest(unittest.TestCase):
    def setUp(self):
        self.index = {"base": {2: 1}, "template_of": {1: "Ship"}, "emitters":
                      {1: {"ActiveSounds": [5]}}, "walking": {2: {"speed": 4.0}},
                      **sounds_1800.build_template_index(TEMPLATES, PROPERTIES)}

    def test_lists_come_from_the_base_then_the_template(self):
        self.assertEqual(sounds_1800.emitter_sounds(self.index, 2, "ActiveSounds"), ([5], 1))
        self.assertEqual(sounds_1800.emitter_sounds(self.index, 2, "DestroySounds"),
                         ([7], "template"))

    def test_a_list_takes_the_place_of_the_inherited_one(self):
        for game, rules in (("1800", sounds_1800), ("117", sounds_117)):
            with self.subTest(game=game):
                own = rules.emitter_lists(ET.fromstring(
                    "<Values><SoundEmitter><ActiveSounds /><DestroySounds><Item><VectorElement>"
                    "<InheritedIndex>1</InheritedIndex></VectorElement></Item>"
                    "<Item><Sound>9</Sound></Item></DestroySounds></SoundEmitter></Values>"))
                index = {"base": {2: 1}, "emitters": {
                    1: {"ActiveSounds": [5], "DestroySounds": [6, 7]}, 2: own}}
                self.assertEqual(rules.emitter_sounds(index, 2, "ActiveSounds"), ([], None))
                self.assertEqual(rules.emitter_sounds(index, 2, "DestroySounds"), ([7, 9], 2))
                self.assertEqual(emitter_index.emitter_kinds(index, 2), ["DestroySounds"])

    def test_the_walk_is_the_asset_over_its_template_over_the_defaults(self):
        self.assertEqual(sounds_1800.asset_walking(self.index, 1),
                         {"sequence": "walk01", "speed": 3.0})
        self.assertEqual(sounds_1800.asset_walking(self.index, 2)["speed"], 4.0)
        self.assertIsNone(sounds_1800.asset_walking(self.index, 9))


class StartCueTest(unittest.TestCase):
    def test_wreck_sounds_start_with_the_sequence(self):
        cue, = sequence_sounds.start_cues("a.cfg", "", 1005, [7], first=3)
        self.assertEqual((cue.index, cue.guid, cue.start, cue.looped), (3, 7, 0.0, False))


if __name__ == "__main__":
    unittest.main()
