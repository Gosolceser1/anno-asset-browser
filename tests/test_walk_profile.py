"""The engine's walk speed profile (Anno1800.exe sub_141c17090).

A walk element (BRDD) starts at full speed, slows at corners
(TurnRadius / TurnDeceleration) and brakes to a stop at Deceleration;
consecutive walk elements are one path (BRDD::vfunc1), so the actor does
not stop at the joins. Random walks and wanders start and stop at rest.
"""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))

import feedback_actors as fa  # noqa: E402

ACCEL, DECEL, RADIUS, SLOWDOWN = 3.0, 6.0, 3.0, 0.6  # properties.xml defaults


class Motion:
    def __enter__(self):
        self.tokens = (fa._WALK_SPEED.set(1.0), fa._WALK_ACCELERATION.set(ACCEL),
                       fa._WALK_MOTION.set((DECEL, RADIUS, SLOWDOWN)))

    def __exit__(self, *_exc):
        fa._WALK_SPEED.reset(self.tokens[0])
        fa._WALK_ACCELERATION.reset(self.tokens[1])
        fa._WALK_MOTION.reset(self.tokens[2])


def walk(at, start, end, speed=1.0):
    return fa.Step(at, 1.0, "walk", position=start, end_position=end, speed=speed)


class PathSecondsTest(unittest.TestCase):
    def test_a_long_walk_cruises_then_brakes(self):
        with Motion():
            (seconds,) = fa._path_seconds([(0, 0, 0), (10, 0, 0)], 1.0, True)
        self.assertAlmostEqual(seconds, 10.0 + 1.0 / (2 * DECEL))

    def test_a_short_walk_only_brakes(self):
        # Full speed is capped by the stop ahead: v0 = sqrt(2 b d), t = v0 / b.
        with Motion():
            (seconds,) = fa._path_seconds([(0, 0, 0), (0.05, 0, 0)], 1.0, True)
        self.assertAlmostEqual(seconds, math.sqrt(2 * 0.05 / DECEL))

    def test_a_random_walk_starts_and_stops_at_rest(self):
        with Motion():
            (seconds,) = fa._path_seconds([(0, 0, 0), (10, 0, 0)], 1.0, False)
        self.assertAlmostEqual(seconds, 10.0 + 1.0 / (2 * ACCEL) + 1.0 / (2 * DECEL))

    def test_a_right_angle_corner_slows_the_walk(self):
        # c = 0, s = sqrt(1/2), share 1: limit = 1 - 0.6 sqrt(1/2).
        limit = 1.0 - SLOWDOWN * math.sqrt(0.5)
        self.assertAlmostEqual(
            fa._corner_limit((-5, 0, 0), (0, 0, 0), (0, 0, 10), 1.0,
                             (DECEL, RADIUS, SLOWDOWN)), limit)
        with Motion():
            bent = sum(fa._path_seconds([(-5, 0, 0), (0, 0, 0), (0, 0, 10)], 1.0, True))
            straight = sum(fa._path_seconds([(-5, 0, 0), (0, 0, 0), (10, 0, 0)], 1.0, True))
        self.assertGreater(bent, straight)

    def test_straight_and_doubling_back_points_keep_full_speed(self):
        motion = (DECEL, RADIUS, SLOWDOWN)
        self.assertEqual(fa._corner_limit((-1, 0, 0), (0, 0, 0), (1, 0, 0), 1.0, motion), 1.0)
        self.assertEqual(fa._corner_limit((-1, 0, 0), (0, 0, 0), (-1, 0, 0.01), 1.0, motion), 1.0)

    def test_without_motion_values_the_old_ramp_stays(self):
        (seconds,) = fa._path_seconds([(0, 0, 0), (10, 0, 0)], 1.0, True)
        self.assertAlmostEqual(seconds, fa._walk_seconds(10.0, 1.0))


class RetimeTest(unittest.TestCase):
    def test_joined_legs_do_not_stop_at_the_join(self):
        steps = [walk(0.0, (0, 0, 0), (5, 0, 0)), walk(1.0, (5, 0, 0), (10, 0, 0)),
                 fa.Step(2.0, 3.0, "wait", position=(10, 0, 0), end_position=(10, 0, 0))]
        with Motion():
            out, cursor = fa._retime_walk_runs(steps, 5.0)
        self.assertAlmostEqual(out[0].duration, 5.0)
        self.assertAlmostEqual(out[1].duration, 5.0 + 1.0 / (2 * DECEL))
        self.assertAlmostEqual(out[2].at, out[1].at + out[1].duration)
        self.assertAlmostEqual(cursor, out[2].at + 3.0)

    def test_a_loop_of_walks_keeps_full_speed_into_the_next_pass(self):
        steps = [walk(0.0, (0, 0, 0), (5, 0, 0)), walk(1.0, (5, 0, 0), (0, 0, 0))]
        with Motion():
            out, _cursor = fa._retime_walk_runs(steps, 2.0, wraps=True)
        # The turn back at (5, 0, 0) doubles back: no corner limit there.
        self.assertAlmostEqual(sum(step.duration for step in out), 10.0)

    def test_nothing_changes_without_motion_values(self):
        steps = [walk(0.0, (0, 0, 0), (5, 0, 0))]
        self.assertEqual(fa._retime_walk_runs(steps, 1.0), (steps, 1.0))


