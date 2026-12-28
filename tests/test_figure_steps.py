"""The compiled library puts the same people and things into the card's tables as Python."""
import os
import random
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import figure_steps  # noqa: E402
import mesh_viewer  # noqa: E402
import pose_steps  # noqa: E402
import pose_tables  # noqa: E402
import rdm_skin  # noqa: E402
import rust_library  # noqa: E402
import shader_sources  # noqa: E402
import test_gpu_poses  # noqa: E402
from feedback_motion import MOVE, TURN, Piece  # noqa: E402
from feedback_timeline import EngineTimeline  # noqa: E402

NEAR = 1e-6                 # single precision, as the tables hold it
THINGS, PEOPLE = 40, 12


def placed(dice):
    """A turned, scaled and moved world."""
    turn = [dice.uniform(-1.0, 1.0) for _ in range(4)]
    return rdm_skin.trs_matrix([dice.uniform(-20.0, 20.0) for _ in range(3)], turn,
                               [dice.uniform(0.5, 2.0)] * 3)


def link(dice):
    """What turns, swings or bobs by the clock."""
    def some(share, most):
        return [dice.uniform(-most, most) if dice.random() < share else 0.0 for _ in range(3)]
    return {"world": placed(dice), "motion": {
        "offset": some(0.5, 2.0), "offset_speed": dice.uniform(-4.0, 4.0),
        "offset_turns": dice.random() < 0.5, "rotation": some(0.7, 6.0),
        "rotation_speed": dice.uniform(-3.0, 3.0),
        "oscillation": dice.choice((0.0, dice.uniform(1.0, 90.0)))}}


def way(dice):
    """Somebody's round: straight on and a turn."""
    there = (dice.uniform(-9.0, 9.0), 0.0, dice.uniform(-9.0, 9.0))
    walk = Piece(MOVE, 3000, (0.0, 0.0, 0.0), there, 0.4)
    turn = Piece(TURN, 1000, there, there, 0.4, 1.5)
    fading = [(0, 0.0), (500, 1.0), (3500, 1.0), (4000, 0.0)]
    return EngineTimeline([(0, 0, walk), (3000, 3000, turn)], [(0, 1, 0)],
                          fading if dice.random() < 0.5 else [(0, 1.0)], [(0, 1.0)], 0, 4000)


def clock(dice, deep=0):
    """What raises bits 1, 2 and 4 (state_clock.record)."""
    kind = dice.random() if deep < 2 else 1.0
    if kind < 0.2:
        return {"layers": [clock(dice, deep + 1) for _ in range(2)]}
    if kind < 0.5:
        runs = [[0.5, 2.0, 0.5, 0], [2.0, 3.0, 1.5, 1], [3.5, 5.0, 3.5, 0]]
        return {"script": {"runs": runs, "length": 5.0, "lead": dice.choice((0.0, 1.0)),
                           "clocks": [clock(dice, 2) for _ in range(2)]}}
    windows = [{"bits": dice.randint(1, 7), "start": at, "end": at + dice.uniform(0.2, 1.0)}
               for at in (0.0, 0.8, 1.1)]
    return {"length": 2.0, "looped": dice.random() < 0.8, "speed": dice.choice((1.0, 0.6)),
            "condition_windows": windows}


def gates(dice):
    """What shows and hides a thing, for one in three nothing."""
    found = []
    for _ in range(dice.randint(0, 2)):
        gate = {"need": dice.randint(1, 7), "color": None, "clock": clock(dice), "fade": None,
                "slice": dice.choice((None, None, 1, 4)), "dayFade": 0.0}
        if dice.random() < 0.5:
            gate["fade"] = {"mode": dice.choice((1, 2)), "time": dice.uniform(0.1, 1.0)}
        if dice.random() < 0.3:
            states = [[[1.0, 1.0, 1.0, dice.random()], dice.random(), need] for need in (1, 2, 0)]
            gate.update(need=0, color={"listens": 3, "states": states,
                                       "startInvisible": dice.random() < 0.5})
        found.append(gate)
    return found


