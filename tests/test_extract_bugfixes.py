import os
import struct
import sys
import tempfile
import threading
import time
import unittest
import zlib
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "app"))

import anno_rda_extract as core


def make_selection(**kw):
    args = dict(include=[], exclude=[], ext=None, skip_ext=None, min_size=None,
                max_size=None, archives=[], skip_archives=[])
    args.update(kw)
    return core.Selection(**args)


def make_extractor(out, sel=None, **kw):
    kw.setdefault("stats", False)
    kw.setdefault("check_space", False)
    return core.Extractor(out, sel or make_selection(), core.Journal(),
                          core.Progress(quiet=True), **kw)


class CopyToSizeCheckTests(unittest.TestCase):
    def test_uncompressed_size_mismatch_is_corrupt(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(tmp)
            reader = core.Reader(data=b"x" * 100)
            entry = core.Entry("a.bin", 0, 10, 20, 0, False)
            target = os.path.join(tmp, "a.bin")
            with self.assertRaises(core.Corrupt):
                ex._copy_to(reader, entry, target)
            self.assertFalse(os.path.exists(target))
            self.assertEqual(os.listdir(tmp), [])

    def test_uncompressed_matching_size_copies(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(tmp)
            reader = core.Reader(data=b"0123456789")
            entry = core.Entry("a.bin", 2, 5, 5, 0, False)
            target = os.path.join(tmp, "a.bin")
            ex._copy_to(reader, entry, target)
            with open(target, "rb") as fh:
                self.assertEqual(fh.read(), b"23456")


class InflateBombTests(unittest.TestCase):
    def test_oversized_stream_rejected_without_full_inflate(self):
        bomb = zlib.compress(b"\0" * (8 * 1024 * 1024))
        with mock.patch.object(core.zlib, "decompress",
                               side_effect=AssertionError("unbounded decompress")):
            with self.assertRaises(core.Corrupt):
                core.inflate(bomb, 16, "bomb")

    def test_exact_and_short(self):
        data = b"hello world" * 10
        self.assertEqual(core.inflate(zlib.compress(data), len(data), "ok"), data)
        with self.assertRaises(core.Corrupt):
            core.inflate(zlib.compress(data), len(data) + 1, "short")
        with self.assertRaises(core.Corrupt):
            core.inflate(b"not zlib", 4, "junk")


def bare_index(buf):
    idx = object.__new__(core.Index)
    idx.path = "test.db"
    idx.buf = buf
    idx.size = len(buf)
    return idx


class TruncatedIndexTests(unittest.TestCase):
    def test_table_ids_past_end(self):
        buf = struct.pack("<I", 100) + b"\0" * 8
        with self.assertRaises(core.Corrupt):
            bare_index(buf)._table(0, "tag")

    def test_walk_attribute_past_end(self):
        # frame open (id 1), then an attribute claiming 64 B with only 4 present
        buf = struct.pack("<II", 0, 1) + struct.pack("<II", 64, 0x8001) + b"abcd"
        with self.assertRaises(core.Corrupt):
            bare_index(buf)._walk(lambda frame, parent: False)

    def test_short_attribute_payload_is_corrupt(self):
        idx = bare_index(b"")
        idx.tags = {"FileMap": 5}
        idx.attrs = {"FileName": 0x8001, "Position": 0x8002}

        def fake_walk(on_end):
            frame = {"id": 1, "key": None, "extra": None,
                     "attrs": {0x8001: "a".encode("utf-16-le"), 0x8002: b"\1\2"}}
            on_end(frame, {"id": 5})

        idx._walk = fake_walk
        with self.assertRaises(core.Corrupt):
            idx.records()


class FailFastThreadedTests(unittest.TestCase):
    def test_fail_fast_cancels_pending_work(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(tmp, jobs=2, fail_fast=True)
            calls = []
            lock = threading.Lock()

            def fake_write(pool, entry):
                with lock:
                    calls.append(entry.path)
                time.sleep(0.01)
                return ("fail", entry, "boom")

            ex._write_one = fake_write
            entries = [core.Entry(f"f{i}.bin", 0, 1, 1, 0, False) for i in range(2000)]
            arch = core.Archive("a.rda")
            arch.entries = {e.path: e for e in entries}
            with self.assertRaises(core.ExtractError):
                ex._write_entries(arch, lambda: core.Reader(data=b"x"))
            self.assertLess(len(calls), 500)


class SizeFilterTests(unittest.TestCase):
    def test_write_entries_filters_on_raw_size(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(tmp, sel=make_selection(min_size=100), jobs=1)
            seen = []
            ex._write_one = lambda pool, e: (seen.append(e.path), ("skip", e, None))[1]
            arch = core.Archive("a.rda")
            arch.entries = {"big": core.Entry("big", 0, 10, 1000, 0, True),
                            "small": core.Entry("small", 0, 500, 50, 0, True)}
            ex._write_entries(arch, lambda: core.Reader(data=b"x"))
            self.assertEqual(seen, ["big"])


class A7MMemberTests(unittest.TestCase):
    def _run(self, sel):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "a7m")
            ex = make_extractor(tmp, sel=sel, a7m_dir=out)
            container = core.Entry("data/isl.a7m", 0, 1, 1, 0, False)
            arch = core.Archive("a.rda")
            arch.entries = {"data/isl.a7m": container}
            nested = core.Archive("data/isl.a7m")
            nested.entries = {"gamedata.data": core.Entry("gamedata.data", 0, 3, 3, 0, False)}
            real_open = open
            opened = []

            def spy_open(path, mode="r", *a, **k):
                if "w" in mode:
                    opened.append(path)
                return real_open(path, mode, *a, **k)

            with mock.patch.object(core, "parse_rda", return_value=nested), \
                    mock.patch.object(core, "entry_bytes", return_value=b"abc"), \
                    mock.patch("builtins.open", spy_open):
                ex._unpack_a7m(arch, lambda: core.Reader(data=b"x"))
            target = os.path.join(out, "data", "isl.a7m", "gamedata.data")
            written = os.path.isfile(target)
            files = [n for _b, _d, fs in os.walk(out) for n in fs]
            return ex, written, opened, target, files

    def test_files_from_selected_container_keeps_members(self):
        sel = make_selection(files_from={"data/isl.a7m"})
        ex, written, opened, target, files = self._run(sel)
        self.assertTrue(written)
        self.assertEqual(ex.a7m_members, 1)
        self.assertNotIn(target, opened)  # written via a temp file
        self.assertEqual(files, ["gamedata.data"])

    def test_include_selected_container_keeps_members(self):
        ex, written, *_ = self._run(make_selection(include=["*.a7m"]))
        self.assertTrue(written)

    def test_exclude_still_applies_to_members(self):
        ex, written, *_ = self._run(make_selection(exclude=["*gamedata*"]))
        self.assertFalse(written)


class RunChangedTombstoneGuardTests(unittest.TestCase):
    def test_tombstone_inside_install_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            victim = os.path.join(tmp, "data", "gone.bin")
            os.makedirs(os.path.dirname(victim))
            with open(victim, "wb") as fh:
                fh.write(b"keep")
            ex = make_extractor(tmp, read_only_root=tmp, jobs=1)
            with mock.patch.object(core, "merged_view",
                                   return_value=({}, {"data/gone.bin"}, {})), \
                    mock.patch.object(core, "changed_paths", return_value=[]):
                ex.run_changed(None, [])
            self.assertTrue(os.path.exists(victim))
            self.assertEqual(ex.deleted, 0)
            self.assertEqual(len(ex.errors), 1)

    def test_unsafe_tombstone_path_is_reported(self):
        with tempfile.TemporaryDirectory() as tmp:
            ex = make_extractor(tmp, jobs=1)
            with mock.patch.object(core, "merged_view",
                                   return_value=({}, {"../evil.bin"}, {})), \
                    mock.patch.object(core, "changed_paths", return_value=[]):
                ex.run_changed(None, [])
            self.assertEqual(len(ex.errors), 1)


if __name__ == "__main__":
    unittest.main()
