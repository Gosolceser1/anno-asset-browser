"""Anno 117's cloth: its numbers in the exe, its space, passes and colliders
(cloth_117, cloth_colliders). What both games share: test_cloth_1800."""
import math
import os
import sys
import types
import unittest
from unittest import mock

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import cloth  # noqa: E402
import cloth_117  # noqa: E402
import cloth_colliders as colliders  # noqa: E402
import engine_runtime  # noqa: E402
import shipped_fixtures  # noqa: E402
import viewer_cloth  # noqa: E402
import weather  # noqa: E402
import weather_117  # noqa: E402

# Made-up numbers of the shipped kind, so the tests need no game.
RULES = cloth.Rules(0.066, 0.2, 1.2, 0.5, 0.5, 30.0, 0.2, 3.0, 11.0, 0.05,
                    0.8, 16.0, 5.0, 2.0, 0.4, 0.1, -1.0 / 15.0, 0.2)
NUMBERS = cloth_117.Numbers(RULES, 1.3, 3.0, 1.0, 4, 3, 1.3, 0.25, 0.001, 7.0, 1.3, 0.5, 320000,
                            cloth.OwnWind(0.2, 0.8, 16.0, 5.0, 2.0))
IDENTITY = (1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
# A square of 1 m hanging from its upper edge.
POSITIONS = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (1.0, -1.0, 0.0)]
TRIANGLES = [(0, 2, 1), (1, 2, 3)]
COLOURS = [(255, 0, 0, 0)] * 2 + [(0, 0, 0, 0)] * 2


def square(limits=()):
    return cloth_117.ClothMesh(POSITIONS, TRIANGLES, COLOURS, limits)


