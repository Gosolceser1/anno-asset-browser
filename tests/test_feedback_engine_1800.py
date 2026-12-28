"""The 1800 feedback plan decoded from the exe: spawner, movement, record.

Rules: feedback_spawn_1800.py, feedback_motion.py, feedback_timeline.py,
feedback_state_1800.py. The numbers come from the installed Anno1800.exe;
without it the plan does not exist and those tests are skipped.
"""
import json
import math
import os
import random
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(__file__))

import actor_sounds  # noqa: E402
import clip_crossfade  # noqa: E402
import feedback_actors as fa  # noqa: E402
import feedback_constants_1800  # noqa: E402
from feedback_compile_1800 import Compiler, Pass  # noqa: E402
import building_floor_1800  # noqa: E402
import feedback_sources_1800  # noqa: E402
import feedback_spawn_1800  # noqa: E402
import feedback_spawn_1800 as spawn  # noqa: E402
import gl_viewer  # noqa: E402
import rdm_skin  # noqa: E402
import sequence_sounds  # noqa: E402
import shader_sources  # noqa: E402
from feedback_motion import MOVE, Mover, Piece, Planner, sample  # noqa: E402
from feedback_state_1800 import StateTable  # noqa: E402
from feedback_timeline import EngineTimeline, loop_clock  # noqa: E402
from test_feedback_actors import FARM, PATROL, element, loop  # noqa: E402

try:
    CONSTANTS = feedback_constants_1800.constants()
except Exception:  # noqa: BLE001 - no game on this machine
    CONSTANTS = None
needs_exe = unittest.skipUnless(CONSTANTS, "needs the installed Anno1800.exe")

WALKING = {"ForwardSpeed": 1.0, "Acceleration": 3.0, "Deceleration": 6.0, "TurnSpeed": 90.0,
           "TurnSpeedInPlace": 45.0, "TurnRadius": 3.0, "TurnDeceleration": 0.6,
           "TurnMovement": 100.0, "CurveSegmentDensity": "Medium",
           "ForcePrimitiveMovement": False}


# What feedback properties leave out (properties.xml).
DEFAULTS = {"create_chance": 100, "actor_count": 1, "max_actor_count": 1}


def sources():
    return spawn.Sources(variations=lambda guid: 3,
                         length=lambda guid, variation, sequence: 2000 if sequence > 0 else 0,
                         speed=lambda guid, variation, sequence: 1.0,
                         movement=lambda guid: WALKING)


SHOWN_FARM = FARM.replace("<Visible>0", "<Visible>1")


def plan(text, state=fa.WORK, seed=1, **options):
    return spawn.plan(fa.read(text, DEFAULTS), state, sources(), CONSTANTS,
                      random.Random(seed), **options)


def mover(**changes):
    values = dict(speed=1.0, acceleration=3.0, deceleration=-6.0, turn_speed=math.pi / 2,
                  turn_in_place=math.pi / 4, turn_radius=0.5, turn_slowdown=0.6,
                  turn_movement=100.0, arc_step=200, primitive=False)
    return Mover(**{**values, **changes})


class LoopClockTest(unittest.TestCase):
    def test_the_lead_is_seen_once(self):
        self.assertEqual([loop_clock(at, 10, 4) for at in (0, 9, 10, 15, 16)], [0, 9, 4, 9, 4])


def record():
    """Stands 1 s, walks 2 m in 2 s and fades out over the last second."""
    motion = [(0, 0, Piece(MOVE, 1000, (0, 0, 0), (0, 0, 0), 0.0)),
              (1000, 1000, Piece(MOVE, 2000, (0, 0, 0), (2, 0, 0), 0.0))]
    clips = [(0, 1000, 0), (1000, 2000, 1000)]
    opacity = [(0, 1.0), (2000, 1.0), (3000, 0.0)]
    return EngineTimeline(motion, clips, opacity, [(0, 1.0)], 1000, 3000)


