"""Anno 117 particle drawing (particle_117) and its plumbing through playback,
the asset loader, the GL source and the viewer light."""
from __future__ import annotations

import dataclasses
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(__file__))

import particle_117 as p117  # noqa: E402
import particle_assets  # noqa: E402
import particle_playback as pp  # noqa: E402
import particle_rdp  # noqa: E402
from test_particle_effects import IDENTITY, SpriteTest, sample_rdp  # noqa: E402

FIRE = (b"<MovieTexPath>data\\fx\\fire_diff.psd</>\r\n"
        b"<AlbedoRampPath>data\\fx\\fire_albedo_ramp.psd</>\r\n"
        b"<EmissiveRampPath>data\\fx\\fire_emissive_ramp.psd</>\r\n")
SMOKE = (b"<MovieTexPath>data\\fx\\smoke_diff.psd</>\r\n"
         b"<LightmapRTBkPath>data\\fx\\smoke_rtbk.psd</>\r\n"
         b"<LightmapLBtFPath>data\\fx\\smoke_lbtf.psd</>\r\n")
QUARTER_TURN_Y = (0.0, math.sin(math.pi / 4), 0.0, math.cos(math.pi / 4))


def close(test, a, b, places=6):
    test.assertEqual(len(a), len(b))
    for x, y in zip(a, b):
        test.assertAlmostEqual(x, y, places=places)


class MaterialTest(unittest.TestCase):
    def test_maps_read_from_the_rdp(self):
        fire = particle_rdp.parse_rdp(sample_rdp(extra=FIRE)).materials[0]
        smoke = particle_rdp.parse_rdp(sample_rdp(extra=SMOKE)).materials[0]
        self.assertEqual(sorted(p117.material_maps(fire)), ["albedo", "emissive"])
        self.assertEqual(sorted(p117.material_maps(smoke)), ["lbtf", "rtbk"])

    def test_light_maps_need_a_flipbook_and_both_halves(self):
        still = particle_rdp.Material(lightmap_rtbk_path="a", lightmap_lbtf_path="b")
        half = particle_rdp.Material(movie_tex_path="m", lightmap_rtbk_path="a")
        self.assertEqual(p117.material_maps(still), {})
        self.assertEqual(p117.material_maps(half), {})

    def test_a_sheet_with_both_light_maps_and_no_speed_plays_once(self):
        def material(**given):
            return particle_rdp.Material(movie_tex_path="m", **given)
        both = {"lightmap_rtbk_path": "a", "lightmap_lbtf_path": "b"}
        effect = particle_rdp.parse_rdp(sample_rdp())
        effect.materials = [material(**both), material(movie_fps=12.0, **both),
                            material(lightmap_rtbk_path="a"), material()]
        p117.play_lit_sheets(effect)
        self.assertEqual([m.movie_fps for m in effect.materials], [0.0, 12.0, -1.0, -1.0])

    def test_view_modes(self):
        self.assertEqual([p117.view_mode(particle_rdp.Material(view_aligned=v))
                          for v in (0, 1, 2, 7)],
                         [p117.VIEW_NONE, p117.VIEW_FULL, p117.VIEW_XZ, p117.VIEW_FULL])


class CornerTest(unittest.TestCase):
    RIGHT, UP = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)

    def offset(self, q, corner, mode=p117.VIEW_FULL, center=(0.0, 0.0), right=RIGHT, up=UP):
        return p117.corner_offset(q, corner, (2.0, 2.0, 2.0), center, mode, right, up, 1.0,
                                  lambda v: v)

    def test_centre_offset_is_added_after_the_turn(self):
        plain = self.offset(QUARTER_TURN_Y, (0.5, 0.5))
        moved = self.offset(QUARTER_TURN_Y, (0.5, 0.5), center=(0.25, 0.0))
        # +0.25 on x after the quarter turn, times the scale 2.
        close(self, [m - p for m, p in zip(moved, plain)], [0.5, 0.0, 0.0])

    def test_upright_mode_keeps_height_on_world_up(self):
        tilted_up = (0.0, math.cos(0.6), -math.sin(0.6))
        full = self.offset((0.0, 0.0, 0.0, 1.0), (0.0, 0.5), up=tilted_up)
        upright = self.offset((0.0, 0.0, 0.0, 1.0), (0.0, 0.5), mode=p117.VIEW_XZ,
                              up=tilted_up)
        close(self, full, [0.0, math.cos(0.6), -math.sin(0.6)])
        close(self, upright, [0.0, 1.0, 0.0])

    def test_own_turn_mode_goes_through_the_emitter(self):
        turned = p117.corner_offset((0.0, 0.0, 0.0, 1.0), (0.5, 0.5), (1.0, 1.0, 1.0),
                                    (0.0, 0.0), p117.VIEW_NONE, self.RIGHT, self.UP, 1.0,
                                    lambda v: (v[0] * 3.0, v[1], v[2]))
        close(self, turned, [1.5, 0.0, 0.5])


