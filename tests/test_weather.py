"""The turning wind both games share, and each game's wind at the viewer."""
import math
import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import gl_viewer  # noqa: E402
import plant_wind_1800  # noqa: E402
import session_winds  # noqa: E402
import weather  # noqa: E402
from tests import shipped_fixtures  # noqa: E402


class Draws:
    """Random numbers from a list; the limits asked for are kept."""

    def __init__(self, *numbers):
        self.numbers, self.asked = list(numbers), []

    def uniform(self, low, high):
        self.asked.append((low, high))
        return self.numbers.pop(0)

    randint = uniform


class Plain(weather.Weather):
    """Waits come from *waits*; the strength grows by a tenth each second."""

    def __init__(self, waits, *angles, blend=10000, most=2.0):
        self.waits = list(waits)
        super().__init__(2 * math.pi, blend, most, source=Draws(*angles))

    def _wait(self, _first):
        return self.waits.pop(0) if self.waits else None

    def _strength(self, seconds, ambient):
        return ambient + seconds / 10


class HeadingTests(unittest.TestCase):
    def test_it_turns_evenly_the_shorter_way(self):
        wind = Plain([50000], 0.1, -0.5)
        self.assertAlmostEqual(wind.heading(49.9), 0.1)
        self.assertAlmostEqual(wind.heading(55.0), (0.1 - 0.25) % (2 * math.pi))
        self.assertAlmostEqual(wind.heading(60.0), (0.1 - 0.5) % (2 * math.pi))
        self.assertAlmostEqual(wind.heading(999.0), (0.1 - 0.5) % (2 * math.pi))
        self.assertAlmostEqual(wind.heading(10.0), 0.1)     # the clock went back
        self.assertEqual(wind._source.asked, [(0.0, 2 * math.pi), (-2.0, 2.0)])

    def test_a_turn_during_a_turn_starts_where_the_wind_is(self):
        wind = Plain([10000, 10000], 1.0, 0.4, -0.2, blend=20000)
        self.assertAlmostEqual(wind.heading(20.0), 1.2)
        self.assertAlmostEqual(wind.heading(25.0), 1.15)

    def test_no_wait_no_turn(self):
        self.assertEqual(Plain([0], 2.0).heading(1e6), 2.0)
        self.assertEqual(Plain([], 2.0).heading(1e6), 2.0)


class WayTests(unittest.TestCase):
    def test_it_adds_up_heading_and_strength(self):
        x, z = Plain([], math.pi / 2).travelled(10.25, 2.0)
        self.assertAlmostEqual(x, 0.0)
        self.assertAlmostEqual(z, 2.0 * 10.25 + 10.25 ** 2 / 20)
        self.assertEqual(Plain([], 1.0).travelled(0.0, 2.0), (0.0, 0.0))

    def test_it_never_jumps_while_the_wind_turns(self):
        wind = Plain([50000], 0.0, 1.5)
        for tenth in range(480, 640):
            before, after = (wind.travelled(at / 10, 1.0) for at in (tenth, tenth + 1))
            self.assertLess(math.dist(before, after), 0.1 * (1.0 + 6.5) + 1e-6)


class SessionTests(unittest.TestCase):
    def session(self, numbers):
        return weather.Session("X", (1.0, 0.0), lambda: numbers, lambda _n, t: (t,))

    def test_new_numbers_draw_a_new_wind_and_the_same_ones_keep_it(self):
        session = self.session("numbers")
        session._make = lambda _numbers, turning: Plain([], float(turning or 0))
        first = session.current()
        self.assertIs(session.current(), first)
        session.learn(3, "file")
        second = session.current()
        self.assertEqual(second.heading(0.0), 3.0)
        session.learn(3, "file")
        self.assertIs(session.current(), second)
        session.learn(None, "file")
        self.assertIs(session.current(), second)

    def test_without_the_exe_it_stays_even(self):
        session = self.session(None)
        self.assertEqual(session.wind(500.0, 1.5), ((1.0, 0.0), 1.5))
        self.assertEqual(session.way(2.0, 1.5), (3.0, 0.0))


class ViewerTests(unittest.TestCase):
    """GLMeshRenderer._advance_plant_wind hands each game its own wind."""

    def blown(self, game, material_game):
        shipped_fixtures.ambient_wind(self, 2.0)
        session_winds.WINDS["1800"].use(weather.Even((0.0, 1.0)))
        session_winds.WINDS["117"].use(weather.Even((-1.0, 0.0)))
        state = plant_wind_1800.WindState()
        state.enabled = True
        renderer = types.SimpleNamespace(
            game_lighting={"game": game, "wind_strength": 2.0} if game else {},
            model=types.SimpleNamespace(
                material_info={0: {"plant_wind": {"game": material_game}}}),
            _plant_wind=lambda: state, _casters_moved=lambda: None,
            _plant_wind_map=lambda _role, _slot: 0)
        gl_viewer.GLMeshRenderer._advance_plant_wind(
            renderer, types.SimpleNamespace(effect_seconds=lambda: 3.0))
        return state.wind, state.way

    def test_each_game_has_its_own(self):
        mine, other = (((0.0, 1.0), 2.0), (0.0, 6.0)), (((-1.0, 0.0), 2.0), (-6.0, 0.0))
        self.assertEqual(self.blown("1800", "1800"), mine)
        self.assertEqual(self.blown("117", "117"), other)
        self.assertEqual(self.blown("", "117"), other)      # no light document's game
        self.assertEqual(self.blown("", "1800"), mine)

    def test_the_shaders_take_the_added_up_way(self):
        for text in (gl_viewer._FRAGMENT_SHADER, plant_wind_1800.GLSL):
            self.assertIn("u_wind_way", text)
            self.assertNotIn("u_wind.z * u_wind_time", text)
            self.assertNotIn("u_wind.z * t;", text)


if __name__ == "__main__":
    unittest.main()
