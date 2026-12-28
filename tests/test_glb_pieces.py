"""A GLB in pieces reads like the file it would be."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import glb_io  # noqa: E402
import glb_pieces  # noqa: E402

PUT = b"12345", b"", b"abcdefgh", b"xyz", b"-"


class PieceTests(unittest.TestCase):
    def setUp(self):
        self.pieces = glb_pieces.Pieces()
        self.starts = [self.pieces.put(data) for data in PUT]
        self.whole = b"12345\0\0\0abcdefghxyz\0-"

    def test_everything_begins_on_a_border(self):
        self.assertEqual(self.starts, [0, 8, 8, 16, 20])
        self.assertEqual(bytes(self.pieces), self.whole)
        self.assertEqual(len(self.pieces), len(self.whole))

    def test_a_whole_piece_is_not_copied(self):
        for start, data in zip(self.starts, PUT):
            if data:
                self.assertIs(self.pieces[start:start + len(data)], data)

    def test_any_stretch_is_that_of_the_bytes(self):
        for start in range(len(self.whole) + 2):
            for stop in range(len(self.whole) + 2):
                self.assertEqual(bytes(self.pieces[start:stop]), self.whole[start:stop])
        self.assertEqual(self.pieces[::2], self.whole[::2])

    def test_a_buffer_that_was_there(self):
        self.assertFalse(glb_pieces.Pieces())
        self.assertEqual(bytes(glb_pieces.Pieces(b"abc")), b"abc")


class GlbTests(unittest.TestCase):
    DOC = {"asset": {"version": "2.0"}, "buffers": [{"byteLength": 6}]}

    def test_written_and_opened_again(self):
        pieces = glb_pieces.Pieces(b"abcdef")
        made = glb_pieces.made(self.DOC, pieces)
        self.assertIs(glb_pieces.opened(made), made)
        self.assertIsNot(made.doc["buffers"], self.DOC["buffers"])
        data = glb_io.encode_glb(self.DOC, b"abcdef")
        self.assertEqual(glb_io.encode_glb(made.doc, made.binary), data)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder, "a.glb")
            path.write_bytes(data)
            for source in data, str(path):
                glb = glb_pieces.opened(source)
                self.assertEqual((glb.doc, bytes(glb.binary)), (self.DOC, b"abcdef\0\0"))

    def test_what_is_no_glb(self):
        with self.assertRaisesRegex(ValueError, "not a GLB file"):
            glb_pieces.opened(b"a picture")

    def test_the_name_in_a_log(self):
        self.assertEqual(glb_pieces.label("a.glb"), "a.glb")
        self.assertEqual(glb_pieces.label(glb_pieces.made({}, b"abc")), "<3 bytes in pieces>")


if __name__ == "__main__":
    unittest.main()
