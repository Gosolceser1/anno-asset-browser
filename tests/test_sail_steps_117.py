"""Anno 117: sails that are taken in, and cloth that blows by itself."""
import math
import sys
import unittest
from array import array
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import anno_asset_browser as browser_module
import cloth
import cloth_117
import engine_runtime
import rdm_mesh
import sail_steps_117
import shader_sources
import viewer_cloth

# Made-up bits, so that the tests need no game.
BITS = sail_steps_117.Bits(taken_in=8, own_wind=2, mark=64)
SHIP, SAIL = "data/s/ship.cfg", "data/s/sail.cfg"
IDENTITY = (1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)


def step(flags, conditions=0):
    return (f"<Config><ConfigType>RENDERFLAG_TRANSFORM</ConfigType><Flags>{flags}</Flags>"
            f"<Conditions>{conditions}</Conditions></Config>")


def entry(kind, name, steps="", more=""):
    return (f"<Config><ConfigType>{kind}</ConfigType><FileName>{name}</FileName>"
            f"<Transformer>{steps}</Transformer>{more}</Config>")


def yard(*marked):
    """A mesh of three corners in a row; the *marked* ones have the bit up."""
    colours = bytes(value for vertex in range(3)
                    for value in (BITS.mark if vertex in marked else 0, 0, 0, 0))
    return rdm_mesh.RdmMesh("sail", array("f", (0, 0, 0, 1, 0, 0, 1, 0, 0)), colors=colours)


class WithBits(unittest.TestCase):
    def setUp(self):
        for patch in (mock.patch.object(sail_steps_117, "bits", return_value=BITS),
                      mock.patch.object(shader_sources, "current_game", return_value="117")):
            patch.start()
            self.addCleanup(patch.stop)


class StepTests(WithBits):
    def test_a_step_counts_while_its_conditions_hold(self):
        sail = entry("CLOTH", "a.rdm", step(2) + step(8, conditions=128))
        self.assertEqual(sail_steps_117.draw_flags(sail, 32), 2)
        self.assertEqual(sail_steps_117.draw_flags(sail, 128 | 32), 10)
        self.assertEqual(sail_steps_117.draw_flags(sail, None), 2)

    def test_a_file_hands_its_flags_on(self):
        self.assertEqual(sail_steps_117.draw_flags(entry("CLOTH", "a.rdm"), 32, 8), 8)
        self.assertEqual(sail_steps_117.draw_flags(entry("CLOTH", "a.rdm", step(2)), 32, 8), 10)

    def test_a_sail_needs_its_two_marked_corners_to_be_taken_in(self):
        def hidden(flags, mesh):
            return bool(sail_steps_117.hidden_reason(flags, lambda: mesh))
        self.assertTrue(hidden(8, yard(0, 1)))
        self.assertTrue(hidden(8, yard(0, 1, 2)))
        self.assertFalse(hidden(2, yard(0, 1)))
        self.assertFalse(hidden(8, yard(0)))
        self.assertFalse(hidden(8, yard(1, 2)))         # both in one place
        self.assertFalse(hidden(8, rdm_mesh.RdmMesh("bare", array("f", (0, 0, 0)))))
        self.assertFalse(hidden(8, None))

    def test_only_a_cloth_that_may_blows_by_itself(self):
        allowed, forbidden = (entry("CLOTH", "a.rdm", more=f"<AllowLocalWind>{value}"
                                    "</AllowLocalWind>") for value in (1, 0))
        self.assertTrue(sail_steps_117.blows_by_itself(allowed, 2))
        self.assertFalse(sail_steps_117.blows_by_itself(allowed, 8))
        self.assertFalse(sail_steps_117.blows_by_itself(forbidden, 2))

    def test_without_the_game_a_sail_hangs_out(self):
        with mock.patch.object(sail_steps_117, "bits", return_value=None):
            self.assertEqual(sail_steps_117.hidden_reason(8, lambda: yard(0, 1)), "")
            self.assertFalse(sail_steps_117.blows_by_itself(
                entry("CLOTH", "a.rdm", more="<AllowLocalWind>1</AllowLocalWind>"), 2))


