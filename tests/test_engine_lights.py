"""Exact Anno 1800 / 117 CFG light data and shading (functions_light.fxh,
functions_lighting_base.fxh, functions_pbr_lighting.fxh, anno-editor lights.rs)."""
import math
import os
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import gl_viewer  # noqa: E402
import lamp_rules_117  # noqa: E402
import lamp_rules_1800  # noqa: E402
import scene_markers  # noqa: E402
from lamp_rules_117 import LampRules  # noqa: E402
from lamp_rules_1800 import LampRules as LampRules1800  # noqa: E402

TRANSFORM = (
    "<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>"
    "<Position.x>1</Position.x><Position.y>2</Position.y><Position.z>3</Position.z>"
    "<Rotation.x>0</Rotation.x><Rotation.y>0</Rotation.y>"
    "<Rotation.z>0</Rotation.z><Rotation.w>1</Rotation.w>"
    "<Scale>1</Scale></Config>{extra}</Transformer>"
)

DAYNIGHT = (
    "<Config><ConfigType>DAYNIGHT_TRANSFORM</ConfigType>"
    "<FadeTime>0.5</FadeTime><TimeSlice>2</TimeSlice></Config>"
)


def light_block(fields="", extra_transformer=""):
    return (
        "<Config><ConfigType>LIGHT</ConfigType>"
        + TRANSFORM.format(extra=extra_transformer)
        + "<Name>lamp</Name>" + fields + "</Config>"
    )


def markers_for(block, game="1800", texts=()):
    text = "<Config><ConfigType>MAIN</ConfigType><Lights>" + block + "</Lights></Config>"
    return scene_markers.collect_scene_markers(
        "data/base/x.cfg",
        read_entry=lambda path: text if path.endswith(".cfg") else dict(texts).get(path, ""),
        engine_cfg_path=lambda path: path, game=game)


