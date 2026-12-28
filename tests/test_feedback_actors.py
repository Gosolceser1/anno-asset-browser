"""Feedback actors (.fc workers and animals): placement and their loop.

Users: "can we get feed back workers for everything like its devs preplaced
them animated", "some things are flying ... fix the placements of all
feedbacks", then "keep improving animations of feedbacks. we have to fully
port it like its in gamefiles".

Rules: app/feedback_actors.py - the decode of the 1800
spawner sub_140ed4ab0 and placer 0x140ed52a0, plus the element timeline read
from both executables (element classes and their duration rules, see that
module's docstring). A held tool follows its hand with
S(t) * S(bind)^-1 (rdm_skin.CompositeRig followers); S(t) alone placed it a
second time by the actor's own placement.
"""
import json
import math
import random
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import feedback_actors as fa  # noqa: E402
import package_glb  # noqa: E402
import rdm_skin  # noqa: E402
import timetables  # noqa: E402


def dummy(name, x, y, z, rotation_y):
    return (f"<i><hasValue>1</hasValue><Name>{name}</Name><Position><x>{x}</x><y>{y}</y>"
            f"<z>{z}</z></Position><RotationY>{rotation_y}</RotationY></i>")


def loop(number, *, dummy_name="", group="", sequence=-1, visible=0, elements=""):
    return (f"<Loop{number}><hasValue>1</hasValue><DefaultState><DummyName>{dummy_name}</DummyName>"
            f"<SequenceID>{sequence}</SequenceID><Visible>{visible}</Visible>"
            f"<StartDummyGroup>{group}</StartDummyGroup></DefaultState>"
            f"<ElementContainer><Elements>{elements}</Elements></ElementContainer></Loop{number}>")


def element(kind, **fields):
    return ("<i><hasValue>1</hasValue>" + f"<elementType>{kind}</elementType>"
            + "".join(f"<{k}>{v}</{k}>" for k, v in fields.items()) + "</i>")


SHOW = element(6, ShowObject=1)
SHOW_FADED = element(6, ShowObject=1, FadingMode=2, TimeOffset=30)

# Shaped like 1800 agriculture_02.fc: cattle multiplied by their dummies,
# one farmer whose loop starts with no sequence and then works (3002).
FARM = (
    "<DummyRoot><hasValue>1</hasValue><Name></Name><Groups>"
    "<i><hasValue>1</hasValue><Name>cattle</Name><Groups></Groups><Dummies>"
    + dummy("cattle_0", 1, 0, 2, 0) + dummy("cattle_1", -1, 0, 2, math.pi / 2)
    + "</Dummies></i>"
    "<i><hasValue>1</hasValue><Name>farmer</Name><Groups></Groups><Dummies>"
    + dummy("farmer_0", 0.5, 0.25, -1, 0) + "</Dummies></i>"
    "</Groups></DummyRoot>"
    "<FeedbackDefinition><FeedbackConfigs>"
    "<i><hasValue>1</hasValue><AssetVariationList><GuidVariationList>CDATA[16 1000135 0 1000136 -1]"
    "</GuidVariationList></AssetVariationList>"
    "<FeedbackLoops><k>0</k><v>0</v><k>1</k><v>0</v></FeedbackLoops><SequenceDefinitions>"
    "<i><hasValue>1</hasValue>"
    + loop(0, group="cattle", sequence=1000, elements=element(9, m_MinScaleFactor=0.5,
                                                              m_MaxScaleFactor=0.5) + SHOW)
    + loop(1, dummy_name="cattle_0", group="cattle", sequence=1000)
    + "</i></SequenceDefinitions><ActorCount>1</ActorCount>"
    "<MultiplyActorByDummyCount>cattle</MultiplyActorByDummyCount></i>"
    "<i><hasValue>1</hasValue><AssetVariationList><GuidVariationList>CDATA[8 1000128 0]"
    "</GuidVariationList></AssetVariationList>"
    "<FeedbackLoops><k>0</k><v>0</v><k>1</k><v>1</v></FeedbackLoops><SequenceDefinitions>"
    "<i><hasValue>1</hasValue>" + loop(0, visible=1) + "</i>"
    "<i><hasValue>1</hasValue>"
    + loop(1, dummy_name="farmer_0", elements=SHOW + element(
        0, WalkSequence=2000) + element(1, m_IdleSequenceID=3002))
    + "</i></SequenceDefinitions><ActorCount>1</ActorCount>"
    "<MultiplyActorByDummyCount></MultiplyActorByDummyCount></i>"
    "</FeedbackConfigs></FeedbackDefinition>")


class PlanTest(unittest.TestCase):
    def setUp(self):
        self.actors = fa.plan(fa.read(FARM), fa.WORK).actors

    def test_one_cattle_per_dummy_and_one_farmer(self):
        self.assertEqual([(a.config, a.dummy) for a in self.actors],
                         [(0, "cattle_0"), (0, "cattle_1"), (1, "farmer_0")])

    def test_actor_list_is_shared_out(self):
        self.assertEqual([a.guid for a in self.actors[:2]], [1000135, 1000136])

    def test_dummy_position_turn_and_scale(self):
        second = self.actors[1].matrix
        self.assertEqual(second[12:15], [-1.0, 0.0, 2.0])
        # RotationY 90 degrees, scale 0.5 (element 9): the engine's
        # z' = x sin a + z cos a (0x140ed6140) takes local +X to +Z.
        self.assertAlmostEqual(second[0], 0.0, places=6)
        self.assertAlmostEqual(second[2], 0.5, places=6)
        self.assertAlmostEqual(second[5], 0.5, places=6)

    def test_no_default_sequence_plays_the_first_element_sequence(self):
        self.assertEqual(self.actors[0].sequence_id, 1000)
        self.assertEqual(self.actors[2].sequence_id, 2000)

    def test_without_work_loop_the_default_one_is_used(self):
        idle = fa.plan(fa.read(FARM), fa.SEQUENCE_TYPES.index("Riot")).actors
        self.assertEqual(len(idle), 3)

    def test_paths_and_variations(self):
        self.assertEqual(fa.fc_path("Data/A/b.cfg"), "data/a/b.fc")
        self.assertEqual(fa.fc_path("data/a/b.prp"), "")
        self.assertEqual(fa.variation_index(-1, 3), (2 ** 32 - 1) % 3)
        self.assertEqual(fa.variation_index(4, 3), 1)

    def test_intro_dummy_places_when_loop1_names_none(self):
        """canalbridge_01 config 0: Loop0 names walk_0, Loop1 nothing."""
        bridge = FARM.replace(
            "<Loop1><hasValue>1</hasValue><DefaultState><DummyName>farmer_0</DummyName>",
            loop(0, dummy_name="farmer_0", visible=1)
            + "<Loop1><hasValue>1</hasValue><DefaultState><DummyName></DummyName>")
        farmer = fa.plan(fa.read(bridge), fa.WORK).actors[-1]
        self.assertEqual(farmer.dummy, "farmer_0")
        self.assertAlmostEqual(farmer.matrix[12], 0.5)


def translation(x, y, z):
    return [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, x, y, z, 1.0]


