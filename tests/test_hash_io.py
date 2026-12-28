import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


class HashIoTests(unittest.TestCase):
    def test_hash_creation_does_not_hash_its_own_output_file(self):
        with tempfile.TemporaryDirectory() as folder:
            source = os.path.join(folder, "asset.bin")
            with open(source, "wb") as fh:
                fh.write(b"content")
            args = core.build_parser().parse_args(["hash", folder, "--json"])
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                result = core.cmd_hash(args, None, lambda _message: None)

            payload = json.loads(stdout.getvalue())
            with open(payload["checksum_file"], encoding="utf-8") as fh:
                rows = fh.read().splitlines()

        self.assertEqual(result, 0)
        self.assertEqual(payload["files"], 1)
        self.assertEqual(len(rows), 2)
        self.assertIn("asset.bin", rows[1])

    def test_hash_creation_reports_unreadable_file_and_returns_failure(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "blocked.txt")
            output = os.path.join(folder, "checksums.tsv")
            with open(path, "wb") as fh:
                fh.write(b"content")
            args = core.build_parser().parse_args([
                "hash", folder, "--out", output, "--json",
            ])
            stdout = io.StringIO()
            with mock.patch.object(
                    core, "_walk_tree",
                    return_value=[("blocked.txt", "blocked.txt", path)]), \
                    mock.patch.object(
                        core, "_hash_file",
                        side_effect=PermissionError("read denied")), \
                    contextlib.redirect_stdout(stdout):
                result = core.cmd_hash(args, None, lambda _message: None)

            payload = json.loads(stdout.getvalue())

        self.assertEqual(result, 1)
        self.assertEqual(payload["files"], 0)
        self.assertEqual(payload["unreadable"], 1)
        self.assertEqual(payload["unreadable_examples"][0]["path"], "blocked.txt")
        self.assertIn("read denied", payload["unreadable_examples"][0]["error"])

    def test_hash_verification_does_not_call_unreadable_files_missing(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "blocked.txt")
            checksum = os.path.join(folder, "checksums.tsv")
            with open(path, "wb") as fh:
                fh.write(b"content")
            with open(checksum, "w", encoding="utf-8") as fh:
                fh.write("algo\thash\tsize\tpath\n")
                fh.write("sha1\tdeadbeef\t7\tblocked.txt\n")
            args = core.build_parser().parse_args([
                "hash", folder, "--check", checksum, "--json",
            ])
            stdout = io.StringIO()
            with mock.patch.object(
                    core, "_walk_tree",
                    return_value=[("blocked.txt", "blocked.txt", path)]), \
                    mock.patch.object(
                        core, "_hash_file",
                        side_effect=PermissionError("read denied")), \
                    contextlib.redirect_stdout(stdout):
                result = core._hash_check(args, folder, core._selection(args), args.algo)

            payload = json.loads(stdout.getvalue())

        self.assertEqual(result, 2)
        self.assertEqual(payload["missing"], 0)
        self.assertEqual(payload["unreadable"], 1)
        self.assertFalse(payload["clean"])

    def test_invalid_checksum_size_has_file_and_line_context(self):
        with tempfile.TemporaryDirectory() as folder:
            checksum = os.path.join(folder, "bad.tsv")
            with open(checksum, "w", encoding="utf-8") as fh:
                fh.write("algo\thash\tsize\tpath\n")
                fh.write("sha1\tdeadbeef\tnot-a-size\tfile.txt\n")
            args = core.build_parser().parse_args([
                "hash", folder, "--check", checksum,
            ])

            with self.assertRaises(core.ExtractError) as raised:
                core._hash_check(args, folder, core._selection(args), args.algo)

            self.assertIn(f"invalid checksum size at {checksum}:2", str(raised.exception))


if __name__ == "__main__":
    unittest.main()
