"""Anno 117's wind: its numbers, waits and gust."""
import math
import pathlib
import struct
import sys
import types
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import mesh_viewer  # noqa: E402
import weather_117 as weather  # noqa: E402
from tests import shipped_fixtures  # noqa: E402
from tests.test_weather import Draws  # noqa: E402

NUMBERS = weather.Numbers(loop=100.0, clock=1000.0, speed=10.0, half=0.5, first_angle=0.4,
                          second_angle=0.1, one=1.0, most=3.0, degree=math.pi / 180,
                          circle=2 * math.pi, reach=0.3, pace=0.2)
PROPERTIES = """<DefaultContainerValues><WindFeature /></DefaultContainerValues><DefaultValues>
<WindFeature><WindIndicatorDecalCfg>a.cfg</WindIndicatorDecalCfg>
<ChangeAfter_Min>60000</ChangeAfter_Min><ChangeAfter_Max>100000</ChangeAfter_Max>
<BlendDuration>20000</BlendDuration><MaxAngleChange>90</MaxAngleChange></WindFeature>"""
TURNING = weather.Turning(60000, 100000, 20000, 90.0)


class ReadTests(unittest.TestCase):
    def test_the_filled_feature_is_read(self):
        self.assertEqual(weather.turning_in(PROPERTIES), TURNING)
        self.assertIsNone(weather.turning_in(PROPERTIES.replace("BlendDuration", "Else")))
        self.assertIsNone(weather.turning_in(None))

    def load(self, missing=None):
        loads = [tuple(struct.pack("<f", 1.0) for _name in names) for names in weather._LOADS]
        if missing is not None:
            loads[missing] = None
        with (mock.patch.object(weather.engine_runtime.GameExecutable, "open", lambda _path: 1),
              mock.patch.object(weather.exe_instructions, "operands", lambda *_a: (0.2, 0.4)),
              mock.patch.object(weather.exe_instructions, "loads", side_effect=loads)):
            return weather.load_numbers("root")

    def test_a_number_missing_in_the_exe_means_none(self):
        self.assertEqual(self.load()[-2:], (0.2, 0.4))
        for run in range(len(weather._LOADS)):
            self.assertIsNone(self.load(run))


class RuleTests(unittest.TestCase):
    def test_the_first_wait_is_the_middle_and_the_others_are_drawn(self):
        draws = Draws(1.0, 0.5, 70000, -0.25, 100000)   # heading, turn, wait, turn, wait
        wind = weather.Weather(NUMBERS, TURNING, source=draws)
        self.assertAlmostEqual(wind.heading(80.0), 1.0)
        self.assertAlmostEqual(wind.heading(90.0), 1.25)
        self.assertAlmostEqual(wind.heading(149.0), 1.5)
        self.assertAlmostEqual(wind.heading(170.0), 1.25)
        self.assertEqual(draws.asked[2], (60000, 100000))
        self.assertAlmostEqual(draws.asked[1][1], math.pi / 2)

    def test_the_gust_follows_the_formula_of_the_exe(self):
        wind = weather.Weather(NUMBERS, None, source=Draws(0.0))
        reach = 0.3 * (math.sin(0.4) * 0.5 * math.sin(0.1) + 0.5)
        for seconds in (0.0, 0.7, 5.0, 103.0):
            u = seconds % 100.0 * 2.0
            self.assertAlmostEqual(wind.gust(seconds), math.sin(u - math.sin(u) / 2) * reach)

    def test_the_gust_scales_the_strength_up_to_the_limit(self):
        wind = weather.Weather(NUMBERS, None, source=Draws(0.0))
        self.assertAlmostEqual(wind.at(0.7, 2.0)[1], 2.0 * (1.0 + wind.gust(0.7)))
        self.assertEqual([wind.at(0.7, asked)[1] for asked in (0.0, 9.0)], [0.0, 3.0])


class ReachTests(unittest.TestCase):
    def test_turning_things_follow_it(self):
        shipped_fixtures.ambient_wind(self)
        weather.SESSION.use(weather.Weather(NUMBERS, None, source=Draws(math.pi / 2)))
        view = types.SimpleNamespace(is_night=lambda: False, effect_seconds=lambda: 3.0,
                                     unit_eye=None, day_share=lambda: 1.0,
                                     lighting_now=lambda: {"game": "117", "wind_strength": 1.0})
        self.assertAlmostEqual(mesh_viewer.MeshViewer.motion_context(view)["wind_dir"][1], 1.0)


if __name__ == "__main__":
    unittest.main()
