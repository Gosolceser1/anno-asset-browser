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

from filedb_conversion import convert_prp_to_xml, is_text_prp


class FileDbConversionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.converter = self.root / "FileDBReader.exe"
        self.converter.write_bytes(b"converter")
        self.source = self.root / "sample.prp"
        self.source.write_bytes(b"prp data")
        self.staging = self.root / "staging"
        self.staging.mkdir()

    def test_decodes_a_copy_in_staging_without_writing_next_to_source(self):
        def fake_run(command, **kwargs):
            staged_prop = Path(command[-1])
            self.assertEqual(staged_prop.parent, self.staging)
            staged_prop.with_suffix(".xml").write_text("<Prop/>", encoding="utf-8")
            return SimpleNamespace(returncode=0, stdout="", stderr="")

        with mock.patch("filedb_conversion.subprocess.run", side_effect=fake_run) as run:
            result = convert_prp_to_xml(self.converter, self.source, self.staging)

        self.assertEqual(result, self.staging / "sample.xml")
        self.assertTrue(result.is_file())
        self.assertFalse(self.source.with_suffix(".xml").exists())
        self.assertEqual(run.call_args.kwargs["cwd"], str(self.staging))
        self.assertEqual(run.call_args.kwargs["timeout"], 60)
        self.assertEqual(run.call_args.args[0], [
            str(self.converter), "fctohex", "-y", "-f",
            str(self.staging / "sample.prp"),
        ])

    def test_a_shipped_prp_is_text_and_needs_no_converter(self):
        """All 3,405 of Anno 1800: without the tool every prop was missing in Blender."""
        for data, text in ((b"<Prop><Type>Plant</>\r\n</>", True), (b"\xef\xbb\xbf <Prop>", True),
                           (b"\x08\x00\x00\x00\xfd\xff", False), (b"", False)):
            self.source.write_bytes(data)
            self.assertIs(is_text_prp(self.source), text)

    def test_missing_converter_has_path_context(self):
        with self.assertRaisesRegex(FileNotFoundError, "missing-FileDBReader"):
            convert_prp_to_xml(self.root / "missing-FileDBReader", self.source, self.staging)

    def test_timeout_has_source_path_context(self):
        timeout = subprocess.TimeoutExpired("FileDBReader.exe", 12)
        with mock.patch("filedb_conversion.subprocess.run", side_effect=timeout):
            with self.assertRaisesRegex(RuntimeError, r"timed out after 12s.*sample.prp"):
                convert_prp_to_xml(self.converter, self.source, self.staging, timeout=12)

    def test_nonzero_or_missing_xml_output_is_rejected(self):
        with mock.patch(
                "filedb_conversion.subprocess.run",
                return_value=SimpleNamespace(returncode=1, stdout="", stderr="bad prop")):
            with self.assertRaisesRegex(RuntimeError, "bad prop"):
                convert_prp_to_xml(self.converter, self.source, self.staging)


if __name__ == "__main__":
    unittest.main()