# Shaped like 117 institution_01.fc: walkers whose repeating loop is a patrol
# between waypoint dummies, with idles, a turn, a wait, a branch, a show/hide
# pair and a scale element.
PATROL_LOOP1 = (
    element(0, WalkSequence=950, SpeedFactorF=0.5, StartDummy="walkies_0",
            TargetDummy="walkies_1", WalkFromCurrentPosition=1,
            UseTargetDummyDirection=1)
    + element(1, m_IdleSequenceID=900, MinPlayTime=2000, MaxPlayTime=2000,
              MinPlayCount=0, MaxPlayCount=0, ResetStartTime=0)
    + element(0, WalkSequence=950, SpeedFactorF=0.5, StartDummy="",
              TargetDummy="walkies_2", WalkFromCurrentPosition=1,
              UseTargetDummyDirection=0)
    + element(10, TurnToDummy="rotator_0", TurnAngleF=0, TurnSequence=970)
    + element(2, MinTime=500, MaxTime=500)
    + element(3, BranchList=(
        "<i><pair1>100</pair1><pair2><hasValue>1</hasValue><Elements>"
        + element(0, WalkSequence=950, SpeedFactorF=0.5, StartDummy="",
                  TargetDummy="walkies_0", WalkFromCurrentPosition=1)
        + element(9, m_MinScaleFactor=0.8, m_MaxScaleFactor=0.8)
        + "</Elements></pair2></i>"))
)

PATROL = "".join((
    "<DummyRoot><hasValue>1</hasValue><Name></Name><Groups>",
    "<i><hasValue>1</hasValue><Name>walkies</Name><Groups></Groups><Dummies>",
    dummy("walkies_0", 0.0, 1.0, 0.0, 0.5),
    dummy("walkies_1", 2.0, 1.0, 0.0, 0.5),
    dummy("walkies_2", 2.0, 1.0, 3.0, 1.5),
    "</Dummies></i>",
    "<i><hasValue>1</hasValue><Name>rotator</Name><Groups></Groups><Dummies>",
    dummy("rotator_0", 2.0, 1.0, -1.0, 0.0),
    "</Dummies></i></Groups></DummyRoot>",
    "<FeedbackDefinition><FeedbackConfigs><i><hasValue>1</hasValue>",
    "<AssetVariationList><GuidVariationList>CDATA[16 7001 0 7002 -1]</GuidVariationList>",
    "</AssetVariationList><FeedbackLoops><k>0</k><v>0</v></FeedbackLoops>",
    "<SequenceDefinitions><i><hasValue>1</hasValue>",
    loop(0, group="walkies", sequence=0, visible=0,
         elements=element(1, m_IdleSequenceID=900, MinPlayTime=1000, MaxPlayTime=1000,
                          MinPlayCount=0, MaxPlayCount=0, ResetStartTime=0) + SHOW_FADED),
    loop(1, dummy_name="walkies_0", group="walkies", sequence=0, visible=1,
         elements=PATROL_LOOP1),
    loop(2, group="walkies", sequence=0, visible=1,
         elements=element(1, m_IdleSequenceID=900, MinPlayTime=1000, MaxPlayTime=1000)
         + element(6, ShowObject=0, FadingMode=2, TimeOffset=30)),
    "</i></SequenceDefinitions><ActorCount>2</ActorCount>",
    "<MultiplyActorByDummyCount>walkies</MultiplyActorByDummyCount></i>",
    "</FeedbackConfigs></FeedbackDefinition>",
))


class StrayControlByteTest(unittest.TestCase):
    """1800 dlc12 dam_construction_state_01.fc ships a \\x01 after a dummy's
    </y>; the whole document failed to parse and its actors were lost."""

    def test_a_stray_control_byte_is_skipped(self):
        dirty = FARM.replace("</y>", "</y>\x01", 1)
        self.assertNotEqual(dirty, FARM)
        self.assertEqual(fa.read(dirty), fa.read(FARM))


class HeldToolTest(unittest.TestCase):
    """A placed actor (joint world includes its placement at x=5)."""

    def rig(self):
        placed = translation(5.0, 0.0, 0.0)
        rig = rdm_skin.SkinRig(["hand"], [-1], [placed],
                               [rdm_skin.mat_inverse(translation(0.0, 1.0, 0.0))])
        return rdm_skin.CompositeRig([rig], (), [(0, 0)])

    def test_follower_is_identity_in_bind_pose(self):
        composite = self.rig()
        matrices = composite.sample(None, 0.0)
        for got, want in zip(matrices[composite.follower_base], rdm_skin.IDENTITY):
            self.assertAlmostEqual(got, want, places=9)

    def test_joint_slot_itself_carries_the_placement(self):
        # Why the tool flew: binding to this slot moved it by +5 again.
        self.assertAlmostEqual(self.rig().sample(None, 0.0)[0][12], 5.0)


class ElementDecodeTest(unittest.TestCase):
    """What the .fc reader takes from an element (engine field names)."""

    def setUp(self):
        self.document = fa.read(PATROL)
        self.loop = self.document.configs[0].definitions[0][1]

    def test_walk_fields_are_read(self):
        walk = self.loop.elements[0]
        self.assertEqual(walk.kind, fa.ELEMENT_WALK)
        self.assertEqual(walk.fields["WalkSequence"], "950")
        self.assertEqual(walk.fields["TargetDummy"], "walkies_1")
        self.assertEqual(walk.fields["SpeedFactorF"], "0.5")

    def test_branches_keep_their_weight_and_elements(self):
        branch = self.loop.elements[5]
        self.assertEqual(branch.kind, fa.ELEMENT_BRANCH)
        self.assertEqual([weight for weight, _branch in branch.branches], [100])
        self.assertEqual([item.kind for item in branch.branches[0][1]],
                         [fa.ELEMENT_WALK, fa.ELEMENT_SCALE])

    def test_a_show_element_carries_its_fade(self):
        show = self.document.configs[0].definitions[0][2].elements[1]
        self.assertEqual((show.kind, show.fields["ShowObject"]), (fa.ELEMENT_SHOW, "0"))
        self.assertEqual(show.fields["FadingMode"], "2")

    def test_every_loop_keeps_its_default_state(self):
        loops = self.document.configs[0].definitions[0]
        self.assertEqual([loop.visible for loop in loops], [False, True, True])
        self.assertEqual([loop.sequence_id for loop in loops], [0, 0, 0])
        self.assertEqual(loops[1].start_group, "walkies")


