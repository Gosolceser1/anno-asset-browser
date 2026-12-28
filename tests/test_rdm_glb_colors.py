import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module
import package_glb
import mesh_viewer
from rdm_glb_colors import (
    RdmColorRecoveryError,
    add_rdm_c4b_channels_to_glb,
    extract_rdm_c4b_channels,
)


_GLB_MAGIC = 0x46546C67
_JSON_CHUNK = 0x4E4F534A
_BIN_CHUNK = 0x004E4942


def _write_u32(data, offset, value, endian):
    data[offset:offset + 4] = int(value).to_bytes(
        4, "big" if endian == ">" else "little")


def _make_rdm(marker=1, semantics=(5, 5)):
    endian = ">" if marker == 0 else "<"
    data = bytearray(0x1C)
    data[:4] = b"RDM" + bytes((marker,))
    _write_u32(data, 0x14, 1, endian)
    _write_u32(data, 0x18, 48, endian)
    data.extend(b"\0" * 48)

    meta_start = len(data)
    data.extend(struct.pack(f"{endian}II", 1, 68))
    meta_row = len(data)
    data.extend(b"\0" * 68)
    _write_u32(data, 0x20, meta_start + 8, endian)

    vert_id_container = len(data)
    data.extend(struct.pack(f"{endian}II", 1, 4))
    vert_id_row = len(data)
    data.extend(b"\0" * 4)
    _write_u32(data, meta_row + 4, vert_id_container + 8, endian)

    descriptor_container = len(data)
    data.extend(struct.pack(f"{endian}II", len(semantics), 16))
    for channel_index, semantic in enumerate(semantics):
        interpretation = (2, 6)[channel_index] if channel_index < 2 else channel_index
        data.extend(struct.pack(
            f"{endian}IIII", semantic, 5, interpretation, 1))
    _write_u32(data, vert_id_row, descriptor_container + 8, endian)

    vertex_container = len(data)
    data.extend(struct.pack(f"{endian}II", 2, 4 * len(semantics)))
    _write_u32(data, meta_row + 12, vertex_container + 8, endian)
    channel_values = [
        bytes(range(1 + i * 8, 9 + i * 8))
        for i in range(len(semantics))
    ]
    for vertex_index in range(2):
        for channel in channel_values:
            data.extend(channel[vertex_index * 4:vertex_index * 4 + 4])
    return bytes(data)


def _write_glb(path, document, binary):
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    binary += b"\0" * ((-len(binary)) % 4)
    total = 12 + 8 + len(json_chunk) + 8 + len(binary)
    Path(path).write_bytes(
        struct.pack("<III", _GLB_MAGIC, 2, total)
        + struct.pack("<II", len(json_chunk), _JSON_CHUNK)
        + json_chunk
        + struct.pack("<II", len(binary), _BIN_CHUNK)
        + binary
    )


def _read_glb(path):
    raw = Path(path).read_bytes()
    magic, version, declared_size = struct.unpack_from("<III", raw, 0)
    if (magic, version, declared_size) != (_GLB_MAGIC, 2, len(raw)):
        raise AssertionError("invalid GLB header")
    document = None
    binary = b""
    offset = 12
    while offset < len(raw):
        length, kind = struct.unpack_from("<II", raw, offset)
        offset += 8
        chunk = raw[offset:offset + length]
        offset += length
        if kind == _JSON_CHUNK:
            document = json.loads(chunk.rstrip(b" \0").decode("utf-8"))
        elif kind == _BIN_CHUNK:
            binary = chunk
    return document, binary


def _minimal_glb(path, *, position_count=2):
    positions = struct.pack("<6f", 0.0, 0.0, 0.0, 1.0, 0.0, 0.0)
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
        "materials": [{"name": "plant"}],
        "buffers": [{"byteLength": len(positions)}],
        "bufferViews": [{
            "buffer": 0, "byteOffset": 0, "byteLength": len(positions),
            "target": 34962,
        }],
        "accessors": [{
            "bufferView": 0, "componentType": 5126,
            "count": position_count, "type": "VEC3",
        }],
    }
    _write_glb(path, document, positions)


