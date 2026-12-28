import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser


def _record(shader, effect_class=None):
    record = {
        "name": f"material-{shader}",
        "shader": shader,
        "enabled": "1",
        "diffuse": "",
        "color": (1.0, 1.0, 1.0),
        "cutout": False,
        "alpha_mode": "",
        "alpha_cutoff": None,
        "double_sided": None,
        "material_source": "CFG",
        "prop_type": "",
        "vertex_format": "",
        "prp_settings": (),
        "uninterpreted_prp_fields": (),
        "texture_references": (),
    }
    if effect_class:
        record["effect_class"] = effect_class
    return record


def _patch(shader, game="117", effect_class=None):
    document = {
        "asset": {"version": "2.0"},
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                    "material": 0}]}],
        "materials": [{"pbrMetallicRoughness": {}}],
    }
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "material.glb"
        path.write_bytes(
            struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
            + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk)
        anno_asset_browser.AssetBrowser._patch_glb_materials(
            path, [_record(shader, effect_class)], model_path="model.rdm",
            cfg_path="model.cfg", game=game)
        raw = path.read_bytes()
    length, kind = struct.unpack_from("<II", raw, 12)
    return json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))[
        "materials"][0]


class ShaderMappingTests(unittest.TestCase):
    def test_glass_is_not_a_decal_and_shader_six_blends(self):
        glass = _patch(2)
        self.assertEqual(glass["name"], "anno_glass")
        self.assertEqual(glass["alphaMode"], "BLEND")
        self.assertTrue(glass["doubleSided"])
        decal = _patch(6)
        self.assertEqual(decal["name"], "anno_decal")
        self.assertEqual(decal["alphaMode"], "BLEND")

    def test_normal_and_metallic_textures_are_bound(self):
        record = _record(8)
        record["texture_references"] = (
            ("cModelNormalTex", "normal.psd", ""),
            ("cModelMetallicTex", "metal.psd", ""),
        )
        png = (b"\x89PNG\r\n\x1a\n" + b"\x00" * 32)
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                        "material": 0}]}],
            "materials": [{"pbrMetallicRoughness": {}}],
            "buffers": [{"byteLength": 0}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "textures.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk)
            anno_asset_browser.AssetBrowser._patch_glb_materials(
                path, [record], model_path="model.rdm", cfg_path="model.cfg",
                texture_loader=lambda _raw, _cfg: png)
            raw = path.read_bytes()
        length, kind = struct.unpack_from("<II", raw, 12)
        patched = json.loads(raw[20:20 + length].rstrip(b" \0").decode("utf-8"))
        material = patched["materials"][0]
        # Neither fake PNG decodes, so no glTF-standard normal can be built:
        # the Anno normal (X/Y + gloss alpha) is kept for the viewer only.
        self.assertIsInstance(material["extras"]["annoRda"]["annoNormalTexture"], int)
        self.assertNotIn("normalTexture", material)
        # The fake PNG cannot be decoded, so no glTF-standard ORM texture can be
        # built: the Anno metal map is kept for the viewer only, never bound
        # where glTF tools would read its green channel as roughness.
        self.assertIsInstance(material["extras"]["annoRda"]["annoMetalTexture"], int)
        self.assertNotIn("metallicRoughnessTexture",
                         material["pbrMetallicRoughness"])
        self.assertEqual(len(patched["images"]), 2)
        self.assertEqual(len(patched["textures"]), 2)

    def test_cutout_cloth_and_default_ids_are_mapped(self):
        cutout = _patch(5)
        self.assertEqual(cutout["name"], "anno_cutout")
        self.assertEqual(cutout["alphaMode"], "MASK")
        cloth = _patch(0)
        self.assertEqual(cloth["name"], "anno_cloth")
        default = _patch(8)
        self.assertEqual(default["name"], "anno_default")
        self.assertEqual(default["extras"]["annoRda"]["shaderName"], "default")

    def test_anno117_extended_shader_ids_are_mapped(self):
        self.assertEqual(_patch(9)["name"], "anno_flipbook")
        self.assertEqual(_patch(19)["name"], "anno_decal")
        self.assertEqual(_patch(20)["name"], "anno_pbr")
        self.assertEqual(_patch(24)["name"], "anno_pbr")

    def test_emissive_and_metallic_factors_are_applied(self):
        record = _record(8)
        record.update({"emissive": (0.5, 0.4, 0.3), "metallic": 0.7,
                       "glossiness": 0.25})
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                        "material": 0}]}],
            "materials": [{"pbrMetallicRoughness": {}}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "factors.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk)
            anno_asset_browser.AssetBrowser._patch_glb_materials(
                path, [record], model_path="model.rdm", cfg_path="model.cfg")
            raw = path.read_bytes()
        length, _kind = struct.unpack_from("<II", raw, 12)
        material = json.loads(
            raw[20:20 + length].rstrip(b" \0").decode("utf-8"))["materials"][0]
        # No glow mask (normal map blue or cNightGlowMap) is bound, so the
        # glow is dropped instead of lighting the whole surface.
        self.assertNotIn("emissiveFactor", material)
        self.assertAlmostEqual(
            material["pbrMetallicRoughness"]["metallicFactor"], 0.7)
        self.assertAlmostEqual(
            material["pbrMetallicRoughness"]["roughnessFactor"], 0.75)


    def test_separate_ao_texture_binds_to_the_occlusion_slot(self):
        record = _record(8)
        record["texture_references"] = (
            ("cSeparateAOTex", "data/a/ao.psd", "data/a/ao_0.dds"),
        )
        png = (b"\x89PNG\r\n\x1a\n" + b"\x00" * 32)
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                        "material": 0}]}],
            "materials": [{"pbrMetallicRoughness": {}}],
            "buffers": [{"byteLength": 0}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "ao.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk)
            anno_asset_browser.AssetBrowser._patch_glb_materials(
                path, [record], model_path="model.rdm", cfg_path="model.cfg",
                texture_loader=lambda _raw, _cfg: png)
            raw = path.read_bytes()
        length, _kind = struct.unpack_from("<II", raw, 12)
        material = json.loads(
            raw[20:20 + length].rstrip(b" \0").decode("utf-8"))["materials"][0]
        self.assertIn("occlusionTexture", material)
        self.assertEqual(len(material["extras"]["annoRda"]["boundMaterialTextures"]),
                         1)

    def test_engine_placeholder_ao_texture_is_not_bound(self):
        record = _record(8)
        record["texture_references"] = (
            ("cSeparateAOTex", "data/graphics/effects/default_model_mask.png",
             "data/graphics/effects/default_model_mask.png"),
        )
        document = {
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0},
                                        "material": 0}]}],
            "materials": [{"pbrMetallicRoughness": {}}],
            "buffers": [{"byteLength": 0}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "placeholder.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk)
            anno_asset_browser.AssetBrowser._patch_glb_materials(
                path, [record], model_path="model.rdm", cfg_path="model.cfg",
                texture_loader=lambda _raw, _cfg: b"")
            raw = path.read_bytes()
        length, _kind = struct.unpack_from("<II", raw, 12)
        material = json.loads(
            raw[20:20 + length].rstrip(b" \0").decode("utf-8"))["materials"][0]
        self.assertNotIn("occlusionTexture", material)


if __name__ == "__main__":
    unittest.main()
