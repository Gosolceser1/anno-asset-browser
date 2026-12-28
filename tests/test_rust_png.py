"""PNG files from rust/files: Pillow reads the same pixels back."""
import io
import os
import random
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

from PIL import Image, PngImagePlugin  # noqa: E402

import rust_library  # noqa: E402
import rust_names
import rust_png  # noqa: E402


def read_back(file):
    image = Image.open(io.BytesIO(file))
    image.load()
    return image


@unittest.skipUnless(rust_library.load("files", rust_names.VERSION), "library not built")
class WrittenTests(unittest.TestCase):
    def setUp(self):
        self.random = random.Random(1)

    def check(self, image):
        with mock.patch.object(Image.Image, "save", side_effect=AssertionError("Pillow wrote it")):
            file = rust_png.written(image)
        read = read_back(file)
        self.assertEqual((read.mode, read.size), (image.mode, image.size))
        self.assertEqual(read.tobytes(), image.tobytes())
        return file

    def test_every_kind_of_content_in_every_shape(self):
        for mode, channels in rust_png._CHANNELS.items():
            for width, height in ((1, 1), (7, 5), (300, 1), (1, 300), (513, 200)):
                size = width * height * channels
                repeated = self.random.randbytes(40_000) * (size // 40_000 + 1)
                for content in (bytes(size), self.random.randbytes(size), repeated[:size],
                                bytes(at // 3 % 256 for at in range(size))):
                    with self.subTest(mode=mode, width=width, height=height):
                        self.check(Image.frombytes(mode, (width, height), content))

    def test_flat_colour_gets_small_and_noise_hardly_grows(self):
        self.assertLess(len(self.check(Image.new("RGBA", (1024, 1024), (9, 8, 7, 6)))), 30_000)
        noise = self.random.randbytes(512 * 512 * 4)
        self.assertLess(len(self.check(Image.frombytes("RGBA", (512, 512), noise))),
                        len(noise) * 1.01)


class NotesTests(unittest.TestCase):
    def test_notes_are_in_the_file_with_and_without_the_library(self):
        notes = PngImagePlugin.PngInfo()
        notes.add_text("size", "2048x1024")
        for library in (rust_library.load("files", rust_names.VERSION), None):
            with mock.patch.object(rust_library, "load", return_value=library):
                read = read_back(rust_png.written(Image.new("RGB", (3, 2), (1, 2, 3)), notes))
            self.assertEqual(read.text, {"size": "2048x1024"})
            self.assertEqual(read.getpixel((2, 1)), (1, 2, 3))

    def test_what_only_pillow_can_write_goes_to_it(self):
        image = Image.new("P", (2, 2), 1)
        self.assertEqual(read_back(rust_png.written(image)).mode, "P")


if __name__ == "__main__":
    unittest.main()
