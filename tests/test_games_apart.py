"""Each game is drawn by its own rules: every check here runs once per game.

Rules of one game had been used for both: the wind of cloth, the gloss of bent
surfaces, water, the owner colour, clips that hide a model, particle edges.
"""
import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402,F401

import cfg_text  # noqa: E402
import gl_particles  # noqa: E402
import gl_viewer  # noqa: E402
import owner_colour  # noqa: E402
import particle_playback as pp  # noqa: E402
import particle_rdp  # noqa: E402
import plant_wind_117  # noqa: E402
import plant_wind_1800  # noqa: E402
import sequence_models  # noqa: E402
import shader_rules  # noqa: E402
import shader_sources  # noqa: E402
from mesh_viewer import GlbModel  # noqa: E402
from test_particle_effects import IDENTITY, SpriteTest, sample_rdp  # noqa: E402

_GLOSS = ("float roughness = pow(saturate(max(dot(normalWSdx, normalWSdx), "
          "dot(normalWSdy, normalWSdy))), {});\n")
# The shipped lines, as read from both installs on 2026-12-21.
SOURCES = {
    "1800": {
        "data/shaders/include/functions.fxh": _GLOSS.format("0.333"),
        "data/shaders/fx/model_water.fx": (
            "normalMapSample.rgb = normalize(float3(gradientSmall.x, 64, "
            "gradientSmall.y)).xzy * 0.5 + 0.5;\n")},
    "117": {
        "data/shaders/include/functions.fxh": _GLOSS.format("0.5"),
        "data/shaders/include/functions_water.fxh":
            "#define MODEL_WATER_WAVE_NORMAL_STRENGTH 0.5f\n"},
}
WATER = """<ShaderID>7</ShaderID><cWaterDepth>0.681</cWaterDepth>
<cAbsorption>5.5</cAbsorption><cScattering>1.5</cScattering>
<USE_SMALL_WAVE_TEXTURE>1</USE_SMALL_WAVE_TEXTURE>"""


class ShaderRuleTests(unittest.TestCase):
    def setUp(self):
        saved = dict(shader_sources._SOURCE)
        self.addCleanup(lambda: (shader_sources.uninstall(),
                                 shader_sources._SOURCE.update(saved)))

    def open_game(self, game):
        shader_sources.install(lambda path: SOURCES[game].get(path, ""),
                               key=(game, "test"), game=game)

    def test_each_game_has_its_own_exponent_and_wave(self):
        for game, exponent, wave in (("1800", 0.333, 64.0), ("117", 0.5, 2.0)):
            self.open_game(game)
            self.assertEqual(shader_rules.gloss_exponent(game), exponent)
            self.assertEqual(shader_rules.wave_height(game), wave)

    def test_an_unreadable_number_is_not_found(self):
        shader_sources.install(lambda path: "", key="empty", game="117")
        self.assertIsNone(shader_rules.gloss_exponent("117"))
        self.assertIsNone(shader_rules.wave_height("117"))

    def test_water_takes_only_its_own_games_inputs(self):
        for game, has, lacks in (("1800", {"depth"}, {"absorption", "scattering"}),
                                 ("117", {"absorption", "scattering"}, {"depth"})):
            self.open_game(game)
            surface = GlbModel._water_surface(cfg_text.water_record(WATER), {}, 0)
            self.assertEqual(surface["game"], game)
            self.assertLessEqual(has, set(surface))
            self.assertFalse(lacks & set(surface))

    def test_the_shader_types_no_exponent_or_wave(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertNotIn("0.333", source)
        self.assertNotIn("g.y, 64.0", source)


class WindTests(unittest.TestCase):
    def test_cloth_alone_takes_the_open_games_wind(self):
        cloth = SimpleNamespace(material_info={0: {"cloth_sim": True}})
        self.assertEqual(plant_wind_1800.model_wind(cloth, "117")[0],
                         plant_wind_117.WIND_DIRECTION)
        self.assertEqual(plant_wind_1800.model_wind(cloth, "1800")[0],
                         plant_wind_1800.WIND_DIRECTION)


class OwnerColourTests(unittest.TestCase):
    LIST_1800 = ("<ParticipantColors><Color1>\n<ParticipantColor>-13807416</ParticipantColor>"
                 "</Color1></ParticipantColors>")
    LIST_117 = (
        "<Asset><GUID>91304</GUID><ParticipantUIColor><None>-14261860</None>"
        "</ParticipantUIColor><ParticipantInGameColor><Tritanopia>-1</Tritanopia>"
        "<None>-13019533</None></ParticipantInGameColor></Asset>"
        "<ParticipantColors><Item><Color>91304</Color></Item></ParticipantColors>")

    def test_each_game_has_its_own_blue(self):
        for game, text, blue in (("1800", self.LIST_1800, 0.64),
                                 ("117", self.LIST_117, 49 / 225)):
            for got, want in zip(owner_colour._first_colour(game, text),
                                 (0.04, 1 / 9, blue)):
                self.assertAlmostEqual(got, want, places=6)

    def test_a_list_of_the_other_game_is_not_found(self):
        self.assertIsNone(owner_colour._first_colour("117", self.LIST_1800))
        self.assertIsNone(owner_colour._first_colour("1800", self.LIST_117))


class ClipGateTests(unittest.TestCase):
    def test_a_model_hides_between_its_clips(self):
        # 117 mud_bathing_elephant_01, sequence 1000. The rule is the same in
        # 1800, traced there on its own (sequence_models).
        sequence = {"length": 6.633, "looped": True, "clips": [
            {"model": 0, "animation": 0, "start": 0.0, "end": 1.2},
            {"model": 0, "animation": 0, "start": 4.0, "end": 6.633}]}
        gate = sequence_models.clip_gate("", sequence, 0)
        windows = gate["clock"]["condition_windows"]
        self.assertEqual([(w["start"], w["end"]) for w in windows],
                         [(0.0, 1.2), (4.0, 6.633)])


class EdgeFadeTests(unittest.TestCase):
    def batch(self, game, switched_off):
        rdp = particle_rdp.parse_rdp(sample_rdp(additive=False, view_aligned=0))
        rdp.materials[0].disable_view_angle_fade = switched_off
        emitter = {"matrix": IDENTITY, "tint": (1.0,) * 4, "subImages": None,
                   "time": 0.1875, "textures": {0: "atlas"}, "game": game}
        (batch,) = pp.material_batches(rdp, emitter, SpriteTest.CAMERA, {"atlas": (64, 64)})
        return batch

    def test_only_117_can_switch_the_fade_off(self):
        for game, switched_off, fades in (("117", True, False), ("117", False, True),
                                          ("1800", True, True), ("1800", False, True)):
            self.assertEqual(self.batch(game, switched_off).edge_fade, fades,
                             (game, switched_off))

    def test_the_graphics_card_asks_the_batch(self):
        self.assertIn("if (u_edge_fade == 1) edge", gl_particles.VERTEX_SHADER)


if __name__ == "__main__":
    unittest.main()