class ShipTests(WithBits):
    """A ship that holds a sail: out while it sails (2000), in while it rests (1000)."""

    def walk(self, game="117", sequence=None, handed=""):
        wide = entry("CLOTH", "data/s/wide.rdm", step(2) + step(8, conditions=128),
                     "<AllowLocalWind>1</AllowLocalWind>")
        texts = {
            SHIP: f"<Files>{entry('FILE', SAIL, handed)}</Files>" + self.plays(1000, 2000),
            SAIL: (f"<Models>{entry('MODEL', 'data/s/mast.rdm')}</Models><Clothes>{wide}"
                   f"{entry('CLOTH', 'data/s/pennant.rdm')}</Clothes>" + self.plays(1000, 2000))}
        browser = object.__new__(browser_module.AssetBrowser)
        browser.app = SimpleNamespace(game=game)
        browser.entries = {path: ("x.rda", path) for path in (
            *texts, "data/s/wide.rdm", "data/s/mast.rdm", "data/s/pennant.rdm")}
        browser._read_entry = lambda path: texts.get(path, "")
        browser._pick_ref = lambda target, _ext, **_kwargs: (target, "")
        browser._first_mesh = lambda _path: yard(0, 1)
        browser._dep_reports = {}
        browser._sequence_choice = sequence and (SHIP, sequence)
        with mock.patch.object(browser_module, "_dbg"), \
                mock.patch.object(shader_sources, "current_game", return_value=game):
            placed = [row[0][7:-4] for row in browser._collect_cfg_package_nodes(SHIP)]
        entries = [component["entry"] for component in browser._last_package_components
                   if component.get("placement_index")]
        return placed, [bool(one.get(sail_steps_117.OWN_WIND)) for one in entries]

    @staticmethod
    def plays(*numbers):
        return "<Sequences>" + "".join(
            f"<Config><ConfigType>SEQUENCE</ConfigType><SequenceID>{number}</SequenceID>"
            "<Track><TrackElement><Type>2</Type><StartTime>0</StartTime>"
            "<EndTime>1000</EndTime><Condition>"
            f"{128 if number == 1000 else 32}</Condition></TrackElement></Track></Config>"
            for number in numbers) + "</Sequences>"

    def test_a_ship_at_rest_has_its_sail_in(self):
        self.assertEqual(self.walk(), (["mast", "pennant"], [False, False]))

    def test_a_sail_that_is_out_blows_by_itself(self):
        self.assertEqual(self.walk(sequence=2000),
                         (["mast", "wide", "pennant"], [False, True, False]))

    def test_a_file_that_takes_its_sails_in(self):
        self.assertEqual(self.walk(sequence=2000, handed=step(8))[0], ["mast"])

    def test_anno_1800_does_not_know_the_step(self):
        with mock.patch.object(sail_steps_117, "draw_flags", side_effect=AssertionError):
            self.assertEqual(self.walk("1800")[0], ["mast", "wide", "pennant"])


class OwnWindTests(unittest.TestCase):
    RULES = cloth.Rules(0.066, 0.2, 1.2, 0.5, 0.5, 30.0, 0.2, 3.0, 11.0, 0.05,
                        0.8, 16.0, 5.0, 2.0, 0.4, 0.1, -1.0 / 15.0, 0.2)
    WIND = cloth.OwnWind(0.2, 0.8, 16.0, 5.0, 2.0)
    MESH = cloth_117.ClothMesh([(0, 0, 0), (1, 0, 0), (0, -1, 0)], [(0, 2, 1)],
                               [(255, 0, 0, 0), (255, 0, 0, 0), (0, 0, 0, 0)])

    def setUp(self):
        numbers = cloth_117.Numbers(self.RULES, 1.3, 3.0, 1.0, 4, 3, 1.3, 0.25, 0.001,
                                    7.0, 1.3, 0.5, 320000, self.WIND)
        patch = mock.patch.object(cloth_117, "numbers", return_value=numbers)
        patch.start()
        self.addCleanup(patch.stop)

    def state(self, own_wind=True, matrix=IDENTITY, allowed=True):
        params = cloth_117.ClothParams(gravity=0.05, wind_strength=2.0, allow_local_wind=allowed,
                                       local_wind_direction=math.pi / 2)
        return cloth_117.ClothState(self.MESH, params, matrix, own_wind=own_wind)

    def test_it_blows_along_its_own_direction_without_gravity(self):
        gravity, wind = self.state().forces(1 / 60, (1.0, 0.0, 0.0))
        self.assertEqual(gravity, (0.0, 0.0, 0.0))
        for got, expected in zip(wind, (0.0, 0.0, 0.2 * 2.0)):
            self.assertAlmostEqual(got, expected)

    def test_the_direction_turns_and_the_gusts_come_with_the_cloth(self):
        state = self.state(matrix=(0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 3, 0, 0, 1))
        state.time = 1.9
        _gravity, wind = state.forces(1 / 60, (0.0, 0.0, 1.0))
        gust = 1 + 0.2 * math.sin(0.8 * 1.9) ** 16 * math.sin(5 * 1.9) ** 2
        for got, expected in zip(wind, (0.4 * gust, 0.0, 0.0)):
            self.assertAlmostEqual(got, expected)

    def test_the_weather_blows_where_the_step_or_the_file_does_not_say_so(self):
        for state in (self.state(own_wind=False), self.state(allowed=False)):
            gravity, _wind = state.forces(1 / 60, (1.0, 0.0, 0.0))
            self.assertAlmostEqual(gravity[1], -0.05)

    def test_the_viewer_hears_it_from_the_cfg_entry(self):
        model = SimpleNamespace(cloth_parts=[])
        for placed in ({sail_steps_117.OWN_WIND: True, "name": "sail"}, {"name": "flag"}, None):
            viewer_cloth.note_part(
                model, material=0, sim={"game": "117"}, triangle_start=0, corners=[0, 1, 2],
                positions=[(0, 0, 0)] * 3, normals=None, indices=[0, 1, 2],
                colours=[(0, 0, 0, 0)] * 3, matrix=IDENTITY, entry=placed)
        self.assertEqual([part["sim"] for part in model.cloth_parts], [
            {"game": "117", sail_steps_117.OWN_WIND: True}, {"game": "117"}, {"game": "117"}])


@unittest.skipUnless(engine_runtime.executable_path("117", engine_runtime.installed_root("117")),
                     "Anno 117 is not installed")
class InstalledTests(unittest.TestCase):
    def test_the_exe_holds_the_bits(self):
        found = sail_steps_117.bits()
        self.assertIsNotNone(found)
        self.assertEqual([bin(bit).count("1") for bit in found], [1, 1, 1])
        self.assertEqual(len(set(found)), 3)


if __name__ == "__main__":
    unittest.main()