class RecordTest(unittest.TestCase):
    def test_it_moves_and_repeats_after_the_lead(self):
        timeline = record()
        self.assertIsNone(timeline.delta(0.5))
        self.assertEqual(timeline.pose(2.0)[0], (1.0, 0.0, 0.0))
        self.assertEqual(timeline.pose(4.0)[0], timeline.pose(2.0)[0])

    def test_opacity_runs_straight(self):
        self.assertAlmostEqual(record().opacity_at(2.25), 0.75)

    def test_movements_name_the_walk(self):
        self.assertEqual(record().movements(), [(1.0, 3.0, "walk")])

    def test_transport_keeps_every_pose(self):
        copy = EngineTimeline.from_extras(json.loads(json.dumps(record().to_extras())))
        for tenth in range(60):
            self.assertEqual(copy.pose(tenth / 10), record().pose(tenth / 10))

    def test_clip_windows_carry_their_start(self):
        rows = record().cycle_extras()
        self.assertEqual([(row["at"], row["duration"], row["sequence"], row["since"], row["lead"])
                          for row in rows], [(0.0, 1.0, 1000, 0.0, 1.0), (1.0, 2.0, 2000, 1.0, 1.0)])


@needs_exe
class MovementTest(unittest.TestCase):
    def setUp(self):
        self.planner = Planner(CONSTANTS)

    def walk(self, points, **changes):
        return self.planner.plan(points, 0.0, None, 0.0, 0.0, mover(**changes))

    def test_a_walk_is_continuous_and_arrives(self):
        for primitive in (False, True):
            points = [(0.0, 0.0, 0.0), (6.0, 0.0, 0.0), (6.0, 0.0, 6.0)]
            pieces = self.walk(points, primitive=primitive)
            for piece, following in zip(pieces, pieces[1:]):
                self.assertLess(math.dist(piece.end, following.start), 1e-3)
            self.assertLess(math.dist(pieces[-1].end, points[-1]), 1e-3)

    def test_a_dropped_last_leg_still_turns_the_actor(self):
        compiler = Compiler(None, SimpleNamespace(mover=lambda *_a: mover()), self.planner,
                            None, (0.0, 0.0, 0.0), 0.0)
        compiler.done = Pass([], [], [], 0)
        compiler._walk([(0.0, 0.0, 0.0), (0.0, 0.0, 0.0005)], 1, 1.0, None, 0.0, 0.0)
        self.assertAlmostEqual(compiler.yaw, math.pi / 2, places=4)

    def test_the_corner_is_rounded_by_the_accelerated_walk(self):
        pieces = self.walk([(0.0, 0.0, 0.0), (6.0, 0.0, 0.0), (6.0, 0.0, 6.0)])
        nearest = min(math.dist(piece.end, (6.0, 0.0, 0.0)) for piece in pieces)
        self.assertGreater(nearest, 0.05)

    def test_it_speeds_up_instead_of_starting_at_full_speed(self):
        pieces = self.walk([(0.0, 0.0, 0.0), (20.0, 0.0, 0.0)])
        early = math.dist(sample(pieces, 100)[0], (0.0, 0.0, 0.0))
        middle = math.dist(sample(pieces, 8100)[0], sample(pieces, 8000)[0])
        self.assertLess(early, middle)


