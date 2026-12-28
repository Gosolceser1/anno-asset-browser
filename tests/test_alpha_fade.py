"""117 decal edge fade (ALPHA_TEXTURE_ENABLED) and ShaderID 6 as model_decal.fx,
following the game's functions_pbr.fxh and model_decal.fx."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import package_glb  # noqa: E402
import glb_io  # noqa: E402
from glb_materials import alpha_fade_textures, anno_shader, patch_glb_materials  # noqa: E402
from mesh_viewer import GlbModel  # noqa: E402

MOSAIC = """<HEIGHT_MAP_ENABLED>1</HEIGHT_MAP_ENABLED>
<cHeightMap>maps/mosaic_height.psd</cHeightMap>
<cHeightmapLowestPoint>0.15</cHeightmapLowestPoint><cHeightmapHighestPoint>0.9</cHeightmapHighestPoint>
<ALPHA_TEXTURE_ENABLED>1</ALPHA_TEXTURE_ENABLED>
<cAlphaTex>library/systems/polygon_base/maps/polygon_alpha_gradient.psd</cAlphaTex>
<HEIGHTMAP_BASED_ALPHA_BLENDING>1</HEIGHTMAP_BASED_ALPHA_BLENDING>"""


class AlphaFadeRecordTests(unittest.TestCase):
    def test_height_based_fade_keeps_the_height_map_and_its_range(self):
        self.assertEqual(cfg_text.alpha_fade_record(MOSAIC), {
            "alpha": "library/systems/polygon_base/maps/polygon_alpha_gradient.psd",
            "height": "maps/mosaic_height.psd", "low": 0.15, "high": 0.9})

    def test_without_height_blending_the_fade_is_plain(self):
        record = cfg_text.alpha_fade_record(MOSAIC.replace(
            "<HEIGHTMAP_BASED_ALPHA_BLENDING>1<", "<HEIGHTMAP_BASED_ALPHA_BLENDING>0<"))
        self.assertIsNone(record["height"])

    def test_height_blending_needs_the_height_map_enabled(self):
        record = cfg_text.alpha_fade_record(MOSAIC.replace(
            "<HEIGHT_MAP_ENABLED>1<", "<HEIGHT_MAP_ENABLED>0<"))
        self.assertIsNone(record["height"])

    def test_engine_defaults_for_a_missing_range(self):
        record = cfg_text.alpha_fade_record(
            "<ALPHA_TEXTURE_ENABLED>1</ALPHA_TEXTURE_ENABLED><cAlphaTex>a.psd</cAlphaTex>",
            schema=shipped_fixtures.SCHEMA_117)
        self.assertEqual((record["low"], record["high"]), (0.4, 1.0))

    def test_disabled_flag_has_no_fade(self):
        self.assertIsNone(cfg_text.alpha_fade_record(MOSAIC.replace(
            "<ALPHA_TEXTURE_ENABLED>1<", "<ALPHA_TEXTURE_ENABLED>0<")))


class AlphaFadeTextureTests(unittest.TestCase):
    def _bind(self, available):
        added = []

        def loader(raw, _cfg):
            return b"png:" + raw.encode() if raw in available else b""

        def add_texture(png):
            added.append(png)
            return len(added) - 1

        return alpha_fade_textures(cfg_text.alpha_fade_record(MOSAIC), loader,
                                   "data/x.cfg", add_texture, {})

    def test_both_textures_bound(self):
        self.assertEqual(self._bind({
            "library/systems/polygon_base/maps/polygon_alpha_gradient.psd",
            "maps/mosaic_height.psd"}),
            {"alphaTexture": 0, "heightTexture": 1, "low": 0.15, "high": 0.9})

    def test_missing_height_map_falls_back_to_the_plain_fade(self):
        result = self._bind({"library/systems/polygon_base/maps/polygon_alpha_gradient.psd"})
        self.assertNotIn("heightTexture", result)

    def test_missing_alpha_texture_binds_nothing(self):
        self.assertIsNone(self._bind({"maps/mosaic_height.psd"}))


class AlphaFadeViewerTests(unittest.TestCase):
    @staticmethod
    def _surface(fade, maps):
        document = {"materials": [{"pbrMetallicRoughness": {},
                                   "extras": {"annoRda": {"alphaFade": fade}}}]}
        return GlbModel._material_surfaces(document, maps)[0]

    def test_height_fade_when_both_maps_loaded(self):
        surface = self._surface({"alphaTexture": 0, "heightTexture": 1, "low": 0.15, "high": 0.9},
                                {"alpha_fade": {0: object()}, "height_fade": {0: object()}})
        self.assertEqual((surface["has_alpha_fade"], surface["fade_range"]), (2, (0.15, 0.9)))

    def test_smoothstep_fade_without_the_height_map(self):
        surface = self._surface({"alphaTexture": 0, "low": 0.4, "high": 1.0},
                                {"alpha_fade": {0: object()}})
        self.assertEqual(surface["has_alpha_fade"], 1)

    def test_no_fade_without_the_alpha_image(self):
        self.assertNotIn("has_alpha_fade", self._surface({"alphaTexture": 0}, {}))

    def test_package_merge_rebases_fade_textures(self):
        material = {"extras": {"annoRda": {"alphaFade": {"alphaTexture": 0, "heightTexture": 1}}}}
        fade = package_glb._rebase_material(material, 5)["extras"]["annoRda"]["alphaFade"]
        self.assertEqual((fade["alphaTexture"], fade["heightTexture"]), (5, 6))

    def test_shader_mirrors_functions_pbr(self):
        source = gl_viewer._FRAGMENT_SHADER
        self.assertIn("clamp(height / 0.06, 0.0, 1.0)", source)       # LinearStep(0, 0.06, h)
        self.assertIn("fade * fade * (3.0 - 2.0 * fade)", source)     # SmoothStep(fade)
        for name in ("u_has_alpha_fade", "u_alpha_fade", "u_height_fade", "u_fade_range"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)


class ParallaxTests(unittest.TestCase):
    HEIGHT = ("<HEIGHT_MAP_ENABLED>1</HEIGHT_MAP_ENABLED>"
              "<cHeightMap>maps/pavement_height.psd</cHeightMap>"
              "<cParallaxScale>0.75</cParallaxScale>"
              "<SELF_SHADOWING_ENABLED>1</SELF_SHADOWING_ENABLED>"
              "<PARALLAX_MAPPING_ENABLED>1</PARALLAX_MAPPING_ENABLED>")

    def test_parallax_record_reads_engine_fields(self):
        rec = cfg_text.parallax_record(self.HEIGHT)
        self.assertEqual((rec["height"], rec["scale"], rec["self_shadow"]),
                         ("maps/pavement_height.psd", 0.75, True))
        self.assertIsNone(cfg_text.parallax_record(
            self.HEIGHT.replace("PARALLAX_MAPPING_ENABLED>1", "PARALLAX_MAPPING_ENABLED>0")))
        self.assertIsNone(cfg_text.parallax_record(
            self.HEIGHT.replace("HEIGHT_MAP_ENABLED>1", "HEIGHT_MAP_ENABLED>0")))
        self.assertIsNone(cfg_text.parallax_record(
            self.HEIGHT.replace("cParallaxScale>0.75", "cParallaxScale>0.0")))

    def test_surface_has_parallax_only_with_the_height_map(self):
        document = {"materials": [{"extras": {"annoRda": {
            "parallax": {"height": "h.psd", "scale": 0.75, "self_shadow": True}}}}]}
        surface = GlbModel._material_surfaces(
            document, {"height_fade": {0: object()}})[0]
        self.assertEqual((surface["has_parallax"], surface["parallax_scale"],
                          surface["parallax_self_shadow"]), (1, 0.75, 1))
        self.assertNotIn("has_parallax", GlbModel._material_surfaces(document, {})[0])

    def test_parallax_texture_slots_rebase_on_package_merge(self):
        material = {"extras": {"annoRda": {"heightMapTexture": 2,
                                           "nightGlowTexture": 3}}}
        extra = package_glb._rebase_material(material, 5)["extras"]["annoRda"]
        self.assertEqual((extra["heightMapTexture"], extra["nightGlowTexture"]), (7, 8))

    def test_cfg_material_binds_the_height_map_for_parallax(self):
        import io
        from PIL import Image
        record = cfg_text.material_records(
            "<Materials><Config><ConfigType>MATERIAL</ConfigType><ShaderID>8</ShaderID>"
            "<Name>pave</Name>" + self.HEIGHT + "</Config></Materials>")[0]
        self.assertEqual(record["parallax"]["scale"], 0.75)
        self.assertIn("cHeightMap", [ref[0] for ref in record["texture_references"]])
        out = io.BytesIO()
        Image.new("L", (4, 4), 128).save(out, "PNG")
        png = out.getvalue()
        document = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
                    "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                                "material": 0}]}],
                    "materials": [{"pbrMetallicRoughness": {}}]}
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, document, b"")
            patch_glb_materials(path, [record], model_path="m.rdm", cfg_path="m.cfg",
                                texture_loader=lambda _path, _cfg: png)
            from glb_io import read_glb_file
            mat = read_glb_file(path).doc["materials"][0]
        extra = mat["extras"]["annoRda"]
        self.assertEqual(extra["parallax"]["scale"], 0.75)
        self.assertIsInstance(extra.get("heightMapTexture"), int)

    def test_shader_ports_parallax_occlusion_mapping(self):
        source = gl_viewer._FRAGMENT_SHADER
        for text in ("u_has_parallax == 1", "vec3 viewTS = -to_cam_ts;",
                     "maxOffset = (-viewTS.xy / viewTS.z) * (pscale * 0.01)",
                     "textureGrad(", "curOffset = mix(curOffset, lastOffset, ratio)",
                     "uv = v_uv + curOffset", "u_parallax_self_shadow == 1",
                     "ss = 1.0 - ss * 6.0;", "shadow = min(shadow, self_shadow);"):
            self.assertIn(text, source)
        for name in ("u_has_parallax", "u_parallax_scale", "u_parallax_self_shadow"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)


class MeasurementOutputTests(unittest.TestCase):
    """ANNO_VIEWER_DEBUG outputs unlit values so the viewer can be measured
    against references computed from the game data; off unless set."""

    def test_debug_outputs_are_named_and_declared(self):
        self.assertEqual(gl_viewer._DEBUG_OUTPUTS, {"splat-albedo": 1, "fade-alpha": 2})
        self.assertIn("u_debug_albedo", gl_viewer._MAIN_UNIFORMS)
        self.assertIn("if (u_debug_albedo == 1)", gl_viewer._FRAGMENT_SHADER)
        self.assertIn("if (u_debug_albedo == 2)", gl_viewer._FRAGMENT_SHADER)


class ShaderSixTests(unittest.TestCase):
    """117 ShaderID 6 materials all carry [ModelDecal] groups; 1800's 6 is unrelated."""

    def test_117_shader_six_is_a_decal(self):
        self.assertEqual(anno_shader("117", 6), ("decal", "model_decal.fx"))
        self.assertEqual(gl_viewer.shader_kind({"shader_name": "decal"}), 3)

    def test_117_shader_19_is_model_street_drawn_as_a_decal(self):
        self.assertEqual(anno_shader("117", 19), ("decal", "model_street.fx"))

    def test_1800_shader_six_is_model_decal_too(self):
        self.assertEqual(anno_shader("1800", 6), ("decal", "model_decal.fx"))

    @staticmethod
    def _written_material(game):
        cfg = ("<Materials><Config><ConfigType>MATERIAL</ConfigType><Name>m</Name>"
               "<ShaderID>6</ShaderID></Config></Materials>")
        records = cfg_text.material_records(cfg)
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, {"asset": {"version": "2.0"},
                                         "materials": [{"name": "m"}]}, b"")
            patch_glb_materials(path, records, cfg_path="data/x.cfg", game=game)
            return glb_io.read_glb_file(path).doc["materials"][0]

    def test_117_shader_six_blends(self):
        material = self._written_material("117")
        self.assertEqual((material["name"], material["alphaMode"]), ("anno_decal", "BLEND"))

    def test_1800_shader_six_blends_too(self):
        # 1800 model_decal.fx: FORCE_ALPHA_BLEND (dirt decals, ice cracks).
        material = self._written_material("1800")
        self.assertEqual((material["name"], material["alphaMode"]), ("anno_decal", "BLEND"))


if __name__ == "__main__":
    unittest.main()
