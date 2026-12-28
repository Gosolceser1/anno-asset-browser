"""Anno 1800's wind: its numbers, waits, gusts, and what it blows on."""
import math
import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import mesh_viewer  # noqa: E402
import viewer_cloth  # noqa: E402
import weather_1800 as weather  # noqa: E402
from tests import shipped_fixtures  # noqa: E402
from tests.test_weather import Draws  # noqa: E402

NUMBERS = weather.Numbers(clock=1000.0, loop=100.0, sine=0.5, cosine=0.25, slow=0.2, gust=2.0,
                          least=0.5, most=3.0, circle=2 * math.pi, degree=math.pi / 180)
CALM = NUMBERS._replace(gust=0.0)
ASSETS = """<Asset><Template>Other</Template><Default><Wind><ChangeInterval>1</ChangeInterval></Wind>
</Default></Asset><Asset><Template>WeatherFeature</Template><Values><WeatherPresets>
<Default><Snow/><Wind><ChangeInterval>70000</ChangeInterval>
<ChangeIntervalRandomDeviation>20000</ChangeIntervalRandomDeviation>
<BlendInterval>10000</BlendInterval><MaxDirectionChange>45</MaxDirectionChange></Wind></Default>
<Storm><Wind><ChangeInterval>5</ChangeInterval></Wind></Storm></WeatherPresets></Values></Asset>"""


class ReadTests(unittest.TestCase):
    def test_the_default_weather_of_the_right_asset(self):
        self.assertEqual(weather.turning_in(ASSETS), weather.Turning(70000, 20000, 10000, 45.0))
        self.assertIsNone(weather.turning_in(ASSETS.replace("BlendInterval", "Else")))
        self.assertIsNone(weather.turning_in(""))

    def test_a_number_missing_in_the_exe_means_none(self):
        reader = types.SimpleNamespace(rip_float=lambda at, _form, _name: float(at & 0xFF))
        self.assertEqual(weather.load_numbers(reader).clock, 0x39)
        reader.rip_float = lambda _at, _form, name: None if name == "Wind.most" else 1.0
        self.assertIsNone(weather.load_numbers(reader))


class RuleTests(unittest.TestCase):
    def test_every_wait_is_the_interval_give_or_take(self):
        draws = Draws(0.1, -20000, -0.5, 0)     # heading, wait, turn, wait
        wind = weather.Weather(CALM, weather.Turning(70000, 20000, 10000, 45.0), source=draws)
        self.assertAlmostEqual(wind.heading(49.9), 0.1)
        self.assertAlmostEqual(wind.heading(119.0), (0.1 - 0.5) % (2 * math.pi))
        self.assertEqual(draws.asked[1], (-20000, 20000))
        self.assertAlmostEqual(draws.asked[2][1], math.pi / 4)

    def test_without_the_asset_it_keeps_its_heading(self):
        wind = weather.Weather(CALM, None, source=Draws(2.0))
        self.assertEqual((wind.heading(0.0), wind.heading(1e6)), (2.0, 2.0))

    def test_the_gust_follows_the_formula_of_the_exe(self):
        wind = weather.Weather(NUMBERS, None, source=Draws(0.0))
        for seconds in (0.0, 3.0, 98.0, 103.0):
            t = seconds % 100.0
            expected = 2.0 * (math.sin(t / 2) * math.cos(t / 4) - math.sin(math.cos(t / 5) * t / 5))
            self.assertAlmostEqual(wind.gust(seconds), expected)

    def test_the_strength_stays_between_the_limits(self):
        wind = weather.Weather(CALM, None, source=Draws(0.0))
        self.assertEqual([wind.at(5.0, asked)[1] for asked in (0.0, 1.111, 9.0)], [0.5, 1.111, 3.0])


class ReachTests(unittest.TestCase):
    def setUp(self):
        shipped_fixtures.ambient_wind(self)
        weather.SESSION.use(weather.Weather(CALM, None, source=Draws(math.pi / 2)))  # to +z

    def test_cloth_and_turning_things_share_it(self):
        run = types.SimpleNamespace(
            seconds=3.0, mirror_x=True, game="1800", feels=None,
            state=types.SimpleNamespace(in_view_space=True))
        self.assertAlmostEqual(viewer_cloth._Run.wind.fget(run)[2], 1.111)
        view = types.SimpleNamespace(is_night=lambda: False, effect_seconds=lambda: 3.0,
                                     unit_eye=None, day_share=lambda: 1.0,
                                     lighting_now=lambda: {"game": "1800", "wind_strength": 1.111})
        self.assertAlmostEqual(mesh_viewer.MeshViewer.motion_context(view)["wind_dir"][1], 1.0)

    def test_no_light_document_no_strength(self):
        self.assertEqual(weather.SESSION.wind(3.0, None), (weather.CONSTRUCTED, None))
        self.assertEqual(weather.SESSION.way(3.0, None), (0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
