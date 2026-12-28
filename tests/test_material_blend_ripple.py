"""117/1800 material blending and wind ripples in the viewer.

Sources: 117 include/model_common.fxh:245-258/670-681/762-808,
include/functions_pbr.fxh:258-265/1218-1240 (GetMaterialBlendFactor,
BlendSplat), include/functions_environment.fxh:7-70 (ApplyWindRipplesVS/PS,
GetWindRippleCoords), include/functions.fxh:123 LinearStep and :2287
BlendSplat.  Both games' ShaderID 8 model_pbr.fx uses the same ripple shader;
117 adds the VERTEX_COLOR_WIND_RIPPLES_ENABLED weight in C4b alpha.
"""
import io
import os
import sys
import tempfile
import unittest
from unittest import mock
from types import SimpleNamespace

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

from PIL import Image  # noqa: E402

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import glb_io  # noqa: E402
import glb_materials  # noqa: E402
import mesh_viewer  # noqa: E402
import package_glb  # noqa: E402
import plant_wind_1800 as wind  # noqa: E402
import prp_fields  # noqa: E402


def make_cfg(name, shader, **fields):
    body = "".join(f"<{key}>{value}</{key}>" for key, value in fields.items())
    return ("<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            f"<Name>{name}</Name><ShaderID>{shader}</ShaderID>{body}"
            "</Config></Materials>")


BLEND_FIELDS = {
    "MATERIAL_BLEND_ENABLED": "1",
    "MATERIAL_BLEND_NORMAL_MAP_ENABLED": "1",
    "cMaterialBlendModifier": "0.25",
    "c2ndModelDiffTex": "maps/dirt_diff.psd",
    "c2ndModelNormalTex": "maps/dirt_norm.psd",
    "HEIGHT_MAP_ENABLED": "1",
    "cHeightMap": "maps/height.psd",
    "WIND_RIPPLES_ENABLED": "1",
    "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "1",
    "cWindRippleTiling": "0.5",
    "cWindRippleSpeed": "1.25",
    "cWindRippleNormalIntensity": "0.75",
    "cWindRippleMeshIntensity": "0.125",
    "cWindRippleTex": "maps/cloth_ripple.psd",
}
WIND_FIELDS = {
    "WIND_RIPPLES_ENABLED": "1",
    "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "0",
    "cWindRippleTiling": "0.2",
    "cWindRippleSpeed": "1.0",
    "cWindRippleNormalIntensity": "0.2",
    "cWindRippleMeshIntensity": "0.2",
    "cWindRippleTex": "maps/cloth_ripple.psd",
}


def png_bytes():
    stream = io.BytesIO()
    Image.new("RGBA", (4, 4), (128, 128, 128, 255)).save(stream, "PNG")
    return stream.getvalue()


