import json
import os
import struct
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(__file__)), "app"))

import rdm_multimesh as mm  # noqa: E402


def fake_rdm(meta_rows):
    """Minimal RDM: header container at 0x14 pointing at a Meta container."""
    size = 92
    data = bytearray(b"RDM\x01" + b"\0" * 0x10)
    data += struct.pack("<II", 1, 48)          # header container (count, size)
    header_row = len(data)
    data += b"\0" * 48
    meta_container = len(data)
    data += struct.pack("<II", len(meta_rows), size)
    for value in meta_rows:
        data += struct.pack("<I", value) + b"\0" * (size - 4)
    struct.pack_into("<I", data, header_row + 4, meta_container + 8)
    return bytes(data), meta_container


def write_glb(path, doc, binary):
    mm._write_glb(path, doc, binary)


def piece_doc(material, materials, vertex_count):
    return {
        "asset": {"version": "2.0"},
        "buffers": [{"byteLength": 16}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 16}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": vertex_count, "type": "VEC3"},
            {"bufferView": 0, "componentType": 5123, "count": 3, "type": "SCALAR"},
        ],
        "materials": [{} for _ in range(materials)],
        "meshes": [{"primitives": [
            {"attributes": {"POSITION": 0}, "indices": 1, "material": material}]}],
    }


class MetaSplitTests(unittest.TestCase):
    def test_single_meta_is_left_alone(self):
        data, _ = fake_rdm([7])
        self.assertEqual(mm.meta_count(data), 1)
        self.assertEqual(mm.split_meta_records(data), [data])

    def test_each_piece_holds_one_meta_row(self):
        data, container = fake_rdm([11, 22, 33])
        self.assertEqual(mm.meta_count(data), 3)
        pieces = mm.split_meta_records(data)
        self.assertEqual(len(pieces), 3)
        for piece, expected in zip(pieces, (11, 22, 33)):
            self.assertEqual(struct.unpack_from("<I", piece, container)[0], 1)
            self.assertEqual(struct.unpack_from("<I", piece, container + 8)[0], expected)
            self.assertEqual(len(piece), len(data))

    def test_piece_keeps_only_its_own_skeleton_record(self):
        data, container = fake_rdm([11, 22])
        data = bytearray(data)
        size = struct.unpack_from("<I", data, container + 4)[0]
        # second mesh uses skeleton 1; append a two-record skin container
        struct.pack_into("<I", data, container + 8 + size + mm._MESH_SKELETON, 1)
        skin = len(data)
        data += struct.pack("<II", 2, 4) + struct.pack("<II", 0xAAAA, 0xBBBB)
        struct.pack_into("<I", data, 0x1C + 12, skin + 8)
        pieces = mm.split_meta_records(bytes(data))
        for piece, expected in zip(pieces, (0xAAAA, 0xBBBB)):
            self.assertEqual(struct.unpack_from("<I", piece, skin)[0], 1)
            self.assertEqual(struct.unpack_from("<I", piece, skin + 8)[0], expected)
            self.assertEqual(struct.unpack_from(
                "<I", piece, container + 8 + mm._MESH_SKELETON)[0], 0)

    def test_non_rdm_is_not_split(self):
        self.assertEqual(mm.meta_count(b"not an rdm at all" * 4), 0)


