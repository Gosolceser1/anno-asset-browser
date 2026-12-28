"""RDMs rdm4 refused in shipped 117 data are prepared so it can read them.

- ui/placeholder anchor.rdm / walking_person.rdm: another exporter's layout
  (root last, backward pointers, no export info, 80-byte mesh and 52-byte
  material records). relayout_for_rdm4 rewrites it.
- egypt ship_01 (5 LODs): one skeleton record with a null joint pointer.
  drop_empty_skeletons removes the table.
Both were checked on the real files: they convert, bounds equal the stored
bounds, every face agrees with its vertex normals.
"""
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "app"))

import rdm_multimesh  # noqa: E402

VERTICES = struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0)


def _u32(data, offset):
    return int.from_bytes(data[offset:offset + 4], "little")


class _Writer:
    """Appends ``count, stride, payload`` blocks and returns payload addresses."""

    def __init__(self, root_pointer_slot=True):
        self.data = bytearray(b"RDM\x01" + struct.pack("<4I", 0x14, 0, 4, 0))

    def block(self, count, stride, payload):
        self.data += struct.pack("<2I", count, stride)
        at = len(self.data)
        self.data += payload
        return at


def _placeholder_layout():
    """Children first, root last, as the 117 UI placeholders are written."""
    w = _Writer()
    name = w.block(6, 1, b"Anchor")
    material_name = w.block(4, 1, b"Iron")
    mesh_name = w.block(1, 28, struct.pack("<I", name) + bytes(24))
    vertices = w.block(3, 12, VERTICES)
    indices = w.block(3, 2, struct.pack("<3H", 0, 1, 2))
    ranges = w.block(1, 28, struct.pack("<3I", 0, 3, 0) + bytes(16))
    meta = w.block(1, 80, struct.pack("<7I", mesh_name, 0, 0, vertices, indices, ranges,
                                      0xFFFFFFFF) + struct.pack("<6f", 0, 0, 0, 1, 1, 0)
                   + bytes(28))
    material = w.block(1, 52, struct.pack("<3I", material_name, 0, 0xFFFFFFFF)
                       + bytes(36) + struct.pack("<I", 1))
    materials = w.block(1, 28, struct.pack("<I", material) + bytes(24))
    root = w.block(1, 52, struct.pack("<3I", 0, meta, materials) + bytes(40))
    w.data[0x10:0x14] = struct.pack("<I", root)
    return bytes(w.data)


class RelayoutTests(unittest.TestCase):
    def setUp(self):
        self.out = rdm_multimesh.relayout_for_rdm4(_placeholder_layout())

    def test_root_at_0x1c_with_export_info_after_it(self):
        out = self.out
        self.assertEqual(_u32(out, 0x10), 0x1C)
        self.assertEqual((_u32(out, 0x14), _u32(out, 0x18)), (1, 52))
        export = _u32(out, 0x1C)
        self.assertEqual(export, 0x1C + 52 + 8)
        self.assertEqual(_u32(out, export - 4), 72)
        profile = _u32(out, export + 4)
        self.assertEqual(out[profile:profile + _u32(out, profile - 8)], b"Model_Default")

    def test_records_resized_and_data_kept(self):
        out = self.out
        meta = _u32(out, 0x1C + 4)
        self.assertEqual(_u32(out, meta - 4), 92)
        vertices = _u32(out, meta + 12)
        self.assertEqual(out[vertices:vertices + 36], VERTICES)
        bounds = struct.unpack_from("<6f", out, meta + 28)
        self.assertEqual(bounds, (0, 0, 0, 1, 1, 0))
        name = _u32(out, _u32(out, meta))
        self.assertEqual(out[name:name + 6], b"Anchor")
        material = _u32(out, _u32(out, 0x1C + 8))
        self.assertEqual(_u32(out, material - 4), 48)
        self.assertEqual(out[_u32(out, material):_u32(out, material) + 4], b"Iron")

    def test_every_pointer_points_forward(self):
        out = self.out
        meta = _u32(out, 0x1C + 4)
        pointers = [(0x1C + 4 * i, _u32(out, 0x1C + 4 * i)) for i in range(3)]
        pointers += [(meta + 4 * i, _u32(out, meta + 4 * i)) for i in (0, 3, 4, 5)]
        for at, target in pointers:
            if target:
                self.assertGreater(target, at)

    def test_standard_layout_is_returned_untouched(self):
        standard = self.out
        self.assertIs(rdm_multimesh.relayout_for_rdm4(standard), standard)
        self.assertIs(rdm_multimesh.prepare_for_rdm4(b"not an rdm"), b"not an rdm")


class EmptySkeletonTests(unittest.TestCase):
    @staticmethod
    def _with_skeleton(joint_pointer):
        data = bytearray(b"RDM\x01" + struct.pack("<4I", 0x14, 0, 4, 0x1C))
        data += struct.pack("<2I", 1, 52) + bytes(52)
        skin = len(data) + 8
        data += struct.pack("<2I", 1, 32) + struct.pack("<I", joint_pointer) + bytes(28)
        data[0x1C + 12:0x1C + 16] = struct.pack("<I", skin)
        return bytes(data)

    def test_null_joint_table_is_dropped(self):
        out = rdm_multimesh.drop_empty_skeletons(self._with_skeleton(0))
        self.assertEqual(_u32(out, 0x1C + 12), 0)

    def test_real_skeleton_is_kept(self):
        data = self._with_skeleton(0x60)
        self.assertIs(rdm_multimesh.drop_empty_skeletons(data), data)


if __name__ == "__main__":
    unittest.main()