class CfgRecordTests(unittest.TestCase):
    def test_material_blend_and_ripple_fields(self):
        record = cfg_text.material_records(
            make_cfg("blended", 8, **BLEND_FIELDS))[0]
        self.assertTrue(record["material_blend"])
        self.assertTrue(record["material_blend_normal"])
        self.assertEqual(record["material_blend_modifier"], 0.25)
        self.assertEqual(record["second_diffuse"], "maps/dirt_diff.psd")
        self.assertEqual(record["second_normal"], "maps/dirt_norm.psd")
        self.assertTrue(record["height_map_enabled"])
        self.assertEqual(record["height_map"], "maps/height.psd")
        self.assertTrue(record["wind_ripples_vertex_color"])
        self.assertEqual(record["wind_ripple"]["tiling"], 0.5)
        self.assertEqual(record["wind_ripple"]["texture"], "maps/cloth_ripple.psd")

    def test_default_modifier_comes_from_the_shipped_schema(self):
        record = cfg_text.material_records(
            make_cfg("blended", 8, MATERIAL_BLEND_ENABLED="1"),
            schema=shipped_fixtures.SCHEMA_117)[0]
        self.assertEqual(record["material_blend_modifier"], 0.0)

    def test_absent_blend_stays_off_and_asks_for_no_default(self):
        # 1800 declares no cMaterialBlendModifier: asking for it on every
        # material logged thousands of false NF-MATERIAL-DEFAULT warnings.
        with mock.patch.object(cfg_text, "_missing_default") as missing:
            record = cfg_text.material_records(
                make_cfg("plain", 8, **WIND_FIELDS))[0]
        self.assertNotIn("cMaterialBlendModifier",
                         [call.args[2] for call in missing.call_args_list])
        self.assertFalse(record["material_blend"])
        self.assertIsNone(record["material_blend_modifier"])
        self.assertEqual(record["second_diffuse"], "")
        self.assertFalse(record["height_map_enabled"])
        self.assertEqual(record["height_map"], "")

    def test_roles_name_drawn_c4b_uses(self):
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"MATERIAL_BLEND_ENABLED": "1"}, shader=8),
            "material blend weights")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"WIND_RIPPLES_ENABLED": "1",
                 "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "1"}, shader=8),
            "wind-ripple weights")
        self.assertEqual(prp_fields.vertex_data_role(
            "", {"MATERIAL_BLEND_ENABLED": "1",
                 "WIND_RIPPLES_ENABLED": "1",
                 "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "1"}, shader=8),
            "material blend weights + wind-ripple weights")


class GlbPatchTests(unittest.TestCase):
    @staticmethod
    def _patched(records, loader=None):
        document = {
            "asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
            "meshes": [{"primitives": [
                {"attributes": {"POSITION": 0, "_ANNO_C4B_0": 1},
                 "material": index} for index in range(len(records))]}],
            "materials": [{} for _ in records]}
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, document, b"")
            glb_materials.patch_glb_materials(
                path, records, model_path="m.rdm", cfg_path="m.cfg", game="117",
                texture_loader=loader)
            return glb_io.read_glb_file(path).doc

    def test_extras_bind_second_maps_height_and_ripple(self):
        record = cfg_text.material_records(
            make_cfg("blended", 8, **BLEND_FIELDS))[0]
        doc = self._patched([record], loader=lambda *_args: png_bytes())
        extra = doc["materials"][0]["extras"]["annoRda"]
        self.assertTrue(extra["materialBlend"])
        self.assertTrue(extra["materialBlendNormal"])
        self.assertEqual(extra["materialBlendModifier"], 0.25)
        self.assertTrue(extra["materialBlendHeight"])
        for key in ("secondDiffuseTexture", "secondNormalTexture",
                    "heightMapTexture", "windRippleTexture"):
            self.assertIsInstance(extra.get(key), int, key)
        self.assertEqual(extra["windRipple"]["tiling"], 0.5)
        self.assertIn("wind_ripple", extra["boundMaterialTextures"])
        self.assertEqual(extra["vertexDataRole"],
                         "material blend weights + wind-ripple weights")
        # wind_ripple is a custom texture, not the glTF MR slot.
        self.assertNotIn("metallicRoughnessTexture",
                         doc["materials"][0].get("pbrMetallicRoughness", {}))

    def test_default_height_placeholder_is_bound_for_blend_height(self):
        fields = dict(BLEND_FIELDS, cHeightMap="data/base/graphics/engine/default_height.png",
                      c2ndModelNormalTex="maps/dirt_norm.psd")
        record = cfg_text.material_records(make_cfg("blended", 8, **fields))[0]
        doc = self._patched([record], loader=lambda *_args: png_bytes())
        extra = doc["materials"][0]["extras"]["annoRda"]
        self.assertTrue(extra["materialBlendHeight"])
        self.assertIsInstance(extra.get("heightMapTexture"), int)
        # Without material blending the shipped default_height stays ignored.
        plain = cfg_text.material_records(make_cfg("plain", 8, **{
            "HEIGHT_MAP_ENABLED": "1",
            "cHeightMap": "data/base/graphics/engine/default_height.png",
            "PARALLAX_MAPPING_ENABLED": "0"}))[0]
        plain_doc = self._patched([plain], loader=lambda *_args: png_bytes())
        self.assertNotIn("heightMapTexture",
                         plain_doc["materials"][0]["extras"]["annoRda"])

    def test_wind_only_material_binds_ripple_texture(self):
        record = cfg_text.material_records(
            make_cfg("roof", 8, **WIND_FIELDS))[0]
        doc = self._patched([record], loader=lambda *_args: png_bytes())
        extra = doc["materials"][0]["extras"]["annoRda"]
        self.assertFalse(extra["materialBlend"])
        self.assertFalse(extra["windRipplesVertexColor"])
        self.assertIsInstance(extra.get("windRippleTexture"), int)
        self.assertEqual(extra["vertexDataRole"], "unused by material shader")

    def test_package_merge_rebases_new_extra_texture_slots(self):
        material = {"extras": {"annoRda": {
            "secondDiffuseTexture": 0, "secondNormalTexture": 1,
            "windRippleTexture": 2, "heightMapTexture": 3}}}
        extra = package_glb._rebase_material(material, 10)["extras"]["annoRda"]
        self.assertEqual((extra["secondDiffuseTexture"], extra["secondNormalTexture"],
                          extra["windRippleTexture"], extra["heightMapTexture"]),
                         (10, 11, 12, 13))
        self.assertEqual(material["extras"]["annoRda"]["secondDiffuseTexture"], 0)


class SurfaceTests(unittest.TestCase):
    @staticmethod
    def _surface(extra, maps):
        document = {"materials": [{"extras": {"annoRda": extra}}]}
        return mesh_viewer.GlbModel._material_surfaces(document, maps)[0]

    def test_material_blend_surface_fields(self):
        maps = {"second_diffuse": {0: object()}, "second_normal": {0: object()},
                "height_fade": {0: object()}}
        surface = self._surface({
            "materialBlend": True, "materialBlendModifier": -0.3,
            "materialBlendNormal": True, "materialBlendHeight": True}, maps)
        self.assertEqual(surface["material_blend"], 1)
        self.assertEqual(surface["material_blend_modifier"], -0.3)
        self.assertEqual((surface["material_blend_normal"],
                          surface["material_blend_height"]), (1, 1))
        # Missing second diffuse means there is no blend layer to draw.
        self.assertNotIn("material_blend", self._surface(
            {"materialBlend": True}, {"second_normal": {0: object()}}))
        # Normal blending only with a bound second normal.
        plain = self._surface({"materialBlend": True, "materialBlendNormal": True},
                              {"second_diffuse": {0: object()}})
        self.assertEqual((plain["material_blend"],
                          plain["material_blend_normal"],
                          plain["material_blend_height"]), (1, 0, 0))

    def test_wind_ripple_surface_fields(self):
        ripple = {"tiling": 0.5, "speed": 1.25, "normalIntensity": 0.75,
                  "meshIntensity": 0.125, "texture": "maps/cloth_ripple.psd"}
        surface = self._surface({
            "windRipple": ripple, "windRipplesVertexColor": True},
            {"wind_ripple": {0: object()}})
        self.assertEqual((surface["has_wind_ripple"], surface["ripple_tiling"],
                          surface["ripple_speed"], surface["ripple_normal_intensity"],
                          surface["ripple_mesh_intensity"],
                          surface["ripple_vertex_color"]),
                         (1, 0.5, 1.25, 0.75, 0.125, 1))
        self.assertNotIn("has_wind_ripple",
                         self._surface({"windRipple": ripple}, {}))


class Mode6LayoutTests(unittest.TestCase):
    def test_note_c4b_triangles_layout_and_vertex_data(self):
        model = SimpleNamespace(mirror_x=True, triangles=[((None,) * 3, None, 0)])
        matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0,
                  0.0, 0.0, 1.0, 0.0, -7.0, 0.0, -2.0, 1.0]
        wind.note_c4b_triangles(
            model, triangle_start=0, corners=[0, 1, 2],
            positions=[(1.0, 2.0, 3.0), (2.0, 4.0, 5.0), (3.0, 6.0, 7.0)],
            attributes=[(0.25, 0.0, 0.0, 0.5), (0.5, 0.0, 0.0, 0.75),
                        (1.0, 0.0, 0.0, 1.0)],
            matrix=matrix)
        floats = model.plant_wind[0]
        self.assertEqual(len(floats), 3 * wind.FLOATS_PER_CORNER)
        first = floats[:16]
        self.assertEqual(first[:4], (0.0, 0.0, 2.0, 0.25))  # posOS.y, leaf R
        self.assertEqual(first[4:8], (2.0, float(wind.MODE_C4B), -1.0, 0.0))
        self.assertEqual(first[8:12], (1.0, 1.0, 1.0, 0.0))
        self.assertEqual(first[12:16], (0.0, 0.0, 0.25, 0.5))  # leaf, C4b A
        self.assertEqual(floats[2 * 16 + 2], 6.0)            # raw object-space y
        data = wind.vertex_data(model, [{"material": 0, "count": 3}])
        self.assertEqual(len(data), 3 * wind.FLOATS_PER_CORNER)
        self.assertEqual(data[5], float(wind.MODE_C4B))

    def test_missing_c4b_defaults_leaf_one_alpha_zero(self):
        model = SimpleNamespace(mirror_x=False, triangles=[((None,) * 3, None, 0)])
        matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                  0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        wind.note_c4b_triangles(
            model, triangle_start=0, corners=[0, 1, 2],
            positions=[(0.0, 1.5, 0.0)] * 3, attributes=None, matrix=matrix)
        first = model.plant_wind[0][:16]
        self.assertEqual((first[4], first[6], first[14], first[15]),
                         (1.0, 1.0, 1.0, 0.0))


