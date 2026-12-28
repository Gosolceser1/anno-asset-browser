import os
import sys
import tempfile
import unittest

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module


def gradient(path, size=(900, 640), mode="RGB", alpha=255):
    image = Image.new(mode, size, (20, 24, 30) + ((alpha,) if mode == "RGBA" else ()))
    draw = ImageDraw.Draw(image)
    draw.rectangle((120, 120, 780, 520), fill=(190, 140, 90) + ((alpha,) if mode == "RGBA" else ()))
    image.save(path)


class RenderedPngValidationTests(unittest.TestCase):
    def test_valid_render_passes(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "ok.png")
            gradient(path)
            browser_module.AssetBrowser._validate_rendered_png(path, (900, 640))

    def test_flat_blank_render_is_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "blank.png")
            Image.new("RGB", (900, 640), (10, 10, 10)).save(path)
            with self.assertRaisesRegex(ValueError, "flat/blank"):
                browser_module.AssetBrowser._validate_rendered_png(path, (900, 640))

    def test_fully_transparent_render_is_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "empty-alpha.png")
            gradient(path, mode="RGBA", alpha=0)
            with self.assertRaisesRegex(ValueError, "fully transparent"):
                browser_module.AssetBrowser._validate_rendered_png(path, (900, 640))

    def test_wrong_resolution_is_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "small.png")
            gradient(path, size=(320, 200))
            with self.assertRaisesRegex(ValueError, "unexpected PNG size"):
                browser_module.AssetBrowser._validate_rendered_png(path, (900, 640))

    def test_truncated_png_is_rejected(self):
        with tempfile.TemporaryDirectory() as folder:
            good = os.path.join(folder, "good.png")
            broken = os.path.join(folder, "broken.png")
            gradient(good)
            with open(good, "rb") as fh:
                data = fh.read()
            with open(broken, "wb") as fh:
                fh.write(data[: len(data) // 3])
            with self.assertRaisesRegex(ValueError, "unreadable PNG"):
                browser_module.AssetBrowser._validate_rendered_png(broken, (900, 640))

    def test_size_is_clamped_like_render_model(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "clamped.png")
            gradient(path, size=(640, 480))
            browser_module.AssetBrowser._validate_rendered_png(path, (200, 100))


if __name__ == "__main__":
    unittest.main()
