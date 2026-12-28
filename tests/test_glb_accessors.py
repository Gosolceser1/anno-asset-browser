"""Reading a GLB's numbers, and which joints move a vertex."""
import struct
import sys
import unittest
from array import array
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import corner_bones  # noqa: E402
import glb_accessors  # noqa: E402


def reader(binary, *accessors, stride=None):
    """The Accessors of a file with one view over *binary*."""
    view = {"byteLength": len(binary), **({"byteStride": stride} if stride else {})}
    return glb_accessors.Accessors(
        [{"bufferView": 0, "count": 2, "type": "SCALAR", **own} for own in accessors],
        [view], binary)


class AccessorTests(unittest.TestCase):
    def test_values_close_together_and_apart(self):
        packed = struct.pack("<4f", 1.0, 2.0, 3.0, 4.0)
        near = reader(packed, {"componentType": 5126, "type": "VEC2"})
        self.assertEqual(near(0), [(1.0, 2.0), (3.0, 4.0)])
        self.assertIs(near(0), near(0))
        self.assertEqual(near.decoded, 1)
        apart = reader(packed, {"componentType": 5126}, stride=8)
        self.assertEqual(apart(0), [(1.0,), (3.0,)])
        self.assertEqual(apart.single(0), array("f", [1.0, 3.0]))

    def test_shares_of_the_largest_number(self):
        read = reader(struct.pack("<4b", -128, 127, 0, -64),
                      {"componentType": 5120, "type": "VEC2", "normalized": True})
        self.assertEqual(read(0), [(-1.0, 1.0), (0.0, -64 / 127.0)])

    def test_numbers_of_corners(self):
        read = reader(struct.pack("<3H", 7, 65535, 2), {"componentType": 5123, "count": 3})
        self.assertEqual(read.single(0), array("H", [7, 65535, 2]))

    def test_columns_of_values(self):
        packed = struct.pack("<4f", 1.0, 2.0, 3.0, 4.0)
        near = reader(packed, {"componentType": 5126, "type": "VEC2"})
        self.assertEqual(near.columns(0), [array("f", [1.0, 3.0]), array("f", [2.0, 4.0])])
        self.assertIs(near.columns(0), near.columns(0))
        self.assertEqual((near.decoded, near.count(0)), (1, 2))
        apart = reader(packed, {"componentType": 5126}, stride=8)
        self.assertEqual(apart.columns(0), [array("f", [1.0, 3.0])])
        colours = reader(bytes((0, 255, 51, 102)), {
            "componentType": 5121, "type": "VEC2", "normalized": True})
        self.assertEqual(colours.stored(0), array("B", (0, 255, 51, 102)))
        self.assertEqual(colours.columns(0), [array("f", [0.0, 0.2]), array("f", [1.0, 0.4])])

    def test_an_accessor_past_the_end(self):
        read = reader(b"\0" * 4, {"componentType": 5123, "count": 3})
        with self.assertRaisesRegex(ValueError, "accessor 0 needs 6 bytes; buffer has 4"):
            read(0)
        with self.assertRaisesRegex(ValueError, "accessor 0 needs 6 bytes; buffer has 4"):
            read.single(0)

    def test_one_without_bytes_is_zeros(self):
        read = glb_accessors.Accessors(
            [{"componentType": 5126, "type": "VEC3", "count": 2}], [], b"")
        self.assertEqual(read(0), [(0.0, 0.0, 0.0)] * 2)
        self.assertEqual(read.columns(0), [array("f", [0.0, 0.0])] * 3)


class BoneTests(unittest.TestCase):
    @staticmethod
    def bones(joints, weights, offset=0):
        """Of one vertex, with a set of four after the other."""
        attributes, values = {}, []
        for number, pair in enumerate(zip(joints, weights)):
            for name, row in zip(("JOINTS", "WEIGHTS"), pair):
                attributes[f"{name}_{number}"] = len(values)
                values.append([row])
        return corner_bones.of_vertices(attributes, values.__getitem__, (0,), offset)[0]

    def test_the_heaviest_first_and_together_one(self):
        joints, weights = self.bones([(1, 2, 3, 0)], [(0.25, 0.5, 0.25, 0.0)], offset=10)
        self.assertEqual((joints, weights), ((12, 11, 13, 10), (0.5, 0.25, 0.25, 0.0)))

    def test_more_than_four_and_the_same_joint_twice(self):
        joints, weights = self.bones(
            [(1, 2, 3, 4), (5, 1, 0, 0)], [(0.2, 0.2, 0.1, 0.1), (0.1, 0.3, 0.0, 0.0)])
        self.assertEqual(joints, (1, 2, 3, 4, 5))
        self.assertAlmostEqual(weights[0], 0.5)
        self.assertAlmostEqual(sum(weights), 1.0)

    def test_nothing_moves_it(self):
        still = (3, 3, 3, 3), (1.0, 0.0, 0.0, 0.0)
        self.assertEqual(self.bones([(1, 2, 3, 0)], [(0.0,) * 4], offset=3), still)
        self.assertEqual(corner_bones.of_vertices({}, None, (0,), 3), {0: still})

    def test_equal_ones_are_one_record(self):
        values = [[(1, 0, 0, 0)] * 2, [(1.0, 0.0, 0.0, 0.0)] * 2]
        found = corner_bones.of_vertices(
            {"JOINTS_0": 0, "WEIGHTS_0": 1}, values.__getitem__, (0, 1), 5)
        self.assertIs(found[0], found[1])


if __name__ == "__main__":
    unittest.main()