def scene(seed):
    """``(tables, model)`` of people with things in their hands and things by themselves."""
    dice = random.Random(seed)
    rigid = [([link(dice) for _ in range(dice.randint(1, 3))], dice.random() < 0.5, (), None)
             for _ in range(THINGS)]
    rigid += [((), False, gates(dice), number) for number in range(PEOPLE)]
    skin = rdm_skin.CompositeRig(
        [test_gpu_poses.rig("ab", (-1, 0), float(at)) for at in range(PEOPLE)], rigid,
        [(number, 1) for number in range(PEOPLE)])
    model = mesh_viewer.GlbModel.__new__(mesh_viewer.GlbModel)
    model.skin, model.people = skin, None
    model._feedback_parts = [
        (part, way(dice), *mesh_viewer.feedback_roots(skin.rigs[part]), {"carried": False})
        for part in range(PEOPLE)]
    model._feedback_walkers = [(slot, way(dice), None, None, None)
                               for slot in (*range(0, THINGS, 3), THINGS)]
    played = test_gpu_poses.clip("a", "b")
    skin.actor_slots = frozenset(
        [*range(skin.rigid_base), *(skin.rigid_base + slot for slot in range(len(rigid))),
         *(skin.follower_base + number for number in range(PEOPLE))])
    skin.fading_slots = frozenset(range(THINGS, len(rigid), 2))
    animation = test_gpu_poses.package(*[(played, test_gpu_poses.looped(played))] * PEOPLE)
    return pose_tables.PoseTables(skin, animation), model


class FigureStepTests(unittest.TestCase):
    def setUp(self):
        if rust_library.load("picture", figure_steps.VERSION) is None:
            self.skipTest("the compiled library is not there")

    def steps(self, seed, library):
        made = scene(seed)
        if library:
            return pose_steps.PoseSteps(*made)
        with mock.patch.object(figure_steps, "taken", return_value=None):
            return pose_steps.PoseSteps(*made)

    def compare(self, game):
        with mock.patch.object(shader_sources, "current_game", return_value=game):
            if rdm_skin._motion_constants() is None:
                self.skipTest(f"no numbers of Anno {game}")
            for seed in range(6):
                ours, theirs = self.steps(seed, True), self.steps(seed, False)
                self.assertEqual(len(ours._plain.numbers), THINGS + PEOPLE)
                self.assertIsNone(theirs._plain)
                for picture in range(200):
                    now = 0.3 + picture / 30.0
                    if picture in (60, 110):
                        for steps in (ours, theirs):
                            steps.hold(set(steps.units[::3]) if picture == 60 else set())
                    night = {"night": 100 <= picture < 140}
                    a, b = (steps.frame(now, night, None, 1.0) for steps in (ours, theirs))
                    if picture % 20 == 0:
                        self.same_bones(a.palette, b.palette)
                    self.assertEqual(len(a.texels), len(b.texels))
                    apart = max(abs(one - two) for one, two in zip(a.texels, b.texels))
                    self.assertLess(apart, NEAR * 20.0, f"seed {seed}, picture {picture}")

    def same_bones(self, ours, theirs):
        self.assertEqual(list(ours), [ours[slot] for slot in range(len(ours))])     # at once
        for slot in range(len(ours)):
            for a, b in zip(ours[slot], theirs[slot]):
                self.assertAlmostEqual(a, b, delta=NEAR * 20.0, msg=f"bone {slot}")

    def test_the_same_tables_by_the_rules_of_anno_117(self):
        self.compare("117")

    def test_the_same_tables_by_the_rules_of_anno_1800(self):
        self.compare("1800")

    def test_what_keeps_a_state_stays_with_python(self):
        for more in ({"spring_enabled": True}, {"alignment": 1}):
            tables, model = scene(1)
            tables.skin.rigid[0][0][0]["motion"].update(more)
            steps = pose_steps.PoseSteps(tables, model)
            self.assertEqual(len(steps._others()), 1)


if __name__ == "__main__":
    unittest.main()