class RdmGlbColorPreservationTests(unittest.TestCase):
    def test_extracts_c4b_streams_without_reordering_source_bytes(self):
        expected = (
            bytes((1, 2, 3, 4, 5, 6, 7, 8)),
            bytes((9, 10, 11, 12, 13, 14, 15, 16)),
        )

        for marker in (0, 1):
            with self.subTest(byte_order_marker=marker):
                vertex_count, channels = extract_rdm_c4b_channels(
                    _make_rdm(marker))
                self.assertEqual(vertex_count, 2)
                self.assertEqual(
                    tuple(channel["data"] for channel in channels), expected)
                self.assertEqual(
                    tuple(channel["interpretation"] for channel in channels),
                    (2, 6))
                self.assertEqual(
                    tuple(channel["sourceByteOrder"] for channel in channels),
                    ("big", "big") if marker == 0 else ("little", "little"))

    def test_extracts_half_float_color_channels(self):
        # 140 Anno 117 meshes (e.g. roman_gate_wood_die_04_*) store 4xF16 color
        # (storage=6, count=4, interpretation=0).
        endian = "<"
        data = bytearray(0x1C)
        data[:4] = b"RDM\x01"
        _write_u32(data, 0x14, 1, endian)
        _write_u32(data, 0x18, 48, endian)
        data.extend(b"\0" * 48)
        meta_start = len(data)
        data.extend(struct.pack("<II", 1, 68))
        meta_row = len(data)
        data.extend(b"\0" * 68)
        _write_u32(data, 0x20, meta_start + 8, endian)
        vert_id = len(data)
        data.extend(struct.pack("<II", 1, 4))
        vert_id_row = len(data)
        data.extend(b"\0" * 4)
        _write_u32(data, meta_row + 4, vert_id + 8, endian)
        desc = len(data)
        data.extend(struct.pack("<II", 1, 16))
        data.extend(struct.pack("<IIII", 5, 6, 0, 4))
        _write_u32(data, vert_id_row, desc + 8, endian)
        vbuf = len(data)
        data.extend(struct.pack("<II", 2, 8))
        _write_u32(data, meta_row + 12, vbuf + 8, endian)
        data.extend(struct.pack("<4e", 0.0, 0.5, 1.0, 1.5))
        data.extend(struct.pack("<4e", -0.2, 0.25, 0.75, 1.0))

        vertex_count, channels = extract_rdm_c4b_channels(bytes(data))
        self.assertEqual(vertex_count, 2)
        self.assertEqual(len(channels), 1)
        self.assertEqual(
            channels[0]["data"],
            bytes((0, 128, 255, 255, 0, 64, 191, 255)))

    def test_non_color_rdm_returns_no_channels(self):
        vertex_count, channels = extract_rdm_c4b_channels(
            _make_rdm(semantics=(0, 1)))

        self.assertEqual(vertex_count, 2)
        self.assertEqual(channels, [])

    def test_glb_gets_custom_accessors_and_source_metadata(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "plant.glb"
            _minimal_glb(path)

            added = add_rdm_c4b_channels_to_glb(path, _make_rdm(marker=0))
            document, binary = _read_glb(path)

            self.assertEqual(added, ("_ANNO_C4B_0", "_ANNO_C4B_1"))
            attributes = document["meshes"][0]["primitives"][0]["attributes"]
            self.assertEqual(attributes["_ANNO_C4B_0"], 1)
            self.assertEqual(attributes["_ANNO_C4B_1"], 2)
            for accessor_index in (1, 2):
                accessor = document["accessors"][accessor_index]
                self.assertEqual(accessor["componentType"], 5121)
                self.assertTrue(accessor["normalized"])
                self.assertEqual(accessor["count"], 2)
                self.assertEqual(accessor["type"], "VEC4")
            first_view, second_view = document["bufferViews"][1:]
            self.assertEqual(binary[first_view["byteOffset"]:
                                   first_view["byteOffset"] + first_view["byteLength"]],
                             bytes((1, 2, 3, 4, 5, 6, 7, 8)))
            self.assertEqual(binary[second_view["byteOffset"]:
                                   second_view["byteOffset"] + second_view["byteLength"]],
                             bytes((9, 10, 11, 12, 13, 14, 15, 16)))
            metadata = document["meshes"][0]["extras"]["annoRdaC4bStreams"]
            self.assertEqual(metadata["attributes"], [
                "_ANNO_C4B_0", "_ANNO_C4B_1"])
            self.assertEqual(metadata["interpretations"], [2, 6])
            self.assertEqual(metadata["sourceByteOrder"], "big")
            self.assertEqual(metadata["shader_mapping"], "unknown")
            self.assertFalse(metadata["rendered_by_preview"])
            self.assertEqual(
                document["buffers"][0]["byteLength"], len(binary))

    def test_glb_model_reads_rdm_to_cfg_lod_material_mapping(self):
        positions = struct.pack(
            "<9f", 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0)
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
                "name": "bark",
                "extras": {"annoRda": {
                    "materialName": "bark",
                    "rdmMaterialIndex": 0,
                    "cfgMaterialIndex": 1,
                    "materialLod": 1,
                }},
            }],
            "buffers": [{"byteLength": len(positions)}],
            "bufferViews": [{
                "buffer": 0, "byteOffset": 0, "byteLength": len(positions),
                "target": 34962,
            }],
            "accessors": [{
                "bufferView": 0, "componentType": 5126,
                "count": 3, "type": "VEC3",
            }],
        }

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lod1.glb"
            _write_glb(path, document, positions)

            model = mesh_viewer.GlbModel(path)

        self.assertEqual(model.material_info[0]["material_name"], "bark")
        self.assertEqual(model.material_info[0]["rdm_material_index"], 0)
        self.assertEqual(model.material_info[0]["cfg_material_index"], 1)
        self.assertEqual(model.material_info[0]["material_lod"], 1)
        self.assertEqual(len(model.triangles), 1)

    def test_glb_augmentation_is_idempotent(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "plant.glb"
            _minimal_glb(path)
            rdm = _make_rdm()

            first = add_rdm_c4b_channels_to_glb(path, rdm)
            augmented = path.read_bytes()
            second = add_rdm_c4b_channels_to_glb(path, rdm)

            self.assertEqual(len(first), 2)
            self.assertEqual(second, ())
            self.assertEqual(path.read_bytes(), augmented)

    def test_mismatched_vertex_counts_leave_original_glb_untouched(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "mismatched.glb"
            _minimal_glb(path, position_count=3)
            original = path.read_bytes()

            with self.assertRaises(RdmColorRecoveryError):
                add_rdm_c4b_channels_to_glb(path, _make_rdm())

            self.assertEqual(path.read_bytes(), original)

    def test_custom_streams_and_metadata_survive_package_merge(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "plant.glb"
            merged = Path(folder) / "package.glb"
            _minimal_glb(source)
            add_rdm_c4b_channels_to_glb(source, _make_rdm())
            records = [{
                "name": "leaves",
                "shader": -1,
                "enabled": "1",
                "diffuse": "",
                "color": (1.0, 1.0, 1.0),
                "cutout": False,
                "alpha_mode": "MASK",
                "alpha_cutoff": 0.459,
                "double_sided": True,
                "material_source": "PRP",
                "prop_type": "Plant",
                "vertex_format": "P4h_N4b_G4b_B4b_T2h_C4b_C4b",
                "prp_settings": (),
            }]
            with patch.object(browser_module, "_dbg", lambda *_args, **_kwargs: None):
                browser_module.AssetBrowser._patch_glb_materials(
                    source, records, model_path="plant.rdm", cfg_path="plant.prp")

            key = ("plant.rdm", "plant.cfg", (), ())
            instances = [(
                "plant.rdm", "plant.cfg",
                [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
                (), (),
            )]
            package_glb.merge_glb_instances(
                {key: source}, instances, merged)
            document, binary = _read_glb(merged)

            primitive = document["meshes"][0]["primitives"][0]
            package_info = document["asset"]["extras"]["annoRdaPackage"]
            self.assertEqual(package_info["requestedPlacements"], 1)
            self.assertEqual(package_info["mergedPlacements"], 1)
            self.assertEqual(package_info["omittedPlacementCount"], 0)
            instance_node = next(
                node for node in document["nodes"]
                if (node.get("extras") or {}).get("annoRdaPackageInstance"))
            self.assertEqual(instance_node["extras"]["placementIndex"], 1)
            self.assertEqual(instance_node["extras"]["sourceRdm"], "plant.rdm")
            self.assertEqual(instance_node["extras"]["ownerCfg"], "plant.cfg")
            self.assertIn("_ANNO_C4B_0", primitive["attributes"])
            self.assertIn("_ANNO_C4B_1", primitive["attributes"])
            material_info = document["materials"][0]["extras"]["annoRda"]
            self.assertEqual(
                material_info["preservedVertexColorAttributes"],
                ["_ANNO_C4B_0", "_ANNO_C4B_1"])
            self.assertEqual(material_info["vertexColorInterpretations"], [2, 6])
            self.assertEqual(material_info["missingVertexColorStreams"], [])
            mesh_metadata = document["meshes"][0]["extras"]["annoRdaC4bStreams"]
            self.assertEqual(mesh_metadata["interpretations"], [2, 6])
            for semantic in ("_ANNO_C4B_0", "_ANNO_C4B_1"):
                accessor = document["accessors"][
                    primitive["attributes"][semantic]]
                view = document["bufferViews"][accessor["bufferView"]]
                self.assertEqual(
                    binary[view["byteOffset"]:view["byteOffset"] + view["byteLength"]],
                    bytes((1, 2, 3, 4, 5, 6, 7, 8))
                    if semantic.endswith("_0")
                    else bytes((9, 10, 11, 12, 13, 14, 15, 16)))

    def test_package_merge_manifest_counts_a_placement_without_a_glb(self):
        instance = (
            "data/example/missing.rdm",
            "data/example/building.cfg",
            [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
            None,
            (),
        )
        with tempfile.TemporaryDirectory() as folder:
            merged = Path(folder) / "incomplete-package.glb"
            with patch.object(package_glb, "_dbg",
                              lambda *_args, **_kwargs: None):
                package_glb.merge_glb_instances(
                    {}, [instance], merged)
            document, _binary = _read_glb(merged)

        manifest = document["asset"]["extras"]["annoRdaPackage"]
        self.assertEqual(manifest["requestedPlacements"], 1)
        self.assertEqual(manifest["mergedPlacements"], 0)
        self.assertEqual(manifest["omittedPlacementCount"], 1)
        self.assertEqual(
            manifest["omittedPlacementExamples"][0]["sourceRdm"],
            "data/example/missing.rdm")


if __name__ == "__main__":
    unittest.main()
