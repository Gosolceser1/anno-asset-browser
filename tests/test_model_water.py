"""Water materials (ShaderID 7) follow the game's model_water.fx.

The viewer used one fixed blue, a hard-coded reflectivity of 0.6 and made-up
sine ripples for every liquid; the lake (cdlc03 lake.cfg) sets its own colour,
reflectivity 0.299, flow map, foam and depth.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import material_params  # noqa: E402
import struct  # noqa: E402
from glb_materials import water_settings  # noqa: E402
from water_waves import engine_water_file, read_wave_volume  # noqa: E402

FOAM = engine_water_file("1800", "foam")
NOISE = engine_water_file("1800", "noise")
from mesh_viewer import GlbModel  # noqa: E402

# Shipped data/graphics/buildings/ornamental/cdlc03/lake/lake.cfg, material "water".
LAKE_WATER = """<ShaderID>7</ShaderID>
<cFlowNormalIntensity>1.250000</cFlowNormalIntensity><cWaterTexScale>2.650000</cWaterTexScale>
<cWaterDistortion>0.711000</cWaterDistortion><cWaterDepthFade>0.035000</cWaterDepthFade>
<cWaterDepth>0.681000</cWaterDepth><cBaseReflectivity>0.299000</cBaseReflectivity>
<cWaterFoam>0.528000</cWaterFoam><VERTEX_COLOR_FOAM>0</VERTEX_COLOR_FOAM>
<FLOW_MAP_ENABLED>1</FLOW_MAP_ENABLED>
<cWaterFlowTex>data/graphics/effects/animated/still_water_flowmap.psd</cWaterFlowTex>
<cFlowSpeed>0.306000</cFlowSpeed><USE_SMALL_WAVE_TEXTURE>1</USE_SMALL_WAVE_TEXTURE>
<cSmallWaveTexScale>2.500000</cSmallWaveTexScale><DIFFUSE_ENABLED>0</DIFFUSE_ENABLED>
<cGlossinessFactor>1.000000</cGlossinessFactor>"""


class WaterRecordTests(unittest.TestCase):
    def test_lake_settings_are_read(self):
        record = cfg_text.water_record(LAKE_WATER)
        self.assertEqual(record["cBaseReflectivity"], 0.299)
        self.assertEqual(record["cWaterDepth"], 0.681)
        self.assertEqual(record["cWaterTexScale"], 2.65)
        self.assertEqual(record["cFlowSpeed"], 0.306)
        self.assertEqual(record["cWaterFoam"], 0.528)
        self.assertTrue(record["FLOW_MAP_ENABLED"])
        self.assertEqual(record["flow"], "data/graphics/effects/animated/still_water_flowmap.psd")

    def test_missing_values_take_the_shader_defaults(self):
        record = cfg_text.water_record(
            "<ShaderID>7</ShaderID>", schema=shipped_fixtures.SCHEMA_1800_WATER)
        self.assertEqual(record["cBaseReflectivity"], 0.6)
        self.assertEqual(record["cWaterDepth"], 0.6)
        self.assertEqual(record["cFlowSpeed"], 0.25)
        self.assertEqual(record["flow"], "")

    def test_flow_map_needs_its_flag(self):
        record = cfg_text.water_record(LAKE_WATER.replace(
            "<FLOW_MAP_ENABLED>1<", "<FLOW_MAP_ENABLED>0<"))
        self.assertEqual(record["flow"], "")

    def test_other_shaders_have_no_water(self):
        self.assertIsNone(cfg_text.water_record("<ShaderID>8</ShaderID>"))


class WaterSheetTests(unittest.TestCase):
    """What the diffuse map does differs per game (each game's model_water.fx)."""
    SCHEMA_117 = material_params.parse_fxm("""
material ModelWater { section Common {
    bool cAlphaBlendsOpaque { default = true }
    float cOpaqueAlpha { default = 0.0 }
} }
material Flipbook { section Common {
    int cNumSubImagesX { default = 1 }
    int cNumSubImagesY { default = 1 }
    int cNumFrames { default = 1 }
    float cFrameDuration { default = 0.1 }
    float2 cFlipbookTiling { default = float2( 1.0, 1.0) }
} }
""")
    JET = ("<ShaderID>7</ShaderID><DIFFUSE_ENABLED>1</DIFFUSE_ENABLED>"
           "<cAlphaBlendsOpaque>0</cAlphaBlendsOpaque><cOpaqueAlpha>0.25</cOpaqueAlpha>"
           "<FLIPBOOK_ENABLED>1</FLIPBOOK_ENABLED><cNumSubImagesX>10</cNumSubImagesX>"
           "<cNumSubImagesY>8</cNumSubImagesY><cNumFrames>80</cNumFrames>"
           "<FLOW_MAP_ENABLED>1</FLOW_MAP_ENABLED><cWaterFlowTex>flow.psd</cWaterFlowTex>")

    def test_a_117_jet_plays_its_frames_and_has_no_flow(self):
        record = cfg_text.water_record(self.JET, schema=self.SCHEMA_117)
        self.assertFalse(record["cAlphaBlendsOpaque"])
        self.assertEqual(record["cOpaqueAlpha"], 0.25)
        self.assertEqual(record["flipbook"], [10.0, 8.0, 80.0, 0.1, 1.0, 1.0])
        self.assertEqual(record["flow"], "")

    def test_117_defaults_blend_the_solid_parts(self):
        record = cfg_text.water_record("<ShaderID>7</ShaderID>", schema=self.SCHEMA_117)
        self.assertTrue(record["cAlphaBlendsOpaque"])
        self.assertNotIn("flipbook", record)

    def test_1800_has_neither_flipbook_nor_water_alpha(self):
        record = cfg_text.water_record(self.JET, schema=shipped_fixtures.SCHEMA_1800_WATER)
        for name in ("flipbook", "cAlphaBlendsOpaque", "cOpaqueAlpha"):
            self.assertNotIn(name, record)
        self.assertEqual(record["flow"], "flow.psd")
        surface = GlbModel._water_surface(record, {}, 0)
        self.assertEqual((surface["alpha_is_water"], surface["opaque_alpha"]), (0, 0.0))


class WaterSettingsTests(unittest.TestCase):
    def _bind(self, available):
        added = []

        def loader(raw, _cfg):
            return b"png:" + raw.encode() if raw in available else b""

        def add_texture(png):
            added.append(png)
            return len(added) - 1

        record = cfg_text.water_record(LAKE_WATER)
        return water_settings(record, loader, "lake.cfg", add_texture, {}), added

    def test_flow_foam_and_noise_maps_are_bound(self):
        settings, added = self._bind({
            "data/graphics/effects/animated/still_water_flowmap.psd", FOAM, NOISE})
        self.assertEqual(added[settings["flowTexture"]],
                         b"png:data/graphics/effects/animated/still_water_flowmap.psd")
        self.assertEqual(added[settings["foamTexture"]], b"png:" + FOAM.encode())
        self.assertEqual(added[settings["noiseTexture"]], b"png:" + NOISE.encode())
        self.assertEqual(settings["cBaseReflectivity"], 0.299)

    def test_a_missing_texture_is_left_out(self):
        settings, _added = self._bind(set())
        self.assertNotIn("flowTexture", settings)
        self.assertNotIn("foamTexture", settings)


class WaterSurfaceTests(unittest.TestCase):
    def test_viewer_uniforms_come_from_the_material(self):
        record = cfg_text.water_record(LAKE_WATER)
        maps = {"water_flow": {0: object()}, "water_foam": {}}
        surface = GlbModel._water_surface(record, maps, 0)
        self.assertEqual(surface["flow"], 1)
        self.assertEqual(surface["foam_map"], 0)
        self.assertEqual(surface["reflectivity"], 0.299)
        self.assertEqual(surface["depth"], 0.681)
        self.assertEqual(surface["tex_scale"], 2.65)
        self.assertEqual(surface["small_waves"], 1)
        self.assertEqual(surface["small_scale"], 2.5)


class EngineWaterFileTests(unittest.TestCase):
    def test_each_game_has_its_own_paths(self):
        self.assertEqual(engine_water_file("117", "foam"),
                         "data/base/graphics/engine/water/foam01_0.dds")
        self.assertEqual(engine_water_file("1800", "waves"),
                         "data/graphics/effects/water/waves_small_y.dds")
        self.assertEqual(engine_water_file("other", "foam"), "")

    @staticmethod
    def _dds(width, height, depth, dxgi, payload):
        header = bytearray(148)
        header[:4] = b"DDS "
        struct.pack_into("<2I", header, 12, height, width)
        struct.pack_into("<I", header, 24, depth)
        header[84:88] = b"DX10"
        struct.pack_into("<I", header, 128, dxgi)
        return bytes(header) + payload

    def test_bc6h_volume_is_read(self):
        # 8x8 = 2x2 blocks of 16 bytes per slice, 3 slices.
        volume = read_wave_volume(self._dds(8, 8, 3, 96, bytes(range(192))))
        self.assertEqual((volume.width, volume.height, volume.depth), (8, 8, 3))
        self.assertTrue(volume.signed)
        self.assertEqual(len(volume.data), 192)

    def test_short_or_other_formats_are_refused(self):
        with self.assertRaises(ValueError):
            read_wave_volume(self._dds(8, 8, 3, 96, bytes(100)))
        with self.assertRaises(ValueError):
            read_wave_volume(self._dds(8, 8, 3, 71, bytes(192)))


class WaterShaderTests(unittest.TestCase):
    def test_reflectivity_is_the_material_uniform_not_a_constant(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("mix(u_water_reflectivity, 1.0", source)
        self.assertNotIn("alpha = mix(0.97, 0.6, facing)", source)

    def test_water_uniforms_are_registered(self):
        for name in ("u_water_flow_map", "u_water_foam_tex", "u_water_depth",
                     "u_inv_view_proj", "u_water_reflectivity"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)

    def test_water_roles_load_as_material_maps(self):
        for role in gl_viewer.WATER_ROLES:
            self.assertIn(role, gl_viewer.MATERIAL_MAP_ROLES)


if __name__ == "__main__":
    unittest.main()
