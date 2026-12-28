"""fc_codec: .fc <-> cf7 without AnnoFCConverter."""
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), os.pardir,
                                "tools", "blender-addons", "io_annocfg"))
from fc_codec import FcFormatError, read_fc, write_fc  # noqa: E402


def blob(*values):
    return b"CDATA[" + struct.pack(f"<I{len(values)}i", 4 * len(values), *values) + b"]"


# Shapes from shipped files: spline SequenceIds (1800 cemetery_church.fc, where
# AnnoFCConverter stops), an empty-value field and a -1 dummy group.
FC = (b"<Dummies><i>\r\n<SequenceIds>" + blob(1040, 1010, 3001, 3004) + b"</SequenceIds>\r\n"
      b"<ValidSequenceIDs>" + blob(0) + b"</ValidSequenceIDs>\r\n"
      b"<DummyGroup>" + blob(-1, -1, -1) + b"</DummyGroup>\r\n"
      b"<Empty>" + b"CDATA[" + struct.pack("<I", 0) + b"]</Empty>\r\n"
      b"<Name>caf\xc3\xa9 ]</Name></i></Dummies>\r\n")
CF7 = (b"<Dummies><i>\r\n<SequenceIds>CDATA[16 1040 1010 3001 3004]</SequenceIds>\r\n"
       b"<ValidSequenceIDs>CDATA[4 0]</ValidSequenceIDs>\r\n"
       b"<DummyGroup>CDATA[12 -1 -1 -1]</DummyGroup>\r\n"
       b"<Empty>CDATA[0]</Empty>\r\n"
       b"<Name>caf\xc3\xa9 ]</Name></i></Dummies>\r\n")


class FcCodecTest(unittest.TestCase):
    def test_read_writes_blobs_as_converter_text(self):
        self.assertEqual(read_fc(FC), CF7)

    def test_write_packs_text_back_byte_for_byte(self):
        self.assertEqual(write_fc(CF7), FC)

    def test_blob_bytes_that_look_like_brackets_are_read_by_size(self):
        # 93 is ']' and 91 is '['; the size field, not the bracket, ends a blob.
        data = b"<a>" + blob(93, 91, 0x5d5d5d5d) + b"</a>"
        self.assertEqual(read_fc(data), b"<a>CDATA[12 93 91 1566399837]</a>")
        self.assertEqual(write_fc(read_fc(data)), data)

    def test_truncated_or_misaligned_blob_is_an_error(self):
        with self.assertRaises(FcFormatError):
            read_fc(b"<a>CDATA[\x08\x00\x00\x00\x01\x00\x00\x00]</a>")
        with self.assertRaises(FcFormatError):
            read_fc(b"<a>CDATA[\x01")

    def test_write_rejects_a_byte_count_that_does_not_match(self):
        with self.assertRaises(FcFormatError):
            write_fc(b"<a>CDATA[8 1]</a>")


if __name__ == "__main__":
    unittest.main()
