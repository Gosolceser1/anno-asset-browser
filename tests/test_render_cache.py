import io
import os
import sys
import tempfile
import unittest
from unittest import mock

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser


class RenderCacheTests(unittest.TestCase):
    def test_package_render_cache_round_trip(self):
        browser = object.__new__(anno_asset_browser.AssetBrowser)
        browser._asset_cache_fingerprint = "fingerprint"
        browser.rdm4 = ""
        browser.texconv = ""
        browser.colors = {"bg": "#202020"}
        browser._validate_rendered_png = staticmethod(lambda _path, _size: None)
        image = Image.new("RGB", (640, 480))
        pixels = image.load()
        for y in range(480):
            for x in range(640):
                pixels[x, y] = (x % 255, y % 255, (x + y) % 255)
        stream = io.BytesIO()
        image.save(stream, format="PNG")
        with tempfile.TemporaryDirectory() as folder, \
                mock.patch.object(anno_asset_browser, "_cache_folder",
                                  return_value=folder):
            browser._write_package_render_cache(
                "data/example/building.cfg", (640, 480), stream.getvalue(),
                "detail text", ["data/example/building.cfg"])
            paths = browser._package_render_cache_paths(
                "data/example/building.cfg", (640, 480))
            self.assertIsNotNone(paths)
            loaded = browser._read_package_render_cache(*paths, (640, 480))
        self.assertIsNotNone(loaded)
        loaded_image, detail, package_cfgs = loaded
        self.assertEqual(loaded_image.size, (640, 480))
        self.assertEqual(detail, "detail text")
        self.assertEqual(package_cfgs, ["data/example/building.cfg"])


if __name__ == "__main__":
    unittest.main()
