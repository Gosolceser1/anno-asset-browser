import os
import json
import struct
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import debug_tools


class DiagnosticsTests(unittest.TestCase):
    def test_verify_glb_reports_package_instances_and_import_relevant_counts(self):
        document = {
            "asset": {
                "version": "2.0",
                "extras": {"annoRdaPackage": {
                    "requestedPlacements": 2,
                    "mergedPlacements": 1,
                    "omittedPlacementCount": 1,
                    "omittedPlacementExamples": [{
                        "placementIndex": 2, "sourceRdm": "missing.rdm",
                    }],
                }},
            },
            "scene": 0,
            "scenes": [{"nodes": [0, 1]}],
            "nodes": [
                {"mesh": 0, "extras": {
                    "annoRdaPackageInstance": True,
                    "placementIndex": 1,
                    "sourceRdm": "part.rdm",
                }},
                {"mesh": 0},
            ],
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0},
                    "material": 0,
                }],
            }],
            "materials": [{
                "pbrMetallicRoughness": {
                    "baseColorTexture": {"index": 0},
                },
            }],
            "textures": [{"source": 0}],
            "images": [{"bufferView": 0}],
            "accessors": [{
                "bufferView": 0, "componentType": 5126,
                "count": 3, "type": "VEC3",
            }],
            "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36}],
            "buffers": [{"byteLength": 36}],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        raw = (
            struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
            + struct.pack("<II", len(json_chunk), 0x4E4F534A)
            + json_chunk
        )
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "package.glb"
            path.write_bytes(raw)

            info = debug_tools.verify_glb(path)

        self.assertTrue(info["ok"])
        self.assertEqual(info["package_placements_requested"], 2)
        self.assertEqual(info["package_placements_merged"], 1)
        self.assertEqual(info["package_placements_omitted"], 1)
        self.assertEqual(info["package_instance_nodes"], 1)
        self.assertEqual(info["reachable_package_instance_nodes"], 1)
        self.assertEqual(info["mesh_nodes"], 2)
        self.assertEqual(info["reachable_mesh_nodes"], 2)
        self.assertEqual(info["triangles"], 1)
        self.assertEqual(info["base_color_texture_bindings"], 1)
        self.assertEqual(info["images"], 1)
        self.assertEqual(info["warnings"], [])

    def test_verify_glb_reports_invalid_material_references(self):
        document = {
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{
                "primitives": [{
                    "attributes": {"POSITION": 0},
                    "material": 5,
                }],
            }],
            "materials": [{}],
            "accessors": [{
                "componentType": 5126, "count": 3, "type": "VEC3",
            }],
        }
        json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
        json_chunk += b" " * ((-len(json_chunk)) % 4)
        raw = (
            struct.pack("<III", 0x46546C67, 2, 20 + len(json_chunk))
            + struct.pack("<II", len(json_chunk), 0x4E4F534A)
            + json_chunk
        )
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "invalid-material.glb"
            path.write_bytes(raw)

            info = debug_tools.verify_glb(path)

        self.assertTrue(info["ok"])
        self.assertTrue(any("material index out of range" in row
                            for row in info["warnings"]))

    def test_report_contains_environment_and_recent_exception(self):
        with tempfile.TemporaryDirectory() as folder:
            log_path = os.path.join(folder, "debug.log")
            with mock.patch.object(debug_tools, "LOG_DIR", folder), \
                    mock.patch.object(debug_tools, "LOG_PATH", log_path):
                try:
                    raise ValueError("diagnostic test failure")
                except ValueError:
                    debug_tools.exception("test", trace_id="trace-test")

                report_path = debug_tools.report()

            with open(report_path, encoding="utf-8") as fh:
                report = fh.read()

        self.assertIn("Anno Asset Browser diagnostics", report)
        self.assertIn("session_id:", report)
        self.assertIn("debug log tail:", report)
        self.assertIn("trace-test", report)
        self.assertIn("diagnostic test failure", report)

    def test_report_explains_when_debug_log_cannot_be_read(self):
        with tempfile.TemporaryDirectory() as folder:
            with mock.patch.object(debug_tools, "LOG_DIR", folder), \
                    mock.patch.object(debug_tools, "LOG_PATH", folder):
                report_path = debug_tools.report()

            with open(report_path, encoding="utf-8") as fh:
                report = fh.read()

        self.assertIn("debug log tail unavailable:", report)

    def test_verify_glb_validates_embedded_images_and_flags_corrupt_payload(self):
        def build_glb_with_image(payload_bytes, mime="image/png", bv_index=0):
            bin_chunk = payload_bytes + b"\x00" * ((-len(payload_bytes)) % 4)
            document = {
                "asset": {"version": "2.0"},
                "scene": 0,
                "scenes": [{"nodes": [0]}],
                "nodes": [{"mesh": 0}],
                "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
                "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}],
                "textures": [{"source": 0}],
                "images": [{"bufferView": bv_index, "mimeType": mime}],
                "accessors": [{"componentType": 5126, "count": 3, "type": "VEC3"}],
                "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": len(payload_bytes)}],
                "buffers": [{"byteLength": len(bin_chunk)}],
            }
            json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
            json_chunk += b" " * ((-len(json_chunk)) % 4)
            return (
                struct.pack("<III", 0x46546C67, 2, 28 + len(json_chunk) + len(bin_chunk))
                + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk
                + struct.pack("<II", len(bin_chunk), 0x004E4942) + bin_chunk
            )

        with tempfile.TemporaryDirectory() as folder:
            good_path = Path(folder) / "good.glb"
            good_path.write_bytes(build_glb_with_image(b"\x89PNG\r\n\x1a\n" + b"\x00" * 16))
            good_info = debug_tools.verify_glb(good_path)

            bad_path = Path(folder) / "bad.glb"
            bad_path.write_bytes(build_glb_with_image(b"NOT_A_PNG_123456"))
            bad_info = debug_tools.verify_glb(bad_path)

            oob_path = Path(folder) / "oob.glb"
            oob_path.write_bytes(build_glb_with_image(b"\x89PNG\r\n\x1a\n" + b"\x00" * 8, bv_index=4))
            oob_info = debug_tools.verify_glb(oob_path)

        self.assertEqual(good_info["broken_images"], 0)
        self.assertEqual(good_info["warnings"], [])
        self.assertEqual(bad_info["broken_images"], 1)
        self.assertTrue(any("payload header invalid" in w for w in bad_info["warnings"]))
        self.assertEqual(oob_info["broken_images"], 1)
        self.assertTrue(any("bufferView out of range" in w for w in oob_info["warnings"]))

    def test_system_health_check_and_report_include_pipeline_status(self):
        class FakeParticlePass:
            failed = {"1800"}

        class FakeRenderer:
            _gl_errors_seen = {("draw", 1282)}
            _particles = FakeParticlePass()
            driver_info = {"renderer": "FakeGPU"}

        class FakePlayer:
            error = "device unavailable"

        class FakeSoundCtrl:
            player = FakePlayer()
            reason = "no device"

        class FakeViewer:
            _gl = FakeRenderer()
            _gl_failed = False
            sound_control = FakeSoundCtrl()

        class FakeBrowser:
            loaded = True
            scanning = False
            entries = {"a": (None, None)}
            paths = ["a"]
            readers = {}
            _asset_guid_index_status = "ready"
            _last_package_glb_info = {
                "ok": True, "triangles": 12, "images": 1, "broken_images": 1, "warning_count": 1,
            }
            _last_model_health = {"facts": {"triangles": 12}, "warnings": ["LOW_RES_TEXTURE"]}
            mesh_viewer = FakeViewer()

        class FakeApp:
            game = "117"
            install_path = ""

        res = debug_tools.system_health_check(app=FakeApp(), browser=FakeBrowser())
        self.assertFalse(res["ok"])
        by_name = {c["component"]: c for c in res["checks"]}
        self.assertEqual(by_name["Last package GLB"]["status"], "FAIL")
        self.assertEqual(by_name["OpenGL 3D viewer"]["status"], "WARN")
        self.assertEqual(by_name["Viewer sound"]["status"], "WARN")
        self.assertEqual(by_name["Archive index"]["status"], "OK")

        with tempfile.TemporaryDirectory() as folder:
            log_path = os.path.join(folder, "debug.log")
            with mock.patch.object(debug_tools, "LOG_DIR", folder), \
                    mock.patch.object(debug_tools, "LOG_PATH", log_path):
                report_path = debug_tools.report(app=FakeApp(), browser=FakeBrowser())
            text = Path(report_path).read_text(encoding="utf-8")
        self.assertIn("system health check:", text)
        self.assertIn("[FAIL] Last package GLB:", text)

    def test_verify_blender_scene_textures_flags_broken_images_and_slots(self):
        import blender_preview_utils

        class Img:
            def __init__(self, name, size, has_data=True, packed_file=None):
                self.name = name
                self.size = size
                self.has_data = has_data
                self.packed_file = packed_file

        class Link:
            def __init__(self, from_node):
                self.from_node = from_node

        class Socket:
            def __init__(self, links=()):
                self.links = links

        class TexNode:
            type = "TEX_IMAGE"
            def __init__(self, image):
                self.image = image

        class Principled:
            type = "BSDF_PRINCIPLED"
            def __init__(self, tex_node):
                self.inputs = {"Base Color": Socket([Link(tex_node)])}

        class Tree:
            def __init__(self, nodes):
                self.nodes = nodes

        class Material:
            use_nodes = True
            def __init__(self, name, node_tree):
                self.name = name
                self.node_tree = node_tree

        good_img = Img("ok.png", (1024, 1024), has_data=True)
        bad_img = Img("broken.png", (0, 0), has_data=False)
        render_res = Img("Render Result", (0, 0), has_data=False)

        class FakeData:
            images = [good_img, bad_img, render_res]
            materials = [
                Material("good_mat", Tree([Principled(TexNode(good_img))])),
                Material("bad_mat", Tree([Principled(TexNode(bad_img))])),
            ]

        class FakeBpy:
            data = FakeData()

        audit = blender_preview_utils.verify_blender_scene_textures(FakeBpy())
        self.assertEqual(audit["images"], 2)
        self.assertEqual(audit["broken_images"], 1)
        self.assertEqual(audit["broken_image_names"], ["broken.png"])
        self.assertEqual(audit["textured_base_color_materials"], 2)
        self.assertEqual(audit["broken_base_color_materials"], 1)
        self.assertEqual(audit["broken_material_names"], ["bad_mat"])


if __name__ == "__main__":
    unittest.main()