class TimelineTest(unittest.TestCase):
    """The loop an actor plays: walks, idles, turns, shows and scale."""

    def setUp(self):
        self.actors = fa.plan(fa.read(PATROL), fa.WORK).actors
        self.actor = self.actors[0]
        self.timeline = self.actor.timeline
        # The timeline starts with Loop0 (the intro); its clock is absolute.
        self.offset = self.timeline.intro_length

    def at(self, seconds):
        """A point *seconds* into the repeating loop."""
        return self.offset + seconds

    def test_one_actor_per_dummy_in_the_multiply_group(self):
        self.assertEqual([actor.dummy for actor in self.actors],
                         ["walkies_0", "walkies_1", "walkies_2"])

    def test_the_loop_is_the_patrol_in_file_order(self):
        self.assertEqual([step.kind for step in self.timeline.steps],
                         ["walk", "idle", "walk", "turn", "wait", "walk", "scale"])

    def test_steps_follow_each_other_without_gaps(self):
        for previous, following in zip(self.timeline.steps, self.timeline.steps[1:]):
            self.assertAlmostEqual(previous.at + previous.duration, following.at, places=9)
        self.assertAlmostEqual(self.timeline.loop,
                               self.timeline.steps[-1].at + self.timeline.steps[-1].duration,
                               places=9)

    def test_a_walk_lasts_its_distance_over_speed_times_the_base_speed(self):
        walk = self.timeline.steps[0]
        # walkies_0 (0, 1, 0) -> walkies_1 (2, 1, 0), 0.5 * 5 m/s.
        self.assertAlmostEqual(walk.duration, 2.0 / (0.5 * fa.WALK_SPEED_METRES_PER_SECOND),
                               places=9)
        self.assertEqual(walk.position, (0.0, 1.0, 0.0))
        self.assertEqual(walk.end_position, (2.0, 1.0, 0.0))
        self.assertEqual(walk.sequence, 950)

    def test_walk_from_current_position_continues_from_the_last_target(self):
        second = self.timeline.steps[2]
        self.assertEqual(second.position, (2.0, 1.0, 0.0))
        self.assertEqual(second.end_position, (2.0, 1.0, 3.0))
        self.assertAlmostEqual(second.duration, 3.0 / (0.5 * 5.0), places=9)

    def test_an_idle_and_a_wait_last_their_own_times(self):
        self.assertAlmostEqual(self.timeline.steps[1].duration, 2.0, places=9)
        self.assertAlmostEqual(self.timeline.steps[4].duration, 0.5, places=9)

    def test_a_turn_faces_the_dummy_at_the_engine_turn_rate(self):
        turn = self.timeline.steps[3]
        # From (2, 1, 3) to rotator_0 (2, 1, -1): -Z -> yaw = atan2(-4, 0) = -pi/2.
        # actor_matrix applies Ry(-yaw) = Ry(+pi/2), mapping +X to (0, 0, -1).
        self.assertAlmostEqual(math.remainder(turn.end_yaw + math.pi / 2, 2 * math.pi), 0.0,
                               places=9)
        self.assertLessEqual(abs(turn.end_yaw - turn.yaw), math.pi + 1e-9)
        self.assertAlmostEqual(turn.duration,
                               abs(turn.end_yaw - turn.yaw) / fa.TURN_RADIANS_PER_SECOND,
                               places=9)

    def test_a_turn_takes_the_short_way_at_the_asset_turn_speed(self):
        element = fa.Element(fa.ELEMENT_TURN, {"TurnAngleF": str(-3 * math.pi / 2)})
        token = fa._TURN_SPEED.set(math.radians(45.0))
        try:
            steps, _cursor = fa._walk_elements([element], None, None, (0.0, 0.0, 0.0),
                                               0.0, 1.0, 0.0)
        finally:
            fa._TURN_SPEED.reset(token)
        # A 270 degree turn is a 90 degree turn the other way: 2 s at 45/s.
        self.assertAlmostEqual(steps[0].end_yaw, math.pi / 2, places=9)
        self.assertAlmostEqual(steps[0].duration, 2.0, places=9)

    def test_the_branch_walk_and_scale_are_planned_in_place(self):
        walk, scale = self.timeline.steps[5], self.timeline.steps[6]
        self.assertEqual(walk.end_position, (0.0, 1.0, 0.0))
        self.assertAlmostEqual(walk.duration, math.dist((2, 1, 3), (0, 1, 0)) / 2.5, places=9)
        self.assertAlmostEqual(scale.scale, 0.8, places=9)

    def test_a_walk_faces_the_direction_it_travels(self):
        first = self.timeline.steps[0]  # (0, 1, 0) -> (2, 1, 0): +X
        self.assertAlmostEqual(first.end_yaw, 0.0, places=9)
        second = self.timeline.steps[2]  # (2, 1, 0) -> (2, 1, 3): +Z
        # +Z -> yaw = atan2(dz, dx) = +pi/2; Ry(-yaw) maps +X to (0, 0, +1).
        self.assertAlmostEqual(second.end_yaw, math.pi / 2, places=9)
        # Halfway through the 90-degree turn-in walk leg, the actor already
        # faces end_yaw rather than sliding sideways until the end of the leg.
        mid = self.timeline.delta(self.at(second.at + second.duration / 2))
        expected = second.end_yaw - self.timeline.origin_yaw
        self.assertAlmostEqual(mid[0], math.cos(expected), places=6)
        self.assertAlmostEqual(mid[2], math.sin(expected), places=6)
        # The short way round: never more than half a turn.
        for step in self.timeline.steps:
            self.assertLessEqual(abs(step.end_yaw - step.yaw), math.pi + 1e-9)

    def test_an_actor_that_starts_turned_stands_and_faces_where_the_file_says(self):
        # 1800 factory_01's engineer starts at RotationY 4.5: its path was
        # drawn rotated about the start, 4.6 outside the plot.
        import mesh_viewer
        start = fa.Dummy("start", (2.0, 0.0, -1.0), 2.1)
        heading = math.atan2(3.0, -1.0)
        walk = fa.Step(0.0, 4.0, "walk", position=start.position,
                       end_position=(1.0, 0.0, 2.0), yaw=heading, end_yaw=heading)
        timeline = fa.Timeline([walk], 4.0, origin=start.position,
                               origin_yaw=start.rotation_y)
        extras = package_glb.actor_node_extras(fa.ActorPlayback(None, timeline))
        frame, inverse = mesh_viewer.feedback_frame(extras)
        moved = mesh_viewer._mat_mul(frame, mesh_viewer._mat_mul(timeline.delta(2.0), inverse))
        drawn = mesh_viewer._mat_mul(moved, fa.actor_matrix(start, 1.0))
        expected = fa.actor_matrix(fa.Dummy("", (1.5, 0.0, 0.5), heading), 1.0)
        for got, want in zip(drawn, expected):
            self.assertAlmostEqual(got, want, places=9)

    def test_a_timeline_keeps_the_files_start_angle(self):
        wait = fa.Element(fa.ELEMENT_TURN, {"TurnAngleF": "0.5"})
        loop = fa.Loop("a", "", 1000, True, [wait])
        timeline = fa.build_timeline(None, loop, placement=fa.Dummy("a", (0.0, 0.0, 0.0), 1.25))
        self.assertAlmostEqual(timeline.origin_yaw, 1.25)
        self.assertAlmostEqual(timeline.steps[0].end_yaw, 1.75)

    def test_a_scale_span_draws_a_factor_in_its_range(self):
        element_fields = {"m_MinScaleFactor": "0.5", "m_MaxScaleFactor": "1.5"}
        drawn = [fa._scale_of(element_fields, random.Random(seed)) for seed in range(60)]
        self.assertTrue(all(0.5 <= value <= 1.5 for value in drawn))
        self.assertGreater(len({round(value, 3) for value in drawn}), 40)
        fixed = {"m_MinScaleFactor": "0.8", "m_MaxScaleFactor": "0.8"}
        self.assertEqual(fa._scale_of(fixed, random.Random(1)), 0.8)

    def test_a_still_actor_stands_at_its_placement(self):
        self.assertIsNone(self.timeline.delta(self.at(0.0)))
        # ... while a walking one is away from it.
        self.assertNotEqual(self.timeline.delta(self.at(0.4)), None)

    def test_the_delta_walks_from_the_origin_to_the_target(self):
        walk = self.timeline.steps[0]
        half = self.timeline.delta(self.at(walk.at + walk.duration / 2))
        self.assertAlmostEqual(half[12], 1.0, places=6)  # halfway to x=2
        self.assertAlmostEqual(half[14], 0.0, places=6)
        end = self.timeline.delta(self.at(walk.at + walk.duration))
        self.assertAlmostEqual(end[12], 2.0, places=6)
        self.assertAlmostEqual(end[14], 0.0, places=6)

    def test_the_delta_stays_non_singular_and_bounded(self):
        span = self.timeline.loop
        for step in range(41):
            delta = self.timeline.delta(self.at(span * step / 40.0))
            if delta is None:
                continue
            self.assertEqual(len(delta), 16)
            # An axis-aligned, uniformly scaled transform: Y is untouched and
            # the XZ basis keeps its length (the actor's scale).
            self.assertEqual([delta[index] for index in (1, 3, 4, 6, 7, 9, 11)],
                             [0.0] * 7)
            self.assertAlmostEqual(math.hypot(delta[0], delta[2]), delta[5], places=6)
            self.assertGreater(delta[5], 0.0)
            self.assertLessEqual(abs(delta[12]) + abs(delta[14]), 6.0)

    def test_a_scale_step_scales_the_actor_from_its_step_on(self):
        scale = self.timeline.steps[-1]
        before = self.timeline.delta(self.at(scale.at - 0.1))
        after = self.timeline.delta(self.at(scale.at + scale.duration / 2.0))
        self.assertAlmostEqual(before[5], 1.0, places=6)
        self.assertAlmostEqual(after[5], 0.8, places=6)

    def test_sampling_wraps_with_the_preview_cycle(self):
        cycle = self.timeline.cycle_length
        self.assertAlmostEqual(cycle, self.timeline.intro_length + self.timeline.loop,
                               places=9)
        every = list(self.timeline.intro) + list(self.timeline.steps)
        for step in range(20):
            seconds = cycle * step / 20.0
            found = self.timeline.step_at(seconds)
            self.assertIn(found, every)
            self.assertIs(found, self.timeline.step_at(seconds + cycle))

    def test_the_intro_leads_the_preview_cycle(self):
        self.assertEqual([step.kind for step in self.timeline.intro], ["idle", "show"])
        self.assertAlmostEqual(self.timeline.intro_length, 2.2, places=9)
        self.assertTrue(self.timeline.loop_repeat)
        self.assertTrue(self.timeline.intro_repeat)  # a preview cycle
        # The intro is not part of the repeating loop itself.
        self.assertEqual([step.kind for step in self.timeline.steps][0], "walk")
        self.assertEqual(self.timeline.step_at(0.5).kind, "idle")
        self.assertEqual(self.timeline.step_at(self.at(0.5)).kind, "walk")

    def test_the_engine_mode_plays_the_intro_once(self):
        document = fa.read(PATROL)
        loops = document.configs[0].definitions[0]
        timeline = fa.build_timeline(document, loops[1], seed=1, placement=None,
                                     intro_loop=loops[0])
        self.assertFalse(timeline.intro_repeat)
        self.assertEqual([step.kind for step in timeline.intro], ["idle", "show"])
        # Intro once, then the loop for ever (late times never reach the intro).
        self.assertEqual(timeline.step_at(0.5).kind, "idle")
        self.assertIn(timeline.step_at(timeline.intro_length + 0.5).kind, ("walk", "idle"))
        self.assertIn(timeline.step_at(500.0).kind, ("walk", "idle", "turn", "wait", "scale"))

    def test_the_cycle_windows_carry_the_intro_then_the_shifted_loop(self):
        entries = self.timeline.cycle_extras()
        self.assertEqual([entry["kind"] for entry in entries][:2], ["idle", "show"])
        self.assertAlmostEqual(entries[2]["at"],
                               self.timeline.steps[0].at + self.timeline.intro_length,
                               places=6)
        # The browser reads the loop length off the last window: intro + loop.
        self.assertAlmostEqual(entries[-1]["at"] + entries[-1]["duration"],
                               self.timeline.cycle_length, places=6)

    def test_a_show_fade_ramps_the_actor_in(self):
        timeline = fa.Timeline(
            [fa.Step(0.0, 0.5, "show", visible=False),
             fa.Step(0.5, fa.FADE_SECONDS, "show", visible=True,
                     fade=fa.FADE_SECONDS)], 2.0)
        self.assertEqual(timeline.delta(0.4), [0.0] * 16)  # hidden
        start = timeline.delta(0.5)
        middle = timeline.delta(0.5 + fa.FADE_SECONDS / 2)
        self.assertAlmostEqual(start[5], 0.0, places=6)
        self.assertAlmostEqual(middle[5], 0.5, places=6)
        self.assertIsNone(timeline.delta(0.5 + fa.FADE_SECONDS))  # fully shown

    def test_a_show_that_changes_nothing_takes_the_fade_time_but_does_not_ramp(self):
        show = self.timeline.intro[1]
        self.assertEqual(show.kind, "show")
        self.assertTrue(show.visible)  # already visible: nothing to fade
        self.assertEqual(show.fade, 0.0)
        self.assertAlmostEqual(show.duration, fa.FADE_SECONDS, places=9)

    def test_a_hide_hides_the_steps_after_it(self):
        document = fa.read(PATROL)
        hide = fa.Element(fa.ELEMENT_SHOW, {"ShowObject": "0", "FadingMode": "2"})
        idle = fa.Element(fa.ELEMENT_IDLE, {"m_IdleSequenceID": "900",
                                           "MinPlayTime": "1000"})
        loop = fa.Loop("", "", 0, True, [hide, idle])
        timeline = fa.build_timeline(document, loop, seed=2, placement=None)
        self.assertFalse(timeline.steps[0].visible)
        self.assertFalse(timeline.steps[1].visible)  # the idle stays hidden
        self.assertEqual(timeline.delta(1.5), [0.0] * 16)

    def test_a_hidden_step_with_a_fade_shrinks_then_vanishes(self):
        timeline = fa.Timeline([fa.Step(0.0, 2.4, "show", visible=False,
                                        fade=fa.FADE_SECONDS)], 2.4)
        self.assertIsNone(timeline.delta(0.0))  # full scale: identity
        self.assertAlmostEqual(timeline.delta(0.6)[5], 0.5, places=6)
        self.assertEqual(timeline.delta(1.3), [0.0] * 16)

    def test_an_outro_plays_once_and_holds_when_the_loop_does_not_repeat(self):
        timeline = fa.Timeline(
            [fa.Step(0.0, 1.0, "walk", position=(0.0, 0.0, 0.0),
                     end_position=(1.0, 0.0, 0.0))], 1.0, loop_repeat=False,
            outro=[fa.Step(0.0, 1.0, "walk", position=(1.0, 0.0, 0.0),
                           end_position=(2.0, 0.0, 0.0)),
                   fa.Step(1.0, 1.0, "show", visible=False, position=(2.0, 0.0, 0.0),
                           end_position=(2.0, 0.0, 0.0))])
        self.assertAlmostEqual(timeline.total_length, 3.0, places=9)
        self.assertAlmostEqual(timeline.delta(0.5)[12], 0.5, places=6)
        self.assertAlmostEqual(timeline.delta(1.5)[12], 1.5, places=6)
        self.assertEqual(timeline.delta(2.5), [0.0] * 16)  # the outro hides it
        self.assertEqual(timeline.delta(30.0), [0.0] * 16)  # ... and holds
        timeline.loop_repeat = True
        self.assertAlmostEqual(timeline.delta(1.5)[12], 0.5, places=6)  # loops

    def test_hidden_steps_collapse_the_actor(self):
        timeline = fa.Timeline([fa.Step(0.0, 1.0, "show", visible=False)], 1.0)
        self.assertEqual(timeline.delta(0.5), [0.0] * 16)

    def test_a_branch_with_no_winning_roll_contributes_nothing(self):
        branch = fa.Element(fa.ELEMENT_BRANCH, {}, [(40, [fa.Element(fa.ELEMENT_IDLE, {
            "m_IdleSequenceID": "900", "MinPlayTime": "1000"})])])
        loop = fa.Loop("", "", 0, True, [branch])
        document = fa.read(PATROL)
        steps = [fa.build_timeline(document, loop, seed=seed) for seed in range(40)]
        built = [timeline for timeline in steps if timeline is not None]
        self.assertTrue(built)
        self.assertTrue(any(timeline is None for timeline in steps))

    def test_the_same_seed_plans_the_same_timeline(self):
        first = fa.plan(fa.read(PATROL), fa.WORK)
        second = fa.plan(fa.read(PATROL), fa.WORK)
        self.assertEqual([actor.timeline.to_extras() for actor in first.actors],
                         [actor.timeline.to_extras() for actor in second.actors])

    def test_extras_round_trip(self):
        restored = fa.Timeline.from_extras(self.timeline.to_extras())
        self.assertEqual([step.kind for step in restored.steps],
                         [step.kind for step in self.timeline.steps])
        self.assertEqual([step.kind for step in restored.intro],
                         [step.kind for step in self.timeline.intro])
        self.assertAlmostEqual(restored.intro_length, self.timeline.intro_length, places=5)
        for seconds in (0.0, 0.6, 2.2, 3.3, 6.0, 7.0):
            before, after = self.timeline.delta(seconds), restored.delta(seconds)
            self.assertEqual(before is None, after is None)
            for got, want in zip(after or (), before or ()):
                self.assertAlmostEqual(got, want, places=5)

    def test_extras_stay_readable_without_phases(self):
        data = self.timeline.to_extras()
        for key in ("intro", "outro"):
            data.pop(key, None)
        data.pop("loopRepeat", None)
        restored = fa.Timeline.from_extras(data)
        self.assertIsNotNone(restored)
        self.assertEqual(restored.intro, [])
        self.assertTrue(restored.loop_repeat)

    def test_the_loop_duration_matches_the_steps(self):
        self.assertAlmostEqual(
            sum(step.duration for step in self.timeline.steps),
            self.timeline.loop, places=9)

    def test_the_clip_sequence_is_the_one_the_loop_plays_longest(self):
        # The three walks (3.4 s) cover more of the loop than the 2 s idle.
        self.assertEqual(self.actor.clip_sequence, 950)
        self.assertEqual(self.actor.sequence_id, 950)  # the first element's
        # A loop that idles most of its time plays the idle clip instead.
        idle = fa.Timeline([fa.Step(0.0, 20.0, "idle", 900),
                            fa.Step(20.0, 2.0, "walk", 950, position=(0.0, 0.0, 0.0),
                                    end_position=(1.0, 0.0, 0.0))], 22.0)
        self.assertEqual(idle.dominant_sequence(), 900)
        self.assertEqual(idle.sequences(), [900, 950])

    def test_the_actor_plans_movement_and_the_engine_time_base(self):
        self.assertTrue(self.actor.plans_movement)
        self.assertGreater(self.timeline.loop, 5.0)