class ShaderSourceTests(unittest.TestCase):
    def test_material_blend_shader_matches_engine(self):
        source = gl_viewer._FRAGMENT_SHADER
        for text in (
                "material_blend_factor = clamp(v_color_alpha + u_material_blend_modifier,",
                "float height_sample = 1.0 - clamp(texture(u_height_fade, uv).r, 0.0, 1.0);",
                "4.0 * (height_sample - 1.0) + 5.0 * material_blend_factor,",
                "vec3 second_diffuse = pow(max(texture(u_second_diffuse, uv).rgb,",
                "raw_diffuse = mix(raw_diffuse, second_diffuse, material_blend_factor);",
                "ntex = mix(ntex, texture(u_second_normal, uv), material_blend_factor);",
                "float raw_glow = clamp(normal_sample.b, 0.0, 1.0);"):
            self.assertIn(text, source)
        for name in ("u_material_blend", "u_material_blend_normal",
                     "u_material_blend_modifier", "u_material_blend_height",
                     "u_second_diffuse", "u_second_normal"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)

    def test_wind_ripple_shader_matches_engine(self):
        fragment = gl_viewer._FRAGMENT_SHADER
        for text in (
                "float ripple_strength = u_wind.z",
                "vec2 ripple_acc = u_wind_way;",
                "vec2 ripple_coord0 = ripple_pos.xz * u_ripple_tiling",
                "u_ripple_speed * -ripple_acc * 0.05;",
                "u_ripple_speed * -ripple_acc * -0.015;",
                "vec3 ripple_normal = (2.0 * ripple_sample0.rgb - 1.0)",
                "wn.xy += vec2(ripple_normal.x * v_wind_mirror, ripple_normal.y)",
                "u_ripple_normal_intensity",
                "clamp(ripple_strength, 0.0, 1.0);",
                "in float v_wind_mirror;"):
            self.assertIn(text, fragment)
        vertex = gl_viewer._VERTEX_SHADER
        for text in (
                "vec3 wind_ripple_move(vec3 p, float pos_os_y, float vertex_alpha) {",
                "vec2 ripple0 = p.xz * u_ripple_tiling + u_ripple_speed * -u_wind_way * 0.05;",
                "vec4 s0 = textureLod(u_wind_ripple, ripple0 * 0.5, 2.0);",
                "float offset = (s0.g * 2.0 - 1.0) * (s1.g * 2.0 - 1.0);",
                "offset *= clamp(pos_os_y / 0.3, 0.0, 1.0);",
                "p += wind_dir_ws * offset * u_ripple_mesh_intensity * min(strength, 1.5);",
                "if (mode == 6) {",
                "out float v_wind_mirror;"):
            self.assertIn(text, vertex)
        for name in ("u_ripple_on", "u_wind_ripple", "u_ripple_tiling",
                     "u_ripple_speed", "u_ripple_mesh_intensity",
                     "u_ripple_normal_intensity", "u_ripple_vertex_color"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)
        for role in ("second_diffuse", "second_normal", "wind_ripple"):
            self.assertIn(role, gl_viewer.MATERIAL_MAP_ROLES)


if __name__ == "__main__":
    unittest.main()