class LightParsingTests(unittest.TestCase):
    def test_light_fields_are_kept_raw(self):
        block = light_block(
            "<Diffuse.r>2</Diffuse.r><Diffuse.g>1</Diffuse.g><Diffuse.b>0.5</Diffuse.b>"
            "<Diffuse.a>3</Diffuse.a><Range>2.5</Range><Falloff>1.2</Falloff>"
            "<Type>0</Type><Theta>0.3</Theta><Phi>0.7</Phi>"
            "<Width>0.5</Width><Height>0.25</Height>")
        light = markers_for(block)["lights"][0]
        self.assertEqual(light["diffuse"], [2.0, 1.0, 0.5])
        self.assertEqual(light["intensity"], 3.0)
        self.assertEqual(light["range"], 2.5)
        self.assertEqual(light["falloff"], 1.2)
        self.assertEqual((light["theta"], light["phi"]), (0.3, 0.7))
        self.assertEqual((light["width"], light["height"]), (0.5, 0.25))
        # Marker colour stays the normalized display colour (test compatibility).
        self.assertEqual(light["color"], [1.0, 0.5, 0.25])

    def test_color_graph_keys_multiply_colour_by_alpha(self):
        block = light_block(
            "<Diffuse.r>1</Diffuse.r><Diffuse.g>1</Diffuse.g><Diffuse.b>1</Diffuse.b>"
            "<Diffuse.a>1</Diffuse.a><Range>1</Range><GraphDuration>4</GraphDuration>"
            "<ColorGraph><i><t>0</t><c.r>1</c.r><c.g>0.5</c.g><c.b>0.25</c.b>"
            "<c.a>0.5</c.a></i><i><t>1</t><c.r>1</c.r><c.g>1</c.g><c.b>1</c.b>"
            "<c.a>1</c.a></i></ColorGraph>")
        light = markers_for(block)["lights"][0]
        self.assertEqual(light["graph"],
                         [(0.0, [0.5, 0.25, 0.125]), (1.0, [1.0, 1.0, 1.0])])
        self.assertEqual(light["graph_duration"], 4.0)

    def test_single_key_graph_is_not_animated(self):
        block = light_block(
            "<Diffuse.r>1</Diffuse.r><Diffuse.g>1</Diffuse.g><Diffuse.b>1</Diffuse.b>"
            "<ColorGraph><i><t>0</t><c.r>1</c.r><c.g>1</c.g><c.b>1</c.b>"
            "<c.a>1</c.a></i></ColorGraph>")
        self.assertIsNone(scene_markers.light_graph_at(
            markers_for(block)["lights"][0], 1.0))

    def test_day_night_and_animate_offset(self):
        block = light_block(
            "<Diffuse.r>1</Diffuse.r><Range>1</Range>"
            "<AnimateOffset><x>0.1</x><y>0.2</y><z>0.3</z></AnimateOffset>"
            "<AnimateSpeed>2</AnimateSpeed>", extra_transformer=DAYNIGHT)
        light = markers_for(block)["lights"][0]
        self.assertEqual(light["day_night"], {"slice": 2, "fade": 0.5})
        self.assertEqual(light["animate"],
                         {"offset": [0.1, 0.2, 0.3], "speed": 2.0})
        # Slice 2 is a night slice (lights.rs DayNight::lit).
        self.assertEqual(scene_markers.day_night_lit(light, night=False), 0.0)
        self.assertEqual(scene_markers.day_night_lit(light, night=True), 1.0)

    def test_frame_slice_4_lights_only_by_day(self):
        extra = DAYNIGHT.replace("<TimeSlice>2", "<TimeSlice>4")
        block = light_block("<Range>1</Range>", extra_transformer=extra)
        light = markers_for(block)["lights"][0]
        self.assertEqual(scene_markers.day_night_lit(light, night=False), 1.0)
        self.assertEqual(scene_markers.day_night_lit(light, night=True), 0.0)

    def test_spot_aim_is_local_minus_y_and_cone_stores_cosines(self):
        block = light_block(
            "<Type>2</Type><Theta>0.2</Theta><Phi>0.35</Phi><Range>4</Range>")
        light = markers_for(block)["lights"][0]
        self.assertEqual(light["aim"], [0.0, -1.0, 0.0])
        aim, cos_outer, delta = scene_markers.light_spot(light)
        self.assertEqual(aim, [0.0, -1.0, 0.0])
        self.assertAlmostEqual(cos_outer, math.cos(0.35), 5)
        self.assertAlmostEqual(delta, 1.0 / (math.cos(0.2) - math.cos(0.35)), 3)
        point = markers_for(light_block("<Type>0</Type><Range>4</Range>"))["lights"][0]
        self.assertIsNone(scene_markers.light_spot(point))

    def test_rotated_spot_aim_follows_transform(self):
        # 90 degrees about Z maps local -Y to world +X.
        s = math.sqrt(0.5)
        block = (
            "<Config><ConfigType>LIGHT</ConfigType><Transformer><Config>"
            "<ConfigType>ORIENTATION_TRANSFORM</ConfigType><Rotation.z>"
            + str(s) + "</Rotation.z><Rotation.w>" + str(s)
            + "</Rotation.w></Config></Transformer><Type>2</Type>"
            "<Theta>0.2</Theta><Phi>0.3</Phi><Range>2</Range></Config>")
        light = markers_for(block)["lights"][0]
        self.assertAlmostEqual(light["aim"][0], 1.0, 3)
        self.assertAlmostEqual(light["aim"][1], 0.0, 3)