class WithNumbers(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.object(cloth_117, "numbers", return_value=NUMBERS)
        patch.start()
        self.addCleanup(patch.stop)

    def state(self, matrix=IDENTITY, mirrored=False, shapes=(), mesh=None, **params):
        return cloth_117.ClothState(mesh or square(), cloth_117.ClothParams(**params),
                                    matrix, mirrored, shapes)


class StepTests(WithNumbers):
    def test_at_least_four_passes(self):
        self.assertEqual([cloth_117.relax_passes(level) for level in range(8)],
                         [4, 4, 4, 5, 7, 10, 13, 17])

    def test_edge_limits_of_the_levels(self):
        limits = cloth_117.edge_limits()
        self.assertEqual(len(limits), 7)
        self.assertAlmostEqual(limits[2], 0.5 / 1.3 ** 2)

    def test_gravity_is_turned_into_the_cloth_and_keeps_its_length(self):
        # Three times as large and a quarter turn about z: own +x points up.
        matrix = (0, 3, 0, 0, -3, 0, 0, 0, 0, 0, 3, 0, 5, 6, 7, 1)
        own = self.state(matrix)._own((0.0, -0.05, 0.0))
        for got, expected in zip(own, (-0.05, 0.0, 0.0)):
            self.assertAlmostEqual(got, expected)

    def test_a_scaled_cloth_moves_by_its_scale(self):
        def drop(scale):
            matrix = [value * scale if at < 12 else value for at, value in enumerate(IDENTITY)]
            state = self.state(matrix, gravity=0.05)
            rest = state.vertex_positions()[2][1]
            for _ in range(20):
                state.step(1 / 60)
            return rest - state.vertex_positions()[2][1]
        self.assertGreater(drop(1.0), 0.0)
        self.assertAlmostEqual(drop(0.5), drop(1.0) * 0.5)

    def test_the_drawn_mesh_stands_where_it_is_placed(self):
        matrix = (-2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 1, 2, 3, 1)      # x mirrored
        state = self.state(matrix, mirrored=True)
        self.assertEqual(state.vertex_positions()[3], (-1.0, 0.0, 3.0))
        self.assertEqual(state.origin, (-1.0, 2.0, 3.0))                # as in the game
        self.assertAlmostEqual(abs(state.vertex_normals()[0][2]), 1.0)

    def test_a_mirrored_view_shows_the_mirrored_motion(self):
        plain = self.state(gravity=0.02)
        mirror = self.state((-1, *IDENTITY[1:]), mirrored=True, gravity=0.02)
        for _ in range(30):
            for state in (plain, mirror):
                state.step(1 / 60, (0.6, 0.0, 0.8))
        self.assertGreater(abs(plain.vertex_positions()[2][2]), 1e-5)
        for (x, y, z), seen in zip(plain.vertex_positions(), mirror.vertex_positions()):
            for value, expected in zip(seen, (-x, y, z)):
                self.assertAlmostEqual(value, expected)

    def test_without_numbers_the_cloth_stays_still(self):
        with mock.patch.object(cloth_117, "numbers", return_value=None):
            self.assertEqual(cloth_117.edge_limits(), ())
            self.assertRaises(ValueError, self.state)


class ColliderTests(WithNumbers):
    def push(self, point, margin=0.0, **shape):
        shape = {"turn": (0, 0, 0, 1), "at": (0, 0, 0), "scale": 1.0, "size": [], **shape}
        now, before = [list(point)], [[9.0, 9.0, 9.0]]
        colliders.prepared([shape], margin, 0.001)[0](now, before)
        return now[0], before[0]

    def test_a_sphere_is_as_large_as_its_scale(self):
        now, before = self.push((0.5, 0, 0), kind="sphere", scale=2.0, margin=0.5)
        self.assertAlmostEqual(now[0], 2.5 + 0.0005)
        self.assertEqual(before, now)           # it stands still there
        self.assertEqual(self.push((3, 0, 0), kind="sphere", scale=2.0)[1], [9.0] * 3)

    def test_a_cylinder_stands_on_its_y_axis_with_round_ends(self):
        size = [4.0, 0.5]
        self.assertAlmostEqual(self.push((0.1, 1.0, 0), kind="cylinder", size=size)[0][0], 0.5001)
        self.assertAlmostEqual(self.push((0, 2.1, 0), kind="cylinder", size=size)[0][1], 2.5001)
        turned = {"kind": "cylinder", "size": size, "turn": (0, 0, math.sqrt(.5), math.sqrt(.5))}
        self.assertAlmostEqual(self.push((1.0, 0.1, 0), **turned)[0][1], 0.5001)

    def test_a_box_keeps_the_margin_off_its_nearest_point(self):
        now, _before = self.push((1.1, 0.3, 0), margin=0.25, kind="box", size=[1.0, 1.0, 1.0])
        self.assertAlmostEqual(now[0], 1.0 + 0.1 * (0.25 / 0.1 + 0.001))
        self.assertAlmostEqual(now[1], 0.3)

    def test_a_particle_in_the_middle_of_a_box_starts_the_cloth_over(self):
        box = {"kind": "box", "turn": (0, 0, 0, 1), "at": (0, -1, 0), "scale": 1.0,
               "size": [0.1, 0.1, 0.1]}
        state = self.state(shapes=[box], gravity=0.05)
        state.step(1 / 60)
        self.assertTrue(math.isnan(state.pos[2][1]))
        self.assertTrue(math.isfinite(state.residual))      # it was measured before the push
        state.step(1 / 60)
        self.assertEqual(state.resets, 0)
        state.step(1 / 60)
        self.assertEqual(state.resets, 1)

    def test_a_plane_lifts_what_is_below_it(self):
        now, _before = self.push((3, -2, 1), margin=5.0, kind="plane", at=(0, 1, 0))
        self.assertAlmostEqual(now[1], 1 - 0.001)      # it keeps no margin
        self.assertEqual(self.push((3, 2, 1), kind="plane", at=(0, 1, 0))[0], [3, 2, 1])

    def test_cloth_rests_on_a_sphere(self):
        ball = {"kind": "sphere", "turn": (0, 0, 0, 1), "at": (0, -1.0, -0.3), "scale": 0.4,
                "size": []}
        state = self.state(shapes=[ball], gravity=0.05)
        for _ in range(60):
            state.step(1 / 60)
        self.assertGreaterEqual(math.dist(state.pos[2], ball["at"]), 0.4)


CFG = """<Config><Clothes><Config><ConfigType>CLOTH</ConfigType><Transformer><Config>
<ConfigType>ORIENTATION_TRANSFORM</ConfigType><Conditions>0</Conditions><Position.x>1</Position.x>
<Rotation.y>0.70710678</Rotation.y><Rotation.w>0.70710678</Rotation.w><Scale>2</Scale></Config>
{extra}</Transformer><Gravity>0.05</Gravity><CollisionIndex>1</CollisionIndex>
<CollisionIndex>7</CollisionIndex></Config></Clothes><Collisions>
<Config><ConfigType>COLLISION</ConfigType><CollisionType>Plane</CollisionType></Config>
<Config><ConfigType>COLLISION</ConfigType><Transformer><Config>
<ConfigType>ORIENTATION_TRANSFORM</ConfigType><Conditions>0</Conditions><Position.x>1</Position.x>
<Position.z>4</Position.z><Scale>0.5</Scale></Config></Transformer>
<CollisionType>Cylinder</CollisionType><Length>5</Length><Radius>0.1</Radius></Config>
</Collisions></Config>"""
LINK = ("<Config><ConfigType>BONELINK_TRANSFORM</ConfigType><Conditions>0</Conditions>"
        "<ModelID>0</ModelID><BoneHash>77</BoneHash></Config>")


class RecordTests(unittest.TestCase):
    def records(self, extra=""):
        text = CFG.format(extra=extra)
        return colliders.records(text, text[text.index("<Clothes>") + 9:text.index("</Clothes>")])

    def test_a_shape_is_seen_from_the_cloth(self):
        shape, = self.records()                 # the eighth does not exist
        self.assertEqual((shape["kind"], shape["size"], shape["scale"]),
                         ("cylinder", [5.0, 0.1], 0.25))
        for got, expected in zip(shape["at"], (-2.0, 0.0, 0.0)):
            self.assertAlmostEqual(got, expected)
        self.assertAlmostEqual(shape["turn"][1], -math.sqrt(0.5))

    def test_a_cloth_on_a_bone_leaves_the_still_shapes(self):
        self.assertEqual(self.records(LINK), [])


class WindTests(WithNumbers):
    def test_it_is_the_weather_of_117(self):
        shipped_fixtures.ambient_wind(self)
        weather_117.SESSION.use(weather.Even((0.0, 1.0)))
        run = types.SimpleNamespace(seconds=3.0, mirror_x=True, game="117", feels=None,
                                    state=types.SimpleNamespace(in_view_space=False))
        x, _y, z = viewer_cloth._Run.wind.fget(run)
        self.assertEqual(x, 0.0)
        self.assertEqual(z, cloth_117.plant_wind_117.ambient_wind_strength("117"))
        self.assertGreater(z, 0.0)
        run.feels = (1.0, 0.0, 2.0), (3.0, 4.0, 5.0), (0.6, -0.8, 0.0)
        felt = viewer_cloth._Run.wind.fget(run)     # in the space of the game
        self.assertEqual(felt[1:], ((-1.0, 0.0, 2.0), (-3.0, 4.0, 5.0), (-0.6, -0.8, 0.0)))
        self.assertEqual(felt.wind[2], z)


@unittest.skipUnless(engine_runtime.executable_path("117", engine_runtime.installed_root("117")),
                     "Anno 117 is not installed")
class InstalledTests(unittest.TestCase):
    def test_the_exe_holds_every_number(self):
        found = cloth_117.numbers()
        self.assertIsNotNone(found)
        self.assertGreater(found.rules.longest_frame, 0.0)
        self.assertEqual(len(cloth_117.edge_limits()), int(found.finest))
        self.assertGreater(found.rules.tether_slack, 1.0)
        self.assertLess(found.rules.fade_span, 0.0)


if __name__ == "__main__":
    unittest.main()
