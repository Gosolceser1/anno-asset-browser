import json
import os
import struct
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser
import package_glb


DECAL = """<Config><ConfigType>DECAL</ConfigType>
<Transformer><Config><ConfigType>ORIENTATION_TRANSFORM</ConfigType>
<Position.x>0</Position.x><Position.y>0</Position.y><Position.z>0</Position.z>
<Rotation.x>0</Rotation.x><Rotation.y>-0.707107</Rotation.y>
<Rotation.z>0</Rotation.z><Rotation.w>0.707107</Rotation.w>
<Scale>1</Scale></Config></Transformer>
<Materials><Config><ConfigType>MATERIAL</ConfigType>
<ShaderID>1</ShaderID>
<cModelDiffTex>data/graphics/example/ground_diff.psd</cModelDiffTex>
<cDiffuseColor.r>0.8</cDiffuseColor.r>
<cDiffuseColor.g>0.7</cDiffuseColor.g>
<cDiffuseColor.b>0.6</cDiffuseColor.b>
</Config></Materials>
<Type>Terrain</Type>
<Extents.x>1.6</Extents.x><Extents.y>0.25</Extents.y><Extents.z>1.6</Extents.z>
</Config>"""


class DecalPackageTests(unittest.TestCase):
    def test_decal_spec_and_matrix_use_plane_extents(self):
        spec = package_glb.decal_spec(
            "data/example/building.cfg", DECAL)
        matrix = package_glb.decal_matrix(DECAL)
        self.assertEqual(spec["type"], "Terrain")
        self.assertTrue(spec["diffuse"].endswith("ground_diff.psd"))
        self.assertEqual(spec["color"], (0.8, 0.7, 0.6))
        self.assertAlmostEqual(matrix[0], 0.0, places=6)
        self.assertAlmostEqual(matrix[2], 1.6, places=6)
        self.assertAlmostEqual(matrix[5], 0.25, places=6)
        self.assertAlmostEqual(matrix[8], -1.6, places=6)

    def test_aspect_is_width_over_depth(self):
        self.assertEqual(package_glb.decal_aspect(DECAL), 1.0)
        wide = DECAL.replace("<Extents.x>1.6<", "<Extents.x>8<")
        self.assertEqual(package_glb.decal_spec("data/example/building.cfg", wide)["aspect"], 5.0)
        for size in ("0", "wide"):
            broken = DECAL.replace("<Extents.x>1.6<", "<Extents.x>1<").replace(
                "<Extents.z>1.6<", f"<Extents.z>{size}<")
            self.assertEqual(package_glb.decal_aspect(broken), 1.0)

    def test_decal_glb_is_a_textured_plane(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.texconv = ""
        spec = package_glb.decal_spec(
            "data/example/building.cfg", DECAL)
        spec["diffuse"] = ""
        with tempfile.TemporaryDirectory() as folder:
            path = browser._write_decal_glb(spec, folder, 0)
            with open(path, "rb") as fh:
                raw = fh.read()
        self.assertEqual(raw[:4], b"glTF")
        offset = 12
        doc = None
        while offset + 8 <= len(raw):
            length, kind = struct.unpack_from("<II", raw, offset)
            offset += 8
            chunk = raw[offset:offset + length]
            offset += length
            if kind == 0x4E4F534A:
                doc = json.loads(bytes(chunk).rstrip(b" \x00").decode())
        self.assertEqual(len(doc["meshes"]), 1)
        attrs = doc["meshes"][0]["primitives"][0]["attributes"]
        self.assertIn("POSITION", attrs)
        self.assertEqual(doc["nodes"][0]["name"], "DECAL")

    def _material(self, block):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser.texconv = ""
        spec = package_glb.decal_spec("data/example/building.cfg", block)
        spec["diffuse"] = ""
        with tempfile.TemporaryDirectory() as folder:
            with open(browser._write_decal_glb(spec, folder, 0), "rb") as fh:
                raw = fh.read()
        length = struct.unpack_from("<I", raw, 12)[0]
        doc = json.loads(raw[20:20 + length].rstrip(b" \x00").decode())
        return spec, doc["materials"][0]

    def test_diffuse_opacity_is_the_decal_alpha(self):
        # terrain_baking.fx psBakeDecal: colour alpha = diffuse.a * cDiffuseOpacity.
        block = DECAL.replace("</cDiffuseColor.b>",
                              "</cDiffuseColor.b><cDiffuseOpacity>0.4</cDiffuseOpacity>")
        spec, material = self._material(block)
        self.assertEqual(spec["opacity"], 0.4)
        self.assertEqual(material["pbrMetallicRoughness"]["baseColorFactor"][3], 0.4)
        self.assertEqual(material["alphaMode"], "BLEND")

    def test_height_only_decal_paints_nothing(self):
        block = DECAL.replace("</cDiffuseColor.b>",
                              "</cDiffuseColor.b><cDiffuseOpacity>0</cDiffuseOpacity>")
        _spec, material = self._material(block)
        self.assertEqual(material["pbrMetallicRoughness"]["baseColorFactor"][3], 0.0)

    def test_pbr_opacity_is_the_decal_alpha(self):
        # decal_pbr.fx names it cOpacity; read as opaque, food_cheese's
        # untextured decal was a white sheet under the building.
        for value in (0.0, 0.4):
            block = DECAL.replace("</cDiffuseColor.b>",
                                  f"</cDiffuseColor.b><cOpacity>{value}</cOpacity>")
            spec, material = self._material(block)
            self.assertEqual(spec["opacity"], value)
            self.assertEqual(material["pbrMetallicRoughness"]["baseColorFactor"][3], value)
            self.assertEqual(package_glb.decal_draws_nothing(spec), value == 0.0)

    def test_disabled_diffuse_is_solid_grey(self):
        spec = package_glb.decal_spec("data/example/building.cfg", DECAL.replace(
            "<cModelDiffTex>", "<DIFFUSE_ENABLED>0</DIFFUSE_ENABLED><cModelDiffTex>"))
        self.assertEqual(spec["diffuse"], "")
        self.assertEqual(spec["color"], (0.4, 0.35, 0.3))

    def test_height_stamp_is_kept(self):
        block = DECAL.replace("</cDiffuseColor.b>",
                              "</cDiffuseColor.b><cDiffuseOpacity>0</cDiffuseOpacity>")
        spec, _material = self._material(block)
        self.assertFalse(package_glb.decal_draws_nothing(spec))

    def test_plane_takes_the_viewers_decal_path(self):
        import gl_viewer
        _spec, material = self._material(DECAL)
        extras = material["extras"]["annoRda"]
        self.assertEqual(gl_viewer.shader_kind({"shader_name": extras["shaderName"]}), 3)
        self.assertTrue(extras.get("terrainDecal"))

    def test_decal_spec_keeps_cfg_material_maps(self):
        # ShaderID 1 decal_pbr.fx materials declare normal/metal/height maps
        # and parallax; a diffuse-only decal plane rendered flat.
        block = DECAL.replace("</Config></Materials>", """
<METALLIC_TEX_ENABLED>1</METALLIC_TEX_ENABLED>
<cModelMetallicTex>data/example/ground_metal.psd</cModelMetallicTex>
<NORMAL_ENABLED>1</NORMAL_ENABLED>
<cModelNormalTex>data/example/ground_norm.psd</cModelNormalTex>
<HEIGHT_MAP_ENABLED>1</HEIGHT_MAP_ENABLED>
<cHeightMap>data/example/ground_height.psd</cHeightMap>
<cParallaxScale>4.667</cParallaxScale>
<PARALLAX_MAPPING_ENABLED>1</PARALLAX_MAPPING_ENABLED>
<SELF_SHADOWING_ENABLED>1</SELF_SHADOWING_ENABLED>
</Config></Materials>""", 1)
        spec = package_glb.decal_spec("data/example/building.cfg", block)
        records = spec["records"]
        self.assertEqual(len(records), 1)
        rec = records[0]
        self.assertEqual(rec["shader"], 1)
        self.assertEqual(rec["parallax"]["height"],
                         "data/example/ground_height.psd")
        self.assertAlmostEqual(rec["parallax"]["scale"], 4.667)
        self.assertTrue(rec["parallax"]["self_shadow"])
        fields = {field for field, _raw, _res in rec["texture_references"]}
        self.assertIn("cModelMetallicTex", fields)
        self.assertIn("cModelNormalTex", fields)
        self.assertIn("cHeightMap", fields)

    def test_missing_opacity_is_opaque(self):
        spec, material = self._material(DECAL)
        self.assertEqual(spec["opacity"], 1.0)
        self.assertEqual(material["pbrMetallicRoughness"]["baseColorFactor"][3], 1.0)


if __name__ == "__main__":
    unittest.main()