class LightColorTests(unittest.TestCase):
    def test_117_colour_is_srgb_to_linear_times_intensity_and_gain(self):
        # Diffuse 2.845939, a=0.35 -> 0.996^2.2 * 0.35 * LightFactor 0.04 * 3.
        light = {"diffuse": [2.845939, 2.845939, 2.845939], "intensity": 0.35, "gain_117": 0.12}
        color = scene_markers.light_color_at(light, "117", 0.0)
        expected = (2.845939 * 0.35) ** 2.2 * 0.35 * 0.12
        self.assertAlmostEqual(color[0], expected, 5)
        self.assertAlmostEqual(color[1], expected, 5)
        self.assertAlmostEqual(color[0], 0.996 ** 2.2 * 0.35 * 0.12, 3)

    def test_1800_strength_counts_before_the_power(self):
        light = {"diffuse": [1.0, 0.5, 0.25], "intensity": 2.0}
        rules = LampRules1800(2.0, 3.0, 0.5, 0.01, 2.0)
        with mock.patch.object(lamp_rules_1800, "read", return_value=rules):
            self.assertEqual(scene_markers.light_color_at(light, "1800"), [12.0, 3.0, 0.75])
            dim = {"diffuse": [0.004, 0.003, 0.002], "intensity": 1.0}
            self.assertEqual(scene_markers.light_color_at(dim, "1800"), [0.0] * 3)
        with mock.patch.object(lamp_rules_1800, "read", return_value=None):
            self.assertEqual(scene_markers.light_color_at(light, "1800"), [0.0] * 3)

    def test_a_lamp_can_leave_the_surfaces_dark(self):
        light = markers_for(light_block(
            "<ClusteredShading>0</ClusteredShading><Range>4</Range>"))["lights"][0]
        self.assertFalse(light["lights_surfaces"])
        for game in ("1800", "117"):
            self.assertEqual(scene_markers.light_reach({**light, "reach_117": 5.0}, game), 0.0)

    def test_color_graph_loops_over_graph_duration(self):
        light = {
            "diffuse": [1.0, 1.0, 1.0], "intensity": 0.35, "gain_117": 0.12,
            "graph_duration": 4.0,
            "graph": [(0.0, [0.5, 0.5, 0.5]), (0.5, [1.0, 1.0, 1.0]),
                      (1.0, [0.5, 0.5, 0.5])],
        }
        start = scene_markers.light_color_at(light, "117", 0.0)[0]
        self.assertAlmostEqual(start, 0.5 ** 2.2 * 0.35 * 0.12, 4)
        quarter = scene_markers.light_color_at(light, "117", 1.0)[0]
        self.assertAlmostEqual(quarter, 0.75 ** 2.2 * 0.35 * 0.12, 4)
        looped = scene_markers.light_color_at(light, "117", 4.0)[0]
        self.assertAlmostEqual(looped, start, 5)

    def test_117_reach_ends_at_cutoff_and_scales_with_area(self):
        reach = LampRules(0.04, 0.008, 3.0).reach(1.0, 0.35, 2.0)
        self.assertAlmostEqual(reach, 2.0 * math.sqrt(0.35 * 0.04 / 0.008), 4)
        self.assertEqual(scene_markers.light_area(5, 0.5, 0.25), 0.5)
        self.assertEqual(scene_markers.light_area(7, 0.5, 1.0), 2.0 * math.pi * 0.25)
        self.assertEqual(scene_markers.light_area(8, 0.5, 0.25), 4.0 * math.pi * 0.125)

    def test_reach_uses_reach_117_only_for_117(self):
        light = {"intensity": 0.35, "type": 0, "width": 1.0, "height": 1.0,
                 "scale": 1.0, "reach_117": 7.5, "range": 2.0}
        self.assertEqual(scene_markers.light_reach(light, "117"), 7.5)
        self.assertEqual(scene_markers.light_reach(light, "1800"), 2.0)
        self.assertEqual(scene_markers.light_reach({**light, "scale": 1.5}, "1800"), 3.0)

    def test_a_117_lamp_takes_its_numbers_from_the_games_files(self):
        texts = {lamp_rules_117.GLOBALS_PATH:
                 "<Config><LightFactor>0.04</><LightFalloffEps>0.008</></Config>"}
        block = light_block("<Diffuse.a>0.35</Diffuse.a>")
        with mock.patch.object(lamp_rules_117, "_upload", return_value=3.0):
            light = markers_for(block, "117", texts)["lights"][0]
            self.assertAlmostEqual(light["reach_117"], math.sqrt(0.35 * 0.04 / 0.008), 4)
            self.assertAlmostEqual(light["gain_117"], 0.12)
            dark = markers_for(block, "117")["lights"][0]       # no globals.xml
        self.assertEqual(scene_markers.light_reach(dark, "117"), 0.0)
        self.assertNotIn("gain_117", markers_for(block)["lights"][0])

    def test_wobble_matches_lights_rs_phase_offsets(self):
        light = {"pos": [1.0, 2.0, 3.0],
                 "animate": {"offset": [0.5, 0.25, 0.1], "speed": 1.0}}
        at_zero = scene_markers.light_position_at(light, 0.0)
        self.assertAlmostEqual(at_zero[0], 1.0, 5)
        self.assertAlmostEqual(at_zero[1], 2.25, 5)
        self.assertAlmostEqual(at_zero[2], 3.0, 5)
        quarter = scene_markers.light_position_at(light, math.pi / 2.0)
        self.assertAlmostEqual(quarter[0], 1.5, 5)
        self.assertAlmostEqual(quarter[1], 2.0, 5)
        # z sits a half turn from x: sin(pi/2 + pi) = -1.
        self.assertAlmostEqual(quarter[2], 2.9, 5)

    def test_no_gate_day_or_fade_keeps_light_fully_lit(self):
        self.assertEqual(scene_markers.day_night_lit({"pos": [0, 0, 0]}, False), 1.0)
        self.assertEqual(scene_markers.day_night_lit({"pos": [0, 0, 0]}, True), 1.0)


