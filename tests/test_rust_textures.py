"""rust/files unpacks BC7 pictures to the pixels that Pillow gives."""
import io
import random
import struct
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "app"))

import rust_library  # noqa: E402
import rust_names  # noqa: E402
import rust_textures  # noqa: E402

try:
    from PIL import Image
except ImportError:
    Image = None
MODES = 9                   # the eight of the format, and the number that is none


def dds(width, height, blocks, kind=98):
    head = bytearray(148)
    head[:4], head[84:88] = b"DDS ", b"DX10"
    struct.pack_into("<4I", head, 4, 124, 0x1007, height, width)
    struct.pack_into("<II", head, 76, 32, 4)
    struct.pack_into("<I", head, 108, 0x1000)
    struct.pack_into("<5I", head, 128, kind, 3, 0, 1, 0)
    return bytes(head) + blocks


def blocks_for(chance, width, height, mode=None):
    data = bytearray(chance.randbytes((width + 3) // 4 * ((height + 3) // 4) * 16))
    for at in range(0, len(data), 16) if mode is not None else ():
        # The mode is how many zeros stand before the first one.
        data[at] = (data[at] >> mode << mode | 1 << mode) & 0xFF if mode < 8 else 0
        data[at] = data[at] & ~((1 << mode) - 1) & 0xFF
    return bytes(data)


@unittest.skipIf(Image is None, "no Pillow")
class TextureTests(unittest.TestCase):
    def setUp(self):
        self.chance = random.Random(98)

    def _pillow(self, data):
        with Image.open(io.BytesIO(data)) as image:
            return image.convert("RGBA").tobytes()

    @unittest.skipIf(rust_library.load("files", rust_names.VERSION) is None, "no Rust library")
    def test_the_pixels_are_those_of_pillow(self):
        cases = [(256, 512, mode) for mode in range(MODES)]
        cases += [(1, 1, None), (5, 3, None), (7, 9, None), (130, 66, None), (4, 1100, None)]
        for width, height, mode in cases:
            data = dds(width, height, blocks_for(self.chance, width, height, mode),
                       self.chance.choice((98, 99)))
            with self.subTest(width=width, height=height, mode=mode):
                with mock.patch.object(Image, "open", side_effect=AssertionError):
                    image = rust_textures.opened(data)
                self.assertEqual((image.mode, image.size), ("RGBA", (width, height)))
                self.assertEqual(image.tobytes(), self._pillow(data))

    def test_pillow_gets_all_others(self):
        whole = dds(8, 8, blocks_for(self.chance, 8, 8))
        for data, limit in ((whole[:-1], None), (whole, 63), (dds(8, 8, bytes(64), 95), None),
                            (dds(0, 8, b""), None), (b"\x89PNG", None), (b"", None)):
            with self.subTest(size=len(data), limit=limit), \
                    mock.patch.object(Image, "open", return_value="Pillow"):
                self.assertEqual(rust_textures.opened(data, limit), "Pillow")

    def test_without_the_library(self):
        data = dds(8, 8, blocks_for(self.chance, 8, 8))
        with mock.patch.object(rust_library, "load", return_value=None):
            self.assertEqual(rust_textures.opened(data).convert("RGBA").tobytes(),
                             self._pillow(data))


if __name__ == "__main__":
    unittest.main()
