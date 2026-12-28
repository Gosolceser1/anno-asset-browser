"""What the logs call a problem: only what the viewer gets wrong or misses."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import cfg_text  # noqa: E402
import debug_tools  # noqa: E402
import effect_lookup  # noqa: E402
import gl_viewer  # noqa: E402
import material_params  # noqa: E402
import particle_assets  # noqa: E402
import plant_wind_1800  # noqa: E402

WATER = "<Config><ConfigType>MATERIAL</ConfigType><ShaderID>7</ShaderID></Config>"
FADE = ("<Config><ConfigType>MATERIAL</ConfigType><ALPHA_TEXTURE_ENABLED>1</ALPHA_TEXTURE_ENABLED>"
        "<cAlphaTex>a.psd</cAlphaTex>{}</Config>")


class ShadowUniformTests(unittest.TestCase):
    def test_shadow_passes_ask_only_for_what_they_read(self):
        for source in (gl_viewer._SHADOW_VERTEX_SHADER, gl_viewer._SKINNED_SHADOW_VERTEX_SHADER):
            for name in plant_wind_1800.SHADOW_UNIFORMS:
                self.assertGreater(source.count(name), 1, name)     # declared and read
            self.assertEqual(source.count("u_ripple_normal_intensity"), 1)


class HealthTests(unittest.TestCase):
    def test_shipped_facts_are_no_problem(self):
        for kind in ("PLAYER_DYE", "LOW_RES_TEXTURE", "DEGENERATE", "SOURCE_PIECES"):
            self.assertEqual(debug_tools.health_level(f"{kind}: x"), "INFO")
        for kind in ("UNTEXTURED", "NO_NORMALS", "CLIP_MISMATCH", "ANIM_STRETCH", "DARK_TEXTURE"):
            self.assertEqual(debug_tools.health_level(f"{kind}: x"), "WARN")

    def test_a_material_without_diffuse_by_its_cfg_is_not_untextured(self):
        points = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
        model = SimpleNamespace(
            triangles=[(points, ((0, 0),) * 3, 0), (points, ((0, 0),) * 3, 1)],
            triangle_normals=[points, points], skin=None,
            material_info={0: {"material_name": "off", "diffuse_enabled": "0"},
                           1: {"material_name": "lost", "diffuse_enabled": "1"}})
        found = [w for w in debug_tools.model_health(model)["warnings"]
                 if w.startswith("UNTEXTURED")]
        self.assertEqual(len(found), 1)
        self.assertIn("lost", found[0])


class MissingDefaultTests(unittest.TestCase):
    def test_water_of_one_game_does_not_warn_about_the_other_games_values(self):
        schema = material_params.parse_fxm(
            "material ModelWater { section Common { float cFlowSpeed { default = 0.25 } } }")
        with mock.patch.object(cfg_text, "_dbg") as log:
            record = cfg_text.water_record(WATER, schema)
        self.assertEqual(record["cFlowSpeed"], 0.25)
        levels = {call.kwargs["parameter"]: call.kwargs["level"] for call in log.call_args_list}
        self.assertEqual(levels["cWaterDepth"], "INFO")
        with mock.patch.object(cfg_text, "_dbg") as log:
            cfg_text.water_record(WATER, material_params.MaterialSchema())
        self.assertEqual({call.kwargs["level"] for call in log.call_args_list
                          if call.kwargs["parameter"] == "cWaterDepth"}, {"WARN"})

    def test_a_caller_that_reads_only_textures_reports_no_default(self):
        with mock.patch.object(cfg_text, "_dbg") as log:
            cfg_text.diffuses_from_cfg("<Materials>" + WATER + "</Materials>")
        self.assertNotIn("NF-MATERIAL-DEFAULT",
                         [call.kwargs.get("code") for call in log.call_args_list])

    def test_a_height_range_in_the_cfg_asks_for_no_default(self):
        whole = FADE.format("<cHeightmapLowestPoint>0.2</cHeightmapLowestPoint>"
                            "<cHeightmapHighestPoint>0.9</cHeightmapHighestPoint>")
        with mock.patch.object(cfg_text, "_missing_default") as missing:
            record = cfg_text.alpha_fade_record(whole, None)
        missing.assert_not_called()
        self.assertEqual((record["low"], record["high"]), (0.2, 0.9))
        with mock.patch.object(cfg_text, "_missing_default") as missing:
            self.assertIsNone(cfg_text.alpha_fade_record(FADE.format(""), None))
        self.assertEqual(missing.call_count, 2)


class MissingExecutableTests(unittest.TestCase):
    def test_a_missing_executable_is_reported_once_per_game_and_folder(self):
        with mock.patch.object(effect_lookup, "_NOT_FOUND", set()), \
                mock.patch.object(effect_lookup.engine_runtime, "executable_path",
                                  return_value=None), \
                mock.patch.object(effect_lookup, "_log") as log:
            for game, root in (("117", "a"), ("117", "a"), ("1800", "a"), ("117", "b")):
                self.assertIsNone(effect_lookup.load_lookup(game, root))
        self.assertEqual(log.call_count, 3)


class EffectLevelTests(unittest.TestCase):
    def test_an_effect_the_game_keeps_off_is_no_problem(self):
        lines = []
        particle_assets.load_emitters(
            [{"run": {"mode": "off", "reason": "another sequence's track starts it"}}, {}],
            read_bytes=None, resolve_texture=None, decode_texture=None,
            log=lambda message, **fields: lines.append(fields["level"]))
        self.assertEqual(lines, ["INFO", "WARN"])


if __name__ == "__main__":
    unittest.main()
