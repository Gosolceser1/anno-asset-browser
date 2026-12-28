"""Static mode must render an uncached complete package.

Tester report (117 Garden Temple, Orbit -> Static).  _load_cfg_package_model
passed an undefined ``png_bytes`` to the render cache, so every uncached
package ended with "static render failed: name 'png_bytes' is not defined".
"""
import io
import os
import queue
import sys
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_asset_browser as browser_module  # noqa: E402

try:
    from PIL import Image
except ImportError:  # pragma: no cover - Pillow is optional
    Image = None

CFG = "data/x/garden_temple_01.cfg"


def _png():
    out = io.BytesIO()
    Image.new("RGB", (8, 6), (90, 120, 200)).save(out, "PNG")
    return out.getvalue()


@unittest.skipIf(Image is None, "Pillow is needed to decode the rendered PNG")
class PackageStaticRenderTests(unittest.TestCase):
    def _browser(self):
        browser = object.__new__(browser_module.AssetBrowser)
        browser.__dict__.update(
            model_cache={}, queue=queue.Queue(), preview_token=1, rdm4="rdm4.exe",
            blender="blender.exe", colors={}, _dep_reports={},
            _last_dep_counts={"instances": 2, "partial": False},
            _last_dep_trace=[("cfg", CFG, 0, "ok")])
        browser._package_render_cache_paths = lambda cfg, size: None
        browser._start_asset_guid_lookup = mock.Mock()
        browser._write_package_render_cache = mock.Mock()

        def build(cfg_path, folder, **_kwargs):
            glb = os.path.join(folder, "package.glb")
            with open(glb, "wb") as fh:
                fh.write(b"glTF")
            return glb, 2, 1, 3

        def render(glb, png, size, **_kwargs):
            with open(png, "wb") as fh:
                fh.write(_png())
        browser._build_cfg_package_glb = build
        browser._render_glb_to_png = render
        return browser

    def test_uncached_package_renders_and_is_cached(self):
        browser = self._browser()
        browser._load_cfg_package_model(1, CFG, size=(8, 6), trace_id="t")
        kind, token, path, image, detail = browser.queue.get_nowait()
        self.assertEqual((kind, token, path), ("model", 1, CFG))
        self.assertIsNotNone(image, detail)
        self.assertIn("Complete 3D package", detail)
        args = browser._write_package_render_cache.call_args.args
        self.assertEqual(args[0], CFG)
        self.assertTrue(args[2].startswith(b"\x89PNG"))


if __name__ == "__main__":
    unittest.main()
