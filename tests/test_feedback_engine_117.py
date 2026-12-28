"""Anno 117's own feedback rules, apart from Anno 1800's.

Rules: feedback_compile_117.py, feedback_spawn_117.py, feedback_state_117.py.
The numbers come from the installed Anno117.exe; without the game those tests
are skipped.
"""
import math
import random
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import building_floor_117  # noqa: E402
import feedback_actors as fa  # noqa: E402
import feedback_compile_1800  # noqa: E402
import feedback_constants_117  # noqa: E402
import feedback_spawn_1800  # noqa: E402
import feedback_spawn_117  # noqa: E402
from feedback_compile_117 import Compiler  # noqa: E402
from feedback_compile_1800 import Aborted  # noqa: E402
from feedback_motion import Mover  # noqa: E402
from feedback_random_117 import Dice  # noqa: E402
from feedback_spawn_117 import Planner, Track  # noqa: E402
from feedback_state_117 import StateTable  # noqa: E402
from sequence_events import Event  # noqa: E402

try:
    CONSTANTS = feedback_constants_117.constants()
except Exception:  # noqa: BLE001 - no game on this machine
    CONSTANTS = None
needs_exe = unittest.skipUnless(CONSTANTS, "needs the installed Anno117.exe")

STILL = Mover(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 275, False)
WALKER = Mover(1.0, 3.0, -6.0, math.pi, math.pi, 1.0, 0.6, 100.0, 275, True)


def element(kind, **fields):
    return fa.Element(kind, {name: str(value) for name, value in fields.items()})


def loop(*elements):
    return fa.Loop("", "", fa.NO_SEQUENCE, True, list(elements))


def compiler(document=None, mover=WALKER, owned=(), event=None, seed=1):
    actor = SimpleNamespace(
        mover=lambda *_a: mover, event=lambda _number: event,
        sequence_ms=lambda sequence: 1000 if sequence in owned else 0)
    return Compiler(document, actor, Planner(CONSTANTS), Dice(random.Random(seed), CONSTANTS),
                    (0.0, 0.0, 0.0), 0.0)


@needs_exe
class SequenceEventTest(unittest.TestCase):
    PLAY = element(fa.ELEMENT_PLAY, SequenceEventID=135, m_SequenceIds="CDATA[4 5]")

    def shown(self, **options):
        done = compiler(**options).compile(loop(self.PLAY))
        return done and done.events[0][2][0]

    def test_the_event_decides_and_the_files_list_is_not_read(self):
        self.assertEqual(self.shown(owned={5, 7}, event=Event(((7, 100.0),), 1)), 7)

    def test_only_what_the_actor_has_is_drawn(self):
        event = Event(((7, 90.0), (8, 10.0)), 1)
        self.assertEqual({self.shown(owned={8}, event=event, seed=seed) for seed in range(20)}, {8})

    def test_probability_weighs_the_draw(self):
        event = Event(((7, 90.0), (8, 10.0)), 1)
        drawn = [self.shown(owned={7, 8}, event=event, seed=seed) for seed in range(500)]
        self.assertTrue(420 < drawn.count(7) < 480, drawn.count(7))

    def test_the_default_or_no_loop_at_all(self):
        event = Event(((7, 100.0),), 1)
        self.assertEqual(self.shown(owned={1}, event=event), 1)
        self.assertIsNone(self.shown(owned={5}, event=event))
        self.assertIsNone(self.shown(owned={5}, event=None))


