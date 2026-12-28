"""text_preview: readable preview text for Anno's XML-with-binary-CDATA files."""
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir, "app"))
import text_preview  # noqa: E402


def blob(fmt, *values):
    data = struct.pack(fmt, *values)
    return b"CDATA[" + struct.pack("<I", len(data)) + data + b"]"


# Shapes from 1800 excavator_dust_01.rdp: u16 frame numbers, RGBA bytes.
RDP = (b"<FrameCount>41</>\r\n<P_Starts>" + blob("<3H", 40, 40, 39) + b"</>\r\n"
       b"<T_Colors>" + blob("<4B", 255, 255, 255, 0) + b"</>\r\n")


class TextPreviewTest(unittest.TestCase):
    def test_rdp_blobs_shown_as_size_and_hex(self):
        text, note = text_preview.readable("x/dust.rdp", RDP)
        self.assertEqual(text, "<FrameCount>41</>\r\n<P_Starts>CDATA[6 bytes: 28 00 28 00 27 00]</>\r\n"
                               "<T_Colors>CDATA[4 bytes: ff ff ff 00]</>\r\n")
        self.assertIn("2 binary CDATA field(s)", note)

    def test_fc_blobs_shown_as_int32_cf7(self):
        text, note = text_preview.readable("x/a.fc", b"<S>" + blob("<2i", 1000, -1) + b"</S>")
        self.assertEqual(text, "<S>CDATA[8 1000 -1]</S>")
        self.assertIn("int32", note)

    def test_fc_that_is_not_int32_falls_back_to_hex(self):
        text, _note = text_preview.readable("x/a.fc", b"<S>" + blob("<3B", 1, 2, 3) + b"</S>")
        self.assertEqual(text, "<S>CDATA[3 bytes: 01 02 03]</S>")

    def test_unframed_cdata_is_left_alone(self):
        raw = b"<a>CDATA[not a blob]</a>"
        self.assertEqual(text_preview.readable("x/a.xml", raw), (raw.decode(), ""))

    def test_sniff(self):
        self.assertTrue(text_preview.looks_like_text(RDP))
        self.assertTrue(text_preview.looks_like_text("<a>café</a>".encode()))
        self.assertFalse(text_preview.looks_like_text(b"DDS |\x00\x00\x00\x07\x10"))
        self.assertFalse(text_preview.looks_like_text(b""))

    def test_sniff_accepts_cp1252_text(self):
        # 117 cloth.fx: a shader comment with a cp1252 copyright sign.
        self.assertTrue(text_preview.looks_like_text(b"// \xa9 Ubisoft\r\nfloat4 a;"))

    def test_sniff_renders_a_blob_that_crosses_the_window(self):
        count = text_preview.SNIFF_BYTES
        big = b"<P>" + blob(f"<{count}H", *([0] * count)) + b"</P>"
        self.assertTrue(text_preview.looks_like_text(big))

    def test_limit_cuts_after_blobs_are_rendered(self):
        raw = b"<P>" + blob("<4B", 1, 2, 3, 4) + b"</P>"
        text, note = text_preview.readable("x/a.rdp", raw, limit=12)
        self.assertEqual(text, "<P>CDATA[4 b")
        self.assertIn("first 12 bytes", note)

    def test_utf8_with_a_few_broken_bytes_stays_utf8(self):
        # 1800 texts_chinese.xml: UTF-8 text with stray invalid bytes.
        raw = "<t>中文文本</t>".encode() + b"\xff"
        self.assertTrue(text_preview.readable("x/t.xml", raw)[0].startswith("<t>中文"))

    def test_non_utf8_text_decodes_as_cp1252(self):
        text, _note = text_preview.readable("x/a.rdp", b"<n>caf\xe9</n>")
        self.assertEqual(text, "<n>café</n>")


if __name__ == "__main__":
    unittest.main()
