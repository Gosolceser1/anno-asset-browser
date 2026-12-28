"""Anno 117 C4b vertex data roles and the shader effects that read it.

Evidence: 117 include/model_base.fxh:29-38/129-143, model_common.fxh:113-
117/576/658-660, functions_vegetation.fxh:28-48,
functions_pbr.fxh:215-226, model_tree.fx:23.  GUID 2878 Production Forest
Roman Wood (forest_wood.cfg) uses tree_strawberry_01_b.cfg and two
library/props/tools cfgs for its C4b materials.
"""
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shipped_fixtures  # noqa: E402

import cfg_text  # noqa: E402
import gl_viewer  # noqa: E402
import glb_io  # noqa: E402
import glb_materials  # noqa: E402
import mesh_viewer  # noqa: E402
from anno_asset_browser import AssetBrowser  # noqa: E402


def material_cfg(name, shader, **fields):
    body = "".join(f"<{key}>{value}</{key}>" for key, value in fields.items())
    return ("<Materials><Config><ConfigType>MATERIAL</ConfigType>"
            f"<Name>{name}</Name><ShaderID>{shader}</ShaderID>{body}"
            "</Config></Materials>")


TREE_FLAGS = {
    "VERTEX_COLORED_TERRAIN_ADAPTION": "0",
    "VERTEX_COLORED_LOCAL_PIVOTS": "0",
    "ENABLE_CAM_DEPEND_ALPHA": "1",
    "PLANT_VERTEX_AO_ENABLED": "0",
}
TOOL_FLAGS = {
    "VERTEX_COLORED_TERRAIN_ADAPTION": "0",
    "VERTEX_COLORED_LOCAL_PIVOTS": "0",
    "VERTEX_COLOR_WIND_RIPPLES_ENABLED": "0",
    "MATERIAL_BLEND_ENABLED": "0",
}


class C4bRecordTests(unittest.TestCase):
    def test_117_vertex_colour_flags_and_plant_ao_reach_the_record(self):
        text = material_cfg(
            "tree_tint__soap_factorymaterial57_1dbdbb0_0", 23, **TREE_FLAGS,
            cPlantAOIntensity="0.8", cPlantAoOnAlbedo="0.5")
        record = cfg_text.material_records(text)[0]
        self.assertEqual(record["shader"], 23)
        self.assertTrue(record["cam_dep_alpha"])
        self.assertFalse(record["plant_vertex_ao"])
        self.assertFalse(record["local_pivots"])
        self.assertEqual(record["terrain_adaption"], "0")
        self.assertEqual(record["model_plant"]["ENABLE_CAM_DEPEND_ALPHA"], "1")
        self.assertEqual(record["model_plant"]["cPlantAOIntensity"], "0.8")
        self.assertEqual(record["model_plant"]["cPlantAoOnAlbedo"], "0.5")

    def test_tool_record_has_no_vertex_colour_use(self):
        record = cfg_text.material_records(
            material_cfg("pbr_prlx_brush_01_7b1f5c81_0", 8, **TOOL_FLAGS))[0]
        self.assertFalse(record["material_blend"])
        self.assertFalse(record["wind_ripples_vertex_color"])
        self.assertEqual(record["terrain_adaption"], "0")