class GlassAndNightGlowTests(unittest.TestCase):
    def test_glass_reflectivity_is_parsed_from_cfg(self):
        import cfg_text
        xml = ("<Materials><Config><ConfigType>MATERIAL</ConfigType>"
               "<ShaderID>2</ShaderID><cGlassReflectivity>0.653000"
               "</cGlassReflectivity></Config></Materials>")
        record = cfg_text.material_records(xml)[0]
        self.assertEqual(float(record["glass_reflectivity"]), 0.653)

    def test_glass_surface_uses_cfg_reflectivity_or_default_0_1(self):
        from mesh_viewer import GlbModel
        base = {"pbrMetallicRoughness": {"baseColorFactor": [1.0, 1.0, 1.0, 1.0]},
                "extras": {"annoRda": {"glassReflectivity": "0.653"}}}
        surface = GlbModel._material_surfaces({"materials": [base]}, {})[0]
        self.assertAlmostEqual(surface["glass_reflectivity"], 0.653)
        plain = GlbModel._material_surfaces(
            {"materials": [{"pbrMetallicRoughness": {}}]}, {})[0]
        self.assertAlmostEqual(plain["glass_reflectivity"], 0.1)

    def test_night_glow_map_sets_surface_flag_and_channel(self):
        from mesh_viewer import GlbModel
        document = {"materials": [{"extras": {"annoRda": {"nightGlowChannel": 1}}}]}
        surface = GlbModel._material_surfaces(
            document, {"night_glow": {0: object()}})[0]
        self.assertEqual(surface.get("has_night_glow"), 1)
        self.assertEqual(surface.get("night_glow_channel"), 1)
        without = GlbModel._material_surfaces(document, {})[0]
        self.assertNotIn("has_night_glow", without)

    def test_sky_117_json_holds_a_prefiltered_specular_cube(self):
        import json
        with open(os.path.join(ROOT, "app", "sky_117.json"), encoding="utf-8") as handle:
            data = json.load(handle)
        for ambient, light in data["ambients"].items():
            cube = light["spec_cube"]
            self.assertTrue(light["path"].endswith(f"/{ambient}.xml"))
            self.assertEqual(cube["size"], 32)
            self.assertEqual(len(cube["levels"]), 6)
            self.assertEqual(len(cube["levels"][0]), 6)
            self.assertEqual(len(cube["levels"][0][0]), 32)
            self.assertEqual(len(cube["levels"][0][0][0]), 32)
            self.assertEqual(len(cube["levels"][-1][0]), 1)
            self.assertEqual(len(cube["levels"][-1][0][0][0]), 3)
            pixel = cube["levels"][0][2][16][16]  # +Y face (sky)
            self.assertGreater(sum(pixel), 0.0)

    def test_glass_shader_ports_ps_glass(self):
        source = gl_viewer._FRAGMENT_SHADER
        for text in (
                "uniform float u_glass_reflectivity; // model_glass.fx cGlassReflectivity (F0)",
                "glass_opacity_value = u_factor.a > 0.0 ? clamp(tex.a, 0.0, 1.0) : 0.0;",
                "albedo = clamp(albedo, 0.0, 1.0) * glass_opacity_value;",
                "gloss = glass_gloss_material * (1.0 - glass_opacity_value);",
                "reflections = spec_cube * glass_env_factor;",
                "float fresnel_alpha = fresnel_s * glass_gloss_material;",
                "alpha = clamp(mix(fresnel_alpha, 1.0, glass_opacity_value), 0.0, 1.0);",
                "f0 = vec3(0.04);",
                "texture_ao = 1.0;"):
            self.assertIn(text, source)
        self.assertIn("u_glass_reflectivity", gl_viewer._MAIN_UNIFORMS)


