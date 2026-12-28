"""package_glb.merge_glb_instances: stable output and placement manifest."""
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_io  # noqa: E402
import package_glb  # noqa: E402

IDENTITY = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def _write_glb(path, document, binary=b""):
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    body = struct.pack("<II", len(json_chunk), glb_io.JSON_CHUNK) + json_chunk
    if binary:
        binary += bytes((-len(binary)) % 4)
        body += struct.pack("<II", len(binary), glb_io.BIN_CHUNK) + binary
    path.write_bytes(struct.pack("<III", glb_io.GLB_MAGIC, 2, 12 + len(body)) + body)


def _read_doc(path):
    raw = path.read_bytes()
    length, _kind = struct.unpack_from("<II", raw, 12)
    return json.loads(raw[20:20 + length])


def _part(name, size):
    """One-mesh part whose single buffer view is ``size`` bytes long."""
    return {
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"name": name, "mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": 1, "type": "VEC3"}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": size}],
        "buffers": [{"byteLength": size}],
    }


class MergeGlbInstancesTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.dir = Path(self.folder.name)
        patcher = mock.patch.object(package_glb, "_dbg", lambda *_a, **_k: None)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.instances = [
            ("a.rdm", "pkg.cfg", IDENTITY, (), ()),
            ("b.rdm", "pkg.cfg", IDENTITY, (), ()),
        ]
        self.keys = [package_glb.instance_key(rdm, cfg, d, o)
                     for rdm, cfg, _w, d, o in self.instances]
        _write_glb(self.dir / "a.glb", _part("a", 12), bytes(12))
        _write_glb(self.dir / "b.glb", _part("b", 24), bytes(24))

    def _merge(self, unique_glbs, name):
        out = self.dir / name
        package_glb.merge_glb_instances(unique_glbs, self.instances, str(out))
        return out

    def test_output_does_not_depend_on_conversion_finish_order(self):
        first_done_a = {self.keys[0]: self.dir / "a.glb", self.keys[1]: self.dir / "b.glb"}
        first_done_b = {self.keys[1]: self.dir / "b.glb", self.keys[0]: self.dir / "a.glb"}
        left = self._merge(first_done_a, "left.glb").read_bytes()
        right = self._merge(first_done_b, "right.glb").read_bytes()
        self.assertEqual(left, right)

    def test_parts_are_rebased_and_placed_in_placement_order(self):
        unique = {self.keys[1]: self.dir / "b.glb", self.keys[0]: self.dir / "a.glb"}
        doc = _read_doc(self._merge(unique, "merged.glb"))
        self.assertEqual([view["byteOffset"] for view in doc["bufferViews"]], [0, 12])
        self.assertEqual(doc["buffers"][0]["byteLength"], 36)
        placed = [doc["nodes"][index] for index in doc["scenes"][0]["nodes"]]
        self.assertEqual([node["extras"]["sourceRdm"] for node in placed], ["a.rdm", "b.rdm"])
        child_meshes = [doc["nodes"][node["children"][0]]["mesh"] for node in placed]
        self.assertEqual(child_meshes, [0, 1])

    def test_placement_without_converted_part_is_listed_not_fatal(self):
        doc = _read_doc(self._merge({self.keys[0]: self.dir / "a.glb"}, "partial.glb"))
        manifest = doc["asset"]["extras"]["annoRdaPackage"]
        self.assertEqual(manifest["requestedPlacements"], 2)
        self.assertEqual(manifest["mergedPlacements"], 1)
        self.assertEqual(manifest["omittedPlacementCount"], 1)
        self.assertEqual(manifest["omittedPlacementExamples"][0]["reason"],
                         "no converted GLB root")

    def test_identical_part_images_are_stored_once(self):
        # Parts embed their own copy of shared textures; the merge keeps one
        # image per distinct (mimeType, bytes) and points every texture at it.
        def textured(name, pixels):
            doc = _part(name, 12)
            doc["bufferViews"].append({"buffer": 0, "byteOffset": 12, "byteLength": len(pixels)})
            doc["buffers"][0]["byteLength"] = 12 + len(pixels)
            doc["images"] = [{"bufferView": 1, "mimeType": "image/png", "name": name}]
            doc["textures"] = [{"source": 0}]
            doc["materials"] = [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]
            return doc
        shared, other = b"same-pixels!", b"other-pixel!"
        _write_glb(self.dir / "a.glb", textured("a", shared), bytes(12) + shared)
        _write_glb(self.dir / "b.glb", textured("b", shared), bytes(12) + shared)
        unique = {self.keys[0]: self.dir / "a.glb", self.keys[1]: self.dir / "b.glb"}
        doc = _read_doc(self._merge(unique, "shared.glb"))
        self.assertEqual(len(doc["images"]), 1)
        self.assertEqual([tex["source"] for tex in doc["textures"]], [0, 0])
        _write_glb(self.dir / "b.glb", textured("b", other), bytes(12) + other)
        doc = _read_doc(self._merge(unique, "distinct.glb"))
        self.assertEqual(len(doc["images"]), 2)
        self.assertEqual([tex["source"] for tex in doc["textures"]], [0, 1])
        # The kept image still points at its own bytes in the merged buffer.
        self.assertEqual(doc["bufferViews"][doc["images"][1]["bufferView"]]["byteOffset"], 36)


if __name__ == "__main__":
    unittest.main()
