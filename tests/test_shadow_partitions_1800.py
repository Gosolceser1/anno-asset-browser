import math
import pathlib
import re
import sys
import types
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import engine_runtime  # noqa: E402
import gl_shadow_partitions as gl_parts  # noqa: E402
import gl_viewer  # noqa: E402
import shader_sources  # noqa: E402
import shadow_partitions  # noqa: E402
import shadow_partitions_1800 as parts  # noqa: E402

RULES = parts.PartitionRules1800(
    map_size=5120, most=4, step=0.25, one=1.0, look_range=1.3, look_power=2.0, half=0.5,
    parts=4, farthest=500.0, overlap=1.1, unused_split=9999999.0, nearest=5.0,
    short_count=3, short_part=1, short_factor=0.6667, empty_depth=0.9999999,
    plane_limit=1e-7, margin=10.0)

SHIPPED = """
#define SHADOW_MAP_CASCADE_COUNT	4
#define MAX_SHADOW_DISTANCE_WS		500.0
	#define SHADOW_CASCADE_OVERLAP_FACTOR		1.1
	if (partition >= cUsedShadowPartitions)
	{
		return 9999999.0;
	}
	minZ = max(minZ, 5.0);
	if (cUsedShadowPartitions == 3 && partition == 1)
	{
		splitDistanceVS *= 0.6667;
	}
	if (rDotn < 0.0000001)
	bool noTerrain = depthPS >= 0.9999999;
	float zOffset = 10.0;
"""


class RulesTest(unittest.TestCase):
    def test_a_view_ahead_uses_more_parts_than_one_from_above(self):
        self.assertEqual(RULES.count(-1.0, -0.9), 1)
        self.assertEqual(RULES.count(-0.7, -0.34), 2)
        self.assertEqual(RULES.count(-0.4, 0.05), 3)
        self.assertEqual(RULES.count(0.0, 0.5), 4)

    def test_the_pieces_fill_the_map_without_overlap(self):
        for count in range(1, 5):
            pieces = RULES.rectangles(count)
            self.assertEqual(len(pieces), count)
            self.assertAlmostEqual(sum(w * h for _x, _y, w, h in pieces), 1.0)
            self.assertEqual(len({piece[:2] for piece in pieces}), count)

    def test_splits_grow_by_the_same_factor(self):
        splits = RULES.splits(2, 10.0, 160.0)
        self.assertAlmostEqual(splits[0], 40.0)
        self.assertAlmostEqual(splits[1], 160.0)
        self.assertEqual(splits[2:], (9999999.0,) * 2)

    def test_the_second_of_three_parts_is_shorter(self):
        splits = RULES.splits(3, 10.0, 80.0)
        self.assertAlmostEqual(splits[0], 20.0)
        self.assertAlmostEqual(splits[1], 40.0 * 0.6667)
        self.assertAlmostEqual(splits[2], 80.0)

    def test_the_distances_are_held_between_the_games_limits(self):
        self.assertAlmostEqual(RULES.splits(1, 0.1, 9000.0)[0], 500.0)
        self.assertAlmostEqual(RULES.splits(2, 0.1, 500.0)[0], math.sqrt(5.0 * 500.0))

    def test_a_box_goes_out_to_whole_units(self):
        box = RULES.box((-1.2, 0.1, 3.5), (2.1, 4.0, 7.2))
        self.assertEqual(box, shadow_partitions.PartBox(-2, 3, 0, 4, -7.0, 18.0))
        self.assertIsNone(RULES.box((1e8,) * 3, (-1e8,) * 3))

    def test_the_projection_puts_the_top_in_the_first_row(self):
        box = shadow_partitions.PartBox(-2, 3, 0, 4, -7.0, 18.0)
        at = gl_viewer._mat_mul(box.projection(), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0,
                                                   -2.0, 4.0, 7.0, 1.0])[12:15]
        for value in at:
            self.assertAlmostEqual(value, -1.0)

    def test_a_sun_straight_above_has_another_up(self):
        self.assertEqual(shadow_partitions.light_up((0.0, -1.0, 0.0)), (1.0, 0.0, 0.0))
        self.assertEqual(shadow_partitions.light_up((0.1, -1.0, 0.0)), (0.0, 1.0, 0.0))


class ReadingTest(unittest.TestCase):
    def setUp(self):    # shader_sources remembers a file by its name
        for cache in (shader_sources._CACHE, shader_sources._CONSTANT_CACHE):
            patch = mock.patch.dict(cache, clear=True)
            patch.start()
            self.addCleanup(patch.stop)

    @classmethod
    def setUpClass(cls):
        root = engine_runtime.installed_root("1800")
        cls.reader = engine_runtime.open_reader("1800", root) if root else None
        if cls.reader is None or cls.reader.executable is None:
            raise unittest.SkipTest("Anno 1800 is not installed")

    def test_the_games_numbers(self):
        found = parts._read_rules(self.reader, lambda _path: SHIPPED.encode())
        self.assertEqual((found.map_size, found.most, found.step), (5120, 4, 0.25))
        self.assertAlmostEqual(found.look_range, 1.3, places=6)
        self.assertEqual((found.look_power, found.half, found.parts), (2.0, 0.5, 4))

    def test_a_missing_line_gives_no_rules(self):
        text = SHIPPED.replace("zOffset", "other")
        self.assertIsNone(parts._read_rules(self.reader, lambda _path: text.encode()))


class ShaderTest(unittest.TestCase):
    def test_both_casters_can_be_flattened(self):
        for source in (gl_viewer._SHADOW_VERTEX_SHADER, gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            self.assertIn("if (u_flatten > 0.5) gl_Position.z = clamp", source)

    def test_the_scene_asks_for_the_parts_first(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("if (u_sun_parts > 0) return sun_part(world, proj);", source)
        self.assertNotIn("v_light_pos", source)
        for name in gl_parts.UNIFORMS:
            self.assertRegex(source, r"uniform \w+ " + name + r"\b")
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)

    def test_shader_brackets_are_balanced(self):
        for source in (gl_parts._DISTANCES, gl_parts._BOUNDS, gl_parts._shrink(8)):
            text = re.sub(r"//.*", "", gl_parts._filled(source, RULES))
            self.assertEqual(text.count("{"), text.count("}"))
            self.assertEqual(text.count("#version"), 1)

    def test_noise_too_large_for_the_shader_is_refused(self):
        self.assertTrue(gl_parts.fits(RULES, types.SimpleNamespace(texels=bytes(1024))))
        self.assertFalse(gl_parts.fits(RULES, types.SimpleNamespace(texels=bytes(4096))))
        self.assertFalse(gl_parts.fits(None, types.SimpleNamespace(texels=b"")))
        self.assertFalse(gl_parts.fits(RULES, None))


class GameTest(unittest.TestCase):
    def renderer(self):
        made = gl_viewer.GLMeshRenderer.__new__(gl_viewer.GLMeshRenderer)
        made._sun_part_passes = {"1800": "one pass", "117": "other pass"}
        return made

    def test_each_games_own_light_has_its_parts(self):
        viewer = types.SimpleNamespace(engine_files=("1800", None))
        renderer = self.renderer()
        self.assertEqual(renderer._sun_parts(viewer, {"game": "1800"}), "one pass")
        self.assertEqual(renderer._sun_parts(viewer, {"game": "117"}), "other pass")
        self.assertIsNone(renderer._sun_parts(viewer, None))
        self.assertIsNone(renderer._sun_parts(types.SimpleNamespace(), {"game": "1800"}))


if __name__ == "__main__":
    unittest.main()