# A spline: the actor's DefaultState names the SplineData entry instead of a
# dummy (the engine's second resolver), and a type 4 element walks it.
SPLINE_POINTS = [(0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 0.0, 2.0), (0.0, 0.0, 3.0)]
SPLINE_PATROL = "".join((
    "<DummyRoot><hasValue>1</hasValue><Name></Name><Groups>",
    "<i><hasValue>1</hasValue><Name>walkies</Name><Groups></Groups><Dummies>",
    dummy("walkies_0", 0.0, 0.0, 0.0, 0.0),
    "</Dummies></i></Groups></DummyRoot>",
    "<SplineData><k>kid and dog</k><v><hasValue>1</hasValue>",
    "<Name>kid and dog</Name><SegmentLength>0.25</SegmentLength>",
    "<ControlPoints>",
    "".join(f"<i><x>{x}</x><y>{y}</y><z>{z}</z></i>" for x, y, z in SPLINE_POINTS),
    "</ControlPoints><ApproximationPoints>",
    "".join(f"<i><x>{x}</x><y>{y}</y><z>{z}</z></i>" for x, y, z in SPLINE_POINTS),
    "</ApproximationPoints></v></SplineData>",
    "<FeedbackDefinition><FeedbackConfigs><i><hasValue>1</hasValue>",
    "<AssetVariationList><GuidVariationList>CDATA[8 7101 0]</GuidVariationList>",
    "</AssetVariationList><FeedbackLoops><k>0</k><v>0</v></FeedbackLoops>",
    "<SequenceDefinitions><i><hasValue>1</hasValue>",
    loop(1, dummy_name="kid and dog", sequence=0, visible=1, elements=element(
        4, SplineName="kid and dog", WalkSequence=950, SpeedFactorF=1,
        MoveToSplineStart=0, FollowBackwards=0)),
    "</i></SequenceDefinitions><ActorCount>1</ActorCount>",
    "<MultiplyActorByDummyCount></MultiplyActorByDummyCount></i>",
    "</FeedbackConfigs></FeedbackDefinition>",
))


