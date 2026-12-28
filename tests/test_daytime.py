"""The games' clock and what each time of day shows."""
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cfg_text  # noqa: E402
import daytime  # noqa: E402
import daytime_117  # noqa: E402
import daytime_1800  # noqa: E402
import studio_lighting  # noqa: E402

MAP = (6.0, 8.0, 18.0, 21.0, 6.0, 15.0)
ASSET = ("<Asset>" + daytime.FEATURE + "<FixTimes><Dawn><Time>6</Time></Dawn>"
         "<Night><Icon>1</Icon></Night></FixTimes>"
         + "".join(f"<{tag}>{value}</{tag}>" for tag, value in zip(daytime.MAP_TAGS, MAP))
         + "</Asset>")
ROMAN = (-0.2, 0.644444)
NUMBERS_117 = types.SimpleNamespace(edge=0.1, moon_low=-0.8, moon_high=0.6, lowest_light=0.15)
NUMBERS_1800 = types.SimpleNamespace(twilight=0.2, sunrise=0.2, half=0.1, day=0.3, night=0.1)


def slices(moment):
    return [number for number in range(6) if cfg_text.day_slice_shown(number, moment)]


class ClockTests(unittest.TestCase):
    def test_settings_come_from_the_asset(self):
        self.assertEqual(daytime.settings("<Asset></Asset>" + ASSET),
                         {"times": {"Dawn": 6.0, "Night": 0.0}, "map": MAP})
        self.assertIsNone(daytime.settings("<Asset></Asset>"))

    def test_clock_hours_become_light_hours(self):
        for hour, light in ((0, 0), (6, 6), (8, 8), (13, 11.5), (18, 15), (21, 18), (22.5, 21)):
            self.assertAlmostEqual(daytime.light_fraction(hour, MAP) * 24.0, light)


class Moment117Tests(unittest.TestCase):
    def at(self, hour):
        return daytime_117.moment("", daytime.light_fraction(hour, MAP), *ROMAN, NUMBERS_117.edge)

    def test_torches_burn_from_the_evening_until_after_sunrise(self):
        self.assertEqual(slices(self.at(0)), [0, 1, 2])
        self.assertEqual(slices(self.at(12)), [3, 4, 5])
        self.assertNotIn(2, slices(self.at(18)))
        self.assertIn(2, slices(self.at(21)))
        self.assertIn(2, slices(self.at(6)))
        self.assertNotIn(2, slices(self.at(7)))

    def test_night_is_told_by_the_sun(self):
        self.assertTrue(self.at(0))
        self.assertFalse(self.at(6))

    def test_the_moon_stands_highest_at_midnight(self):
        self.assertAlmostEqual(daytime_117.moon(0.0, NUMBERS_117, 0.0)[1], 0.6)
        self.assertAlmostEqual(daytime_117.sun(0.5, *ROMAN, 0.0)[1], ROMAN[1])


class Moment1800Tests(unittest.TestCase):
    def test_values_as_the_engine_steps_them(self):
        def values(fraction):
            m = daytime_1800.moment("", fraction, NUMBERS_1800)
            return [round(v, 4) for v in (m.day_ratio, m.day_value, m.night_value)]
        self.assertEqual(values(0.0), [0.0, 0.0, 1.0])
        self.assertEqual(values(0.25), [0.75, 0.5, 0.0])
        self.assertEqual(values(0.75), [0.75, 0.5, 0.0])
        self.assertEqual(values(0.5), [1.0, 1.0, 0.0])


class ExeTests(unittest.TestCase):
    def test_constants_of_the_installed_games(self):
        for module, expected in ((daytime_117, NUMBERS_117), (daytime_1800, NUMBERS_1800)):
            numbers = module.constants()
            if numbers is None:
                self.skipTest(module.GAME + " is not installed")
            for name, value in vars(expected).items():
                self.assertAlmostEqual(getattr(numbers, name), value, 5, name)


class WorldTests(unittest.TestCase):
    def test_the_game_is_remembered_at_its_time_of_day(self):
        state = studio_lighting.ShadingState()
        state.choose_world("Game Night")
        self.assertEqual((state.world, studio_lighting.game_time(state.world)),
                         ("Game Night", "Night"))
        self.assertTrue(studio_lighting.night_in("Game Night", None))
        self.assertFalse(studio_lighting.night_in("Game", {"moment": "unused"}))
        state.choose_world("Night")
        self.assertEqual((state.world, studio_lighting.game_time("Night")), ("Night", ""))


class NightLightTests(unittest.TestCase):
    """What the hour changes beyond the sun."""
    SHADER = ("//return 1.0 - (saturate((cDayNight.z - 0.5) * 2.0)"
              " + saturate((cDayNight.y - 0.25) * 4.0));\n")
    CUBES = "".join(f"<{kind}CubePath{i}>{kind}{i}.dds</{kind}CubePath{i}>"
                    for kind in ("Diffuse", "Specular") for i in range(3))

    @staticmethod
    def moment(day_ratio, day_value, is_day):
        return daytime.Moment("Dusk", 0.75, is_day, day_ratio, day_value, 0.0)

    def cubes(self, moment):
        import game_lighting
        found = game_lighting._cubes_1800(self.CUBES, moment, lambda _path: self.SHADER)
        return found["diffuse_cube"], found["diffuse_cube_2"], found["cube_share"]

    def test_1800_blends_the_sky_cubes_of_the_hour(self):
        self.assertEqual(self.cubes(None), ("diffuse0.dds", "", 0.0))
        self.assertEqual(self.cubes(self.moment(1.0, 1.0, True)),
                         ("diffuse0.dds", "diffuse1.dds", 0.0))
        self.assertEqual(self.cubes(self.moment(0.0, 0.0, False)),
                         ("diffuse2.dds", "diffuse1.dds", 0.0))
        # Dusk counts as day, so the moment is false: it still has its cubes.
        self.assertEqual(self.cubes(self.moment(0.75, 0.5, True)),
                         ("diffuse2.dds", "diffuse1.dds", 1.0))

    def test_1800_night_darkens_sprites_that_ask_for_it(self):
        import types
        import particle_playback as pp
        light = {"night_sprites": {"lit": 0.35, "additive": 0.3}}

        def left(additive, darken, lit_by=light):
            return pp.night_share(types.SimpleNamespace(
                additive=additive, darken_at_night=darken), lit_by)
        self.assertEqual([left(False, True), left(True, True), left(True, False)],
                         [0.35, 0.3, 1.0])
        self.assertEqual(left(True, True, {"night_sprites": None}), 1.0)
        self.assertTrue(pp.particle_entry_fields("")["darkenAtNight"])
        self.assertFalse(pp.particle_entry_fields(
            "<DarkenAtNight>0</DarkenAtNight>")["darkenAtNight"])

    def test_rigid_parts_follow_the_moment_not_just_night(self):
        import rdm_skin
        dusk, seen = self.moment(0.75, 0.5, True), []
        rig = rdm_skin.CompositeRig.__new__(rdm_skin.CompositeRig)
        rig.rigid = [((), False, ("gate",), None)]
        rig._gates_open = lambda _slot, _gates, _seconds, night: seen.append(night)
        rig._own_delta(0, 0.0, {"night": dusk})
        self.assertIs(seen[0], dusk)


if __name__ == "__main__":
    unittest.main()
