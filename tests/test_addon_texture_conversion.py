import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

import texture_conversion
from texture_conversion import PNG_SIGNATURE, convert_dds_to_png, pack_cached_image


class TextureConversionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / "texture.dds"
        self.source.write_bytes(b"dds source")
        self.texconv = self.root / "texconv.exe"
        self.texconv.write_bytes(b"converter")
        self.cache = self.root / "user-cache"

    def _successful_run(self, command, **_kwargs):
        output_dir = Path(command[command.index("-o") + 1])
        (output_dir / "texture.png").write_bytes(PNG_SIGNATURE + b"image bytes")
        return SimpleNamespace(returncode=0, stdout="", stderr="")

    def test_conversion_is_cached_outside_the_source_directory(self):
        with mock.patch("texture_conversion.subprocess.run", side_effect=self._successful_run) as run:
            output = convert_dds_to_png(self.source, self.texconv, self.cache)
            self.assertEqual(convert_dds_to_png(self.source, self.texconv, self.cache), output)

        self.assertTrue(output.is_file())
        self.assertEqual(output.parent, self.cache)
        self.assertFalse(self.source.with_suffix(".png").exists())
        self.assertEqual(self.source.read_bytes(), b"dds source")
        run.assert_called_once()

    def test_invalid_cached_png_is_rebuilt(self):
        with mock.patch("texture_conversion.subprocess.run", side_effect=self._successful_run):
            output = convert_dds_to_png(self.source, self.texconv, self.cache)
            output.write_bytes(b"broken")
            output = convert_dds_to_png(self.source, self.texconv, self.cache)

        self.assertEqual(output.read_bytes(), PNG_SIGNATURE + b"image bytes")

    def test_timeout_and_bad_converter_output_are_reported(self):
        timeout = subprocess.TimeoutExpired(str(self.texconv), 9)
        with mock.patch("texture_conversion.subprocess.run", side_effect=timeout):
            with self.assertRaisesRegex(RuntimeError, r"timed out after 9s.*texture.dds"):
                convert_dds_to_png(self.source, self.texconv, self.cache, timeout=9)

        with mock.patch(
                "texture_conversion.subprocess.run",
                return_value=SimpleNamespace(returncode=4, stdout="", stderr="bad texture")):
            with self.assertRaisesRegex(RuntimeError, "bad texture"):
                convert_dds_to_png(self.source, self.texconv, self.cache)

    def test_packing_cached_texture_is_best_effort_and_logged(self):
        class FakeImage:
            packed = False

            def pack(self):
                self.packed = True

        image = FakeImage()
        self.assertTrue(pack_cached_image(image, self.cache / "texture.png"))
        self.assertTrue(image.packed)

        class BrokenImage:
            def pack(self):
                raise RuntimeError("Blender cannot pack image")

        with mock.patch.object(texture_conversion.log, "warning") as warning:
            self.assertFalse(pack_cached_image(BrokenImage(), self.cache / "broken.png"))
        warning.assert_called_once()


if __name__ == "__main__":
    unittest.main()