class ShadingTest(unittest.TestCase):
    def test_flipbook_frames_mix_premultiplied(self):
        mixed = p117.premultiplied_mix((1.0, 0.0, 0.0, 0.0), (0.0, 1.0, 0.0, 1.0), 0.5)
        # The clear frame's red does not bleed in.
        close(self, mixed, [0.0, 1.0, 0.0, 0.5])

    def test_emissive_weight_starts_past_the_floor(self):
        self.assertEqual(p117.emissive_sample((1.0, 1.0, 1.0, 0.04), 4.0)[3], 0.0)
        self.assertAlmostEqual(p117.emissive_sample((1.0, 1.0, 1.0, 1.0), 4.0)[3], 4.0)

    def test_ramps_replace_colour_and_add_glow(self):
        light = p117.brightness(False, False, None)
        out = p117.shade((0.5, 0.25, 0.0, 0.5), (1.0, 1.0, 1.0, 1.0), light,
                         albedo=lambda r: (0.0, 1.0, 0.0, 1.0) if r == 0.5 else None,
                         emissive=lambda g: (1.0, 0.0, 0.0, 1.0) if g == 0.25 else None,
                         intensity=3.0)
        close(self, out, [3.0, 1.7, 0.0, 0.5])

    def test_additive_takes_the_night_glow(self):
        self.assertEqual(p117.brightness(True, True, None, night_glow=1.5), (1.5, 1.5, 1.5))

    def test_lit_takes_the_full_sun(self):
        light = {"ambient": (0.2, 0.2, 0.2), "diffuse": (4.0, 4.0, 4.0),
                 "sun_dir": (0.0, 1.0, 0.0)}
        lit = p117.brightness(False, True, light, normal=(0.0, 1.0, 0.0))
        # 1800 would keep 40 % of the sun: 0.14 + 2.2.
        close(self, lit, [0.2 * 0.7 + 4.0] * 3)

    def test_six_way_picks_the_lit_side(self):
        rtbk, lbtf = (0.9, 0.8, 0.7), (0.1, 0.2, 0.3)
        identity = (0.0, 0.0, 0.0, 1.0)
        self.assertAlmostEqual(p117.six_way_factor((1.0, 0.0, 0.0), identity, rtbk, lbtf), 0.9)
        self.assertAlmostEqual(p117.six_way_factor((-1.0, 0.0, 0.0), identity, rtbk, lbtf), 0.1)
        self.assertAlmostEqual(p117.six_way_factor((0.0, 1.0, 0.0), identity, rtbk, lbtf), 0.8)
        self.assertAlmostEqual(p117.six_way_factor((0.0, 0.0, 1.0), identity, rtbk, lbtf), 0.7)
        self.assertEqual(p117.six_way_factor((0.0, 0.0, 0.0), identity, rtbk, lbtf), 0.0)

    def test_six_way_scales_ambient_by_the_maps(self):
        light = {"ambient": (1.0, 1.0, 1.0), "diffuse": (2.0, 2.0, 2.0),
                 "sun_dir": (0.0, 1.0, 0.0)}
        close(self, p117.brightness(False, True, light, six_way=(0.5, 3.0)),
              [3.0 * 0.7 + 1.0] * 3)


class ExposureBypassTest(unittest.TestCase):
    def test_only_unlit_sprites_that_ask_cancel_the_exposure(self):
        self.assertAlmostEqual(p117.exposure_bypass(True, False, 0.5), 2.0)
        self.assertEqual(p117.exposure_bypass(True, True, 0.5), 1.0)
        self.assertEqual(p117.exposure_bypass(False, False, 0.5), 1.0)
        self.assertEqual(p117.exposure_bypass(True, False, None), 1.0)

    def test_entry_and_batch_carry_the_flag(self):
        fields = pp.particle_entry_fields("<BypassExposure>1</BypassExposure>")
        self.assertTrue(fields["bypassExposure"])
        self.assertFalse(pp.particle_entry_fields("")["bypassExposure"])


