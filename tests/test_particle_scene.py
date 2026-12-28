"""What the scene does to particles (particle_scene, particle_lamps_117): each game
reads its own shader and its own exe."""
import math
import os
import sys
import types
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(__file__))

import gl_particles  # noqa: E402
import gl_refraction  # noqa: E402
import particle_117  # noqa: E402
import particle_lamps_117  # noqa: E402
import particle_playback  # noqa: E402
import particle_rdp  # noqa: E402
import particle_scene  # noqa: E402
import shader_sources  # noqa: E402
from test_particle_effects import IDENTITY, SpriteTest, sample_rdp  # noqa: E402

COMMON = """
#define SOFT_DELTA_THRESHOLD 0.2f
const float windOffsetPerFrame = windImpactPerFrame * ageSq * 0.0002f;
"""
SOFT = "const float softThresholdVS = min(5.0f, SOFT_DELTA_THRESHOLD * totalScaleX);\n"
EFFECT_1800 = COMMON + "const float BIAS_AMOUNT_WS = UseVeryHighDepthBias() ? 18.0f : 1.0f;\n"
EFFECT_117 = (COMMON + SOFT + "const float BIAS_AMOUNT_WS = 1.0f;\n"
              "float distanceFade = RemapClamp(camDist, 20.0f, 500.0f, 1.0f, 0.1f);\n")


def forget():
    shader_sources._CACHE.clear()
    shader_sources._CONSTANT_CACHE.clear()


def rules(game, limit=2.0, change=lambda text: text):
    forget()
    texts = {particle_scene.EFFECTS["1800"]: EFFECT_1800,
             particle_scene.FUNCTIONS["1800"]: SOFT,
             particle_scene.EFFECTS["117"]: EFFECT_117}
    with mock.patch.dict(particle_scene.WIND_LIMITS, {game: lambda: limit}):
        return particle_scene.rules(game, read=lambda path: change(texts[path]).encode())


def effect(**material):
    return types.SimpleNamespace(frame_time=100.0, center=(0.0, 0.0, 0.0),
                                 materials=[particle_rdp.Material(**material)])


class RulesTest(unittest.TestCase):
    def setUp(self):
        self.addCleanup(forget)

    def test_each_game_reads_its_own_shader(self):
        old, new = rules("1800"), rules("117")
        for found in (old, new):
            self.assertEqual((found.soft_share, found.soft_most, found.wind_step,
                              found.wind_limit, found.pull), (0.2, 5.0, 0.0002, 2.0, 1.0))
        self.assertEqual((old.strong_pull, old.fade), (18.0, None))
        self.assertEqual((new.strong_pull, new.fade), (None, (20.0, 500.0, 1.0, 0.1)))
        self.assertIsNone(particle_scene.rules("2205"))

    def test_a_missing_number_leaves_its_part_out(self):
        found = rules("1800", limit=None,
                      change=lambda text: text.replace("SOFT_DELTA_THRESHOLD 0.2f", ""))
        self.assertFalse(particle_scene.softens(found, effect(), {"soft": True}))
        self.assertEqual(particle_scene.wind_reach(
            found, effect(), {"windImpact": 1.0}, ((1.0, 0.0), 1.0)), (0.0, 0.0))