class EngineLightShaderTests(unittest.TestCase):
    def test_point_light_formulas_are_in_the_shader(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertNotIn("u_anno_boost", source)
        for text in (
                "float engine_d_ggx(float ndh, float roughness)",
                "float engine_vis_schlick(float ndl, float ndv, float roughness)",
                "vec3 engine_fresnel_schlick_spherical(float cos_t, vec3 f0)",
                "float intensity = 2.0 / (r2 + d2 + dist * sqrt(d2 + r2));",
                "float to_zero = clamp(1.0 - (dist / range) * (dist / range), 0.0, 1.0);",
                "float intensity = (range - dist) / max(range, 1e-6);",
                "return pow(abs(intensity), falloff);",
                "float spot_factor = clamp((dot(ld, aim.xyz) - aim.w) * cone, 0.0, 1.0);",
                "intensity *= spot_factor * spot_factor;",
                "vec3 specular = (f * radiance) * ((M_PI / 4.0) * d * vis * ndot_l_spec) * g_spec_scale;",
                "vec3 engine_analytical_lighting(vec3 n, vec3 l, vec3 v, vec3 radiance,",
                "diffuse = radiance * diffuse_color * clamp(dot(n, l), 0.0, 1.0) * ao;",
                "diffuse = M_PI * diffuse_color * radiance * ndot_l_spec * ao;",
                "acc += engine_analytical_lighting(n, ld, v_world, light_color,",
                "vec3 view_world = normalize(transpose(mat3(u_view)) * v);"):
            self.assertIn(text, source)
        # Both lit branches (the game's light, a studio world) evaluate the
        # CFG lights with the unoccluded
        # diffuse/specular colours (GetPointLighting passes AO 1.0).
        self.assertEqual(source.count(
            "eval_anno_point_lights(\n            v_world, wn, view_world, base_diffuse, f0, roughness);"), 2)
        self.assertNotIn("float sun_scale = u_game_light == 2 ? M_PI : 1.0;", source)
        self.assertIn("vec3 sun_lit = engine_analytical_lighting(\n            wn, sun, view_world, u_sun_col * shadow * clouds.y,", source)
        self.assertIn("irradiance = vec3(0.30, 0.37, 0.40) * u_lgt_ambient * ao;", source)

    def test_light_uniforms_are_declared_and_uploaded(self):
        for name in ("u_lamp_loose", "u_lamp_low", "u_lamp_cells", "u_anno_mode"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)
        self.assertNotIn("u_anno_boost", gl_viewer._MAIN_UNIFORMS)
        import inspect
        render = inspect.getsource(gl_viewer.GLMeshRenderer.render)
        self.assertIn('gl.glUniform1i(self.loc["u_anno_mode"], anno_mode)', render)
        self.assertIn("self._draw_lamps(viewer, model_lights, lit, light_game, light_seconds)", render)


if __name__ == "__main__":
    unittest.main()
