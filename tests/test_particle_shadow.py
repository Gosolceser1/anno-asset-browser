"""The sun's shadow on particles (particle_shadow, gl_sun_shadow), both games."""
import sys
import types
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import gl_particle_lines  # noqa: E402
import gl_particle_trail  # noqa: E402
import gl_particles  # noqa: E402
import gl_sun_shadow  # noqa: E402
import gl_viewer  # noqa: E402
import particle_playback  # noqa: E402
import particle_scene  # noqa: E402
import particle_shadow  # noqa: E402
import shader_sources  # noqa: E402

SOURCES = {
    "1800": ("data/shaders/fx/particle.fx",
             "#define SHADOWMAP_INFLUENCE 0.8  // default: 0.5\n"
             "float shadow = psShadow2Obj(4, 9, input.PositionWS, noise, input.PositionPS.xy);"),
    "117": ("data/shaders/include/functions_particles.fxh",
            "#define SHADOWMAP_INFLUENCE 0.7\n"
            "float shadow = GetShadow(6, 11, input.PositionWS, useCloudShadow, 1.0);"),
}


def material(additive=False, colour=True, bends=False):
    return types.SimpleNamespace(additive=additive, draws_colour=colour, bends_scene=bends)


class RulesTest(unittest.TestCase):
    def setUp(self):
        shader_sources.uninstall()
        self.addCleanup(shader_sources.uninstall)

    def read(self, game, change=lambda text: text):
        path, text = SOURCES[game]
        return particle_shadow.rules(
            game, read=lambda wanted: change(text) if wanted == path else "")

    def test_each_game_reads_its_own_shader(self):
        self.assertEqual(self.read("1800"), particle_shadow.Rules(0.8, 4.0, 9))
        shader_sources.uninstall()
        self.assertEqual(self.read("117"), particle_shadow.Rules(0.7, 6.0, 11))

    def test_a_missing_number_means_no_shadow(self):
        for game in SOURCES:
            shader_sources.uninstall()
            self.assertIsNone(self.read(game, lambda text: text.replace("INFLUENCE", "X")))

    def test_an_unknown_game_has_no_rules(self):
        self.assertIsNone(particle_shadow.rules("2070"))

    def test_what_is_left_of_the_sun(self):
        found = particle_shadow.Rules(0.9, 5.0, 12)
        self.assertAlmostEqual(particle_shadow.sun_left(found, 0.0), 0.1)
        self.assertAlmostEqual(particle_shadow.sun_left(found, 1.0), 1.0)
        self.assertAlmostEqual(particle_shadow.sun_left(found, 0.5), 0.55)


class WhichTest(unittest.TestCase):
    def test_the_entry_asks_for_it(self):
        entry = "<Config><ConfigType>PARTICLE</ConfigType>%s</Config>"
        fields = particle_playback.particle_entry_fields
        self.assertTrue(fields(entry % "<ReceiveShadows>1</ReceiveShadows>")["shadows"])
        self.assertFalse(fields(entry % "<ReceiveShadows>0</ReceiveShadows>")["shadows"])
        self.assertFalse(fields(entry % "")["shadows"])

    def test_only_covering_colour_materials_take_it(self):
        asks = {"shadows": True}
        self.assertTrue(particle_shadow.falls_on(asks, material()))
        self.assertFalse(particle_shadow.falls_on({}, material()))
        self.assertFalse(particle_shadow.falls_on(asks, material(additive=True)))
        self.assertFalse(particle_shadow.falls_on(asks, material(colour=False, bends=True)))
        self.assertFalse(particle_shadow.falls_on(asks, material(colour=False)))


class ShaderTest(unittest.TestCase):
    def test_smoke_and_scene_share_the_lookup(self):
        for source in (gl_viewer._FRAGMENT_SHADER, gl_particles.FRAGMENT_SHADER,
                       gl_particle_lines.fragment_source()):
            self.assertEqual(source.count(gl_sun_shadow.GLSL), 1)
            self.assertEqual(source.count(gl_sun_shadow.UNIFORM_GLSL), 1)
            self.assertNotIn("@SUN", source)
        for name in gl_sun_shadow.UNIFORMS:
            self.assertIn(name, gl_particles.UNIFORMS)

    def test_anno_117_adds_its_lamps_after_the_shadow(self):
        source = gl_particles.FRAGMENT_SHADER
        self.assertLess(source.index("u_diffuse * sunny"), source.index("diffuse += u_lamp_colour"))

    def test_the_map_has_a_slot_of_its_own(self):
        taken = {0, 1, gl_particles.BEHIND_UNIT, gl_viewer.CLOUD_UNIT,
                 gl_particle_lines.TABLE_UNIT, gl_particle_trail.UNIT,
                 *gl_particles.MAP_UNITS.values()}
        self.assertNotIn(gl_particles.SUN_MAP_UNIT, taken)
        self.assertEqual(gl_particles.SUN_MAP_UNIT, gl_viewer.LAMP_ATLAS_UNIT)


class BindTest(unittest.TestCase):
    class Gl:
        def __init__(self):
            self.set = {}

        def __getattr__(self, name):
            return lambda *args: self.set.setdefault(args[0], args[1:]) if args else None

    def bound(self, texture):
        gl = self.Gl()
        look = gl_sun_shadow.SunLook(texture, [0.0] * 16, 0.25, None, 100, ())
        look.bind(gl, {name: name for name in gl_sun_shadow.UNIFORMS}, 37, 5.0, 12, ((1.0, 2.0),))
        return gl.set

    def test_with_a_map(self):
        values = self.bound(7)
        self.assertEqual(values["u_shadow_radius"], (5.0,))
        self.assertEqual(values["u_shadow_samples"], (12,))
        self.assertEqual(values["u_shadow_map"], (37,))
        self.assertEqual(values["u_shadow_poisson_count"], (1,))

    def test_without_a_map_the_sun_shines(self):
        values = self.bound(0)
        self.assertEqual(values["u_shadow_radius"], (0.0,))
        self.assertEqual(values["u_shadow_map"], (37,))


class SceneTest(unittest.TestCase):
    def test_the_scene_hands_the_wish_on(self):
        effect = types.SimpleNamespace(materials=(), center=(0.0,) * 3, frame_time=0.03)
        emitter = types.SimpleNamespace(record={"shadows": True}, effect=effect, maps={})
        matrix = [float(i % 5 == 0) for i in range(16)]
        self.assertTrue(particle_scene.Scene(None).around(emitter, matrix)["shadows"])


if __name__ == "__main__":
    unittest.main()
