"""Normal maps of effect sprites (particle_normal, gl_particle_normal)."""
import pathlib
import sys
import types
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / "app"), str(ROOT)]

import gl_particle_lines  # noqa: E402
import gl_particle_normal  # noqa: E402
import gl_particles  # noqa: E402
import particle_assets  # noqa: E402
import particle_normal  # noqa: E402
import particle_playback as pp  # noqa: E402
import particle_rdp  # noqa: E402
from tests.test_particle_effects import IDENTITY, sample_rdp  # noqa: E402


def effect(lighting=True, normal="own.psd"):
    return types.SimpleNamespace(lighting=lighting, normal_map_path=normal)


class Picture:
    """Stands for a decoded texture."""


class SourceTest(unittest.TestCase):
    def test_a_still_sprite_takes_the_effects_map(self):
        self.assertEqual(particle_normal.source(effect(), particle_rdp.Material()), "own.psd")

    def test_a_flipbook_takes_its_own_and_never_the_effects(self):
        movie = particle_rdp.Material(movie_tex_path="m.psd", movie_norm_path="m_norm.psd")
        self.assertEqual(particle_normal.source(effect(), movie), "m_norm.psd")
        self.assertEqual(particle_normal.source(
            effect(), particle_rdp.Material(movie_tex_path="m.psd")), "")

    def test_nothing_the_sun_does_not_light_takes_one(self):
        self.assertEqual(particle_normal.source(effect(lighting=False), particle_rdp.Material()), "")
        for field in ("additive", "refractive", "wave_particle"):
            self.assertEqual(particle_normal.source(
                effect(), particle_rdp.Material(**{field: True})), "", field)
        six_way = particle_rdp.Material(movie_tex_path="m.psd", movie_norm_path="n.psd",
                                        lightmap_rtbk_path="a.psd", lightmap_lbtf_path="b.psd")
        self.assertEqual(particle_normal.source(effect(), six_way), "")

    def test_the_reader_keeps_both_paths(self):
        data = sample_rdp()
        self.assertEqual(particle_rdp.parse_rdp(data).normal_map_path, "")
        data = data.replace(b"<Materials>", b"<NormalMapPath>n.psd</><Materials>", 1)
        self.assertEqual(particle_rdp.parse_rdp(data).normal_map_path, "n.psd")
        self.assertEqual(particle_rdp._MATERIAL_FIELDS["MovieNormPath"][0], "movie_norm_path")


class DirectionTest(unittest.TestCase):
    def test_stored_green_points_down_the_picture_of_a_facing_sprite(self):
        right, toward = (1.0, 0.0, 0.0), (0.0, 0.0, 1.0)
        tangent, bitangent = particle_normal.directions(toward, right)
        self.assertEqual(tangent, right)
        self.assertEqual([round(v, 6) for v in bitangent], [0.0, -1.0, 0.0])
        flat = particle_normal.unpacked((0.5, 0.5, 1.0), False)
        self.assertEqual(particle_normal.turned(flat, tangent, bitangent, toward), toward)

    def test_a_square_seen_from_behind_keeps_green_down(self):
        # Its picture runs from right to left, but not upside down.
        tangent, bitangent = particle_normal.directions((0.0, 0.0, 1.0), (-1.0, 0.0, 0.0))
        down = particle_normal.turned((0.0, 1.0, 0.0), tangent, bitangent, (0.0, 0.0, 1.0), False)
        self.assertEqual([round(v, 6) for v in down], [0.0, -1.0, 0.0])

    def test_a_flipbook_stores_two_colours_only(self):
        x, y, z = particle_normal.unpacked((0.8, 0.5, 0.0), True)
        self.assertAlmostEqual(x, 0.6)
        self.assertAlmostEqual(z, 0.8)
        self.assertLess(particle_normal.unpacked((0.8, 0.5, 0.0), False)[2], 0.0)

    def test_own_turn_squares_are_lit_on_the_cameras_side(self):
        self.assertEqual(particle_normal.flat_normal((0.0, -1.0, 0.0), (0.0, 1.0, 0.0)),
                         (0.0, 1.0, 0.0))
        rdp = particle_rdp.parse_rdp(sample_rdp())
        for material in rdp.materials:
            material.view_aligned = 0
        emitter = {"matrix": IDENTITY, "tint": (1.0,) * 4, "subImages": None, "time": 0.1875,
                   "textures": {0: "atlas"}}
        for height in (10.0, -10.0):
            view = [1.0, 0, 0, 0, 0, 0, 1.0, 0, 0, -1.0, 0, 0, 0, 0, -height, 1.0]
            camera = {"right": (1.0, 0.0, 0.0), "up": (0.0, 0.0, -1.0), "view": view}
            for batch in pp.sprite_batches(rdp, rdp.frame(0.1875), emitter, camera,
                                           {"atlas": (64, 64)}):
                corners = pp.corner_vertices(batch, camera)
                eye = pp.particle_scene.camera_place(view)
                total = [sum(corners[at + 12 + r] for at in range(0, len(corners),
                                                                  pp.VERTEX_FLOATS))
                         for r in range(3)]
                self.assertGreater(sum(a * b for a, b in zip(total, eye)), 0.0)


class LoaderTest(unittest.TestCase):
    def test_map_is_attached_and_left_out_when_missing(self):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=False).replace(
            b"<Lighting>0</>", b"<Lighting>1</>").replace(
            b"<Materials>", b"<NormalMapPath>N.psd</><Materials>", 1))
        for there in (True, False):
            asked, logs = [], []
            emitter = particle_assets.Emitter({}, rdp, textures={0: "atlas"})
            result = particle_assets.EffectSet()

            def decode(key):
                asked.append(key)
                return Picture()

            particle_assets._attach_normals(
                emitter, result, particle_assets.EffectCache(),
                lambda path: path if there else "", decode,
                lambda message, **fields: logs.append(message), {})
            self.assertEqual(asked, ["n.psd"] if there else [])
            self.assertEqual(emitter.maps, {0: {"normal": "n.psd"}} if there else {})
            self.assertEqual(logs, [] if there else ["effect map skipped"])


class ShaderTest(unittest.TestCase):
    def test_both_games_and_the_streams_take_the_same_code(self):
        self.assertEqual(gl_particles.FRAGMENT_SHADER.count("sprite_normal("), 3)
        self.assertIn(gl_particle_normal.VERTEX, gl_particles.VERTEX_SHADER)
        self.assertNotIn("@", gl_particles.VERTEX_SHADER + gl_particles.FRAGMENT_SHADER)
        self.assertNotIn("\nin vec3 v_tangent;", gl_particle_lines.fragment_source())
        for name in gl_particle_normal.UNIFORMS:
            self.assertIn(name, gl_particles.UNIFORMS)


if __name__ == "__main__":
    unittest.main()