@needs_exe
class SpawnTest(unittest.TestCase):
    def test_every_dummy_gets_an_actor(self):
        result = plan(SHOWN_FARM)
        self.assertEqual([(actor.config, actor.dummy) for actor in result.actors],
                         [(0, "cattle_0"), (0, "cattle_1"), (1, "farmer_0")])

    def test_a_dummy_that_follows_the_ground_is_not_below_it(self):
        def height(mode, flags=0):
            text = SHOWN_FARM.replace(
                "<y>0.25</y><z>-1</z></Position>",
                "<y>-0.5</y><z>-1</z></Position>"
                f"<HeightAdaptationMode>{mode}</HeightAdaptationMode>")
            text = text.replace("<ActorCount>1", f"<RenderFlags>{flags}</RenderFlags><ActorCount>1")
            return plan(text).actors[-1].timeline.origin[1]
        self.assertEqual([height(3), height(1), height(3, flags=1)], [0.0, -0.5, -0.5])

    def test_a_missing_state_is_not_replaced_by_the_default_loops(self):
        self.assertEqual(plan(SHOWN_FARM, fa.SEQUENCE_TYPES.index("Riot")).actors, [])

    def test_the_same_seed_gives_the_same_performance(self):
        first, second = (plan(PATROL, fa.DEFAULT, seed=7) for _run in range(2))
        self.assertEqual([actor.timeline.to_extras() for actor in first.actors],
                         [actor.timeline.to_extras() for actor in second.actors])

    def test_a_patrol_moves(self):
        self.assertTrue(any(actor.timeline.moves for actor in plan(PATROL, fa.DEFAULT).actors))

    def test_a_forced_actor_replaces_the_random_one(self):
        guids = {actor.guid for actor in plan(SHOWN_FARM, forced_guid=1000136).actors
                 if actor.config == 0}
        self.assertEqual(guids, {1000136})


def meeting(first_loop0="", first_loop1="", second_loop0="", second_loop1=""):
    """Two actors, 2 s and 4 s a pass, with barrier 1 where asked."""
    def config(guid, before, inside, sequence):
        play = element(1, m_IdleSequenceID=sequence, MinPlayCount=1, MaxPlayCount=0,
                       MinPlayTime=sequence, MaxPlayTime=sequence)
        return ("<i><hasValue>1</hasValue><AssetVariationList><GuidVariationList>"
                f"CDATA[8 {guid} 0]</GuidVariationList></AssetVariationList>"
                "<FeedbackLoops><k>1</k><v>0</v></FeedbackLoops><SequenceDefinitions>"
                "<i><hasValue>1</hasValue>" + loop(0, visible=1, elements=before + play)
                + loop(1, visible=1, elements=inside + play)
                + "</i></SequenceDefinitions><ActorCount>1</ActorCount></i>")
    return ("<FeedbackDefinition><FeedbackConfigs>"
            + config(1, first_loop0, first_loop1, 2000)
            + config(2, second_loop0, second_loop1, 4000)
            + "</FeedbackConfigs></FeedbackDefinition>")


BARRIER = element(7, BarrierId=1)


@needs_exe
class HeightTest(unittest.TestCase):
    """HeightAdaptationMode on flat ground, 0x140cad270."""
    IFO = """<Info>
      <BuildBlocker><Position><xf>-1</xf><zf>0</zf></Position><Position><xf>1</xf><zf>1</zf></Position></BuildBlocker>
      <MeshHeightmap><StartPos><x>-1</x><y>0</y></StartPos><StepSize><x>1</x><y>1</y></StepSize>
        <Heightmap><Width>3</Width><Height>2</Height><Map>
          <i>0.2</i><i>0.4</i><i>-5</i><i>0.6</i><i>0.8</i><i>-5</i></Map></Heightmap>
      </MeshHeightmap></Info>"""

    def height(self, mode, y, x=0.0, z=0.0, floor=True):
        dummy = fa.Dummy("a", (x, y, z), 0.0, mode)
        grid = building_floor_1800.read(self.IFO) if floor else None
        return feedback_spawn_1800._stand(dummy, grid).position[1]

    def test_only_mode_2_stands_on_the_floor(self):
        self.assertAlmostEqual(self.height(2, 0.1), 0.5)        # 0x140cad680 adds both
        self.assertAlmostEqual(self.height(2, 0.1, x=-0.5, z=0.5), 0.6)
        self.assertEqual([self.height(mode, 0.1) for mode in (0, 1, 3, 4)], [0.1] * 4)

    def test_ground_below_or_above_the_object(self):
        def heights(ground):
            return [feedback_spawn_1800._stand(fa.Dummy("a", (0.0, 0.5, 0.0), 0.0, mode), None, ground).position[1]
                    for mode in (0, 1, 2, 3)]
        self.assertEqual(heights(-1.0), [0.5, -0.5, -0.5, 0.5])
        self.assertEqual(heights(1.0), [0.5, 1.5, 1.5, 1.0])

    def test_without_a_floor_there_is_the_ground(self):
        self.assertAlmostEqual(self.height(2, 0.1, x=1.0), 0.1)     # a -5 cell
        self.assertAlmostEqual(self.height(2, 0.1, x=9.0), 0.1)     # outside the blockers
        self.assertAlmostEqual(self.height(2, 0.1, floor=False), 0.1)

    def test_mode_3_never_sinks_into_the_ground(self):
        self.assertEqual([self.height(mode, -2.0) for mode in (0, 1, 3)], [-2.0, -2.0, 0.0])

    def test_unusable_grids(self):
        self.assertIsNone(building_floor_1800.read("<Info />"))
        self.assertIsNone(building_floor_1800.read(self.IFO.replace("<Width>3", "<Width>4")))

    def test_the_ifo_beside_the_cfg_is_read(self):
        browser = SimpleNamespace(entries={"a/b.ifo": (0, 0)}, _expand_anno_xml_closers=str,
                                  _read_bytes=lambda *pair: self.IFO.encode())
        read = building_floor_1800.read
        self.assertIsNotNone(feedback_sources_1800.ifo_floor(browser, "A/b.cfg", read))
        self.assertIsNone(feedback_sources_1800.ifo_floor(browser, "a/c.cfg", read))
        browser._read_bytes = lambda *pair: b"<Info>"
        self.assertIsNone(feedback_sources_1800.ifo_floor(browser, "a/b.cfg", read))