LINE = [(float(x), 0.0, 0.0) for x in range(6)]  # a straight 5 m spline


def spline_steps(fields, rng_seed=1, kind=fa.ELEMENT_SPLINE_STOPS):
    import random
    return fa._spline_steps(kind, fields, LINE, random.Random(rng_seed), 0.0,
                            (0.0, 0.0, 0.0), 0.0, True, 1.0)


class SplineStopsTest(unittest.TestCase):
    """BRCW::vfunc2: walk to each stop index, play one sequence, walk on."""

    def test_listed_stops_split_the_walk(self):
        steps, cursor, position, _yaw = spline_steps(
            {"StopIndices": "CDATA[8 2 4]", "SequenceIds": "CDATA[4 1000]",
             "SpeedFactor": "1"})
        self.assertEqual([step.kind for step in steps],
                         ["walk", "play", "walk", "play", "walk"])
        self.assertEqual([step.end_position[0] for step in steps if step.kind == "walk"],
                         [2.0, 4.0, 5.0])
        self.assertEqual(position, (5.0, 0.0, 0.0))
        self.assertAlmostEqual(cursor, steps[-1].at + steps[-1].duration)

    def test_each_stop_plays_one_listed_sequence(self):
        steps, *_rest = spline_steps({"StopIndices": "CDATA[4 3]",
                                      "SequenceIds": "CDATA[12 1000 1001 1060]",
                                      "SpeedFactor": "1"})
        plays = [step for step in steps if step.kind == "play"]
        self.assertEqual(len(plays), 1)
        self.assertIn(plays[0].sequence, (1000, 1001, 1060))

    def test_random_stops_keep_that_many_points(self):
        steps, *_rest = spline_steps({"RandomStops": "2", "SequenceIds": "CDATA[4 1000]",
                                      "SpeedFactor": "1"})
        self.assertEqual(sum(step.kind == "play" for step in steps), 2)

    def test_a_plain_spline_is_one_walk(self):
        steps, *_rest = spline_steps({"SpeedFactor": "1", "RandomStops": "2"},
                                     kind=fa.ELEMENT_SPLINE)
        self.assertEqual([step.kind for step in steps], ["walk"])

    def test_a_spline_section_starts_and_stops_at_rest(self):
        with Motion():
            steps, *_rest = spline_steps({"SpeedFactor": "1"}, kind=fa.ELEMENT_SPLINE)
        self.assertAlmostEqual(steps[0].duration,
                               5.0 + 1.0 / (2 * ACCEL) + 1.0 / (2 * DECEL))

    def test_stops_count_control_points_and_map_to_walked_points(self):
        # 0x14f66f060 counts ControlPoints; 0x14f670300 maps each stop.
        import random
        steps, *_rest = fa._spline_steps(
            fa.ELEMENT_SPLINE_STOPS, {"StopIndices": "CDATA[4 1]",
                                      "SequenceIds": "CDATA[4 1000]", "SpeedFactor": "1"},
            LINE, random.Random(1), 0.0, (0.0, 0.0, 0.0), 0.0, True, 1.0,
            2, [0, 4])
        self.assertEqual([step.end_position[0] for step in steps if step.kind == "walk"],
                         [4.0, 5.0])

    def test_only_a_plain_spline_with_move_to_start_starts_where_the_actor_stands(self):
        import random

        def first_point(kind, move):
            steps, *_rest = fa._spline_steps(
                kind, {"SpeedFactor": "1", "MoveToSplineStart": move},
                LINE, random.Random(1), 0.0, (0.0, 0.0, 9.0), 0.0, True, 1.0)
            return steps[0].position
        self.assertEqual(first_point(fa.ELEMENT_SPLINE, "1"), (0.0, 0.0, 9.0))
        self.assertEqual(first_point(fa.ELEMENT_SPLINE, "0"), (0.0, 0.0, 0.0))
        self.assertEqual(first_point(fa.ELEMENT_SPLINE_STOPS, "1"), (0.0, 0.0, 0.0))

    def test_no_playable_stop_sequence_ends_the_element(self):
        token = fa._SEQUENCE_SECONDS.set(lambda _sequence: None)
        try:
            steps, *_rest = spline_steps({"StopIndices": "CDATA[4 2]",
                                          "SequenceIds": "CDATA[4 1000]",
                                          "SpeedFactor": "1"})
        finally:
            fa._SEQUENCE_SECONDS.reset(token)
        self.assertEqual([step.kind for step in steps], ["walk"])
        self.assertEqual(steps[0].end_position[0], 2.0)


if __name__ == "__main__":
    unittest.main()