class PlaybackTest(unittest.TestCase):
    def batch(self, game, view_aligned=1):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=False, view_aligned=view_aligned))
        emitter = {"matrix": IDENTITY, "tint": (1.0, 1.0, 1.0, 1.0), "subImages": None,
                   "time": 0.1875, "textures": {0: "atlas"}, "game": game,
                   "maps": {0: {"albedo": "ramp"}}, "emissive": 4.0, "bypassExposure": True}
        batches = pp.material_batches(rdp, emitter, SpriteTest.CAMERA, {"atlas": (64, 64)})
        self.assertEqual(len(batches), 1)
        return rdp, batches[0]

    def test_batch_carries_the_117_fields(self):
        _rdp, batch = self.batch("117", view_aligned=2)
        self.assertEqual((batch.game, batch.view_mode, batch.maps, batch.emissive_intensity,
                          batch.bypass_exposure),
                         ("117", p117.VIEW_XZ, {"albedo": "ramp"}, 4.0, True))

    def test_117_keeps_fainter_particles(self):
        for game, kept in (("1800", 0), ("117", 1)):
            rdp, batch = self.batch(game)
            faint = []
            for particle in rdp.frame(0.1875):
                faint.append(dataclasses.replace(particle, color=(1.0, 1.0, 1.0, 0.015)))
            pp._add_sprites(batch, faint[:1], (0.0, 0.0, 1.0))
            self.assertEqual(batch.quad_count, kept, game)

    def test_117_corners_keep_1800_texture_corners(self):
        # vsParticleCombined (the scene path) maps v as 1800 does.
        corners = {}
        for game in ("1800", "117"):
            rdp, batch = self.batch(game)
            pp._add_sprites(batch, rdp.frame(0.1875), (0.0, 0.0, 1.0))
            corners[game] = pp.corner_vertices(batch, SpriteTest.CAMERA)
        v = pp.VERTEX_FLOATS
        for i in range(6):
            a, b = corners["1800"][i * v:(i + 1) * v], corners["117"][i * v:(i + 1) * v]
            close(self, a, b)

    def test_entry_reads_emissive_intensity(self):
        fields = pp.particle_entry_fields("<EmissiveIntensity>10</EmissiveIntensity>")
        self.assertEqual(fields["emissiveIntensity"], 10.0)
        self.assertEqual(pp.particle_entry_fields("")["emissiveIntensity"], 1.0)


class Picture:
    """Stands for a decoded texture."""


class LoaderTest(unittest.TestCase):
    def load(self, game):
        data = sample_rdp(extra=FIRE)
        record = {"run": {"mode": "own"}, "matrix": IDENTITY, "file": "data\\fx\\f.rdp",
                  "index": 0}
        asked = []
        found = particle_assets.load_emitters(
            [record], read_bytes=lambda p: data,
            resolve_texture=lambda source: source.replace(".psd", ".dds"),
            decode_texture=lambda key: asked.append(key) or Picture(),
            game=game)
        return found, asked

    def test_117_loads_ramps(self):
        found, asked = self.load("117")
        self.assertEqual(found.game, "117")
        self.assertEqual(found.emitters[0].maps, {0: {
            "albedo": "data/fx/fire_albedo_ramp.dds",
            "emissive": "data/fx/fire_emissive_ramp.dds"}})
        self.assertIn("data/fx/fire_albedo_ramp.dds", asked)

    def test_1800_loads_no_maps(self):
        found, _asked = self.load("1800")
        self.assertEqual((found.game, found.emitters[0].maps), ("1800", {}))


class GpuSourceTest(unittest.TestCase):
    def test_each_game_compiles_its_own_branch(self):
        import gl_particles
        old = gl_particles.game_source(gl_particles.FRAGMENT_SHADER, "1800")
        new = gl_particles.game_source(gl_particles.FRAGMENT_SHADER, "117")
        self.assertTrue(old.startswith("#version 330 core\n#define MIN_ALPHA 0.02\n"))
        self.assertNotIn("#define GAME_117", old)
        self.assertTrue(new.startswith("#version 330 core\n#define GAME_117 1\n"))
        self.assertIn("#define MIN_ALPHA 0.01", new)

    def test_viewer_hands_117_its_light_and_night_glow(self):
        from gl_viewer import GLMeshRenderer as GLRenderer
        light = {"model": 1, "sky": (0.1, 0.2, 0.3), "sun_col": (4.0, 3.5, 3.0),
                 "sun_dir": (0.0, 1.0, 0.0), "night_glow": 1.5}
        got = GLRenderer._effect_light(light)
        self.assertEqual((got["night_glow"], got["exposure"]), (1.5, 1.0))
        self.assertEqual(got["diffuse"], (4.0, 3.5, 3.0))
        self.assertIsNone(GLRenderer._effect_light({"model": 0}))


if __name__ == "__main__":
    unittest.main()
