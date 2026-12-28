"""glb_io: one GLB container reader/writer for the app and the add-on."""
import json
import os
import struct
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import glb_io  # noqa: E402

DOC = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 5}]}


def legacy_encode(doc, binary):
    """The writer every module used to inline (package merge, material patch, multimesh)."""
    json_bytes = json.dumps(doc, separators=(",", ":")).encode("utf-8")
    json_bytes += b" " * ((-len(json_bytes)) % 4)
    bin_bytes = binary + b"\0" * ((-len(binary)) % 4) if binary else b""
    total = 12 + 8 + len(json_bytes) + (8 + len(bin_bytes) if bin_bytes else 0)
    out = struct.pack("<III", 0x46546C67, 2, total)
    out += struct.pack("<II", len(json_bytes), 0x4E4F534A) + json_bytes
    if bin_bytes:
        out += struct.pack("<II", len(bin_bytes), 0x004E4942) + bin_bytes
    return out


class EncodeTests(unittest.TestCase):
    def test_bytes_match_the_former_inline_writers(self):
        for binary in (b"", b"abcde", b"abcd"):
            with self.subTest(binary=binary):
                self.assertEqual(glb_io.encode_glb(DOC, binary), legacy_encode(DOC, binary))

    def test_pieces_join_to_the_same_bytes(self):
        for pieces in ([], [b"abcd"], [b"abcd", b"efghijkl"]):
            with self.subTest(pieces=pieces):
                self.assertEqual(glb_io.join_glb_pieces(DOC, pieces),
                                 glb_io.encode_glb(DOC, b"".join(pieces)))

    def test_extra_chunks_follow_bin_and_round_trip(self):
        data = glb_io.encode_glb(DOC, b"abcde", [(0x12345678, b"xyzw")])
        glb = glb_io.parse_glb(data, strict=True)
        self.assertEqual(glb.doc, DOC)
        self.assertEqual(bytes(glb.binary), b"abcde\0\0\0")
        self.assertEqual([(k, bytes(p)) for k, p in glb.extra_chunks], [(0x12345678, b"xyzw")])

    def test_atomic_write_leaves_no_temp_file(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "a.glb")
            size = glb_io.write_glb_file(path, DOC, b"abc", atomic=True)
            self.assertEqual(os.listdir(folder), ["a.glb"])
            self.assertEqual(os.path.getsize(path), size)
            self.assertTrue(glb_io.has_valid_header(path))


class ParseTests(unittest.TestCase):
    def test_lenient_parse_accepts_missing_json_and_short_chunks(self):
        data = glb_io.encode_glb(DOC, b"abcdefgh")[:-3]
        glb = glb_io.parse_glb(data)
        self.assertEqual(glb.doc, DOC)
        self.assertEqual(bytes(glb.binary), b"abcde")
        self.assertIsNone(glb_io.parse_glb(b"glTF" + bytes(8)).doc)

    def test_strict_parse_names_each_defect(self):
        good = glb_io.encode_glb(DOC, b"abcd")
        cases = {
            "truncated GLB header": good[:8],
            "bad magic": b"xxxx" + good[4:],
            "unsupported GLB version 3": good[:4] + struct.pack("<I", 3) + good[8:],
            "declared GLB size mismatch": good + b"\0",
            "GLB chunk extends past file": good[:8] + struct.pack("<I", len(good) - 2) + good[12:-2],
            "truncated GLB chunk header": (good[:8] + struct.pack("<I", len(good) + 4)
                                           + good[12:] + b"\0\0\0\0"),
            "invalid GLB JSON chunk": (
                struct.pack("<III", glb_io.GLB_MAGIC, glb_io.GLB_VERSION, 24)
                + struct.pack("<II", 4, glb_io.JSON_CHUNK) + b"{bad"),
            "GLB JSON root must be an object": (
                struct.pack("<III", glb_io.GLB_MAGIC, glb_io.GLB_VERSION, 24)
                + struct.pack("<II", 4, glb_io.JSON_CHUNK) + b"[1] "),
        }
        for message, data in cases.items():
            with self.subTest(message=message):
                with self.assertRaises(glb_io.GlbFormatError) as caught:
                    glb_io.parse_glb(data, strict=True)
                self.assertEqual(str(caught.exception), message)

    def test_has_valid_header_rejects_other_files(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "x.glb")
            with open(path, "wb") as fh:
                fh.write(b"not a GLB")
            self.assertFalse(glb_io.has_valid_header(path))
            self.assertFalse(glb_io.has_valid_header(os.path.join(folder, "missing.glb")))


if __name__ == "__main__":
    unittest.main()