@needs_exe
class ElementTest(unittest.TestCase):
    def test_an_actor_without_movement_snaps_round(self):
        turn = element(fa.ELEMENT_TURN, TurnAngleF=1.0)
        self.assertEqual(compiler(mover=STILL).compile(loop(turn)).ms, CONSTANTS.event_ms)

    def test_a_group_gives_a_random_dummy(self):
        dummies = [fa.Dummy(name, (x, 0.0, 0.0), 0.0) for name, x in (("a_1", 3.0), ("a_2", 5.0))]
        document = fa.Document({}, {}, [], groups=[([], []), (dummies, [])])
        walk = element(fa.ELEMENT_WALK, DummyGroup="CDATA[12 1 1 -1]", UseTargetDummyDirection=0)
        ends = {compiler(document, seed=seed).compile(loop(walk)).pieces[-1].end[0]
                for seed in range(20)}
        self.assertEqual(ends, {3.0, 5.0})

    def test_a_missing_group_ends_the_loop(self):
        document = fa.Document({}, {}, [], groups=[([], [])])
        walk = element(fa.ELEMENT_WALK, DummyGroup="CDATA[12 1 4 -1]")
        self.assertIsNone(compiler(document).compile(loop(walk)))

    def test_speed_factors(self):
        gait = compiler()._gait
        self.assertAlmostEqual(gait(element(fa.ELEMENT_WALK, SpeedFactor=2048))[1], 0.5)
        self.assertAlmostEqual(gait(element(fa.ELEMENT_RANDOM_WALK))[1], 0.2, places=6)

    def test_stops_on_a_spline_are_not_built(self):
        with self.assertRaises(Aborted):
            compiler()._run([element(fa.ELEMENT_SPLINE_STOPS)])

    def test_movement_values(self):
        track = SimpleNamespace(constants=CONSTANTS)
        self.assertEqual(Track._movement(track, 1.0, None), STILL)
        made = Track._movement(track, 0.5, {
            "BaseSpeed": 2.0, "Acceleration": 3.0, "Deceleration": 6.0, "RotationSpeed": 180.0,
            "SpotTurnRotationSpeed": 0.0, "TurnCornerRadius": 3.0, "TurnDecelerationFactor": 0.6,
            "RotateWhileMovingFactor": 100.0, "primitive": True})
        self.assertEqual((made.speed, made.deceleration, made.primitive), (1.0, -6.0, True))
        self.assertAlmostEqual(made.turn_in_place, math.pi, places=5)

    def test_1800_keeps_its_own_rules(self):
        shared = feedback_compile_1800.Compiler
        self.assertIs(shared.ACTIONS[fa.ELEMENT_PLAY], shared._play_listed)
        self.assertIn(fa.ELEMENT_SPLINE_STOPS, shared.ACTIONS)
        self.assertEqual((shared.SPLINE_FROM_HERE, shared.RANDOM_DIRECTION), (False, True))


class HeightTest(unittest.TestCase):
    """HeightAdaptationMode on flat ground, 0x14339b8e0."""
    IFO = """<Info>
      <BuildBlocker><Position><xf>-1</xf></Position><Position><xf>1</xf><zf>1</zf></Position></BuildBlocker>
      <MeshHeightmap><StartPos><x>-1</x><y>0</y></StartPos><StepSize><x>1</x><y>1</y></StepSize>
        <Heightmap><Width>3</Width><Height>2</Height><Map>
          <i><Height>0.2</Height></i><i><Height>0.4</Height></i><i />
          <i><Height>0.6</Height></i><i><Height>0.8</Height></i><i /></Map></Heightmap>
      </MeshHeightmap></Info>"""
    EMPTY = -5.0

    def setUp(self):
        self.floor = building_floor_117.read(self.IFO, self.EMPTY)

    def height(self, mode, y, x=0.0, z=0.0, floor=True):
        dummy = fa.Dummy("a", (x, y, z), 0.0, mode)
        return feedback_spawn_117.stand(dummy, self.floor if floor else None).position[1]

    def test_the_floor_is_read_between_its_cells(self):
        self.assertAlmostEqual(self.floor.height(-0.5, 0.0), 0.3)       # x along a row
        self.assertAlmostEqual(self.floor.height(-1.0, 0.5), 0.4)       # z from row to row
        self.assertAlmostEqual(self.floor.height(-0.5, 0.5), 0.5)
        self.assertAlmostEqual(self.floor.height(0.0, 1.0), 0.8)        # held at the edge

    def test_no_floor_outside_the_build_blockers(self):
        self.assertIsNone(self.floor.height(1.1, 0.0))
        self.assertIsNone(self.floor.height(0.0, -0.1))

    def test_two_blockers_count_as_one_rectangle(self):
        gate = self.IFO.replace("</Info>", "<BuildBlocker><Position><xf>4</xf><zf>1</zf></Position>"
                                           "</BuildBlocker></Info>")
        self.assertIsNotNone(building_floor_117.read(gate, self.EMPTY).height(2.5, 0.5))

    def test_only_mode_2_stands_on_the_floor(self):
        self.assertAlmostEqual(self.height(2, 0.1), 0.5)
        self.assertEqual([self.height(mode, 0.1) for mode in (0, 1, 3)], [0.1] * 3)

    def test_ground_below_or_above_the_object(self):
        def heights(ground):
            return [feedback_spawn_117.stand(fa.Dummy("a", (0.0, 0.5, 0.0), 0.0, mode), None, ground).position[1]
                    for mode in (0, 1, 2, 3)]
        self.assertEqual(heights(-1.0), [0.5, -0.5, -0.5, 0.5])
        self.assertEqual(heights(1.0), [0.5, 1.5, 1.5, 1.0])

    def test_without_a_floor_there_is_the_ground(self):
        self.assertAlmostEqual(self.height(2, 0.1, x=1.0), 0.1)         # an empty cell
        self.assertAlmostEqual(self.height(2, 0.1, x=9.0), 0.1)
        self.assertAlmostEqual(self.height(2, 0.1, floor=False), 0.1)

    def test_mode_3_never_sinks_into_the_ground(self):
        self.assertEqual([self.height(mode, -2.0) for mode in (0, 1, 3)], [-2.0, -2.0, 0.0])

    def test_unusable_grids(self):
        self.assertIsNone(building_floor_117.read("<Info />", self.EMPTY))
        self.assertIsNone(building_floor_117.read(
            self.IFO.replace("<Width>3", "<Width>4"), self.EMPTY))

    def test_the_dummies_of_groups_stand_too(self):
        low = fa.Dummy("a", (0.0, -2.0, 0.0), 0.0, 3)
        document = fa.Document({"a": low}, {}, [], groups=[([], [([low], [])])])
        done = feedback_spawn_1800._on_flat_ground(
            document, lambda dummy: feedback_spawn_117.stand(dummy, None))
        self.assertEqual(done.groups[0][1][0][0][0].position[1], 0.0)
        self.assertEqual(done.dummies["a"].position[1], 0.0)

    @needs_exe
    def test_the_empty_cell_comes_from_the_exe(self):
        self.assertEqual(CONSTANTS.no_floor, self.EMPTY)