class MergeTests(unittest.TestCase):
    def test_merge_keeps_every_primitive_and_longest_material_list(self):
        with tempfile.TemporaryDirectory() as folder:
            a = os.path.join(folder, "a.glb")
            b = os.path.join(folder, "b.glb")
            out = os.path.join(folder, "out.glb")
            write_glb(a, piece_doc(0, 1, 4), b"A" * 16)
            write_glb(b, piece_doc(2, 3, 5), b"B" * 16)
            mm.merge_glbs([a, b], out)
            doc, binary = mm._read_glb(out)
        primitives = doc["meshes"][0]["primitives"]
        self.assertEqual(len(primitives), 2)
        self.assertEqual(len(doc["materials"]), 3)
        self.assertEqual(sorted(p["material"] for p in primitives), [0, 2])
        counts = sorted(doc["accessors"][p["attributes"]["POSITION"]]["count"]
                        for p in primitives)
        self.assertEqual(counts, [4, 5])
        self.assertEqual(doc["buffers"][0]["byteLength"], len(binary))
        self.assertIn(b"A" * 16, binary)
        self.assertIn(b"B" * 16, binary)

    def test_merge_remaps_joints_of_a_piece_with_its_own_joint_order(self):
        def skinned(material, materials, names, joints):
            doc = piece_doc(material, materials, 2)
            doc["nodes"] = [{"name": n} for n in names]
            doc["skins"] = [{"joints": list(range(len(names)))}]
            doc["bufferViews"].append({"buffer": 0, "byteOffset": 16, "byteLength": 8})
            doc["accessors"].append({"bufferView": 1, "componentType": 5121,
                                     "count": 2, "type": "VEC4"})
            doc["buffers"][0]["byteLength"] = 24
            doc["meshes"][0]["primitives"][0]["attributes"]["JOINTS_0"] = 2
            return doc, b"\0" * 16 + bytes(joints)
        with tempfile.TemporaryDirectory() as folder:
            a = os.path.join(folder, "a.glb")
            b = os.path.join(folder, "b.glb")
            out = os.path.join(folder, "out.glb")
            write_glb(a, *skinned(1, 2, ["root", "tail", "head"], [0, 1, 2, 0] * 2))
            write_glb(b, *skinned(0, 1, ["Head", "root", "tail"], [0, 1, 2, 0] * 2))
            mm.merge_glbs([a, b], out)
            doc, binary = mm._read_glb(out)
        prim = [p for p in doc["meshes"][0]["primitives"] if p["material"] == 0][0]
        acc = doc["accessors"][prim["attributes"]["JOINTS_0"]]
        view = doc["bufferViews"][acc["bufferView"]]
        start = view.get("byteOffset", 0)
        self.assertEqual(list(binary[start:start + 4]), [2, 0, 1, 2])

    def test_run_rdm4_converts_each_piece_and_merges(self):
        data, _ = fake_rdm([1, 2])
        calls = []

        class Result:
            returncode = 0

        def runner(command):
            calls.append(command)
            out = command[command.index("-o") + 1]
            write_glb(out, piece_doc(0, 1, 3), b"\0" * 16)
            return Result()

        with tempfile.TemporaryDirectory() as folder:
            source = os.path.join(folder, "model.rdm")
            glb = os.path.join(folder, "model.glb")
            with open(source, "wb") as fh:
                fh.write(data)
            result, pieces = mm.run_rdm4(["rdm4", "-i", source, "-o", glb], runner)
            doc, _ = mm._read_glb(glb)
            leftovers = [n for n in os.listdir(folder) if "_meta" in n]
        self.assertEqual(pieces, 2)
        self.assertEqual(len(calls), 2)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(len(doc["meshes"][0]["primitives"]), 2)
        self.assertEqual(leftovers, [])


def _skinned_rdm(names):
    """A minimal little-endian RDM: root -> one skeleton -> joints *names*."""
    out = bytearray(b"RDM\x01" + (0x14).to_bytes(4, "little") + bytes(0x14))

    def block(count, stride, payload):
        out.extend(count.to_bytes(4, "little") + stride.to_bytes(4, "little"))
        at = len(out)
        out.extend(payload)
        return at

    name_at = [block(len(raw), 1, raw) for raw in names]
    joints = block(len(names), 36, b"".join(
        at.to_bytes(4, "little") + bytes(28) + (0xFFFFFFFF).to_bytes(4, "little")
        for at in name_at))
    skin = block(1, 8, joints.to_bytes(4, "little") + bytes(4))
    root = block(1, 20, bytes(12) + skin.to_bytes(4, "little") + bytes(4))
    out[0x10:0x14] = root.to_bytes(4, "little")
    return bytes(out)


def _joint_names(data):
    u32 = lambda at: int.from_bytes(data[at:at + 4], "little")
    joints = u32(u32(u32(0x10) + 12))
    names = []
    for index in range(u32(joints - 8)):
        at = u32(joints + index * 36)
        names.append(data[at:at + u32(at - 8)].decode("utf-8"))
    return names


class Utf8JointNameTests(unittest.TestCase):
    def test_latin1_trunk_joints_become_utf8(self):
        # 1800 elephant_lod0: "R\xfc\xdfel_0" stopped rdm4 with Utf8Error.
        data = _skinned_rdm([b"Bip01", b"R\xfc\xdfel_0", b"R\xfc\xdfel_Nub"])
        fixed = mm.utf8_joint_names(data)
        self.assertEqual(_joint_names(fixed), ["Bip01", "R\u00fc\u00dfel_0", "R\u00fc\u00dfel_Nub"])
        self.assertEqual(fixed[:len(data)][:0x1C], data[:0x1C])

    def test_utf8_names_leave_the_file_alone(self):
        data = _skinned_rdm([b"Bip01", "R\u00fc\u00dfel_0".encode("utf-8")])
        self.assertIs(mm.utf8_joint_names(data), data)

    def test_prepare_for_rdm4_runs_it(self):
        data = _skinned_rdm([b"R\xfc\xdfel_0"])
        self.assertEqual(_joint_names(mm.prepare_for_rdm4(data)), ["R\u00fc\u00dfel_0"])


if __name__ == "__main__":
    unittest.main()
