import math
import os
import random
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_studio_background
import gl_studio_blur
import gl_viewer
import mesh_viewer
import studio_controls
from studio_lighting import ShadingState, StudioSettings, studio_light, to_picture
from studio_worlds import SUN_THRESHOLD


class StudioWorldTests(unittest.TestCase):
    def test_menu_names_match_world_table_and_order(self):
        self.assertEqual(
            gl_viewer.STUDIO_WORLD_NAMES,
            ("City", "Courtyard", "Forest", "Interior",
             "Night", "Studio", "Sunrise", "Sunset"),
        )
        self.assertEqual(
            [name.lower() for name in gl_viewer.STUDIO_WORLD_NAMES],
            list(gl_viewer.STUDIO_WORLDS),
        )

    def test_every_world_has_complete_sh_and_sun_data(self):
        for name, world in gl_viewer.STUDIO_WORLDS.items():
            with self.subTest(world=name):
                self.assertEqual(len(world["sh"]), 9)
                for band in world["sh"]:
                    self.assertEqual(len(band), 3)
                    self.assertTrue(all(isinstance(value, (int, float)) for value in band))
                self.assertEqual(len(world["sun_dir"]), 3)
                self.assertEqual(len(world["sun_col"]), 3)
                self.assertTrue(all(isinstance(value, (int, float))
                                    for value in world["sun_dir"] + world["sun_col"]))
                self.assertNotIn("anno_boost", world)

    def test_the_modes_start_as_blenders_do(self):
        state = ShadingState()
        self.assertEqual((state.world, state.scene_lights[state.mode]), ("Game", True))
        state.mode = "material"
        self.assertEqual((state.world, state.scene_lights[state.mode]), ("Forest", False))
        self.assertEqual(state.settings, StudioSettings(0.0, 1.0, 0.0, 0.5, True))
        self.assertEqual(mesh_viewer.WORLD_NAMES[0], "Game")

    def test_the_modes_share_the_studio_world_but_not_the_scene_world(self):
        state = ShadingState()
        state.choose_world("Sunset")
        state.mode = "material"
        self.assertEqual(state.world, "Sunset")
        state.choose_world("Game")
        state.mode = "rendered"
        self.assertEqual(state.world, "Sunset")

    def test_the_sun_directions_are_unit_vectors(self):
        for name, world in gl_viewer.STUDIO_WORLDS.items():
            self.assertAlmostEqual(sum(v * v for v in world["sun_dir"]), 1.0, places=3, msg=name)

    def test_world_names_are_unique_after_title_casing(self):
        self.assertEqual(len(gl_viewer.STUDIO_WORLD_NAMES), len(gl_viewer.STUDIO_WORLDS))


def sky_along(sh, n):
    x, y, z = n
    terms = (1, y, z, x, x * z, y * z, 3 * y * y - 1, x * y, x * x - z * z)
    return [sum(band[c] * term for band, term in zip(sh, terms)) for c in range(3)]


def camera(yaw, pitch):
    return gl_viewer._mat_mul(gl_viewer._rot_x(pitch), gl_viewer._rot_y(yaw))


