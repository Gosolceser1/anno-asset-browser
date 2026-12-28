"""The three layouts of the games' binary tag files."""
import struct
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import filedb_tree  # noqa: E402

TAGS = {2: "Config", 3: "ProbeGrid"}
ATTRIBUTES = {0x8001: "Dimensions", 0x8002: "Name"}
# (tag to open, or attribute and its bytes, or None: close)
NODES = ((2, b""), (0x8001, b"\1\2\3\4\5"), (3, b""), (1, b""), (0x8002, b"abcdefgh"),
         None, None, None)
TREE = [("Config", [("Dimensions", b"\1\2\3\4\5"),
                    ("ProbeGrid", [("None", [("Name", b"abcdefgh")])])])]


def wide(mark):
    data = b""
    for node in NODES:
        number, held = node or (0, b"")
        data += struct.pack("<ii", len(held), number) + held + bytes(-len(held) % 8)
    places = []
    for names in (TAGS, ATTRIBUTES):
        places.append(len(data))
        data += struct.pack(f"<I{len(names)}H", len(names), *names)
        data += b"".join(name.encode() + b"\0" for name in names.values())
        data += bytes(-len(data) % 8)
    return data + struct.pack("<IIii", *places, 8, mark)


def short():
    data = b""
    for node in NODES:
        number, held = node or (0, b"")
        data += struct.pack("<H", number)
        if number >= 0x8000:
            data += bytes([len(held)]) + held
    start = len(data)
    for names in (TAGS, ATTRIBUTES):
        data += bytes([len(names)])
        data += b"".join(name.encode() + b"\0" + struct.pack("<H", number)
                         for number, name in names.items())
    return data + struct.pack("<I", start)


class FileDbTests(unittest.TestCase):
    def test_all_layouts_hold_the_same_tree(self):
        for data in (wide(-3), wide(-2), short()):
            self.assertEqual(filedb_tree.parse(data), TREE)

    def test_a_long_attribute_of_the_short_layout(self):
        held = bytes(300)
        data = struct.pack("<H", 0x8001) + b"\xac\x02" + held + struct.pack("<H", 0)
        start = len(data)
        data += b"\0" + b"\1Name\0\x01\x80" + struct.pack("<I", start)
        self.assertEqual(filedb_tree.parse(data), [("Name", held)])

    def test_children(self):
        self.assertEqual(filedb_tree.children(TREE, "Config", "ProbeGrid"), TREE[0][1][1][1])
        self.assertIsNone(filedb_tree.children(TREE, "Prop", "ProbeGrid"))

    def test_other_bytes_are_reported(self):
        for data in (b"", b"xyz", wide(-3)[:-40] + wide(-3)[-16:], b"\xff" * 64):
            with self.assertRaises(filedb_tree.BadFile):
                filedb_tree.parse(data)


if __name__ == "__main__":
    unittest.main()