class StateTest(unittest.TestCase):
    NAMES = SimpleNamespace(race_track="RaceTrack", monument_event="MonumentEventBuilding",
                            movement_feedback="MovementFeedback", music_hall="MusicHall")
    ACCEPTED = 0x91

    def state(self, block="", valid=(1,), template="<Properties />"):
        table = StateTable(self.NAMES)
        table.add(5, "T", None, block)
        table.add_templates([("T", template)], "")
        return table.state([5], valid, self.ACCEPTED)

    def test_everything_works_when_its_script_lists_work(self):
        self.assertEqual(self.state(), fa.WORK)
        self.assertEqual(self.state(valid=()), fa.DEFAULT)

    def test_what_rests(self):
        self.assertEqual(self.state(template="<RaceTrack />"), fa.DEFAULT)
        self.assertEqual(self.state("<GUIType>MusicHall</GUIType>"), fa.DEFAULT)
        self.assertEqual(self.state("<MonumentEventBuilding />",
                                    template="<GUIType>MusicHall</GUIType>"), fa.WORK)

    def test_properties_come_from_parents_and_templates(self):
        table = StateTable(self.NAMES)
        table.add(5, "", 6, "")
        table.add(6, "T", None, "")
        table.add_templates([("T", "<MovementFeedback />")], "")
        self.assertTrue(table.has(5, "MovementFeedback"))
        self.assertFalse(table.has(5, "RaceTrack"))


class ActorListTest(unittest.TestCase):
    """The second form of the actor list exists in Anno 117 only."""
    TEXT = ("<FeedbackDefinition><FeedbackConfigs><i><hasValue>1</hasValue><AssetVariationList>"
            "<AssetVariations><i><hasValue>1</hasValue><GuidVariation><pair1>52033</pair1>"
            "<pair2>-1</pair2></GuidVariation><AssetGroupId>0</AssetGroupId></i>"
            "</AssetVariations></AssetVariationList></i></FeedbackConfigs></FeedbackDefinition>")

    def actors(self, game):
        with mock.patch.object(fa.shader_sources, "current_game", return_value=game):
            return fa.read(self.TEXT, {"actor_count": 1}).configs[0].actors

    def test_each_game_reads_its_own_form(self):
        self.assertEqual(self.actors("117"), [(52033, -1)])
        self.assertEqual(self.actors("1800"), [])


if __name__ == "__main__":
    unittest.main()
