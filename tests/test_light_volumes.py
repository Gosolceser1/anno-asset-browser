"""The light lamps leave in the air: which list a lamp goes to, its numbers,
the meshes and the shader text, for each game on its own."""
import math
import pathlib
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "app"))

import gl_light_volumes  # noqa: E402
import hlsl_glsl  # noqa: E402
import lamp_rules_117  # noqa: E402
import lamp_rules_1800  # noqa: E402
import light_volumes  # noqa: E402
import scene_markers  # noqa: E402
import shader_sources  # noqa: E402

RULES_1800 = lamp_rules_1800.LampRules(2.0, 3.0, 0.5, 0.01, 2.0)
SPHERE, CONE = light_volumes.half_sphere(35, 56), light_volumes.cone(11, 54)
RULES = light_volumes.Rules(128.0, SPHERE, CONE, light_volumes.Flares(math.pi, 0.9999, "a.psd"))


def lamp(**fields):
    return {"pos": [1.0, 2.0, 3.0], "range": 2.0, "scale": 1.5, "type": 0, "falloff": 5.0,
            "diffuse": [1.0, 0.5, 0.25], "intensity": 2.0, "volume": 0.7, **fields}


def gather(*lamps, game="1800", eye=(1.0, 2.0, 13.0), scale=100.0):
    with mock.patch.object(lamp_rules_1800, "read", return_value=RULES_1800):
        return light_volumes.gather(lamps, game, 0.0, eye, scale, RULES)


class ListTests(unittest.TestCase):
    def test_size_on_screen_picks_square_or_half_sphere(self):
        self.assertEqual([len(gather(lamp()).sprites), len(gather(lamp()).spheres)], [1, 0])
        near = gather(lamp(), scale=300.0)      # 2 * 3 m * 300 / 10 m = 180
        self.assertEqual([len(near.sprites), len(near.spheres)], [0, 1])

    def test_an_1800_glow_row(self):
        row = gather(lamp()).sprites[0]
        # X as in the game, Range by scale, (rgb * a) ^ power * factor, Falloff's limit
        self.assertEqual(row, (-1.0, 2.0, 3.0, 3.0, 2.0, 0.5, 0.125, 2.0, 0.7, 0.0, 0.0, 0.0))

    def test_a_117_glow_takes_its_own_factors(self):
        rules = lamp_rules_117.VolumeRules(0.5, 0.0001)
        light = lamp(gain_117=0.12, intensity=1.0)
        with (mock.patch.object(lamp_rules_117, "_volume", return_value=rules),
              mock.patch.object(lamp_rules_117, "_upload", return_value=3.0)):
            row = gather(light, game="117").sprites[0]
            self.assertFalse(gather(lamp(gain_117=1e-6), game="117"))
        self.assertAlmostEqual(row[4], 0.12 / 3.0 * 0.5)
        self.assertEqual(row[7], 5.0)
        with mock.patch.object(lamp_rules_117, "_volume", return_value=None):
            self.assertFalse(gather(light, game="117"))

    def test_beams_are_grouped_by_picture(self):
        spot = lamp(type=2, theta=0.2, phi=0.4, aim=[1.0, 0.0, 0.0])
        cones = gather(spot, {**spot, "volume_texture": "b.psd"},
                       {**spot, "volume_texture": ""}).cones
        self.assertEqual([(path, [row[15] for row in rows]) for path, rows in cones.items()],
                         [("", [0.0, 1.0]), ("b.psd", [1.0])])
        row = cones["b.psd"][0]
        self.assertAlmostEqual(row[7], math.cos(0.4))
        self.assertAlmostEqual(row[8], 3.0)     # against the aim, which is mirrored
        self.assertAlmostEqual(row[11], 1.0 / (math.cos(0.2) - math.cos(0.4)))
        self.assertAlmostEqual(row[13], math.tan(0.4) * 3.0)

    def test_area_lamps_and_lamps_without_a_volume_leave_nothing(self):
        self.assertFalse(gather(lamp(type=5), lamp(volume=0.0)))
        self.assertFalse(light_volumes.has_any([lamp(volume=0.0)]))

    def test_only_a_point_lamp_has_a_flare(self):
        flare = {"lens_flare": True, "volume": 0.0, "phi": 0.8}
        row, = gather(lamp(**flare)).flares
        self.assertEqual(row[4:7], (4.0, 1.0, 0.25))        # without the glow's factor
        self.assertAlmostEqual(row[11], 1.0 - 2.0 * 0.8 / math.pi)
        self.assertFalse(gather(lamp(**flare, type=2)))


class ReadingTests(unittest.TestCase):
    def fields(self, text, kind=0):
        return scene_markers._volume_fields(text, kind)

    def test_a_plain_lamp_gets_no_fields(self):
        self.assertEqual(self.fields("<Volume>0.000</Volume><LensFlare>0</LensFlare>"
                                     "<ClusteredShading>1</ClusteredShading>"), {})

    def test_volume_tags(self):
        text = ("<Volume>0.4</Volume><BaseOffset>1.5</BaseOffset><TextureVolume>1"
                "</TextureVolume><LightTexture>a/b.psd</LightTexture><LensFlare>1</LensFlare>")
        self.assertEqual(self.fields(text, 2), {"volume": 0.4, "base_offset": 1.5,
                                                "volume_texture": "a/b.psd"})
        self.assertTrue(self.fields(text)["lens_flare"])