class SplineTest(unittest.TestCase):
    """SplineData: the second placement resolver and the type 4 walk."""

    def setUp(self):
        self.document = fa.read(SPLINE_PATROL)
        self.plan = fa.plan(self.document, fa.WORK)

    def test_the_spline_points_are_read(self):
        spline = self.document.splines["kid and dog"]
        self.assertEqual([tuple(point) for point in spline.points], SPLINE_POINTS)
        self.assertAlmostEqual(spline.segment_length, 0.25, places=9)
        self.assertEqual(spline.start()[0], SPLINE_POINTS[0])

    def test_a_name_that_is_not_a_dummy_places_the_actor_on_the_spline(self):
        actor = self.plan.actors[0]
        self.assertEqual(actor.dummy, "kid and dog")
        self.assertEqual(self.plan.skipped, [])
        self.assertEqual(actor.matrix[12:15], [0.0, 0.0, 0.0])
        # The facing is the first segment's: +X, a placement angle of 0.
        self.assertAlmostEqual(actor.matrix[0], 1.0, places=6)
        self.assertAlmostEqual(actor.matrix[2], 0.0, places=6)

    def test_a_spline_walk_is_one_path_step_over_the_polyline(self):
        step = self.plan.actors[0].timeline.steps[0]
        self.assertEqual(step.kind, "walk")
        self.assertEqual(step.sequence, 950)
        self.assertGreaterEqual(len(step.path), 2)
        self.assertEqual(tuple(step.path[0]), SPLINE_POINTS[0])
        self.assertEqual(tuple(step.path[-1]), SPLINE_POINTS[-1])
        length = sum(math.dist(a, b) for a, b in zip(step.path, step.path[1:]))
        self.assertAlmostEqual(step.duration,
                               length / (1.0 * fa.WALK_SPEED_METRES_PER_SECOND), places=6)

    def test_the_actor_follows_the_path_and_faces_it(self):
        timeline = self.plan.actors[0].timeline
        step = timeline.steps[0]
        quarter = timeline.delta(step.at + step.duration * 0.25)
        # A quarter of the way along the polyline is on the first leg (+X).
        self.assertGreater(quarter[12], 0.5)
        self.assertAlmostEqual(quarter[14], 0.0, places=6)
        end = timeline.delta(step.at + step.duration * 0.999)
        # Within a centimetre of the polyline's last point.
        self.assertLess(abs(end[12] - SPLINE_POINTS[-1][0]), 0.02)
        self.assertLess(abs(end[14] - SPLINE_POINTS[-1][2]), 0.02)
        # The last segment heads (-2, 0, +1) -> -X/+Z: local +X (column 0:
        # end[0], end[2]) must match the normalized direction of travel.
        self.assertAlmostEqual(end[0], -2.0 / math.sqrt(5.0), places=6)
        self.assertAlmostEqual(end[2], 1.0 / math.sqrt(5.0), places=6)

    def test_a_missing_spline_walks_nothing(self):
        # sub_140cadd30 finds no points; 0x14402fd40 needs two to walk.
        element = fa.Element(fa.ELEMENT_SPLINE, {"SplineName": "nowhere",
                                                 "WalkSequence": "950"})
        loop = fa.Loop("", "", 0, True, [element])
        timeline = fa.build_timeline(self.document, loop, seed=1)
        self.assertIsNone(timeline)  # no steps: the actor stands still