class BarrierTest(unittest.TestCase):
    def test_actors_that_meet_each_pass_share_one_period(self):
        result = plan(meeting(first_loop1=BARRIER, second_loop1=BARRIER))
        periods = {actor.timeline.length - actor.timeline.lead for actor in result.actors}
        self.assertEqual((len(result.actors), len(periods), result.waiting), (2, 1, 0))

    def test_random_actors_that_meet_repeat_together(self):
        def pause(low, high):
            return BARRIER + element(2, MinTime=low, MaxTime=high)
        result = plan(meeting(first_loop1=pause(0, 9000), second_loop1=pause(0, 7000)))
        records = {(actor.timeline.lead, actor.timeline.length) for actor in result.actors}
        self.assertEqual((len(result.actors), len(records)), (2, 1))

    def test_an_actor_missing_from_the_list_is_still_waited_for(self):
        result = plan(meeting(first_loop1=BARRIER, second_loop1=BARRIER), forced_guid=1)
        self.assertEqual((len(result.actors), result.waiting), (1, 1))

    def test_actors_that_meet_only_at_first_still_end(self):
        result = plan(meeting(first_loop0=BARRIER, second_loop0=BARRIER))
        self.assertEqual((len(result.actors), result.waiting), (2, 0))

    def test_an_actor_whose_partner_never_comes_waits(self):
        text = meeting(first_loop1=BARRIER + BARRIER, second_loop0=BARRIER)
        result = plan(text)
        self.assertEqual(len(result.actors), 2)
        self.assertGreater(result.waiting, 0)


class StateTest(unittest.TestCase):
    def table(self):
        table = StateTable()
        table.add(1, "Works", None, "")
        table.add(2, "Still", None, "<ModuleOwner><ModuleGUID>3</ModuleGUID></ModuleOwner>")
        table.add(3, "Still", None, "")
        table.add(4, "Works", None, "<ModuleOwner><ModuleGUID>5</ModuleGUID></ModuleOwner>")
        table.add(5, "Still", None, "<FeedbackController><DefaultActorVariation>99"
                                    "</DefaultActorVariation></FeedbackController>")
        table.add(6, "", 5, "")
        table.add_templates([("Works", "<Factory7/>"), ("Still", "<Building/>")],
                            "<DefaultFeedbackSequence>Default</DefaultFeedbackSequence>")
        return table

    def test_productive_buildings_and_their_modules_work(self):
        table = self.table()
        self.assertEqual([table.state([guid], (fa.WORK,), 0) for guid in (1, 2, 3, 4, 5)],
                         [fa.WORK, fa.DEFAULT, fa.DEFAULT, fa.WORK, fa.WORK])

    def test_a_state_the_fc_does_not_accept_is_not_shown(self):
        self.assertEqual(self.table().state([1], (), 0), fa.DEFAULT)

    def test_the_work_area_of_a_mine_works(self):
        table = self.table()
        table.add(7, "Works", None, "<Slot><SlotType>Clay</SlotType><WorkArea>3</WorkArea></Slot>")
        self.assertEqual(table.state([3], (), 1 << fa.WORK), fa.WORK)

    def test_the_forced_actor_is_inherited(self):
        self.assertEqual(self.table().forced_actor([6]), 99)


