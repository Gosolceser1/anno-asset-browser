import json
import os
import struct
import sys
import tempfile
import unittest
from types import SimpleNamespace
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

from blender_preview_utils import (
    _alpha_settings,
    cutout_material_indices,
    is_anno_cutout_material,
)
from mesh_viewer import GlbModel


class BlenderPreviewUtilsTests(unittest.TestCase):
    def test_cutout_material_metadata_is_recognized(self):
        material = SimpleNamespace(
            name="anno_shader_5",
            get=lambda key, default=None: (
                {"cutout": True} if key == "annoRda" else default))

        self.assertTrue(is_anno_cutout_material(material))

    def test_legacy_cutout_name_is_recognized_without_metadata(self):
        material = SimpleNamespace(name="anno_cutout", get=lambda *_args: {})

        self.assertTrue(is_anno_cutout_material(material))

    def test_only_tagged_material_slots_are_selected(self):
        cutout = SimpleNamespace(
            name="anno_shader_5",
            get=lambda key, default=None: (
                {"cutout": True} if key == "annoRda" else default))
        regular = SimpleNamespace(
            name="anno_shader_8",
            get=lambda key, default=None: (
                {"cutout": False} if key == "annoRda" else default))
        slots = [
            SimpleNamespace(material=cutout),
            SimpleNamespace(material=regular),
            SimpleNamespace(material=None),
        ]

        self.assertEqual(cutout_material_indices(slots), {0})

    def test_explicit_prp_alpha_mode_and_cutoff_are_preserved(self):
        material = {
            "annoRda": {"alphaMode": "MASK", "alphaCutoff": 0.459},
        }

        self.assertEqual(_alpha_settings(material), ("MASK", 0.459))

    def test_missing_alpha_mode_defaults_to_opaque(self):
        self.assertEqual(_alpha_settings({"annoRda": {}}), ("OPAQUE", 0.5))

    def test_glb_model_preserves_per_material_alpha_cutoff(self):
        document = {
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0},
                    "material": 0,
                }],
            }],
            "materials": [{
                "name": "anno_prop_plant",
                "alphaMode": "MASK",
                "alphaCutoff": 0.459,
                "doubleSided": True,
                "extras": {"annoRda": {
                    "materialSource": "PRP",
                    "propType": "Plant",
                    "preservedVertexColorAttributes": [
                        "_ANNO_C4B_0", "_ANNO_C4B_1"],
                    "vertexColorInterpretations": [2, 6],
                    "vertexColorMapping": "unknown",
                    "uninterpretedPrpFields": [
                        "NORMAL_MAP_ENABLED", "cModelNormalTex"],
                    "prpTextureReferences": [[
                        "cModelNormalTex", "normal.psd", "normal_0.dds"]],
                }},
            }],
            "buffers": [{"byteLength": 36}],
            "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36}],
            "accessors": [{
                "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
            }],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        binary = struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0)
        binary += b"\0" * ((-len(binary)) % 4)
        total = 12 + 8 + len(json_chunk) + 8 + len(binary)

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "plant.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, total)
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
                + struct.pack("<II", len(binary), 0x004E4942)
                + binary
            )
            model = GlbModel(str(path))

        self.assertEqual(model.material_alpha[0], "MASK")
        self.assertAlmostEqual(model.material_alpha_cutoffs[0], 0.459)
        self.assertTrue(model.material_info[0]["double_sided"])
        self.assertEqual(model.material_info[0]["material_source"], "PRP")
        self.assertEqual(model.material_info[0]["prop_type"], "Plant")
        self.assertEqual(
            model.material_info[0]["preserved_vertex_color_attributes"],
            ("_ANNO_C4B_0", "_ANNO_C4B_1"))
        self.assertEqual(model.material_info[0]["vertex_color_interpretations"], (2, 6))
        self.assertEqual(model.material_info[0]["vertex_color_mapping"], "unknown")
        self.assertEqual(
            model.material_info[0]["uninterpreted_prp_fields"],
            ("NORMAL_MAP_ENABLED", "cModelNormalTex"))
        self.assertEqual(
            model.material_info[0]["prp_texture_references"],
            (("cModelNormalTex", "normal.psd", "normal_0.dds"),))
        self.assertEqual(len(model.triangles), 1)

    def test_glb_model_preserves_front_face_after_negative_x_mirror(self):
        document = {
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0, "scale": [-1.0, 1.0, 1.0]}],
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0, "TEXCOORD_0": 1},
                    "material": 0,
                }],
            }],
            "materials": [{}],
            "buffers": [{"byteLength": 60}],
            "bufferViews": [
                {"buffer": 0, "byteOffset": 0, "byteLength": 36},
                {"buffer": 0, "byteOffset": 36, "byteLength": 24},
            ],
            "accessors": [
                {
                    "bufferView": 0, "componentType": 5126,
                    "count": 3, "type": "VEC3",
                },
                {
                    "bufferView": 1, "componentType": 5126,
                    "count": 3, "type": "VEC2",
                },
            ],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        binary = struct.pack(
            "<15f",
            0, 0, 0, 1, 0, 0, 0, 1, 0,
            0, 0, 1, 0, 0, 1,
        )
        total = 12 + 8 + len(json_chunk) + 8 + len(binary)

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "mirrored.glb"
            path.write_bytes(
                struct.pack("<III", 0x46546C67, 2, total)
                + struct.pack("<II", len(json_chunk), 0x4E4F534A)
                + json_chunk
                + struct.pack("<II", len(binary), 0x004E4942)
                + binary
            )
            model = GlbModel(str(path))

        self.assertEqual(len(model.triangles), 1)
        points, uvs, _material = model.triangles[0]
        self.assertEqual(points, ((0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (-1.0, 0.0, 0.0)))
        self.assertEqual(uvs, ((0.0, 0.0), (0.0, 1.0), (1.0, 0.0)))


if __name__ == "__main__":
    unittest.main()