class ViewerFeedbackTest(unittest.TestCase):
    """The viewer moves a placed actor through its skin's root joints."""

    def build(self, extras):
        document = {
            "asset": {"version": "2.0", "extras": {"annoRdaPackage": {
                "requestedPlacements": 1, "mergedPlacements": 1}}},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [
                {"matrix": translation(10.0, 0.0, 0.0), "children": [1],
                 "extras": {"annoRdaPackageInstance": True, "placementIndex": 1,
                            "sourceRdm": "a.rdm", "ownerCfg": "a.cfg",
                            "annoSequence": 950, "annoFeedback": extras}},
                {"name": "root", "children": [2]},
                {"mesh": 0, "skin": 0},
            ],
            "meshes": [{"primitives": [{"attributes": {
                "POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2}}]}],
            "skins": [{"joints": [1], "inverseBindMatrices": 3}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"},
                {"bufferView": 1, "componentType": 5121, "count": 3, "type": "VEC4"},
                {"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC4"},
                {"bufferView": 3, "componentType": 5126, "count": 1, "type": "MAT4"},
            ],
            "bufferViews": [],
            "buffers": [{"byteLength": 0}],
        }
        blob = b""
        for data in (struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0),
                     struct.pack("<12B", 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
                     struct.pack("<12f", 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0),
                     struct.pack("<16f", 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)):
            start = len(blob)
            blob += data + b"\0" * ((-len(data)) % 4)
            document["bufferViews"].append(
                {"buffer": 0, "byteOffset": start, "byteLength": len(data)})
        document["buffers"] = [{"byteLength": len(blob)}]
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = Path(folder.name) / "actor.glb"
        path.write_bytes(_glb_bytes(document, blob))
        import mesh_viewer
        return mesh_viewer.GlbModel(str(path))

    def timeline(self):
        return fa.Timeline(
            [fa.Step(0.0, 1.0, "walk", 950, "walkies_0", "walkies_1",
                     (0.0, 0.0, 0.0), (2.0, 0.0, 0.0), 0.0, 0.0),
             fa.Step(1.0, 1.0, "idle", 900,
                     position=(2.0, 0.0, 0.0), end_position=(2.0, 0.0, 0.0)),
             fa.Step(2.0, 1.0, "show", visible=False)],
            3.0)

    def model(self):
        model = self.build(self.timeline().to_extras())
        self.assertEqual(len(model._feedback_parts), 1)
        return model

    def joint_x(self, model):
        return model.skin.rigs[0].sample(None, 0.0)[0][12]

    def test_the_actor_starts_at_its_placement(self):
        model = self.model()
        model.step_feedback_actors(0.0, {})
        self.assertAlmostEqual(self.joint_x(model), 10.0, places=6)

    def test_a_walk_moves_the_actor_along_its_leg(self):
        model = self.model()
        model.step_feedback_actors(0.5, {})
        self.assertAlmostEqual(self.joint_x(model), 11.0, places=6)
        model.step_feedback_actors(1.0, {})
        self.assertAlmostEqual(self.joint_x(model), 12.0, places=6)
        model.step_feedback_actors(1.5, {})
        self.assertAlmostEqual(self.joint_x(model), 12.0, places=6)

    def test_a_hidden_step_collapses_the_actor(self):
        model = self.model()
        model.step_feedback_actors(2.5, {})
        self.assertEqual(model.skin.rigs[0].sample(None, 0.0)[0], [0.0] * 16)

    def test_the_clock_wraps_without_running_away(self):
        model = self.model()
        for seconds in (0.0, 0.5, 1.5, 2.5, 3.0, 3.5, 30.0):
            model.step_feedback_actors(seconds, {})
            x = self.joint_x(model)
            self.assertTrue(0.0 <= x <= 12.1, (seconds, x))
        model.step_feedback_actors(0.5, {})
        self.assertAlmostEqual(self.joint_x(model), 11.0, places=6)

    def test_a_mirrored_placement_walks_mirrored(self):
        # package_glb conjugates a placement by the X mirror and the part
        # keeps its own mirror root, so +2 m on the object's X is -2 m in
        # package space (it was +2: actors walked the wrong way).
        import mesh_viewer
        extras = package_glb.actor_node_extras(
            fa.ActorPlayback(None, self.timeline(), None, translation(10.0, 0.0, 0.0)),
            mirror=True)
        frame, inverse = mesh_viewer.feedback_frame(extras)
        moved = mesh_viewer._mat_mul(mesh_viewer._mat_mul(
            frame, translation(2.0, 0.0, 0.0)), inverse)
        self.assertAlmostEqual(moved[12], -2.0, places=6)
        self.assertAlmostEqual(moved[0], 1.0, places=6)

    def test_a_model_with_a_turn_of_its_own_faces_where_it_walks(self):
        # 117 horse_01.cfg turns its MODEL a quarter (Rotation.y -0.707107,
        # Rotation.w 0.707107): the mesh lies along Z. The drawn horse went
        # sideways, because that turn was taken for its owner object's.
        import mesh_viewer
        own_turn = package_glb.orient_matrix(
            "<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
            "<Rotation.y>-0.707107</Rotation.y><Rotation.w>0.707107</Rotation.w>"
            "</Config></Transformer>")
        start = fa.Dummy("start", (1.0, 0.0, 1.0), 0.0)
        for heading in (0.0, 1.1, -2.4):
            end = (1.0 + 4.0 * math.cos(heading), 0.0, 1.0 + 4.0 * math.sin(heading))
            walk = fa.Step(0.0, 4.0, "walk", position=start.position, end_position=end,
                           yaw=heading, end_yaw=heading)
            timeline = fa.Timeline([walk], 4.0, origin=start.position, origin_yaw=0.0)
            owner = translation(5.0, 0.0, 7.0)
            placed = package_glb.mul_mat4(
                owner, package_glb.mul_mat4(fa.actor_matrix(start, 1.0), own_turn))
            for mirror in (False, True):
                extras = package_glb.actor_node_extras(
                    fa.ActorPlayback(None, timeline, None, owner), mirror)
                frame = mesh_viewer.feedback_frame(extras)
                drawn = [package_glb.mul_mat4(
                    mesh_viewer._in_frame(timeline.delta(seconds), frame),
                    package_glb.mul_mat4(package_glb.MIRROR_X, placed) if mirror else placed)
                    for seconds in (1.0, 2.0)]
                step = [drawn[1][axis] - drawn[0][axis] for axis in (12, 14)]
                front = [-drawn[1][8], -drawn[1][10]]       # the mesh's -Z
                self.assertAlmostEqual(math.hypot(*step), 1.0, places=6)
                self.assertAlmostEqual(step[0], front[0], places=5)
                self.assertAlmostEqual(step[1], front[1], places=5)

    def test_the_model_tells_where_the_actor_will_stand(self):
        ways = self.model().part_ways
        self.assertEqual(ways, {1: (self.timeline().to_extras(), None)})
        # It is seen for two seconds, and close to the end of its walk after one.
        self.assertEqual(timetables.stands_at(ways[1]), (1.875, 0.0, 0.0))

    def test_a_placement_without_a_timeline_is_untouched(self):
        model = self.build(None)
        self.assertEqual((model._feedback_parts, model.part_ways), ([], {}))
        model.step_feedback_actors(1.5, {})
        self.assertAlmostEqual(self.joint_x(model), 10.0, places=6)


def _glb_bytes(document, blob):
    """The GLB file bytes of *document* with *blob* as its buffer."""
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    blob += b"\0" * ((-len(blob)) % 4)
    total = 12 + 8 + len(json_chunk) + 8 + len(blob)
    return (struct.pack("<III", 0x46546C67, 2, total)
            + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk
            + struct.pack("<II", len(blob), 0x004E4942) + blob)


INSTALLS = {
    "117": r"C:\Program Files (x86)\Steam\steamapps\common\Anno 117 - Pax Romana",
    "1800": r"C:\Program Files (x86)\Steam\steamapps\common\Anno 1800",
}
CACHE = os.path.join(os.environ.get("LOCALAPPDATA", ""), "anno-rda-extract", "browser-cache")


def game_reader(game):
    """``read(path)`` over one game's archives from the browser's index cache.

    Returns None when the game is not installed or the app never indexed it
    (building the index takes minutes, so the test skips instead).
    """

    import anno_asset_browser
    import anno_rda_extract as core
    import index_store

    if not os.path.isdir(INSTALLS[game]):
        return None
    install = core.Install.detect(game, INSTALLS[game])
    refs = core.load_order(install, "index", lambda _message: None)
    fingerprint = anno_asset_browser._cache_key(install, refs, install.game)
    path = os.path.join(anno_asset_browser._cache_folder(), fingerprint + ".pkl")
    if not os.path.isfile(path):
        return None
    with open(path, "rb") as handle:
        entries, _pieces = index_store.unpacked(handle.read())
    archives = {ref.name: ref.path for ref in refs}
    readers = {}

    def read(entry_path):
        pair = entries.get(entry_path.lower())
        if not pair:
            return None
        archive, entry = pair
        reader = readers.get(archive)
        if reader is None:
            reader = readers[archive] = core.Reader(path=archives[archive], name=archive)
        return core.entry_bytes(reader, entry)

    read.close = lambda: [reader.close() for reader in readers.values()]
    return read


def assert_timeline(test, document, timeline, text):
    """Invariants every planned actor's loop must keep against its own .fc."""
    test.assertGreater(timeline.loop, 0.0)
    test.assertLess(timeline.loop, 600.0)
    previous_end = 0.0
    visible_steps = 0
    for step in timeline.steps:
        test.assertAlmostEqual(step.at, previous_end, places=6)
        test.assertGreater(step.duration, 0.0)
        test.assertLess(step.duration, 300.0)
        if step.visible:
            visible_steps += 1
        for name in (step.start_dummy, step.target_dummy):
            if name and name not in document.splines:
                test.assertIn(name, document.dummies)
        if step.sequence > 0:
            test.assertIn(str(step.sequence), text, "a planned sequence is not in the .fc")
        previous_end = step.at + step.duration
    test.assertGreater(visible_steps, 0, "the actor is never shown")
    test.assertAlmostEqual(previous_end, timeline.loop, places=6)
    for phase in (timeline.intro, timeline.outro):
        for step in phase:
            test.assertGreater(step.duration, 0.0)


@unittest.skipUnless(os.path.isdir(CACHE), "the browser index cache is not on this machine")
class RealDataTest(unittest.TestCase):
    """The shipped .fc files: 117 institution_01 and an 1800 walker."""

    def plan_for(self, game, fc_path):
        read = game_reader(game)
        if read is None:
            self.skipTest(f"Anno {game} is not installed here")
        self.addCleanup(read.close)
        raw = read(fc_path)
        self.assertIsNotNone(raw, fc_path)
        text = fc_codec_text(raw)
        return fa.read(text), text, fa.plan(fa.read(text), fa.WORK)

    def test_117_institution_actors_walk_their_patrol(self):
        document, text, plan = self.plan_for(
            "117", "data/base/graphics/celtic/buildings/institution/"
                   "institution_01/institution_01.fc")
        self.assertEqual(len(plan.actors), 13)
        moving = [actor for actor in plan.actors if actor.plans_movement]
        self.assertEqual([actor.dummy for actor in moving],
                         ["walkies_01_0", "walkies_02_0"])
        walks = [step for actor in plan.actors if actor.timeline
                 for step in actor.timeline.steps if step.kind == "walk"]
        self.assertEqual(len(walks), 31)
        for actor in plan.actors:
            if actor.timeline is not None:
                assert_timeline(self, document, actor.timeline, text)
        # The walkers really move between named dummies of the patrol.
        targets = {step.target_dummy for step in walks}
        self.assertIn("walkies_01_1", targets)
        self.assertIn("walkies_02_23", targets)
        self.assertTrue(all(step.moves for step in walks))

    def test_a_117_spline_actor_walks_its_polyline(self):
        document, text, plan = self.plan_for(
            "117", "data/base/graphics/celtic/buildings/public/bardic_hall/"
                   "bardic_hall_01.fc")
        self.assertIn("Spline", document.splines)
        spline = document.splines["Spline"]
        self.assertGreater(len(spline.points), 10)
        placed = [actor for actor in plan.actors if actor.dummy in document.splines]
        self.assertTrue(placed, "no actor took the spline placement fallback")
        walker = next(actor for actor in plan.actors if actor.timeline
                      and any(step.path for step in actor.timeline.steps))
        step = next(step for step in walker.timeline.steps if step.path)
        self.assertGreaterEqual(len(step.path), 2)
        xs = [point[0] for point in spline.points]
        zs = [point[2] for point in spline.points]
        for point in step.path:
            self.assertGreaterEqual(point[0], min(xs) - 0.01)
            self.assertLessEqual(point[0], max(xs) + 0.01)
            self.assertGreaterEqual(point[2], min(zs) - 0.01)
            self.assertLessEqual(point[2], max(zs) + 0.01)
        self.assertGreater(step.duration, 0.5)

    def test_1800_walker_plans_movement(self):
        document, text, plan = self.plan_for(
            "1800", "data/cdlc05/graphics/buildings/ornamental/canalbridge/canalbridge_01.fc")
        self.assertEqual(len(plan.actors), 2)
        self.assertTrue(any(actor.plans_movement for actor in plan.actors))
        for actor in plan.actors:
            if actor.timeline is not None:
                assert_timeline(self, document, actor.timeline, text)


def fc_codec_text(raw):
    """The cf7 text of .fc bytes (so CDATA sequence ids are readable)."""
    import fc_codec
    return fc_codec.read_fc(raw).decode("utf-8", "replace")



class WalkSpeedTest(unittest.TestCase):
    """plan(walk_speed=...) walks at SpeedFactorF x the asset's ForwardSpeed
    (sub_14402c010); without it the stand-in base speed stays."""

    def first_walk(self, walk_speed=None):
        actor = fa.plan(fa.read(PATROL), fa.WORK, walk_speed=walk_speed).actors[0]
        return next(step for step in actor.timeline.steps if step.kind == "walk")

    def test_asset_forward_speed_sets_the_walk_time(self):
        # walkies_0 -> walkies_1 is 2 units at SpeedFactorF 0.5.
        self.assertAlmostEqual(self.first_walk(lambda guid: 1.0).duration, 4.0, places=9)

    def test_unknown_speed_keeps_the_stand_in(self):
        self.assertAlmostEqual(self.first_walk(lambda guid: None).duration,
                               self.first_walk().duration, places=9)


class WalkRampTest(unittest.TestCase):
    """A walk speeds up from rest at the asset's Acceleration (sub_141c17090)."""

    def seconds(self, distance, factor, speed, accel):
        tokens = (fa._WALK_SPEED.set(speed), fa._WALK_ACCELERATION.set(accel))
        try:
            return fa._walk_seconds(distance, factor)
        finally:
            fa._WALK_SPEED.reset(tokens[0])
            fa._WALK_ACCELERATION.reset(tokens[1])

    def test_long_walk_adds_half_the_ramp_time(self):
        # v = 0.5, a = 1: ramp 0.5 s over 0.125 units, then 1.875 / 0.5.
        self.assertAlmostEqual(self.seconds(2.0, 0.5, 1.0, 1.0), 0.5 + 3.75, places=9)

    def test_short_walk_is_all_acceleration(self):
        self.assertAlmostEqual(self.seconds(0.08, 0.5, 1.0, 1.0), 0.4, places=9)

    def test_without_acceleration_it_is_distance_over_speed(self):
        self.assertAlmostEqual(self.seconds(2.0, 0.5, 1.0, None), 4.0, places=9)


class PlayableSequenceTest(unittest.TestCase):
    """BRDO::vfunc2 skips listed sequences the actor lacks (0x144030060)."""

    def pick(self, listed, start, known):
        token = fa._SEQUENCE_SECONDS.set(lambda seq: 2.0 if seq in known else None)
        try:
            return fa._playable(listed, start)
        finally:
            fa._SEQUENCE_SECONDS.reset(token)

    def test_a_missing_draw_moves_to_the_next_listed_id(self):
        self.assertEqual(self.pick([1000, 3001, 3002], 0, {3002}), 3002)

    def test_the_search_wraps_round(self):
        self.assertEqual(self.pick([1000, 3001, 3002], 2, {1000}), 1000)

    def test_none_present_ends_the_element(self):
        self.assertIsNone(self.pick([1000, 3001], 0, set()))

    def test_without_lengths_the_draw_stays(self):
        self.assertEqual(fa._playable([1000, 3001], 1), 3001)


class ZeroSpeedFactorTest(unittest.TestCase):
    """SpeedFactorF 0 walks at the walk sequence's CFG Speed (UTO/EEG vfunc5/6)."""

    def test_zero_factor_uses_the_sequence_speed(self):
        token = fa._SEQUENCE_SPEED.set(lambda sequence: 0.6 if sequence == 2004 else None)
        try:
            fields = {"SpeedFactorF": "0.000000", "WalkSequence": "2004"}
            self.assertAlmostEqual(fa._speed_factor(fields), 0.6)
            fields = {"SpeedFactorF": "0.000000", "WalkSequence": "2000"}
            self.assertEqual(fa._speed_factor(fields), 1.0)
        finally:
            fa._SEQUENCE_SPEED.reset(token)

    def test_a_positive_factor_wins(self):
        self.assertEqual(fa._speed_factor({"SpeedFactorF": "0.3", "WalkSequence": "2004"}), 0.3)

    def test_without_speeds_zero_means_one(self):
        self.assertEqual(fa._speed_factor({"SpeedFactorF": "0", "WalkSequence": "2004"}), 1.0)

if __name__ == "__main__":
    unittest.main()

class BrowserStepClipsTest(unittest.TestCase):
    """The browser gives each .fc step its own clip window (sequence_pose)."""

    def _browser(self):
        import anno_asset_browser

        browser = object.__new__(anno_asset_browser.AssetBrowser)
        calls = []

        def clip_for(_source, _cfg, sequence=None, model=None):
            calls.append(sequence)

            class Clip:
                tracks = [object()]

            return Clip(), f"{sequence}.rdm", {"scale": 1.0}

        browser._model_animation_clip = clip_for
        browser._read_entry = lambda _cfg: ""
        browser._cfg_model_rows = lambda _cfg, _text: []
        return browser, calls

    def test_step_windows_follow_the_loop(self):
        steps = [{"at": 0.0, "duration": 2.0, "sequence": 20, "kind": "walk"},
                 {"at": 2.0, "duration": 1.0, "sequence": -1, "kind": "wait"},
                 {"at": 3.0, "duration": 2.0, "sequence": 10, "kind": "play"}]
        browser, calls = self._browser()
        clip, timing = browser._feedback_step_timing("m.rdm", "a.cfg", steps)
        self.assertIsNotNone(clip)
        self.assertEqual([(w["start"], w["end"]) for w in timing["clips"]],
                         [(0.0, 2.0), (3.0, 5.0)])
        self.assertEqual(timing["length"], 5.0)
        self.assertTrue(timing["looped"])
        self.assertEqual(calls, [20, 10])

    def test_a_slow_sequence_plays_its_clip_slower(self):
        # 117 unit sequences carry <Speed> 0.15-0.8; at 0.3 one second of
        # the window is 0.3 s of the clip (sequence_pose divides by scale).
        browser, _calls = self._browser()
        browser._model_animation_clip = lambda _s, _c, sequence=None, model=None: (
            type("Clip", (), {"tracks": [object()]})(), "w.rdm",
            {"scale": 1.0, "speed": 0.3})
        _clip, timing = browser._feedback_step_timing(
            "m.rdm", "a.cfg", [{"at": 0.0, "duration": 4.0, "sequence": 7}])
        window = timing["clips"][0]
        self.assertEqual(window["timing"]["speed"], 0.3)

    def test_a_step_wraps_at_the_sequence_length_where_its_sound_does(self):
        # 117 units hold a 0.38 s clip in a 0.6 s sequence: wrapping at the
        # clip's own length let the picture run away from its sound.
        from rdm_skin import sequence_pose
        clip = type("Clip", (), {"tracks": [object()], "duration": 0.4})()
        browser, _calls = self._browser()
        browser._model_animation_clip = lambda _s, _c, sequence=None, model=None: (clip, "w.rdm", {
            "speed": 0.5, "looped": True, "length": 0.6,
            "clips": [{"clip": clip, "start": 0.0, "end": 0.6, "scale": 1.0, "loops": 1}]})
        _clip, timing = browser._feedback_step_timing(
            "m.rdm", "a.cfg", [{"at": 1.0, "duration": 9.0, "sequence": 7}])
        for elapsed, local in ((1.2, 0.1), (2.0, 0.4), (2.4, 0.1), (3.6, 0.1)):
            self.assertAlmostEqual(sequence_pose(None, timing, elapsed)[1], local, places=6)

    def test_a_loop_of_waits_only_has_no_clip_window(self):
        browser, _calls = self._browser()
        self.assertIsNone(browser._feedback_step_timing(
            "m.rdm", "a.cfg", [{"at": 0.0, "duration": 1.0, "sequence": -1}]))

    def test_a_shared_actor_asset_parses_each_sequence_once(self):
        steps = [{"at": 0.0, "duration": 1.0, "sequence": 10},
                 {"at": 1.0, "duration": 1.0, "sequence": 10}]
        browser, calls = self._browser()
        browser._feedback_step_timing("m.rdm", "a.cfg", steps)
        browser._feedback_step_timing("m.rdm", "a.cfg", steps)
        self.assertEqual(calls, [10])


class CountPlayLengthTest(unittest.TestCase):
    """A count-based play lasts count x the sequence's real pass (BRDI/BRDO
    vfunc2); the 2 s stand-in is only for an unknown clip."""

    def test_count_times_the_known_pass(self):
        import random
        import feedback_actors as fa
        fields = {"MinPlayTime": "0", "MinPlayCount": "3", "MaxPlayCount": "3"}
        self.assertEqual(fa._play_duration(fields, random.Random(1), 77),
                         3 * fa.DEFAULT_SEQUENCE_SECONDS)
        token = fa._SEQUENCE_SECONDS.set(lambda sequence: 4.5 if sequence == 77 else None)
        try:
            self.assertEqual(fa._play_duration(fields, random.Random(1), 77), 13.5)
            # A sequence the actor lacks has length 0 (BRDI::vfunc2): no time.
            self.assertEqual(fa._play_duration(fields, random.Random(1), 78), 0.0)
        finally:
            fa._SEQUENCE_SECONDS.reset(token)

    def test_time_based_plays_ignore_the_clip(self):
        import random
        import feedback_actors as fa
        fields = {"MinPlayTime": "1500", "MaxPlayTime": "1500"}
        token = fa._SEQUENCE_SECONDS.set(lambda sequence: 9.0)
        try:
            self.assertEqual(fa._play_duration(fields, random.Random(1), 77), 1.5)
        finally:
            fa._SEQUENCE_SECONDS.reset(token)