class PartsTest(unittest.TestCase):
    def setUp(self):
        self.addCleanup(forget)

    def test_only_the_main_list_has_soft_edges(self):
        found = rules("117")
        soft = particle_scene.softens
        self.assertTrue(soft(found, effect(), {"soft": True}))
        self.assertFalse(soft(found, effect(), {}))
        self.assertFalse(soft(found, effect(), {"soft": True, "early": True}))
        self.assertFalse(soft(found, effect(opaque=True), {"soft": True}))

    def test_an_edge_fades_over_a_share_of_the_width(self):
        found = rules("1800")
        self.assertAlmostEqual(particle_scene.soft_edge(found, 0.1, 1.0), 0.5)
        self.assertAlmostEqual(particle_scene.soft_edge(found, 2.5, 100.0), 0.5)   # 5 m
        self.assertEqual(particle_scene.soft_edge(found, -1.0, 1.0), 0.0)
        self.assertEqual(particle_scene.soft_edge(found, 9.0, 1.0), 1.0)

    def test_wind_is_capped_and_grows_with_age(self):
        for game in ("1800", "117"):
            found = rules(game)
            record = {"windImpact": 0.5, "timeScale": 2.0}
            reach = particle_scene.wind_reach(found, effect(), record, ((0.6, -0.8), 9.0))
            # 100 ms x 2 x 0.5 x min(9, 2) x 0.0002
            self.assertAlmostEqual(reach[0], 0.6 * 0.04)
            self.assertAlmostEqual(reach[1], -0.8 * 0.04)
        self.assertEqual(particle_scene.wind_share(0.0, 40.0), 0.0)
        self.assertEqual(particle_scene.wind_share(20.0, 40.0), 10.0)
        self.assertEqual(particle_scene.wind_share(40.0, 40.0), 40.0)

    def test_pull_toward_the_camera(self):
        old, new = rules("1800"), rules("117")
        both = {"depthBias": True, "strongDepthBias": True}
        self.assertEqual(particle_scene.pull_of(old, {"depthBias": True}), 1.0)
        self.assertEqual(particle_scene.pull_of(old, both), 18.0)
        self.assertEqual(particle_scene.pull_of(new, both), 1.0)
        self.assertEqual(particle_scene.pull_of(new, {}), 0.0)

    def test_only_117_fades_with_distance(self):
        far = (0.0, 0.0, 260.0)     # half way from 20 to 500 m
        self.assertAlmostEqual(particle_scene.distance_share(
            rules("117"), IDENTITY, (0.0, 0.0, 0.0), far), 0.55)
        self.assertEqual(particle_scene.distance_share(
            rules("1800"), IDENTITY, (0.0, 0.0, 0.0), far), 1.0)

    def test_camera_place_undoes_the_view(self):
        turn = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0, 4.0, 5.0, 1.0]
        x, y, z = particle_scene.camera_place(turn)
        moved = [turn[r] * x + turn[4 + r] * y + turn[8 + r] * z + turn[12 + r] for r in range(3)]
        for value in moved:
            self.assertAlmostEqual(value, 0.0)


class LampTest(unittest.TestCase):
    def test_the_two_strongest_in_reach_light_the_smoke(self):
        lamps = [((9.0, 0.0, 0.0), 10.0, (1.0, 0.0, 0.0)), ((2.0, 0.0, 0.0), 10.0, (0.0, 1.0, 0.0)),
                 ((1.0, 0.0, 0.0), 10.0, (0.0, 0.0, 1.0)), ((50.0, 0.0, 0.0), 10.0, (1.0,) * 3)]
        found = particle_lamps_117.strongest(lamps, 0.001, (0.0, 0.0, 0.0))
        self.assertEqual([lamp[0][0] for lamp in found], [1.0, 2.0])
        self.assertAlmostEqual(found[0][3], 0.01)

    def test_light_falls_to_nothing_at_the_reach(self):
        self.assertEqual(particle_lamps_117.attenuation(10.0, 0.01, 10.0), 0.0)
        near = particle_lamps_117.attenuation(10.0, 0.01, 1.0)
        self.assertAlmostEqual(near, 0.99, places=3)

    def test_spot_lamps_are_left_to_complex_lighting(self):
        spot = {"type": 2, "pos": (0.0, 0.0, 0.0), "reach_117": 5.0}
        point = {"type": 1, "pos": (0.0, 0.0, 0.0), "reach_117": 5.0}
        self.assertEqual(len(particle_lamps_117.points([spot, point], 0.0)), 1)