class StudioControlTests(unittest.TestCase):
    def test_the_defaults_leave_the_world_as_it_is(self):
        for name, world in gl_viewer.STUDIO_WORLDS.items():
            light = studio_light(name, StudioSettings(), camera(0.4, 0.3))
            for got, band in zip(light["sh"] + (light["sun_dir"], light["sun_col"]),
                                 world["sh"] + (world["sun_dir"], world["sun_col"])):
                for a, b in zip(got, band):
                    self.assertAlmostEqual(a, b, places=4, msg=name)

    def test_the_turned_sky_is_the_sky_looked_up_in_the_picture(self):
        rng = random.Random(1)
        for world_space in (True, False):
            settings = StudioSettings(rotation=1.1, strength=1.7, world_space=world_space)
            light = studio_light("sunset", settings, camera(0.8, 0.5))
            m = light["to_picture"]
            for _ in range(20):
                n = [rng.gauss(0, 1) for _ in range(3)]
                size = math.hypot(*n)
                n = [v / size for v in n]
                there = [sum(m[r * 3 + k] * n[k] for k in range(3)) for r in range(3)]
                want = sky_along(gl_viewer.STUDIO_WORLDS["sunset"]["sh"], there)
                for a, b in zip(sky_along(light["sh"], n), want):
                    self.assertAlmostEqual(a, b * 1.7, places=6)

    def test_rotation_turns_the_sun_about_the_up_axis(self):
        before = gl_viewer.STUDIO_WORLDS["city"]["sun_dir"]
        after = studio_light("city", StudioSettings(rotation=math.pi / 2), None)["sun_dir"]
        # Blender: Z_NEG by the angle, so app (x, y, z) goes to (-z, y, x).
        for a, b in zip(after, (-before[2], before[1], before[0])):
            self.assertAlmostEqual(a, b, places=4)

    def test_light_that_follows_the_camera_stays_put_on_screen(self):
        settings = StudioSettings(world_space=False)
        seen = []
        for view in (camera(0.0, 0.0), camera(1.3, 0.6)):
            sun = studio_light("sunrise", settings, view)["sun_dir"]
            seen.append([sum(view[c * 4 + r] * sun[c] for c in range(3)) for r in range(3)])
        for a, b in zip(*seen):
            self.assertAlmostEqual(a, b, places=6)

    def test_every_world_has_its_picture(self):
        for name, world in gl_viewer.STUDIO_WORLDS.items():
            width, height, data = gl_studio_background.load_picture(name)
            self.assertEqual((width, height, len(data)), (1024, 512, 1024 * 512 * 4), name)
            # Without its sun the picture's average is the sky's light.
            total, solid = [0.0] * 3, 0.0
            for row in range(0, height, 4):
                weight = math.cos(((row + 0.5) / height - 0.5) * math.pi)
                for column in range(0, width, 4):
                    at = (row * width + column) * 4
                    bits = int.from_bytes(data[at:at + 4], "little")
                    color = [(bits >> (9 * c) & 511) * 2.0 ** ((bits >> 27) - 24)
                             for c in range(3)]
                    scale = weight * min(1.0, SUN_THRESHOLD / max(*color, 1e-9))
                    solid += weight
                    for c in range(3):
                        total[c] += color[c] * scale
            for got, want in zip(total, world["sh"][0]):
                self.assertAlmostEqual(got / solid / want, 1.0, delta=0.05, msg=name)

    def test_a_strong_slope_does_not_push_the_blurred_sky_below_black(self):
        flat = ((1.0, 1.0, 1.0),) + ((0.0, 0.0, 0.0),) * 3
        self.assertEqual(gl_studio_background.dering(flat), flat)
        steep = ((1.0, 1.0, 1.0), (3.0, 0.0, 0.0), (0.0, 0.0, 0.0), (4.0, 0.0, 0.0))
        calm = gl_studio_background.dering(steep)
        self.assertEqual(calm[0], steep[0])
        self.assertLess(math.hypot(calm[1][0], calm[3][0]), calm[0][0])

    def test_blur_cones_widen_level_by_level(self):
        self.assertAlmostEqual(gl_studio_blur.lod_to_roughness(0), 0.0)
        self.assertAlmostEqual(gl_studio_blur.lod_to_roughness(gl_studio_blur.MIP_LEVELS - 1),
                               gl_studio_blur.MIP_MAX_ROUGHNESS)
        widths = [gl_studio_blur.cone(lod)[0][-1][2] for lod in range(1, 5)]
        self.assertEqual(widths, sorted(widths, reverse=True))

    def test_typed_values_stay_in_blenders_range(self):
        settings = StudioSettings()
        for name, value, want in (("rotation", 270, math.pi), ("strength", 5, 5.0),
                                  ("strength", -1, 0.0), ("opacity", 2, 1.0), ("blur", 0.25, 0.25)):
            studio_controls.set_value(settings, name, value)
            self.assertAlmostEqual(getattr(settings, name), want)

    def test_values_are_read_and_typed_with_their_units(self):
        settings = StudioSettings(rotation=math.pi / 2, strength=1.5)
        self.assertEqual([studio_controls.shown_text(settings, name)
                          for name in ("rotation", "strength", "opacity", "blur")],
                         ["90°", "150 %", "0 %", "50 %"])
        for name, text, want in (("rotation", " -45° ", -45), ("strength", "150 %", 1.5),
                                 ("blur", "12,5", 0.125)):
            self.assertAlmostEqual(studio_controls.typed_value(name, text), want)
        self.assertTrue(math.isnan(studio_controls.typed_value("blur", "much")))

    def test_the_view_matrix_only_matters_when_light_follows_it(self):
        settings = StudioSettings(rotation=0.3)
        self.assertEqual(to_picture(settings, camera(0, 0)), to_picture(settings, camera(1, 1)))


if __name__ == "__main__":
    unittest.main()