class SequenceTableTest(unittest.TestCase):
    def browser(self, text):
        return SimpleNamespace(
            _game_id=lambda: "1800", entries={"a/b.ifo": ("archive", "entry")},
            _read_bytes=lambda *_pair: text.encode(), _expand_anno_xml_closers=lambda xml: xml)

    def test_lengths_come_from_the_ifo(self):
        browser = self.browser("<Info><Sequence><Id>1000</Id><Duration>2433</Duration>"
                               "<Speed>1.5</Speed></Sequence></Info>")
        self.assertEqual(feedback_sources_1800.sequence_table(browser, "A/b.cfg"),
                         {1000: (2433, 1.5)})

    def test_no_ifo_gives_no_sequences(self):
        self.assertEqual(feedback_sources_1800.sequence_table(self.browser(""), "a/c.cfg"), {})


class ClipWindowTest(unittest.TestCase):
    """rdm_skin: windows on their own clocks, blended where they change."""

    def timing(self):
        windows = [{"clip": name, "start": start, "since": since,
                    "scale": 1.0, "sequence": name,
                    "timing": {"looped": True, "length": 0.0, "speed": 1.0, "scale": 1.0}}
                   for name, start, since in (("stand", 0.0, 0.0), ("walk", 2.0, 2.0),
                                              ("walk", 5.0, 2.0))]
        for window in windows:
            window["clip"] = SimpleNamespace(duration=4.0, tracks=(), name=window["clip"])
        return {"looped": True, "length": 8.0, "lead": 2.0, "blend": 0.5, "speed": 1.0,
                "starts": [window["start"] for window in windows], "clips": windows}

    def test_a_window_cut_by_visibility_keeps_its_phase(self):
        _clip, local = rdm_skin.sequence_pose(None, self.timing(), 5.5)
        self.assertAlmostEqual(local, 3.5)

    def test_the_lead_is_not_repeated(self):
        clip, _local = rdm_skin.sequence_pose(None, self.timing(), 8.5)
        self.assertEqual(clip.name, "walk")

    def test_the_old_clip_fades_after_a_change_only(self):
        self.assertEqual(self.shares(2.125), [("walk", 0.25), ("stand", 0.75)])
        self.assertEqual(self.shares(5.1), [("walk", 1.0)])
        self.assertEqual(self.shares(3.0), [("walk", 1.0)])

    def shares(self, seconds, **changes):
        return [(clip.name, round(share, 4)) for clip, _local, share
                in clip_crossfade.layers({**self.timing(), **changes}, seconds)]

    def record(self, *plays, length, lead):
        windows = [{"clip": SimpleNamespace(duration=100.0, tracks=(), name=name),
                    "start": start, "since": since, "scale": 1.0, "sequence": name,
                    "timing": {"looped": True, "length": 0.0, "speed": 1.0, "scale": 1.0}}
                   for name, start, since in plays]
        return {"looped": True, "length": length, "lead": lead, "blend": 0.5, "speed": 1.0,
                "starts": [window["start"] for window in windows], "clips": windows}

    def test_at_the_repeat_the_last_clip_fades_not_the_one_before_the_lead(self):
        timing = self.record(("a", 0.0, 0.0), ("b", 2.0, 2.0), ("c", 5.0, 5.0),
                             length=8.0, lead=2.0)
        new, old = clip_crossfade.layers(timing, 8.125)
        self.assertEqual((new[0].name, old[0].name, old[2]), ("b", "c", 0.75))
        self.assertAlmostEqual(old[1], 3.125)

    def test_a_clip_that_goes_on_over_the_repeat_keeps_its_clock(self):
        timing = self.record(("a", 0.0, 0.0), ("b", 4.0, 4.0), ("a", 6.0, 6.0),
                             length=8.0, lead=2.0)
        (clip, local, share), = clip_crossfade.layers(timing, 9.0)
        self.assertEqual((clip.name, local, share), ("a", 3.0, 1.0))

    def test_a_clip_replaced_while_it_fades_in_falls_from_its_weight(self):
        timing = self.record(("a", 0.0, 0.0), ("b", 2.0, 2.0), ("c", 2.25, 2.25),
                             length=8.0, lead=0.0)
        before = {clip.name: share for clip, _t, share in clip_crossfade.layers(timing, 2.2499)}
        after = {clip.name: share for clip, _t, share in clip_crossfade.layers(timing, 2.2501)}
        for name in "ab":
            self.assertAlmostEqual(before[name], after[name], places=2)

    def test_an_actor_that_appears_mid_fade_keeps_fading(self):
        timing = self.record(("a", 0.0, 0.0), ("b", 2.0, 2.0), ("b", 2.1, 2.0),
                             length=8.0, lead=0.0)
        self.assertEqual([clip.name for clip, *_rest in clip_crossfade.layers(timing, 2.2)],
                         ["b", "a"])

    def test_a_sequence_that_played_out_is_cut(self):
        timing = self.record(("a", 0.0, 0.0), ("b", 2.0, 2.0), length=8.0, lead=0.0)
        timing["clips"][0]["timing"].update(looped=False, length=2.0)
        self.assertEqual(len(clip_crossfade.layers(timing, 2.1)), 1)


