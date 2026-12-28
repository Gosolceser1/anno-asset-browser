"""In-memory RDM reading and part GLB building (rdm_mesh, rdm_glb).

The viewer converts parts without writing anything to disk
(docs/shared/rules/AGENT_PRINCIPLES.md 2.7). The RDM files here are built byte by byte
in the layout rdm_mesh documents; agreement with rdm4 itself was measured
on both games' archives (see docs/shared/fixes/assets-and-packages.md, Disk writes while
viewing).
"""
import math
import os
import struct
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import dds_packed  # noqa: E402
import glb_io  # noqa: E402
import rdm_glb  # noqa: E402
import rdm_mesh  # noqa: E402
from rdm_multimesh import meta_count  # noqa: E402

NO_SKELETON = 0xFFFFFFFF


class RdmBuilder:
    """A little-endian RDM: preamble, root block at 0x14, then blocks."""

    def __init__(self):
        self.data = bytearray(b"RDM\x01" + struct.pack("<I", 0x14) + bytes(8)
                              + struct.pack("<I", 0x1C))
        self.root = self.block(1, 48, bytes(48))

    def block(self, count, stride, payload):
        self.data += struct.pack("<II", count, stride)
        at = len(self.data)
        self.data += payload
        return at

    def put(self, at, fmt, *values):
        struct.pack_into("<" + fmt, self.data, at, *values)

    def string(self, text):
        raw = text.encode("latin-1")
        return self.block(len(raw), 1, raw)

    def mesh_records(self, meshes, skeleton_of=None):
        """meshes: (descriptors, vertex bytes, stride, count, indices,
        ranges as (material, first index, index count))."""
        rows = self.block(len(meshes), 92, bytes(92 * len(meshes)))
        for k, (descriptors, vertices, stride, count, indices, ranges) in enumerate(meshes):
            rec = rows + 92 * k
            name = self.block(1, 4, struct.pack("<I", self.string(f"mesh{k}")))
            ids = self.block(len(descriptors), 16, b"".join(
                struct.pack("<4I", *d) for d in descriptors))
            fmt = self.block(1, 4, struct.pack("<I", ids))
            index_fmt = self.block(1, 4, struct.pack("<I", 3))
            verts = self.block(count, stride, vertices)
            tris = self.block(len(indices), 2, struct.pack(f"<{len(indices)}H", *indices))
            groups = self.block(len(ranges), 28, b"".join(
                struct.pack("<3I", start, length, material) + bytes(16)
                for material, start, length in ranges))
            skeleton = NO_SKELETON if skeleton_of is None else skeleton_of[k]
            self.put(rec, "7I", name, fmt, index_fmt, verts, tris, groups, skeleton)
            self.put(rec + 28, "6f", -1, -1, -1, 1, 1, 1)
        self.put(self.root + 4, "I", rows)

    def materials(self, names):
        recs = [self.block(1, 48, struct.pack("<II", self.string(n), 0) + bytes(40))
                for n in names]
        self.put(self.root + 8, "I", self.block(len(recs), 4, struct.pack(
            f"<{len(recs)}I", *recs)))

    def skeleton(self, joints):
        """joints: (name, inverse-bind translation, stored rotation xyzw, parent)."""
        rows = bytearray()
        for name, translation, rotation, parent in joints:
            row = struct.pack("<I3f4fI", self.string(name), *translation, *rotation,
                              NO_SKELETON if parent is None else parent)
            rows += row + bytes(84 - len(row))
        joint_block = self.block(len(joints), 84, bytes(rows))
        self.put(self.root + 12, "I", self.block(1, 32, struct.pack("<I", joint_block)
                                                 + bytes(28)))

    def bytes(self):
        return bytes(self.data)


P4H_N4B_T2H = ((0, 6, 0, 4), (1, 5, 6, 1), (4, 6, 0, 2))
P4H_N4B_T2H_I4B_W4B = P4H_N4B_T2H + ((7, 5, 0, 1), (6, 5, 2, 1))


def vertex(position, normal_bytes, uv, joints=None, weights=None):
    out = struct.pack("<4e", *position, 1.0) + bytes(normal_bytes) + struct.pack("<2e", *uv)
    if joints is not None:
        out += bytes(joints) + bytes(weights)
    return out


TRIANGLE = [((0, 0, 0), (128, 255, 128, 0), (0, 0)),
            ((1, 0, 0), (128, 255, 128, 0), (1, 0)),
            ((0, 0, 1), (128, 255, 128, 0), (0, 1))]


