"""People worked out ten times a second stand where the exact ones do."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import mesh_viewer  # noqa: E402
import pose_steps  # noqa: E402
import pose_tables  # noqa: E402
import rdm_skin  # noqa: E402
import test_gpu_poses  # noqa: E402
from feedback_motion import MOVE, TURN, Piece  # noqa: E402
from feedback_timeline import EngineTimeline  # noqa: E402
from rdm_skin import mat_translation  # noqa: E402

clip, looped, package, rig = (getattr(test_gpu_poses, name)
                              for name in ("clip", "looped", "package", "rig"))
PICTURE = 1.0 / 60.0


class Walk:
    """Goes along x at *speed*, is gone from *until* on."""
    def __init__(self, speed=1.0, until=99.0):
        self.speed, self.until, self.asked = speed, until, 0

    def moment(self, seconds):
        self.asked += 1
        if seconds >= self.until:
            return 0.0, [0.0] * 16
        return 1.0, mat_translation(self.speed * seconds, 0.0, 0.0)


def crowd(walks, rigid=(), followers=(), played=None):
    """``(skin, animation, model)``: one skeleton for each of *walks*."""
    played = played or clip("a", "b")
    skin = rdm_skin.CompositeRig([rig("ab", (-1, 0), float(at)) for at in range(len(walks))],
                                 rigid, followers)
    model = mesh_viewer.GlbModel.__new__(mesh_viewer.GlbModel)
    model.skin, model.people = skin, None
    model._feedback_walkers = []
    model._feedback_parts = [
        (part, walk, *mesh_viewer.feedback_roots(skin.rigs[part]), {"carried": False})
        for part, walk in enumerate(walks)]
    return skin, package(*[(played, looped(played))] * len(walks)), model


class PoseStepTests(test_gpu_poses.GpuPoseTests):
    def shown(self, tables, frame):
        self.renderer.pose_bones(tables, frame)
        return self.drawn(len(tables.skin))

    def play(self, made, seconds, first=0.3):
        """Steps and exact pictures side by side; the largest difference of a number."""
        skin, animation, model = made
        tables = pose_tables.PoseTables(skin, animation)
        steps, worst = pose_steps.PoseSteps(tables, model), 0.0
        for picture in range(round(seconds / PICTURE)):
            now = first + picture * PICTURE
            frame = steps.frame(now, {}, None, 1.0)
            ours = self.shown(tables, frame)
            told = [list(frame.palette[slot]) for slot in range(len(skin))]
            model.step_feedback_actors(now, animation.parts)
            exact = tables.frame(now, {})
            theirs = self.shown(tables, exact)
            worst = max(worst, *(abs(a - b) for a, b in zip(ours, theirs)))
            for slot, matrix in enumerate(told):
                for a, b in zip(matrix, exact.palette[slot]):
                    # The library reads keys in single precision, as the files hold them;
                    # the clips made up here are finer: 1e-7 seconds of a turn.
                    self.assertAlmostEqual(a, b, delta=1e-6)
        return worst

    def test_walking_people_are_where_they_would_be(self):
        self.assertLess(self.play(crowd([Walk(1.4), Walk(-0.7), Walk(0.0)]), 2.6), 2e-3)

    def test_a_tool_stays_in_the_hand(self):
        made = crowd([Walk(1.0), Walk(2.0)], [([], False), ([], False, [], 1)],
                     [(0, 1), (1, 1)])
        self.assertLess(self.play(made, 1.5), 2e-3)

    def test_who_goes_is_gone_at_once(self):
        self.assertLess(self.play(crowd([Walk(1.0, until=0.77), Walk(1.0)]), 1.0), 2e-3)

    def test_another_clip_and_its_blend(self):
        old, new = clip("a", "b"), clip("b", "a", first=2)
        skin, _animation, model = crowd([Walk(1.0)])
        animation = package((old, test_gpu_poses.replaced(old, new)))
        self.assertLess(self.play((skin, animation, model), 1.7), 6e-3)

    def test_each_is_worked_out_ten_times_a_second(self):
        walks = [Walk(1.0) for _one in range(30)]
        skin, animation, model = crowd(walks, played=clip("a", "b"))
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        for picture in range(90):
            if picture == 30:
                before = [walk.asked for walk in walks]
            steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
        for walk, had in zip(walks, before):
            self.assertLess(walk.asked - had, 25)       # of 60 pictures; its clip starts again

    def test_no_picture_works_out_all(self):
        walks = [Walk(1.0) for _one in range(60)]
        skin, animation, model = crowd(walks)
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        for picture in range(12):
            before = sum(walk.asked for walk in walks)
            steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
        self.assertLess(sum(walk.asked for walk in walks) - before, 25)

    def test_who_goes_straight_on_needs_fewer_steps(self):
        walks = [Walk(1.0), Walk(1.0)]
        walks[1].straight_until = lambda _seconds: 60.0
        skin, animation, model = crowd(walks)
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        for picture in range(100):
            steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
        self.assertLess(walks[1].asked * 1.5, walks[0].asked)
        self.assertLess(self.play((skin, animation, model), 1.0), 2e-3)

    def test_who_has_no_timeline_needs_fewer_steps_while_his_clip_runs(self):
        long = clip("a", "b")
        for track in long.tracks:
            track.times = type(track.times)(at * 10.0 for at in track.times)
        long.duration *= 10.0
        skin, animation, model = crowd([None] * 4, played=long)
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        asked, real = [], steps.pose
        steps.pose = lambda unit, *more: asked.append(unit) or real(unit, *more)
        for picture in range(120):
            steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
        self.assertLess(len(asked), 4 * 14)
        self.assertLess(self.play((skin, animation, model), 2.2), 2e-3)

    def test_who_goes_straight_on_needs_ever_fewer_steps_until_the_camera_moves(self):
        walks = [Walk(0.3) for _one in range(4)]
        for walk in walks:
            walk.straight_until = lambda _seconds: 600.0
        long = clip("a", "b")
        for track in long.tracks:
            track.times = type(track.times)(at * 10.0 for at in track.times)
        long.duration *= 10.0
        skin, animation, model = crowd(walks, played=long)
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        steps.units[0].sized = steps.units[1].sized = True

        def asked(first, last, eye):
            before = [walk.asked for walk in walks]
            for picture in range(first, last):
                steps.frame(0.1 + picture * PICTURE, {}, eye(picture), 1.0)
            return [walk.asked - was for walk, was in zip(walks, before)]
        asked(0, 240, lambda _picture: (0.0, 0.0, 9.0))
        self.assertLess(max(asked(240, 600, lambda _picture: (0.0, 0.0, 9.0))), 8)  # 6 seconds
        sized, _other, plain, _last = asked(600, 960, lambda picture: (0.0, 0.0, float(picture)))
        self.assertGreater(sized, 14)
        self.assertLess(plain, 8)
        steps.frame(0.1 + 960 * PICTURE, {}, (0.0, 0.0, 959.0), 0.5)     # it gets dark
        self.assertLess(max(unit.due for unit in steps.units), 0.1 + 960 * PICTURE + 0.41)
        due = [unit.due for unit in steps.units]        # not all in the same picture again
        self.assertEqual(len(set(due)), len(due))
        self.assertLess(self.play((skin, animation, model), 6.0), 3e-3)

    def test_a_clip_that_begins_again_needs_no_picture_by_picture(self):
        for walk in (None, Walk(0.6)):
            skin, animation, model = crowd([walk] * 3)
            steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
            alone = 0
            for picture in range(300):          # the clip takes 2.24 seconds
                steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
                alone += len(steps._each) if picture > 10 else 0
            self.assertLess(alone, 6, walk)
            self.assertLess(self.play((skin, animation, model), 5.0), 3e-3)

    def test_who_is_held_stands_still_and_goes_on_from_there(self):
        skin, animation, model = crowd([Walk(1.0), Walk(1.0)])
        tables = pose_tables.PoseTables(skin, animation)
        steps = pose_steps.PoseSteps(tables, model)
        held, free = steps.unit_of(0), steps.unit_of(2)

        def go(first, last):
            seen = []
            for picture in range(first, last):
                frame = steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
                self.shown(tables, frame)
                seen.append((frame.palette[0], frame.palette[2]))
            return seen
        before = go(0, 40)[-1]
        steps.hold({held})
        still = go(40, 100)
        self.assertNotIn(held, steps._each)
        for own, _other in still:
            for a, b in zip(own, before[0]):
                self.assertAlmostEqual(a, b, places=9)
        self.assertNotEqual(still[-1][1], before[1])
        steps.hold(())
        after = go(100, 130)
        self.assertLess(max(abs(a - b) for a, b in zip(after[0][0], before[0])), 0.05)
        self.assertAlmostEqual(held.lag, 1.0, places=6)
        self.assertEqual(free.lag, 0.0)
        steps.catch_up()
        self.assertEqual(held.lag, 0.0)
        self.assertLess(self.play((skin, animation, model), 1.0), 2e-3)

    def test_a_tool_fades_as_it_does_picture_by_picture(self):
        gate = {"clock": {"on": 1}, "need": 1, "fade": {"mode": 1, "time": 0.3}}
        made = crowd([Walk(1.0)], [([], False, [gate], 0)], [(0, 1)])
        made[0].fading_slots = frozenset({0})
        with mock.patch("cfg_text.state_clock.state_at", lambda _clock, now: int(now % 1 < .5)):
            skin, animation, model = made
            tables = pose_tables.PoseTables(skin, animation)
            steps, run = pose_steps.PoseSteps(tables, model), {}
            for picture in range(80):
                now = 0.3 + picture * PICTURE
                drawn = self.shown(tables, steps.frame(now, {}, None, 1.0))
                share = run["share"] = min(1.0, max(0.0, run.get("share", 1.0) + (
                    0.0 if not picture else PICTURE / 0.3 * (1 if now % 1 < .5 else -1))))
                tool = drawn[skin.rigid_base * 16:skin.rigid_base * 16 + 16]
                seen = 1.0 - tool[3] if any(tool[:3]) else 0.0
                # It begins to fade with a step: a tenth of a second at most.
                self.assertAlmostEqual(seen, share, delta=0.1 / 0.3 + 0.01, msg=f"{now:.3f}")

    def test_a_jump_starts_anew(self):
        skin, animation, model = crowd([Walk(1.0)])
        tables = pose_tables.PoseTables(skin, animation)
        steps = pose_steps.PoseSteps(tables, model)
        for now in (0.2, 0.22, 0.4, 1.9, 0.1):
            drawn = self.shown(tables, steps.frame(now, {}, None, 1.0))
            model.step_feedback_actors(now, animation.parts)
            for ours, theirs in zip(drawn, self.shown(tables, tables.frame(now, {}))):
                self.assertAlmostEqual(ours, theirs, delta=2e-3)


class StraightTests(unittest.TestCase):
    def test_a_timeline_tells_when_something_changes(self):
        still = Piece(MOVE, 1000, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), 0.0, 0.0, 0.0, 0.0)
        walk = Piece(MOVE, 2000, (0.0, 0.0, 0.0), (3.0, 0.0, 0.0), 0.0, 0.0, 0.0, 0.0)
        turn = Piece(TURN, 500, (3.0, 0.0, 0.0), (3.0, 0.0, 0.0), 0.0, 1.0, 0.0, 0.0)
        line = EngineTimeline([(0, 0, still), (1000, 1000, walk), (3000, 3000, turn)],
                              [(0, 1, 0), (1500, 2, 1500)], [(0, 1.0)], [(0, 1.0)], 0, 3500)
        for now, until in ((0.2, 1.0), (1.1, 1.5), (1.6, 3.0), (3.1, 3.1), (3.7, 4.5)):
            self.assertAlmostEqual(line.straight_until(now), until, msg=str(now))


class UnitTests(unittest.TestCase):
    def test_what_hangs_together_is_one_unit(self):
        made = crowd([Walk(), Walk(), Walk()], [([], False), ([], False, [], 0)],
                     [(1, 1)])
        tables = pose_tables.PoseTables(made[0], made[1])
        found, _parts, _loose = pose_steps.units(tables, made[2])
        self.assertEqual(sorted((unit.parts, unit.loose) for unit in found),
                         [([], [0]), ([0], []), ([1], [1, 2]), ([2], [])])
        self.assertTrue(all(unit.steady for unit in found))

    def test_what_a_clip_swings_and_the_card_cannot_is_known(self):
        for followers, rigid, wanted in (
                ([], [([], False)], [False, False]),            # stands by itself
                ([(0, 1)], [], [False]),                        # the card hangs it on the bone
                ([(0, 1)], [([], False, [], 0)], [False])):
            made = crowd([Walk()], rigid, followers)
            tables = pose_tables.PoseTables(made[0], made[1])
            found, _parts, _loose = pose_steps.units(tables, made[2])
            self.assertEqual([unit.swings for unit in found], wanted)
            tables.hung = {}
            found, _parts, _loose = pose_steps.units(tables, made[2])
            self.assertEqual([unit.swings for unit in found if unit.parts], [bool(followers)])

    def test_what_stands_by_itself_is_seldom_worked_out(self):
        skin, animation, model = crowd([Walk()], [([], False)])
        steps = pose_steps.PoseSteps(pose_tables.PoseTables(skin, animation), model)
        [thing] = [unit for unit in steps.units if not unit.parts]
        asked, real = [], steps.pose
        steps.pose = lambda unit, *more: asked.append(unit) or real(unit, *more)
        for picture in range(600):                              # 10 seconds
            steps.frame(0.1 + picture * PICTURE, {}, None, 1.0)
        self.assertLess(asked.count(thing), 20)              # and not 100

    def test_what_keeps_a_state_is_worked_out_every_time(self):
        for entry, wanted in ((((), False, (), None), True),
                              (((), False, ({"clock": {}, "need": 1},), None), True),
                              (((), False, ({"clock": {}, "fade": {"to": 1}},), None), True),
                              (((), False, ({"slice": 0},), None), False),
                              (([{"motion": {}}], False, (), None), False)):
            self.assertEqual(pose_steps.steady(entry), wanted)

    def test_what_is_no_straight_line(self):
        stands, layer = mat_translation(0.0, 0.0, 0.0), (0, 1.0, 1.0)

        def rows(matrix=stands, mode=0, layers=(layer,)):
            return pose_steps.Rows([(0, matrix)], [(0, mode, layers)])
        for other, wanted in (
                (rows(layers=((0, 1.1, 1.0),)), True), (rows(layers=((0, 0.1, 1.0),)), False),
                (rows(layers=((3, 1.1, 1.0),)), False), (rows(layers=(layer, layer)), False),
                (rows(mode=1), False), (rows([0.0] * 16), False),
                (rows(mat_translation(0.2, 0.0, 0.0)), True),
                (rows(mat_translation(9.0, 0.0, 0.0)), False),
                (rows([-1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, -1.0, 0, 0, 0, 0, 1.0]), False)):
            self.assertEqual(pose_steps.straight(rows(), other, 0.1), wanted)

    def test_a_clip_that_did_not_run_with_the_clock_is_not_even(self):
        def rows(*layers):
            return pose_steps.Rows([], [(0, 0, layers)])
        for own, then, wanted in (
                ([(0, 1.0, 1.0)], [(0, 1.3, 1.0)], True), ([], [], True),
                ([(0, 1.0, 1.0)], [(0, 1.1, 1.0)], False),
                ([(0, 1.0, 0.5), (1, 1.0, 0.5)], [(0, 1.3, 0.5), (1, 1.3, 0.5)], False)):
            self.assertEqual(pose_steps.evenly(rows(*own), rows(*then), 0.3), wanted)

    def test_exact_poses_while_nothing_plays(self):
        skin, animation, model = crowd([Walk()])
        tables = pose_tables.PoseTables(skin, animation)
        viewer = SimpleNamespace(model=model, play=mock.Mock(get=lambda: False))
        ask = mesh_viewer.MeshViewer._pose_steps
        self.assertIsNone(ask(viewer, tables))
        viewer.play.get = lambda: True
        self.assertIs(ask(viewer, tables), viewer._pose_steps_made)


# Its own tests run in their own module.
for _name in [name for name in dir(test_gpu_poses.GpuPoseTests) if name.startswith("test_")]:
    setattr(PoseStepTests, _name, None)


if __name__ == "__main__":
    unittest.main()