class MeshTests(unittest.TestCase):
    def test_the_half_sphere_holds_the_sphere_and_faces_the_camera(self):
        self.assertEqual(len(SPHERE) % 3, 0)
        for a, b, c in zip(*[iter(SPHERE)] * 3):
            normal = cross(a, b, c)
            size = math.hypot(*normal)
            if size < 1e-9:
                continue                        # the pole and the seam
            distance = sum(n * p for n, p in zip(normal, a)) / size
            self.assertGreater(distance * 1.05, 1.0)    # vsPointLight makes it larger

    def test_the_cone_holds_a_round_beam(self):
        self.assertEqual(len(CONE), 54)
        for angle in range(0, 360, 5):
            x, z = math.cos(math.radians(angle)), math.sin(math.radians(angle))
            for a, b, c in zip(*[iter(CONE)] * 3):
                normal = cross(a, b, c)
                self.assertLessEqual(sum(n * (p - q) for n, p, q in zip(
                    normal, (x, 1.0, z), a)) * -1.0, 1e-9)

    def test_another_cone_is_refused(self):
        with self.assertRaises(ValueError):
            light_volumes.cone(11, 60)


def cross(a, b, c):
    u, v = ([q - p for p, q in zip(a, other)] for other in (b, c))
    return (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])


class ShaderTextTests(unittest.TestCase):
    TEXT = """
// float3 Gone(float3 a) { return a; }
struct Out { float4 Position : SV_Position; float2 Uv : TEXCOORD(1); };
#define LIMIT 2.0f
half Twice(half a) { return a; }
float Twice(float a) { if (a > 0) { return a * 2; } return 0; }
void vs(in uint id : SV_InstanceID, out Out output)
{ const float2 p[2] = {float2(0, 1), float2(1, 0)}; output.Uv = lerp(p[0], p[1], 0.5); }
"""

    def test_parts_are_taken_and_respelled(self):
        source = hlsl_glsl.Source(self.TEXT)
        self.assertEqual(source.function("Twice").strip(),
                         "float Twice(float a) { if (a > 0) { return a * 2; } return 0; }")
        self.assertEqual(source.struct("Out"), "struct Out { vec4 Position; vec2 Uv; };\n")
        self.assertEqual(source.define("LIMIT"), "#define LIMIT 2.0f\n")
        shader = source.function("vs")
        self.assertIn("void vs(in int id, out Out out_)", shader)
        self.assertIn("vec2 p[2] = vec2[2](vec2(0, 1), vec2(1, 0))", shader)
        self.assertIn("out_.Uv = mix(", shader)

    def test_a_missing_part_is_reported(self):
        for take in (hlsl_glsl.Source(self.TEXT).function, hlsl_glsl.Source(self.TEXT).struct):
            with self.assertRaises(hlsl_glsl.NotFound):
                take("Gone")
        with (mock.patch.dict(shader_sources._CACHE, clear=True),
              self.assertRaises(hlsl_glsl.NotFound)):
            gl_light_volumes.shader_texts("1800", "point", lambda _path: None)


class CameraTests(unittest.TestCase):
    def test_the_camera_is_the_games(self):
        import gl_viewer
        proj = gl_viewer._perspective(1.0, 1.5, 0.5, 200.0)
        view = gl_viewer._mat_mul(gl_viewer._rot_y(0.7), gl_viewer._translate(-4.0, -2.0, -9.0))
        camera = gl_light_volumes.Camera(proj, view)
        self.assertAlmostEqual(camera.near, 0.5, 5)
        self.assertAlmostEqual(camera.far, 200.0, 2)
        self.assertAlmostEqual(camera.aspect, 1.5)
        self.assertFalse(camera.parallel)
        for value, wanted in zip(camera.position, (-4.0, 2.0, 9.0)):
            self.assertAlmostEqual(value, wanted)
        # A point 10 m ahead stands in the middle; near / distance is Anno 117's depth.
        ahead = [p + 10.0 * f for p, f in zip(camera.position, camera.forward)] + [1.0]
        def through(matrix, point):
            return [sum(matrix[c * 4 + r] * point[c] for c in range(4)) for r in range(4)]
        x, y, _z, w = through(camera.both, ahead)
        self.assertAlmostEqual(x, 0.0)
        self.assertAlmostEqual(y, 0.0)
        self.assertAlmostEqual(w, 10.0)
        _x, _y, z, w = through(camera.endless, through(camera.view, ahead))
        self.assertAlmostEqual(z / w, 0.05, 5)

    def test_a_parallel_view_has_no_glows_in_117(self):
        import gl_viewer
        proj = gl_viewer._ortho(-6.0, 6.0, -4.0, 4.0, 0.5, 200.0)
        view = gl_viewer._translate(0.0, 0.0, -9.0)
        self.assertTrue(gl_light_volumes.Camera(proj, view).parallel)
        volumes = gl_light_volumes.LightVolumePass(mock.Mock(), "117", RULES, None, None)
        hdr = mock.Mock()
        hdr.frame.shape = (1200, 800, 0)
        with (mock.patch.object(light_volumes, "gather", return_value=mock.Mock()),
              mock.patch.object(volumes, "_copy_depth") as copied):
            self.assertEqual(volumes.draw([], 0.0, proj, view, hdr), 0)
        copied.assert_not_called()


if __name__ == "__main__":
    unittest.main()