def static_rdm(mesh_count=1):
    rdm = RdmBuilder()
    data = b"".join(vertex(*v) for v in TRIANGLE)
    rdm.mesh_records([(P4H_N4B_T2H, data, 16, 3, [0, 1, 2], [(k, 0, 3)])
                      for k in range(mesh_count)])
    rdm.materials([f"mat{k}" for k in range(mesh_count)])
    return rdm.bytes()


def skinned_rdm():
    rdm = RdmBuilder()
    data = b"".join(vertex(p, n, uv, (0, 1, 0, 0), (191, 64, 0, 0)) for p, n, uv in TRIANGLE)
    rdm.mesh_records([(P4H_N4B_T2H_I4B_W4B, data, 24, 3, [0, 1, 2], [(0, 0, 3)])],
                     skeleton_of=[0])
    rdm.materials(["body"])
    half = math.sqrt(0.5)
    rdm.skeleton([
        ("root", (0.0, -1.0, 0.0), (0.0, 0.0, 0.0, 1.0), None),
        # Stored rotations are the bind rotation (rdm4 writes them as is).
        ("child", (0.0, 0.0, -2.0), (0.0, half, 0.0, half), 0),
    ])
    return rdm.bytes()


def accessor_values(doc, binary, index):
    accessor = doc["accessors"][index]
    view = doc["bufferViews"][accessor["bufferView"]]
    code = {5126: "f", 5125: "I", 5121: "B"}[accessor["componentType"]]
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[accessor["type"]]
    return struct.unpack_from(f"<{accessor['count'] * width}{code}", bytes(binary),
                              view.get("byteOffset", 0))


class RdmMeshTests(unittest.TestCase):
    def test_static_mesh_decodes_vertices_indices_and_materials(self):
        rdm = rdm_mesh.parse(static_rdm())
        mesh = rdm.meshes[0]
        self.assertEqual(list(mesh.positions), [0, 0, 0, 1, 0, 0, 0, 0, 1])
        self.assertEqual(list(mesh.uvs), [0, 0, 1, 0, 0, 1])
        self.assertAlmostEqual(mesh.normals[1], 1.0, places=4)
        self.assertEqual(list(mesh.indices), [0, 1, 2])
        self.assertEqual(mesh.groups, [(0, 0, 3)])
        self.assertEqual(rdm.materials, ["mat0"])
        self.assertIsNone(rdm.skeleton)
        self.assertFalse(rdm.skinned)

    def test_every_meta_record_is_read(self):
        data = static_rdm(mesh_count=3)
        self.assertEqual(meta_count(data), 3)
        rdm = rdm_mesh.parse(data)
        self.assertEqual([m.groups[0][0] for m in rdm.meshes], [0, 1, 2])
        self.assertEqual(rdm.vertex_count, 9)

    def test_skeleton_reads_names_parents_and_inverse_bind(self):
        rdm = rdm_mesh.parse(skinned_rdm())
        self.assertEqual(rdm.skeleton.names, ["root", "child"])
        self.assertEqual(rdm.skeleton.parents, [rdm_mesh.NO_PARENT, 0])
        self.assertEqual(rdm.skeleton.hashes[0], rdm_mesh.fnv1a(b"root"))
        self.assertEqual(bytes(rdm.meshes[0].joints[:4]), bytes((0, 1, 0, 0)))

    def test_animation_only_file_is_named(self):
        rdm = RdmBuilder()
        rdm.put(rdm.root + 16, "I", rdm.block(1, 48, bytes(48)))
        with self.assertRaises(rdm_mesh.AnimationOnly):
            rdm_mesh.parse(rdm.bytes())

    def test_not_an_rdm_is_an_error(self):
        with self.assertRaises(rdm_mesh.RdmError):
            rdm_mesh.parse(b"not an rdm at all, just bytes")