class C4bMaterialExtraTests(unittest.TestCase):
    @staticmethod
    def _patched(records):
        document = {
            "asset": {"version": "2.0"}, "buffers": [{"byteLength": 0}],
            "meshes": [{"primitives": [
                {"attributes": {"POSITION": 0, "_ANNO_C4B_0": 1}, "material": index}
                for index in range(len(records))]}],
            "materials": [{"pbrMetallicRoughness": {}} for _ in records]}
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "m.glb")
            glb_io.write_glb_file(path, document, b"")
            glb_materials.patch_glb_materials(
                path, records, model_path="m.rdm", cfg_path="m.cfg", game="117")
            return glb_io.read_glb_file(path).doc

    def test_guid_2878_forest_wood_materials_roles_and_cam_dep_alpha(self):
        records = []
        for text in (
                material_cfg("tree_tint__soap_factorymaterial57_1dbdbb0_0", 23, **TREE_FLAGS),
                material_cfg("pbr_prlx_brush_01_7b1f5c81_0", 8, **TOOL_FLAGS),
                material_cfg("pbr_prlx_frame_saw_roman_prop_1cce9dcf_0", 8, **TOOL_FLAGS)):
            records += cfg_text.material_records(text, schema=shipped_fixtures.SCHEMA_117)
        doc = self._patched(records)
        extras = [mat["extras"]["annoRda"] for mat in doc["materials"]]
        self.assertEqual([extra["vertexDataRole"] for extra in extras], [
            "tree leaf mask", "unused by material shader", "unused by material shader"])
        tree = extras[0]
        self.assertTrue(tree["camDependentAlpha"])
        self.assertFalse(tree["plantVertexAO"])
        self.assertTrue(tree["plantWind"]["camDepAlpha"])
        surface = mesh_viewer.GlbModel._material_surfaces(doc, {})[0]
        self.assertEqual((surface["cam_dep_alpha"], surface["plant_vertex_ao"]), (1, 0))
        infos = [{"preserved_vertex_color_attributes": ("_ANNO_C4B_0",),
                  "vertex_data_role": extra["vertexDataRole"]} for extra in extras]
        caveats = AssetBrowser._material_caveats(infos, ["_ANNO_C4B_0"], [])
        self.assertEqual([label for label, _text in caveats], ["note"])
        self.assertIn("tree leaf mask", caveats[0][1])
        self.assertIn("unused by material shader", caveats[0][1])

    def test_plant_vertex_ao_extra_and_surface(self):
        record = cfg_text.material_records(material_cfg(
            "bush", 22, **{**TREE_FLAGS, "ENABLE_CAM_DEPEND_ALPHA": "0",
                           "PLANT_VERTEX_AO_ENABLED": "1"},
            cPlantAOIntensity="0.8", cPlantAoOnAlbedo="0.5"),
            schema=shipped_fixtures.SCHEMA_117)[0]
        doc = self._patched([record])
        extra = doc["materials"][0]["extras"]["annoRda"]
        self.assertEqual(extra["vertexDataRole"], "plant leaf mask + per-vertex AO")
        self.assertTrue(extra["plantVertexAO"])
        self.assertEqual(extra["plantWind"]["plantAOIntensity"], 0.8)
        self.assertEqual(extra["plantWind"]["plantAOOnAlbedo"], 0.5)
        surface = mesh_viewer.GlbModel._material_surfaces(doc, {})[0]
        self.assertEqual((surface["plant_vertex_ao"],
                          surface["plant_ao_intensity"],
                          surface["plant_ao_on_albedo"]), (1, 0.8, 0.5))

    def test_surface_flags_survive_missing_plant_wind_record(self):
        doc = {"materials": [{"extras": {"annoRda": {
            "camDependentAlpha": True, "plantVertexAO": True}}}]}
        surface = mesh_viewer.GlbModel._material_surfaces(doc, {})[0]
        self.assertEqual((surface["cam_dep_alpha"], surface["plant_vertex_ao"]), (1, 1))


class C4bShaderTests(unittest.TestCase):
    def test_cam_dep_alpha_and_plant_vertex_ao_are_in_the_fragment_shader(self):
        source = gl_viewer._FRAGMENT_SHADER
        for text in (
                "u_cam_dep_alpha == 1 && v_color_leaf > 0.0",
                "cross(dFdx(v_pos), dFdy(v_pos))",
                "clamp((ndotv - 0.30) / (0.10 - 0.30), 0.0, 1.0)",
                "* v_color_leaf;", "c.a = max(0.0, c.a - cam_dep);",
                "u_plant_vertex_ao == 1",
                "clamp(1.0 - (1.0 - v_color_alpha) * u_plant_ao_intensity,",
                "texture_ao *= vertex_ao;",
                "albedo *= mix(1.0, vertex_ao, u_plant_ao_on_albedo);"):
            self.assertIn(text, source)
        for name in ("u_cam_dep_alpha", "u_plant_vertex_ao", "u_plant_ao_intensity",
                     "u_plant_ao_on_albedo", "u_proj"):
            self.assertIn(name, gl_viewer._MAIN_UNIFORMS)
        self.assertIn("in float v_color_leaf;", source)
        self.assertIn("in float v_color_alpha;", source)

    def test_vertex_shader_exposes_c4b_leaf_and_alpha(self):
        self.assertIn("out float v_color_leaf;", gl_viewer._VERTEX_SHADER)
        self.assertIn("out float v_color_alpha;", gl_viewer._VERTEX_SHADER)
        self.assertIn("v_color_leaf = c4b_mode ? a_wind3.z : a_wind0.w;",
                      gl_viewer._VERTEX_SHADER)
        self.assertIn("v_color_alpha = c4b_mode ? a_wind3.w : 1.0;",
                      gl_viewer._VERTEX_SHADER)


if __name__ == "__main__":
    unittest.main()
