import os
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ADDON_DIR = os.path.join(ROOT, "tools", "blender-addons", "io_annocfg")
sys.path.insert(0, ADDON_DIR)

import file_ops
from file_ops import (
    atomic_replace_file, atomic_write_bytes, atomic_write_text, atomic_write_xml,
    export_file_atomically)


class AddonFileOperationTests(unittest.TestCase):
    def test_atomic_text_and_xml_writes_publish_complete_documents(self):
        with tempfile.TemporaryDirectory() as folder:
            text_target = Path(folder) / "feedback.cf7"
            xml_target = Path(folder) / "model.cfg"
            text_target.write_text("old", encoding="utf-8")
            tree = ET.ElementTree(ET.Element("Config", {"Name": "model"}))

            atomic_write_text("new", text_target, encoding="utf-8")
            atomic_write_xml(tree, xml_target)

            self.assertEqual(text_target.read_text(encoding="utf-8"), "new")
            self.assertEqual(ET.parse(xml_target).getroot().attrib["Name"], "model")
            self.assertEqual(list(Path(folder).glob("*.tmp")), [])

    def test_failed_atomic_write_preserves_existing_target_and_cleans_stage(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / "model.cfg"
            target.write_bytes(b"original")

            with mock.patch.object(file_ops.os, "replace",
                                   side_effect=PermissionError("locked")):
                with self.assertRaisesRegex(PermissionError, "locked"):
                    atomic_write_bytes(b"replacement", target)

            self.assertEqual(target.read_bytes(), b"original")
            self.assertEqual(list(Path(folder).glob("*.tmp")), [])

    def test_atomic_replace_replaces_only_after_source_exists(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "generated.rdm"
            target = Path(folder) / "model.rdm"
            source.write_bytes(b"new")
            target.write_bytes(b"old")

            result = atomic_replace_file(source, target)

            self.assertEqual(result, target)
            self.assertEqual(target.read_bytes(), b"new")
            self.assertEqual(list(Path(folder).glob("*.tmp")), [])

    def test_missing_source_preserves_existing_target(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "missing.rdm"
            target = Path(folder) / "model.rdm"
            target.write_bytes(b"original")

            with self.assertRaises(FileNotFoundError):
                atomic_replace_file(source, target)

            self.assertEqual(target.read_bytes(), b"original")
            self.assertEqual(list(Path(folder).glob("*.tmp")), [])

    def test_empty_source_preserves_existing_target(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "empty.rdm"
            target = Path(folder) / "model.rdm"
            source.write_bytes(b"")
            target.write_bytes(b"original")

            with self.assertRaisesRegex(ValueError, "generated output is empty"):
                atomic_replace_file(source, target)

            self.assertEqual(target.read_bytes(), b"original")
            self.assertEqual(list(Path(folder).glob("*.tmp")), [])

    def test_failed_export_preserves_target_and_cleans_staging_folder(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder) / "model.rdm"
            target.write_bytes(b"original")

            def fail_export(staged):
                staged.write_bytes(b"partial")
                raise RuntimeError("converter failed")

            with self.assertRaisesRegex(RuntimeError, "converter failed"):
                export_file_atomically(target, fail_export)

            self.assertEqual(target.read_bytes(), b"original")
            self.assertEqual(list(Path(folder).iterdir()), [target])


if __name__ == "__main__":
    unittest.main()