class RdmGlbTests(unittest.TestCase):
    def test_static_part_has_rdm4_layout(self):
        doc, binary = rdm_glb.build(static_rdm())
        primitive = doc["meshes"][0]["primitives"][0]
        self.assertEqual(set(primitive["attributes"]),
                         {"POSITION", "NORMAL", "TEXCOORD_0"})
        position = doc["accessors"][primitive["attributes"]["POSITION"]]
        self.assertEqual((position["min"], position["max"]), ([0, 0, 0], [1, 0, 1]))
        self.assertEqual(accessor_values(doc, binary, primitive["indices"]), (0, 1, 2))
        self.assertEqual(doc["nodes"], [{"mesh": 0}])
        self.assertEqual(len(doc["materials"]), 1)

    def test_textures_bind_to_the_first_material_slots(self):
        doc, _binary = rdm_glb.build(static_rdm(mesh_count=2), pngs=[b"\x89PNG one"])
        self.assertEqual(len(doc["images"]), 1)
        self.assertEqual(doc["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"],
                         {"index": 0, "texCoord": 0})
        self.assertNotIn("baseColorTexture", doc["materials"][1]["pbrMetallicRoughness"])

    def test_multi_meta_file_gives_one_primitive_per_record(self):
        doc, _binary = rdm_glb.build(static_rdm(mesh_count=2))
        self.assertEqual([p["material"] for p in doc["meshes"][0]["primitives"]], [0, 1])

    def test_tangent_handedness_is_written_as_rdm4_does(self):
        rdm = RdmBuilder()
        fmt = ((0, 6, 0, 4), (1, 5, 6, 1), (2, 5, 6, 1), (3, 5, 6, 1), (4, 6, 0, 2))
        # Bitangent opposite N x T: the stored handedness is -1.
        row = (struct.pack("<4e", 0, 0, 0, 1) + bytes((128, 255, 128, 0))
               + bytes((255, 128, 128, 0)) + bytes((128, 128, 255, 0))
               + struct.pack("<2e", 0, 0))
        rdm.mesh_records([(fmt, row * 3, 24, 3, [0, 1, 2], [(0, 0, 3)])])
        parsed = rdm_mesh.parse(rdm.bytes())
        self.assertEqual(parsed.meshes[0].tangents[3], -1.0)
        doc, binary = rdm_glb.build(rdm.bytes())
        tangents = accessor_values(
            doc, binary, doc["meshes"][0]["primitives"][0]["attributes"]["TANGENT"])
        self.assertEqual(tangents[3::4], (1.0, 1.0, 1.0))

    def test_skinned_part_has_local_joint_nodes_and_unit_weights(self):
        doc, binary = rdm_glb.build(skinned_rdm(), skinned=True)
        root, child, armature = doc["nodes"]
        self.assertEqual(armature, {"children": [0], "mesh": 0, "name": "armature",
                                    "skin": 0})
        self.assertEqual(root["children"], [1])
        self.assertEqual(doc["scenes"], [{"nodes": [2]}])
        # The root sits at the inverse of its inverse bind. The child's bind
        # is (q, -q * t) = (+90 deg about Y, (2, 0, 0)); relative to the
        # root's bind (0, 1, 0) its node is at (2, -1, 0).
        self.assertEqual(root["translation"], [0.0, 1.0, 0.0])
        half = math.sqrt(0.5)
        for got, want in zip(child["rotation"], (0.0, half, 0.0, half)):
            self.assertAlmostEqual(got, want, places=6)
        for got, want in zip(child["translation"], (2.0, -1.0, 0.0)):
            self.assertAlmostEqual(got, want, places=5)
        attributes = doc["meshes"][0]["primitives"][0]["attributes"]
        weights = accessor_values(doc, binary, attributes["WEIGHTS_0"])
        self.assertAlmostEqual(sum(weights[:4]), 1.0, places=6)
        self.assertEqual(accessor_values(doc, binary, attributes["JOINTS_0"])[:4],
                         (0, 1, 0, 0))
        ibm = accessor_values(doc, binary, doc["skins"][0]["inverseBindMatrices"])
        self.assertEqual(ibm[12:16], (0.0, -1.0, 0.0, 1.0))

    def test_every_influence_of_a_sixteen_bone_vertex_is_kept(self):
        # Two JOINT/WEIGHT attributes: six used influences on the first vertex,
        # one on the second, none on the third. The heaviest come first.
        none = bytes(4)
        joints = bytes((1, 2, 3, 4, 9, 0, 0, 0)) + none, bytes((5, 6, 7, 8)) + none + none
        weights = (bytes((10, 20, 30, 40, 255, 0, 0, 0)) + none,
                   bytes((60, 50, 0, 0)) + none + none)
        first, second = rdm_mesh._influence_sets(joints, weights)
        self.assertEqual(first, (bytes((5, 6, 4, 3, 9, 0, 0, 0, 0, 0, 0, 0)),
                                 bytes((60, 50, 40, 30, 255, 0, 0, 0, 0, 0, 0, 0))))
        self.assertEqual(second, (bytes((2, 1) + (0,) * 10), bytes((20, 10) + (0,) * 10)))
        one, two = rdm_glb._normalized_weights([first[1], second[1]])
        for vertex_index in range(3):
            at = vertex_index * 4
            self.assertAlmostEqual(sum(one[at:at + 4]) + sum(two[at:at + 4]), 1.0, places=6)
        self.assertAlmostEqual(two[0], 20 / 210, places=6)
        self.assertEqual(list(one[8:]), [1.0, 0.0, 0.0, 0.0])

    def test_sets_no_vertex_uses_are_left_out(self):
        self.assertEqual(
            rdm_mesh._influence_sets([bytes((1, 2, 0, 0)), bytes(4)],
                                     [bytes((100, 155, 0, 0)), bytes(4)]),
            [(bytes((2, 1, 0, 0)), bytes((155, 100, 0, 0)))])

    def test_later_influence_sets_reach_the_glb(self):
        import types
        from array import array
        writer = rdm_glb._Writer()
        mesh = types.SimpleNamespace(
            positions=array("f", [0.0] * 3), indices=array("I", [0, 0, 0]),
            groups=[(0, 0, 3)], uvs=None, normals=None, tangents=None,
            joints=bytes((1, 2, 3, 4)), weights=bytes((60, 50, 40, 30)),
            more_influences=[(bytes((5, 0, 0, 0)), bytes((20, 0, 0, 0)))])
        attrs = rdm_glb._mesh_primitives(writer, mesh, True, [])[0]["attributes"]
        doc, binary = writer.finish()
        self.assertEqual(accessor_values(doc, binary, attrs["JOINTS_1"]), (5, 0, 0, 0))
        self.assertAlmostEqual(accessor_values(doc, binary, attrs["WEIGHTS_1"])[0], 0.1)

    def test_static_conversion_of_a_skinned_mesh_drops_the_skin(self):
        doc, _binary = rdm_glb.build(skinned_rdm(), skinned=False)
        self.assertNotIn("skins", doc)
        self.assertNotIn("JOINTS_0", doc["meshes"][0]["primitives"][0]["attributes"])

    def test_static_mesh_in_a_skinned_rdm_follows_joint_zero(self):
        # rdm.rs append pads a static mesh merged into a skinned RDM with
        # joints 0 / weights (255,0,0,0); its primitive needs the skin attrs.
        import types
        from array import array
        writer = rdm_glb._Writer()
        mesh = types.SimpleNamespace(
            positions=array("f", [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
            indices=array("I", [0, 1, 2]), groups=[(0, 0, 3)],
            uvs=None, normals=None, tangents=None, joints=None, weights=None)
        primitives = rdm_glb._mesh_primitives(writer, mesh, True, [])
        doc, binary = writer.finish()
        attrs = primitives[0]["attributes"]
        self.assertEqual(accessor_values(doc, binary, attrs["JOINTS_0"]),
                         (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
        self.assertEqual(accessor_values(doc, binary, attrs["WEIGHTS_0"]),
                         (1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
                          1.0, 0.0, 0.0, 0.0))

    def test_glb_bytes_parse_back(self):
        glb = glb_io.parse_glb(rdm_glb.build_glb(static_rdm()), strict=True)
        self.assertEqual(glb.doc["asset"]["version"], "2.0")


class UncompressedDdsTests(unittest.TestCase):
    @staticmethod
    def dds(width, height, fourcc, payload, dxgi=None):
        header = bytearray(128)
        header[:4] = b"DDS "
        struct.pack_into("<II", header, 12, height, width)
        if dxgi is None:
            struct.pack_into("<I", header, 84, fourcc)
            return bytes(header) + payload
        header[84:88] = b"DX10"
        return bytes(header) + struct.pack("<5I", dxgi, 3, 0, 1, 0) + payload

    def test_half_float_rgba_clamps_to_bytes(self):
        payload = struct.pack("<8e", 0.0, 0.5, 1.0, 2.0, -1.0, 0.25, 0.75, 1.0)
        image = dds_packed.decode_uncompressed(self.dds(2, 1, 113, payload))
        self.assertEqual(image.getpixel((0, 0)), (0, 128, 255, 255))
        self.assertEqual(image.getpixel((1, 0)), (0, 64, 191, 255))

    def test_r8g8_shows_red_and_green(self):
        image = dds_packed.decode_uncompressed(self.dds(1, 1, 0, b"\x10\x20", dxgi=49))
        self.assertEqual(image.getpixel((0, 0)), (16, 32, 0, 255))

    def test_other_formats_are_left_to_pillow(self):
        self.assertIsNone(dds_packed.decode_uncompressed(self.dds(4, 4, 0x31545844, bytes(8))))


if __name__ == "__main__":
    unittest.main()