class SoundTest(unittest.TestCase):
    def steps(self):
        return [{"at": 0.0, "duration": 3.0, "sequence": 1, "visible": False, "since": 0.0},
                {"at": 3.0, "duration": 4.0, "sequence": 1, "visible": True, "since": 0.0}]

    def test_a_sequence_that_ran_unseen_keeps_its_rhythm(self):
        runs = list(actor_sounds.sequence_runs(self.steps(), 7.0))
        self.assertEqual(runs, [(3.0, 7.0, 1, 0.0)])
        sequence = {"length": 2.0, "speed": 1.0, "looped": True,
                    "sounds": [{"guid": 5, "start": 0.5, "looped": False}]}
        starts = [row[1] for row in actor_sounds._run_sounds(3.0, 7.0, sequence, 0.0)]
        self.assertEqual(starts, [4.5, 6.5])

    def test_a_sound_of_the_lead_is_heard_once(self):
        def heard(start, until):
            cue = sequence_sounds.Cue(index=0, cfg="", guid=1, start=start, looped=False, length=10.0,
                                       speed=1.0, sequence_looped=True, lead=4.0)
            return sequence_sounds._crossings(cue, start, 0.0, until)
        self.assertEqual(heard(1.0, 30.0), [1.0])
        self.assertEqual(heard(5.0, 20.0), [5.0, 11.0, 17.0])


class FadeTest(unittest.TestCase):
    def test_the_pattern_is_read_from_the_shipped_function(self):
        text = ("void DitheredClip(float2 screenPos, float alpha, bool invert)\n"
                "{ float2x2 m = { screenPos.x, 0.7, screenPos.y, 0.3 }; }")
        self.assertEqual(shader_sources.dither_pattern("dither-test", read=lambda *_a: text),
                         (0.3, -0.7))

    def test_both_vertex_shaders_give_an_opacity(self):
        for source in (gl_viewer._VERTEX_SHADER, gl_viewer._SKINNED_VERTEX_SHADER):
            self.assertIn("out float v_opacity;", source)


if __name__ == "__main__":
    unittest.main()
