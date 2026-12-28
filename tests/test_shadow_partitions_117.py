import pathlib
import sys
import types
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "app"))

import engine_runtime  # noqa: E402
import gl_shadow_partitions as gl_parts  # noqa: E402
import shader_sources  # noqa: E402
import shadow_partitions_117 as parts  # noqa: E402

RULES = parts.PartitionRules117(
    map_size=5120, most=4, step=0.25, one=1.0, look_range=1.3, look_power=2.0, half=0.5,
    parts=4, farthest=500.0, overlap=1.1, unused_split=9999999.0, nearest=0.5,
    empty_depth=1e-6, plane_limit=1e-7, margin=20.0,
    volume_share=0.8, volume_start=0.05, sky_fall=0.1)

SHIPPED = """
#define SHADOW_MAP_CASCADE_COUNT	4
	#define SHADOW_CASCADE_OVERLAP_FACTOR		1.1
	if (partition >= cUsedShadowPartitions)
	{
		return 9999999.0;
	}
		maxZ = min(maxZ,  0.8 * cShadowMaxDistance);
	minZ = max(minZ, 0.5);
	if (rDotn < 0.0000001)
		float prev = 0.05f;
			bool noTerrain = depthPS < 0.000001;
				else if (cUsedShadowPartitions > 1 && dir.y > -0.1 && cShadowVolumetricCascade)
	const float zOffset = 20.0;
"""


class RulesTest(unittest.TestCase):
    def test_the_part_that_holds_all_is_one_more(self):
        self.assertEqual(RULES.count(-1.0, -0.9), 1)
        self.assertEqual(RULES.count(-0.7, -0.34), 3)
        self.assertEqual(RULES.count(-0.4, 0.05), 4)
        self.assertEqual(RULES.count(0.0, 0.5), 4)

    def test_the_last_part_ends_where_shadows_do(self):
        self.assertEqual(RULES.splits(1, 3.0, 40.0)[0], 500.0)
        splits = RULES.splits(3, 10.0, 160.0)
        self.assertAlmostEqual(splits[0], 40.0)
        self.assertAlmostEqual(splits[1], 160.0)
        self.assertEqual(splits[2:], (500.0, 9999999.0))

    def test_the_other_parts_stay_within_their_share(self):
        self.assertAlmostEqual(RULES.splits(2, 0.1, 9000.0)[0], 400.0)
        self.assertAlmostEqual(RULES.splits(3, 0.1, 9000.0)[0], (0.5 * 400.0) ** 0.5)

    def test_the_last_part_takes_over_at_once(self):
        self.assertEqual([RULES.mixed(count) for count in (1, 2, 3, 4)], [0, 1, 2, 3])

    def test_nothing_is_what_lies_a_million_times_further(self):
        self.assertEqual(RULES.nothing_at(0.1, 1000.0), 1.0)
        self.assertLess(RULES.nothing_at(1e-6, 1000.0), 1.0)

    def test_the_corners_lie_just_before_the_eye(self):
        proj = [2.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, -1.0, -1.0, 0, 0, -0.2, 0]
        to_world = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 10.0, 20.0, 30.0, 1]
        found = RULES.corners((proj, None, None, to_world))
        self.assertEqual(len(found), 4)
        for value, wanted in zip(found[0], (9.975, 19.95, 29.95)):
            self.assertAlmostEqual(value, wanted)


class ReadingTest(unittest.TestCase):
    def setUp(self):    # shader_sources remembers a file by its name
        for cache in (shader_sources._CACHE, shader_sources._CONSTANT_CACHE):
            patch = mock.patch.dict(cache, clear=True)
            patch.start()
            self.addCleanup(patch.stop)

    @classmethod
    def setUpClass(cls):
        root = engine_runtime.installed_root("117")
        if not root or engine_runtime.open_reader("117", root).executable is None:
            raise unittest.SkipTest("Anno 117 is not installed")

    def test_the_games_numbers(self):
        found = parts.rules(read=lambda _path: SHIPPED.encode())
        self.assertEqual((found.map_size, found.most, found.step), (5120, 4, 0.25))
        self.assertEqual((found.one, found.half, found.look_power), (1.0, 0.5, 2.0))
        self.assertAlmostEqual(found.look_range, 1.3, places=6)
        self.assertEqual((found.farthest, found.sky_from), (500.0, -0.1))

    def test_a_missing_line_gives_no_rules(self):
        text = SHIPPED.replace("zOffset", "other")
        self.assertIsNone(parts.rules(read=lambda _path: text.encode()))

    def test_the_noise_is_the_shipped_form_of_the_path(self):
        asked = []
        self.assertIsNone(parts.noise(lambda path: asked.append(path)))
        self.assertEqual(asked, ["data/base/graphics/engine/noise/blue_noise_32_0.dds"])


class ShaderTest(unittest.TestCase):
    def test_a_depth_of_zero_counts(self):
        self.assertIn("#define ZERO_IS_NOTHING false", gl_parts._filled(gl_parts._DISTANCES, RULES))

    def test_the_rules_fit_the_shader(self):
        self.assertTrue(gl_parts.fits(RULES, types.SimpleNamespace(texels=bytes(1024))))


if __name__ == "__main__":
    unittest.main()
