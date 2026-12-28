"""The soft darkening around buildings: grids, their sum, rules and materials."""
import math
import struct
import sys
import unittest
from array import array
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import exe_instructions  # noqa: E402
import filedb_tree  # noqa: E402
import gl_probe_volume  # noqa: E402
import probe_rules_117  # noqa: E402
import probe_rules_1800  # noqa: E402
import probe_scene  # noqa: E402
import probe_shader_numbers  # noqa: E402
import probe_volume  # noqa: E402
import shader_sources  # noqa: E402

RANGES = (3.0, 1.5, 1.5, 1.5)
STILL = (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
LIGHTING = """
#ifndef GI_SHADOW_SAMPLES
	#define GI_SHADOW_SAMPLES	16
#endif
	#define GI_SHADOW_RADIUS	80.0
	float  terrainHeight = SampleTerrainHeightMap(samplePosWS) - 0.5;
	float dirBoost = 2.0;
"""
PROBE = """#define PROBE_SAMPLE_OFFSET 1.0
#define OCCLUSION_SH_RANGE	float4(3.0, 1.6, 1.6, 1.6)
#define IRRADIANCE_SH_RANGE float4(3.0, 1.6, 1.6, 1.6)
"""
RANDOM = """float RandomFromPos(float3 p3)
{
	p3  = frac(p3 * 443.8975);
	p3 += dot(p3, p3.yzx + 19.19);
	return frac((p3.x + p3.y) * p3.z);
}
"""
TEXTS = {probe_shader_numbers.LIGHTING: LIGHTING, probe_shader_numbers.PROBE: PROBE,
         probe_shader_numbers.RANDOM: RANDOM}


def rules(**changes):
    values = dict(game="1800", strength=1.0, maximum=0.75, reflections=True, bounce=1.0,
                  fade=(60.0, 8.0), layers=4, ranges=RANGES, steps=127.0, rounds_grids=False,
                  ground=(0.0, 0.0, 0.0, 0.0), skip_flag=0x400, least_height=0.5, offset=1.0,
                  lift=0.5, boost=2.0, bounce_shadow=(80.0, 16), random=(443.8975, 19.19))
    values.update(changes)
    return probe_volume.ProbeRules(**values)


def grid(size, cells, origin=(0.0, 0.0, 0.0)):
    """*cells*: place -> its sixteen numbers."""
    values = array("f", bytes(64 * size[0] * size[1] * size[2]))
    for (x, y, z), numbers in cells.items():
        first = ((z * size[1] + y) * size[0] + x) * 16
        values[first:first + 16] = array("f", numbers)
    return probe_volume.Grid(size, origin, 1.0, values)


def cell(volume, part, x, layer, z):
    at = 4 * ((layer * volume.size[1] + z - volume.origin[1]) * volume.size[0]
              + x - volume.origin[0])
    return struct.unpack_from("<4b", volume.parts[part], at)


FULL = (1.5, 0.75, 0.0, 0.0) + (3.0, 0.0, 0.0, 0.0) + (0.0,) * 8


class GridTests(unittest.TestCase):
    def test_a_grid_is_read_by_its_names(self):
        held = [("Config", [("ProbeGrid", [
            ("Dimensions", struct.pack("<3i", 2, 1, 1)),
            ("GridOriginRS", struct.pack("<3f", -1.0, 0.0, -2.0)),
            ("VoxelSizeRS", struct.pack("<f", 1.0)),
            ("Data", [("None", [("IrradianceRed", struct.pack("<4f", 1, 2, 3, 4))]),
                      ("None", [("Occlusion", struct.pack("<4f", 5, 6, 7, 8))])])])])]
        with mock.patch.object(filedb_tree, "parse", return_value=held):
            found = probe_volume.read_grid(b"", "Config")
            self.assertIsNone(probe_volume.read_grid(b"", "Prop"))
            held[0][1][0][1][3][1].pop()
            with self.assertRaises(filedb_tree.BadFile):
                probe_volume.read_grid(b"", "Config")
        self.assertEqual((found.size, found.origin, found.cell),
                         ((2, 1, 1), (-1.0, 0.0, -2.0), 1.0))
        self.assertEqual(list(found.values[4:8]), [1, 2, 3, 4])
        self.assertEqual(list(found.values[16:20]), [5, 6, 7, 8])

    def test_bytes_round_to_even_and_stop(self):
        kept = probe_volume.rounded(grid((1, 1, 1), {(0, 0, 0): (9.0, 0.01) + (0.0,) * 14}),
                                    rules())
        self.assertAlmostEqual(kept.values[0], 3.0, 5)
        self.assertAlmostEqual(kept.values[1], 1.5 / 127, 6)


class SumTests(unittest.TestCase):
    def test_a_grid_that_fits_the_cells_is_copied(self):
        # Layer n is read at height n, so a cell centred there needs an origin at -0.5.
        placed = probe_volume.Placed(grid((1, 1, 1), {(0, 0, 0): FULL}, (0.0, 0.5, 0.0)), STILL)
        volume = probe_volume.build([placed], rules())
        self.assertEqual(cell(volume, 0, 0, 1, 0), (64, 64, 0, 0))     # 63.5 to even
        self.assertEqual(cell(volume, 1, 0, 1, 0), (127, 0, 0, 0))
        self.assertEqual(cell(volume, 0, 0, 0, 0), (0, 0, 0, 0))
        self.assertEqual((volume.origin, volume.size, volume.layers, volume.grids),
                         ((-1, -1), (4, 4), 4, 1))

    def test_between_two_heights_it_is_mixed(self):
        placed = probe_volume.Placed(grid((1, 1, 1), {(0, 0, 0): FULL}, (0.0, 0.0, 0.0)), STILL)
        volume = probe_volume.build([placed], rules())
        for layer in (0, 1):
            self.assertEqual(cell(volume, 0, 0, layer, 0)[0], 32)

    def test_directions_turn_with_the_object(self):
        # A quarter turn about the height: x becomes -z.
        quarter = (0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
                   5.0, 0.0, 9.0, 1.0)
        placed = probe_volume.Placed(grid((1, 1, 1), {(0, 0, 0): FULL}, (0.0, 0.5, 0.0)), quarter)
        volume = probe_volume.build([placed], rules())
        self.assertEqual(cell(volume, 0, 5, 1, 8), (64, 0, 0, -64))

    def test_no_number_becomes_the_lowest_byte_beside_it_too(self):
        nan = float("nan")
        cells = {(0, 0, 0): FULL[:5] + (nan, nan, nan) + FULL[8:], (1, 0, 0): FULL}
        placed = probe_volume.Placed(grid((2, 1, 1), cells, (0.0, 0.5, 0.0)), STILL)
        volume = probe_volume.build([placed], rules())
        self.assertEqual(cell(volume, 1, 0, 1, 0), (127, -128, -128, -128))
        self.assertEqual(cell(volume, 0, 0, 1, 0), (64, 64, 0, 0))
        self.assertEqual(cell(volume, 1, 1, 1, 0), (127, 0, 0, 0))

    def test_an_enlarged_object_spreads_its_grid(self):
        twice = tuple(2.0 * value if at < 12 else value for at, value in enumerate(STILL))
        placed = probe_volume.Placed(
            grid((2, 1, 2), {(x, 0, z): FULL for x in (0, 1) for z in (0, 1)}), twice)
        volume = probe_volume.build([placed], rules())
        self.assertEqual(cell(volume, 0, 1, 1, 1), (64, 64, 0, 0))
        self.assertEqual(volume.size, (7, 7))

    def test_grids_add_up_and_the_ground_is_everywhere_below(self):
        placed = probe_volume.Placed(grid((1, 1, 1), {(0, 0, 0): FULL}, (0.0, 0.5, 0.0)), STILL)
        ground = probe_volume.ground_values(3.0, 0.3, 1.0)
        self.assertAlmostEqual(ground[0], 0.3 / math.sqrt(3.0))
        volume = probe_volume.build([placed, placed], rules(ground=ground))
        self.assertEqual(cell(volume, 0, 0, 1, 0)[0], 127)
        self.assertEqual(cell(volume, 0, -1, 0, -1)[2], round(-0.3 / 1.5 * 127))
        self.assertEqual(cell(volume, 0, -1, 1, -1), (0, 0, 0, 0))
        self.assertEqual(probe_volume.build([], rules()).size, (2, 2))


CFG = ("<Config><ConfigType>MAIN</ConfigType><RenderPropertyFlags>{}</RenderPropertyFlags>"
       "<Extent.y>{}</Extent.y></Config>")


class SceneTests(unittest.TestCase):
    def found(self, texts, placed, wanted=None):
        asked = []

        def read_bytes(path):
            asked.append(path)
            return b"grid"
        with mock.patch.object(probe_volume, "read_grid",
                               return_value=grid((1, 1, 1), {(0, 0, 0): FULL})):
            grids = probe_scene.grids(placed, wanted or rules(), texts.get, read_bytes, None)
        return grids, asked

    def test_flag_and_height_leave_out_an_object_with_its_files(self):
        texts = {"a.cfg": CFG.format(0, 1.0), "low.cfg": CFG.format(0, 0.4),
                 "off.cfg": CFG.format(0x400, 9.0)}
        item = probe_scene.PlacedCfg
        placed = [item("a.cfg", STILL, 0, 0.0), item("off.cfg", STILL, 1, 0.0),
                  item("a.cfg", STILL, 2, 0.0), item("a.cfg", STILL, 1, -2.0),
                  item("low.cfg", STILL, 1, 0.0)]
        grids, asked = self.found(texts, placed)
        self.assertEqual([item.world[13] for item in grids], [0.0, 2.0])
        self.assertEqual(asked, ["a.bfg"])

    def test_the_scale_counts_for_the_height(self):
        twice = tuple(2.0 * value if at < 12 else value for at, value in enumerate(STILL))
        grids, _asked = self.found({"low.cfg": CFG.format(0, 0.4)},
                                   [probe_scene.PlacedCfg("low.cfg", twice, 0, 0.0)])
        self.assertEqual(len(grids), 1)

    def test_only_a_game_that_keeps_bytes_rounds(self):
        placed = [probe_scene.PlacedCfg("a.cfg", STILL, 0, 0.0)]
        for rounds in (False, True):
            with mock.patch.object(probe_volume, "rounded", side_effect=lambda g, _r: g) as made:
                self.found({"a.cfg": CFG.format(0, 1.0)}, placed, rules(rounds_grids=rounds))
            self.assertEqual(made.called, rounds)

    def test_an_unreadable_grid_is_told(self):
        told = []
        with mock.patch.object(probe_volume, "read_grid", side_effect=filedb_tree.BadFile("x")):
            grids = probe_scene.grids(
                [probe_scene.PlacedCfg("a.cfg", STILL, 0, 0.0)], rules(),
                {"a.cfg": CFG.format(0, 1.0)}.get, lambda _path: b"?",
                lambda message, **fields: told.append(fields["path"]))
        self.assertEqual((grids, told), ([], ["a.bfg"]))

    def test_ships_have_no_ground(self):
        for name, wanted in (("TradeShip", True), ("AirShip", True), ("ShipConfiguration", True),
                             ("Monument_with_Shipyard", False), (None, False)):
            self.assertEqual(probe_scene.without_ground([name]), wanted, name)


def packed(form, *values):
    return struct.pack(form, *values)


class RuleTests(unittest.TestCase):
    def read(self, module, numbers, loads, texts=None):
        told = []
        texts = TEXTS if texts is None else texts
        reader = mock.Mock(executable=object())
        with (mock.patch.object(shader_sources, "source_text", lambda _game, path: texts.get(path)),
              mock.patch.object(module.engine_runtime, "open_reader", return_value=reader),
              mock.patch.object(exe_instructions, "operands",
                                lambda _exe, name, _wanted, _nf: numbers.get(name)),
              mock.patch.object(exe_instructions, "loads",
                                lambda _exe, name, _wanted, _nf: loads.get(name)),
              mock.patch.object(module.debug_tools, "log",
                                lambda *_a, **fields: told.append(fields["name"]))):
            return module._read.__wrapped__("root"), told

    ranges = packed("<4f", 3.0, 1.6, 1.6, 1.6)
    NUMBERS_1800 = {"ProbeStrength": (1.0, 0.75, 0.9), "ProbeFading": (60.0, 8.0),
                    "ProbeLayers": (7,), "ProbeSkipFlag": (0x400,), "ProbeQuality": (0x3D8A,)}
    LOADS_1800 = {"ProbeGround3": (packed("<f", 3.0),), "ProbeGroundShare": (packed("<f", 0.2),),
                  "ProbeGroundOne": (packed("<f", 1.0),),
                  "ProbePacking": (ranges, packed("<4f", *(127.0,) * 4)),
                  "ProbeLeastHeight": (packed("<f", 0.5),),
                  "ProbeQualityWord": (packed("<H", 0x3C8B),)}

    def test_1800(self):
        found, told = self.read(probe_rules_1800, self.NUMBERS_1800, self.LOADS_1800)
        self.assertEqual(told, [])
        self.assertEqual((found.strength, found.maximum, found.bounce), (1.0, 0.75, 0.9))
        self.assertEqual((found.layers, found.steps, found.rounds_grids), (7, 127.0, False))
        self.assertEqual((found.offset, found.lift, found.boost), (1.0, 0.5, 2.0))
        self.assertEqual((found.bounce_shadow, found.random), ((80.0, 16), (443.8975, 19.19)))

    def test_1800_the_menu_switches_both_parts(self):
        loads = {**self.LOADS_1800, "ProbeQualityWord": (packed("<H", 0x3D8A ^ 0x0001),)}
        found, _told = self.read(probe_rules_1800, self.NUMBERS_1800, loads)
        self.assertEqual((found.strength, found.bounce), (1.0, 0.0))

    def test_117(self):
        one, = struct.unpack("<I", packed("<f", 1.0))
        numbers = {"ProbeMaximum": (0xF2800000, 0.75), "ProbeFading": (60.0, 8.0),
                   "ProbeLayers": (7,), "ProbeSkipFlag": (0x400,), "ProbeQuality": (0x101, 1),
                   "ProbeBounceOff": (0,)}
        steps = packed("<4f", *(127.0,) * 4)
        loads = {"ProbeStrength": (packed("<I", (one - 0xF2800000) & 0xFFFFFFFF),),
                 "ProbeGround": tuple(packed("<f", value) for value in (3.0, 0.2, 1.0)),
                 "ProbeGrids": (self.ranges, packed("<4f", *(1.0 / 127.0,) * 4)),
                 "ProbePacking": (steps, self.ranges), "ProbeLeastHeight": (packed("<f", 0.5),)}
        found, told = self.read(probe_rules_117, numbers, loads)
        self.assertEqual(told, [])
        self.assertEqual((found.strength, found.bounce, found.rounds_grids), (1.0, 0.0, True))
        found, told = self.read(probe_rules_117, {**numbers, "ProbeBounceOff": (1,)}, loads)
        self.assertEqual((found, told), (None, ["ProbeBounceOff"]))

    def test_a_missing_number_turns_it_off(self):
        for name in self.NUMBERS_1800:
            found, _told = self.read(
                probe_rules_1800, {**self.NUMBERS_1800, name: None}, self.LOADS_1800)
            self.assertIsNone(found, name)
        found, told = self.read(probe_rules_1800, self.NUMBERS_1800, self.LOADS_1800,
                                {**TEXTS, probe_shader_numbers.PROBE: ""})
        self.assertIsNone(found)
        self.assertEqual(len(told), 1)

    def test_loads_follow_the_displacement(self):
        code = bytes.fromhex("0f2815") + packed("<i", 0x20 - 7)
        image = code + bytes(0x20 - 7) + packed("<f", 4.0)
        executable = mock.Mock(read=lambda at, size: (image[at:at + size], ""))
        wanted = exe_instructions.Instruction("0f2815????????", 0, ((7, 4),))
        self.assertEqual(exe_instructions.loads(executable, "x", wanted, None),
                         (packed("<f", 4.0),))


class MaterialTests(unittest.TestCase):
    def use(self, wanted, defines, kind=0, blended=False):
        with mock.patch.object(gl_probe_volume, "_defines", return_value=defines):
            return gl_probe_volume.use_of({"shader_effect": "a.fx"}, wanted, kind, blended)

    def test_1800_follows_the_effect(self):
        everything = 1 | 2 | 4
        self.assertEqual(self.use(rules(), set()), everything)
        self.assertEqual(self.use(rules(), set(), kind=2, blended=True), everything)
        self.assertEqual(self.use(rules(), {"DISABLE_GLOBAL_ILLUMINATION"}), 3)
        self.assertEqual(self.use(rules(), {"DISABLE_LSAO_SAMPLING"}), 4)
        self.assertEqual(self.use(rules(), {"BRDF_ENABLE_PER_VERTEX_LIGHTING"}), everything | 8)
        self.assertEqual(self.use(rules(), None), 0)
        self.assertEqual(gl_probe_volume.use_of({}, rules(), 0, False), 0)

    def test_117_leaves_out_what_is_seen_through(self):
        wanted = rules(game="117", bounce=0.0)
        self.assertEqual(self.use(wanted, set()), 3)
        self.assertEqual(self.use(wanted, {"DISABLE_LSSO_SAMPLING"}), 1)
        self.assertEqual(self.use(wanted, set(), blended=True), 0)
        self.assertEqual(self.use(wanted, set(), kind=3, blended=True), 3)
        for kind in (1, 2):
            self.assertEqual(self.use(wanted, set(), kind=kind), 0)

    def test_an_include_counts(self):
        files = {"data/shaders/fx/a.fx": '#include "../include/b.fxh"\n',
                 "data/shaders/include/b.fxh": "#define DISABLE_GLOBAL_ILLUMINATION\n"}
        with mock.patch.object(shader_sources, "source_text",
                               lambda _game, path, read=None: files.get(path)):
            self.assertEqual(gl_probe_volume._defines("1800", "data/shaders/fx/a.fx"),
                             {"DISABLE_GLOBAL_ILLUMINATION"})

    def test_the_picture_starts_over_on_both_sides(self):
        volume = probe_volume.Volume((0, 0), (1, 1), 2, (b"aaaabbbb", b"ccccdddd"), 0)
        self.assertEqual(gl_probe_volume.picture(volume, 2),
                         (b"bbbbaaaabbbbaaaa" b"ddddccccddddcccc", 8))
        self.assertEqual(gl_probe_volume.picture(volume, 1)[1], 4)

    def test_the_looked_at_point(self):
        view = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 2, 3, -10, 1]      # moved, not turned
        self.assertEqual(gl_probe_volume.looked_at(view, (0.0, 0.0, 4.0)), (-2, -3, 4.0))


if __name__ == "__main__":
    unittest.main()