class BatchTest(unittest.TestCase):
    def batch(self, game, scene, maps=None, **material):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=False))
        rdp.materials[0] = type(rdp.materials[0])(
            **{**vars_of(rdp.materials[0]), **material})
        emitter = types.SimpleNamespace(
            record={"soft": True, "windImpact": 1.0, "depthBias": True,
                    "run": {"mode": particle_playback.RUN_OWN}, "matrix": IDENTITY},
            effect=rdp, textures={0: "atlas"}, game=game, maps={0: maps or {}})
        found = particle_playback.frame_draws(
            [emitter], 0.1875, SpriteTest.CAMERA, {"atlas": (64, 64)}, scene=scene)
        return found[0]

    def test_a_frame_carries_the_scene_and_none_leaves_it_out(self):
        for game in ("1800", "117"):
            scene = particle_scene.Scene(rules(game), ((1.0, 0.0), 1.0), None, (0.0, 0.0, 9.0))
            batch = self.batch(game, scene)
            self.assertTrue(batch.soft)
            self.assertGreater(batch.wind[0], 0.0)
            self.assertEqual(batch.pull, 1.0)
            plain = self.batch(game, None)
            self.assertEqual((plain.soft, plain.wind, plain.pull), (False, (0.0, 0.0), 0.0))
        self.addCleanup(forget)

    def test_lamps_reach_only_smoke_with_light_maps(self):
        self.addCleanup(forget)
        lamp = ((0.0, 0.0, 0.0), 5.0, (1.0, 1.0, 1.0), 0.005)
        scene = particle_scene.Scene(rules("117"), None, lambda place: (lamp,), None)
        self.assertEqual(self.batch("117", scene).lamps, ())
        self.assertEqual(self.batch("117", scene, {"rtbk": "a", "lbtf": "b"}).lamps, (lamp,))

    def test_the_wind_moves_the_corners(self):
        self.addCleanup(forget)
        scene = particle_scene.Scene(rules("1800"), ((1.0, 0.0), 1.0), None, None)
        batch = self.batch("1800", scene)
        particle_playback._add_sprites(batch, batch.effect.frame(0.1875), (0.0, 0.0, 1.0))
        moved = particle_playback.corner_vertices(batch, SpriteTest.CAMERA)
        share, reach = batch.instances[21], batch.wind[0]
        batch.wind = (0.0, 0.0)
        still = particle_playback.corner_vertices(batch, SpriteTest.CAMERA)
        self.assertGreater(share, 0.0)
        self.assertAlmostEqual(moved[0] - still[0], share * reach)


def vars_of(material):
    return {name: getattr(material, name) for name in material.__dataclass_fields__}


class MotionTest(unittest.TestCase):
    def test_a_motion_map_needs_a_playing_flipbook(self):
        plays = particle_rdp.Material(movie_tex_path="m", motion_path="v", movie_fps=0.0)
        stands = particle_rdp.Material(movie_tex_path="m", motion_path="v", movie_fps=-1.0)
        still = particle_rdp.Material(movie_tex_path="m", motion_path="v", movie_fps=0.0,
                                      motion_multiplier=0.0)
        self.assertEqual(particle_117.material_maps(plays), {"motion": "v"})
        self.assertEqual(particle_117.material_maps(stands), {})
        self.assertEqual(particle_117.material_maps(still), {})

    def test_frames_flow_toward_each_other_inside_their_tile(self):
        now, after = particle_117.flowed((0.1, 0.1), (0.35, 0.1), (1.0, 1.0), (1.0, 1.0),
                                         (4, 4), 0.25, 0.1)
        # One tile is 0.25 wide: a whole step is 0.025; green runs upward.
        self.assertAlmostEqual(now[0], 0.1 - 0.025 * 0.25)
        self.assertAlmostEqual(now[1], 0.1 + 0.025 * 0.25)
        self.assertAlmostEqual(after[0], 0.35 + 0.025 * 0.75)
        far, _after = particle_117.flowed((0.01, 0.1), (0.35, 0.1), (1.0, 0.5), (0.5, 0.5),
                                          (4, 4), 1.0, 1.0)
        self.assertEqual(far[0], 0.0)


class ShaderTest(unittest.TestCase):
    def test_every_particle_program_asks_for_the_soft_edge(self):
        for source in (gl_particles.FRAGMENT_SHADER, gl_refraction.FRAGMENT_SHADER):
            self.assertIn("float soft_edge()", source)
            self.assertIn("*= soft_edge();", source)

    def test_no_marker_is_left(self):
        for game in ("1800", "117"):
            text = gl_particles.game_source(gl_particles.FRAGMENT_SHADER, game)
            self.assertNotIn("@SOFT@", text)
            self.assertNotIn("@LAMPS@", text)


if __name__ == "__main__":
    unittest.main()
